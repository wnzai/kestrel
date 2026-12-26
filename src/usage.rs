use std::{
    sync::Arc,
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use axum::{body::Bytes, http::StatusCode};
use serde_json::{Value, json};

use crate::{
    ledger::{RecordContext, UsageLedger},
    sessions::{PendingTurn, SessionStore},
    status::{Recent, TraceCompletion},
    task::{Ledger, Ticket},
};

const MAX_JSON_SAMPLE_BYTES: usize = 4 * 1024 * 1024;

#[derive(Clone, Copy, Default)]
pub struct Tokens {
    input: Option<u64>,
    output: Option<u64>,
    total: Option<u64>,
    cache_read: Option<u64>,
    cache_write: Option<u64>,
}

impl Tokens {
    pub fn from_json(body: &Value) -> Self {
        // OpenAI puts usage at the top level, the Responses API under
        // `response`, Anthropic's `message_start` event under `message`,
        // and Gemini under `usageMetadata`.
        let usage = [
            &body["usage"],
            &body["response"]["usage"],
            &body["message"]["usage"],
        ]
        .into_iter()
        .find(|usage| !usage.is_null())
        .unwrap_or(&Value::Null);

        if usage.is_null()
            && let Some(gm) = body.get("usageMetadata").filter(|v| v.is_object())
        {
            let input = gm["promptTokenCount"].as_u64();
            let output = gm["candidatesTokenCount"].as_u64();
            let total = gm["totalTokenCount"].as_u64();
            let cache_read = gm["cachedContentTokenCount"].as_u64();
            return Self {
                input,
                output,
                total,
                cache_read,
                cache_write: None,
            };
        }

        let base_input = usage["input_tokens"]
            .as_u64()
            .or_else(|| usage["prompt_tokens"].as_u64());
        let anthropic_cache_create = usage["cache_creation_input_tokens"].as_u64();
        let anthropic_cache_read = usage["cache_read_input_tokens"].as_u64();
        let openai_cached = usage["prompt_tokens_details"]["cached_tokens"]
            .as_u64()
            .or_else(|| usage["input_tokens_details"]["cached_tokens"].as_u64());
        let cache_read = anthropic_cache_read.or(openai_cached);
        let cache_write = anthropic_cache_create;

        // In Anthropic responses, `input_tokens` excludes cache_read & cache_creation.
        // In OpenAI responses, `prompt_tokens` / `input_tokens` already includes cached_tokens.
        let input = match (base_input, anthropic_cache_create, anthropic_cache_read) {
            (None, None, None) => None,
            (b, c, r) => Some(
                b.unwrap_or(0)
                    .saturating_add(c.unwrap_or(0))
                    .saturating_add(r.unwrap_or(0)),
            ),
        };
        let output = usage["output_tokens"]
            .as_u64()
            .or_else(|| usage["completion_tokens"].as_u64());
        let total = usage["total_tokens"].as_u64();
        let (input, output) = match (input, output, total) {
            (Some(i), None, Some(t)) => (Some(i), Some(t.saturating_sub(i))),
            (None, Some(o), Some(t)) => (Some(t.saturating_sub(o)), Some(o)),
            (i, o, _) => (i, o),
        };
        Self {
            input,
            output,
            total,
            cache_read,
            cache_write,
        }
    }

    fn update(&mut self, newer: Self) {
        self.input = newer.input.or(self.input);
        self.output = newer.output.or(self.output);
        self.total = newer.total.or(self.total);
        self.cache_read = newer.cache_read.or(self.cache_read);
        self.cache_write = newer.cache_write.or(self.cache_write);
    }

    pub fn add(&mut self, other: Self) {
        for (total, reported) in [
            (&mut self.input, other.input),
            (&mut self.output, other.output),
            (&mut self.total, other.total),
            (&mut self.cache_read, other.cache_read),
            (&mut self.cache_write, other.cache_write),
        ] {
            if let Some(reported) = reported {
                *total = Some(total.unwrap_or(0).saturating_add(reported));
            }
        }
    }

    pub fn json(self) -> Value {
        json!({"input": self.input, "output": self.output, "total": self.total})
    }

    pub fn from_headers(headers: &axum::http::HeaderMap) -> Self {
        let header_u64 = |names: &[&str]| {
            names.iter().find_map(|name| {
                headers
                    .get(*name)
                    .and_then(|v| v.to_str().ok())
                    .and_then(|s| s.trim().parse::<u64>().ok())
            })
        };
        Self {
            input: header_u64(&["x-usage-input-tokens", "x-ratelimit-tokens-input"]),
            output: header_u64(&["x-usage-output-tokens", "x-ratelimit-tokens-output"]),
            total: header_u64(&["x-usage-total-tokens"]),
            cache_read: header_u64(&["x-usage-cache-read-tokens"]),
            cache_write: header_u64(&["x-usage-cache-write-tokens"]),
        }
    }

    pub fn input(self) -> Option<u64> {
        self.input
    }

    pub fn output(self) -> Option<u64> {
        self.output
    }

    pub fn cache_read(self) -> Option<u64> {
        self.cache_read
    }

    pub fn cache_write(self) -> Option<u64> {
        self.cache_write
    }
}

pub struct Chunk {
    pub bytes: Bytes,
    pub tokens: Tokens,
    pub completed_response: Option<Value>,
    pub parsed: Option<Value>,
}

impl From<Bytes> for Chunk {
    fn from(bytes: Bytes) -> Self {
        Self {
            bytes,
            tokens: Tokens::default(),
            completed_response: None,
            parsed: None,
        }
    }
}

pub struct Report {
    route: String,
    status: StatusCode,
    started: Instant,
    task: Option<(Arc<Ledger>, Ticket)>,
    usage_ledger: Option<(Arc<UsageLedger>, RecordContext)>,
    trace: Option<(Arc<Recent>, u64)>,
    session_capture: Option<(Arc<SessionStore>, PendingTurn)>,
    completed_response: Option<Value>,
    expected_bytes: Option<u64>,
    output_bytes: u64,
    tokens: Tokens,
    json_sample: Option<crate::decompress::Buffer>,
    eof: bool,
    failed: bool,
}

impl Report {
    pub fn new(
        route: &str,
        status: StatusCode,
        task: Option<(Arc<Ledger>, Ticket)>,
        expected_bytes: Option<u64>,
        inspect_json: bool,
    ) -> Self {
        Self {
            route: crate::public_path(route).to_owned(),
            status,
            started: Instant::now(),
            task,
            usage_ledger: None,
            trace: None,
            session_capture: None,
            completed_response: None,
            expected_bytes,
            output_bytes: 0,
            tokens: Tokens::default(),
            json_sample: if inspect_json {
                crate::decompress::Buffer::new().ok()
            } else {
                None
            },
            eof: false,
            failed: false,
        }
    }

    pub fn with_started(mut self, started: Instant) -> Self {
        self.started = started;
        self
    }

    pub fn with_usage_ledger(
        mut self,
        ledger: Arc<UsageLedger>,
        ctx: RecordContext,
        header_tokens: Tokens,
    ) -> Self {
        self.tokens.update(header_tokens);
        self.usage_ledger = Some((ledger, ctx));
        self
    }

    pub fn with_trace(mut self, recent: Arc<Recent>, seq: u64) -> Self {
        self.trace = Some((recent, seq));
        self
    }

    pub fn with_session_capture(mut self, store: Arc<SessionStore>, turn: PendingTurn) -> Self {
        self.session_capture = Some((store, turn));
        self
    }

    pub fn observe(&mut self, chunk: &Chunk) {
        self.output_bytes = self.output_bytes.saturating_add(chunk.bytes.len() as u64);
        self.tokens.update(chunk.tokens);
        if let Some(resp) = &chunk.completed_response {
            self.completed_response = Some(resp.clone());
        }
        // Streaming error responses share the JSON budget. Skip optional
        // inspection if the sample would exceed either limit.
        if let Some(sample) = &mut self.json_sample
            && sample.extend(&chunk.bytes, MAX_JSON_SAMPLE_BYTES).is_err()
        {
            self.json_sample = None;
        }
    }

    pub fn eof(&mut self) {
        self.eof = true;
    }

    pub fn failed(&mut self) {
        self.failed = true;
    }
}

impl Drop for Report {
    fn drop(&mut self) {
        let complete = !self.failed && (self.eof || self.expected_bytes == Some(self.output_bytes));
        let duration_ms = self.started.elapsed().as_secs_f64() * 1000.0;
        let mut parsed_json: Option<Value> = None;
        if complete
            && let Some(sample) = self.json_sample.take()
            && let Ok(bytes) = sample.finish()
            && let Ok(body) = serde_json::from_slice::<Value>(&bytes)
        {
            self.tokens.update(Tokens::from_json(&body));
            parsed_json = Some(body);
        }

        if complete
            && self.status.is_success()
            && let Some((store, turn)) = &self.session_capture
        {
            if let Some(resp) = &self.completed_response {
                store.record_response(turn, resp);
            } else if let Some(body) = &parsed_json
                && body.get("object").and_then(Value::as_str) == Some("response")
            {
                store.record_response(turn, body);
            }
        }

        let recorded = if let Some((usage_ledger, ctx)) = &self.usage_ledger {
            Some(usage_ledger.record_completion_detailed(
                ctx,
                self.status.as_u16(),
                !complete,
                self.output_bytes,
                self.tokens.input(),
                self.tokens.output(),
                self.tokens.cache_read(),
                self.tokens.cache_write(),
                Some(duration_ms),
            ))
        } else {
            None
        };

        if let Some((recent, seq)) = &self.trace {
            recent.complete_trace(
                *seq,
                TraceCompletion {
                    duration_ms,
                    input_tokens: recorded
                        .as_ref()
                        .map(|r| r.input_tokens)
                        .unwrap_or_else(|| self.tokens.input().unwrap_or(0)),
                    output_tokens: recorded
                        .as_ref()
                        .map(|r| r.output_tokens)
                        .unwrap_or_else(|| self.tokens.output().unwrap_or(0)),
                    cache_read_tokens: recorded
                        .as_ref()
                        .map(|r| r.cache_read_tokens)
                        .unwrap_or_else(|| self.tokens.cache_read().unwrap_or(0)),
                    cache_write_tokens: recorded
                        .as_ref()
                        .map(|r| r.cache_write_tokens)
                        .unwrap_or_else(|| self.tokens.cache_write().unwrap_or(0)),
                    priced: recorded.as_ref().is_none_or(|r| r.priced),
                    cost_usd: recorded.as_ref().map(|r| r.cost_usd).unwrap_or(0.0),
                    cache_saved_usd: recorded.as_ref().map(|r| r.cache_saved_usd).unwrap_or(0.0),
                    incomplete_stream: !complete,
                },
            );
        }

        let task = self.task.as_ref().map(|(ledger, ticket)| {
            let recorded_tokens = if complete {
                self.tokens
            } else {
                Tokens::default()
            };
            let (bytes, tokens) = ledger.record_output(*ticket, self.output_bytes, recorded_tokens);
            json!({"number": ticket.number, "output_bytes": bytes, "model_tokens": tokens.json()})
        });
        let time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        crate::paths::write_stderr_line(json!({
            "event": "response_usage",
            "time_unix_ms": time.as_millis(),
            "route": self.route,
            "status": self.status.as_u16(),
            "output_bytes": self.output_bytes,
            "model_tokens": self.tokens.json(),
            "complete": complete,
            "task": task,
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::Tokens;
    use serde_json::json;

    #[test]
    fn reads_usage_from_openai_responses_and_anthropic_shapes() {
        for (body, input, output) in [
            (
                json!({"usage": {"prompt_tokens": 3, "completion_tokens": 2}}),
                3,
                2,
            ),
            (
                json!({"response": {"usage": {"input_tokens": 4, "output_tokens": 1}}}),
                4,
                1,
            ),
            // Anthropic message_start: input tokens live under `message`.
            (
                json!({"type": "message_start", "message": {"usage": {"input_tokens": 9, "output_tokens": 1}}}),
                9,
                1,
            ),
        ] {
            let tokens = Tokens::from_json(&body);
            assert_eq!(
                (tokens.input, tokens.output),
                (Some(input), Some(output)),
                "{body}"
            );
        }
    }

    #[test]
    fn reads_cache_tokens_across_anthropic_openai_and_gemini() {
        let ant = Tokens::from_json(&json!({
            "usage": {
                "input_tokens": 100,
                "cache_read_input_tokens": 800,
                "cache_creation_input_tokens": 200,
                "output_tokens": 50
            }
        }));
        assert_eq!(ant.input(), Some(1100));
        assert_eq!(ant.output(), Some(50));
        assert_eq!(ant.cache_read(), Some(800));
        assert_eq!(ant.cache_write(), Some(200));

        let oai = Tokens::from_json(&json!({
            "usage": {
                "prompt_tokens": 1000,
                "completion_tokens": 40,
                "prompt_tokens_details": { "cached_tokens": 750 }
            }
        }));
        assert_eq!(oai.input(), Some(1000));
        assert_eq!(oai.output(), Some(40));
        assert_eq!(oai.cache_read(), Some(750));
        assert_eq!(oai.cache_write(), None);

        let gem = Tokens::from_json(&json!({
            "usageMetadata": {
                "promptTokenCount": 500,
                "candidatesTokenCount": 60,
                "cachedContentTokenCount": 400
            }
        }));
        assert_eq!(gem.input(), Some(500));
        assert_eq!(gem.output(), Some(60));
        assert_eq!(gem.cache_read(), Some(400));
    }
}
