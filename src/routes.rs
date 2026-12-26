use crate::{Config, upstream_url};
use clap::Args;
use reqwest::{Response, Url};
use serde_json::{Value, json};
use std::{
    collections::VecDeque,
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Args, Default)]
pub struct Routes {
    /// Override the default for /v1/messages.
    #[arg(long,env="MAGPIE_RUST_ANTHROPIC_UPSTREAM",value_parser=upstream_url)]
    pub anthropic_upstream: Option<Url>,
    /// Override the default for OpenAI responses, chat completions and models.
    #[arg(long,env="MAGPIE_RUST_OPENAI_UPSTREAM",value_parser=upstream_url)]
    pub openai_upstream: Option<Url>,
    /// Ordered, trusted backup URLs. Each receives the original credentials and body.
    #[arg(long,env="MAGPIE_RUST_FALLBACK_UPSTREAMS",value_delimiter=',',value_parser=upstream_url)]
    pub fallback: Vec<Url>,
}
impl Routes {
    pub fn settings(&self) -> String {
        let mut out = String::new();
        for (key, url) in [
            ("ANTHROPIC_UPSTREAM", &self.anthropic_upstream),
            ("OPENAI_UPSTREAM", &self.openai_upstream),
        ] {
            if let Some(url) = url {
                out.push_str(&format!("MAGPIE_RUST_{key}={url}\n"));
            }
        }
        if !self.fallback.is_empty() {
            out.push_str(&format!(
                "MAGPIE_RUST_FALLBACK_UPSTREAMS={}\n",
                self.fallback
                    .iter()
                    .map(Url::as_str)
                    .collect::<Vec<_>>()
                    .join(",")
            ));
        }
        out
    }
}
impl Config {
    pub fn targets(&self, path: Option<&str>) -> Vec<&Url> {
        let r = &self.routes;
        let primary = match path.map(|p| p.trim_end_matches('/')) {
            Some("/v1/messages") => r.anthropic_upstream.as_ref(),
            Some("/v1/responses" | "/v1/chat/completions" | "/v1/models") => {
                r.openai_upstream.as_ref()
            }
            Some(p) if p.starts_with("/v1/responses/") => r.openai_upstream.as_ref(),
            _ => None,
        }
        .unwrap_or(&self.upstream);
        let mut urls = vec![primary];
        let overrides = [r.anthropic_upstream.as_ref(), r.openai_upstream.as_ref()];
        for url in overrides
            .into_iter()
            .flatten()
            .filter(|_| path.is_none())
            .chain(&r.fallback)
        {
            if !urls.contains(&url) {
                urls.push(url);
            }
        }
        urls
    }
}

#[derive(Default)]
pub struct History {
    pub current: Option<String>,
    pub count: u64,
    pub events: VecDeque<Value>,
}
impl History {
    pub fn change(&mut self, from: &Url, to: &Url, reason: &str) {
        self.count += 1;
        let event = json!({"event":"failover","from":from.origin().ascii_serialization(),"to":to.origin().ascii_serialization(),"reason":reason,"time_unix_ms":SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis()});
        crate::paths::write_stderr_line(&event);
        if self.events.len() == 20 {
            self.events.pop_front();
        }
        self.events.push_back(event);
    }

    pub fn change_named(
        &mut self,
        from: &Url,
        to: &Url,
        reason: &str,
        group: Option<&str>,
        provider_from: &str,
        provider_to: &str,
    ) {
        self.count += 1;
        let event = json!({
            "event": "failover",
            "from": from.origin().ascii_serialization(),
            "to": to.origin().ascii_serialization(),
            "provider_from": provider_from,
            "provider_to": provider_to,
            "group": group,
            "reason": reason,
            "time_unix_ms": SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis(),
        });
        crate::paths::write_stderr_line(&event);
        if self.events.len() == 20 {
            self.events.pop_front();
        }
        self.events.push_back(event);
    }
}

// Inspect only bounded, non-streaming error payloads. Replay consumed chunks
// unmodified if the response doesn't explicitly indicate exhausted quota.
pub async fn classify(response: Response) -> (Response, Option<&'static str>) {
    classify_for_failover(response, false).await
}

pub async fn classify_for_failover(
    mut response: Response,
    allow_auth_failover: bool,
) -> (Response, Option<&'static str>) {
    let reason = match response.status().as_u16() {
        401 if allow_auth_failover => Some("http_401"),
        403 if allow_auth_failover => Some("http_403"),
        429 => Some("http_429"),
        500 => Some("http_500"),
        502 => Some("http_502"),
        503 => Some("http_503"),
        504 => Some("http_504"),
        501 | 505..=599 => Some("http_5xx"),
        422 | 402 => None,
        _ => return (response, None),
    };
    if reason.is_some()
        || response
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .is_some_and(|v| v.starts_with("text/event-stream"))
    {
        return (response, reason);
    }
    // Inspect decoded quota errors, then replay the same bytes if the caller
    // needs to forward the response. A failed decoder must reach the normal
    // upstream error path instead of becoming a successful, truncated body.
    let Ok(decoding) = crate::decompress::prepare(response.headers_mut(), false, false) else {
        return (response, None);
    };
    let mut rebuilt = axum::http::Response::builder()
        .status(response.status())
        .version(response.version());
    *rebuilt.headers_mut().unwrap() = response.headers().clone();
    use futures_util::StreamExt;
    let mut stream = Box::pin(decoding.stream(response));
    let mut buf = Vec::new();
    let mut complete = false;
    let mut error = None;
    while buf.len() <= 65536 {
        match tokio::time::timeout(std::time::Duration::from_secs(5), stream.next()).await {
            Ok(Some(Ok(chunk))) => buf.extend_from_slice(&chunk),
            Ok(None) => {
                complete = true;
                break;
            }
            Ok(Some(Err(e))) => {
                error = Some(e);
                break;
            }
            Err(_) => break,
        }
    }
    let mut result = None;
    if complete {
        let json = serde_json::from_slice::<Value>(&buf).ok();
        let text = json
            .as_ref()
            .map(|v| {
                [
                    &v["error"]["code"],
                    &v["error"]["message"],
                    &v["error"]["type"],
                    &v["error"],
                    &v["message"],
                    &v["detail"],
                    &v["code"],
                ]
                .into_iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(" ")
            })
            .unwrap_or_else(|| String::from_utf8_lossy(&buf).into_owned())
            .to_lowercase();
        if (text.contains("budget") || text.contains("quota"))
            && [
                "exhaust",
                "exceed",
                "insufficient",
                "depleted",
                "reached",
                "used up",
                "no remaining",
            ]
            .iter()
            .any(|w| text.contains(w))
        {
            result = Some("quota_exhausted");
        }
    }
    let chunks = futures_util::stream::iter([Ok(axum::body::Bytes::from(buf))])
        .chain(futures_util::stream::iter(error.map(Err)))
        .chain(stream);
    (
        rebuilt
            .body(reqwest::Body::wrap_stream(chunks))
            .unwrap()
            .into(),
        result,
    )
}
