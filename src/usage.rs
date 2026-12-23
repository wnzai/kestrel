use std::{
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

use axum::{body::Bytes, http::StatusCode};
use serde_json::{Value, json};

use crate::{
    ledger::{RecordContext, UsageLedger},
    task::{Ledger, Ticket},
};

const MAX_JSON_SAMPLE_BYTES: usize = 1024 * 1024;

#[derive(Clone, Copy, Default)]
pub struct Tokens {
    input: Option<u64>,
    output: Option<u64>,
    total: Option<u64>,
}

impl Tokens {
    pub fn from_json(body: &Value) -> Self {
        // OpenAI puts usage at the top level, the Responses API under
        // `response`, and Anthropic's `message_start` event under `message`.
        let usage = [
            &body["usage"],
            &body["response"]["usage"],
            &body["message"]["usage"],
        ]
        .into_iter()
        .find(|usage| !usage.is_null())
        .unwrap_or(&Value::Null);
        Self {
            input: usage["input_tokens"]
                .as_u64()
                .or_else(|| usage["prompt_tokens"].as_u64()),
            output: usage["output_tokens"]
                .as_u64()
                .or_else(|| usage["completion_tokens"].as_u64()),
            total: usage["total_tokens"].as_u64(),
        }
    }

    fn update(&mut self, newer: Self) {
        self.input = newer.input.or(self.input);
        self.output = newer.output.or(self.output);
        self.total = newer.total.or(self.total);
    }

    pub fn add(&mut self, other: Self) {
        for (total, reported) in [
            (&mut self.input, other.input),
            (&mut self.output, other.output),
            (&mut self.total, other.total),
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
        }
    }

    pub fn input(self) -> Option<u64> {
        self.input
    }

    pub fn output(self) -> Option<u64> {
        self.output
    }
}

pub struct Chunk {
    pub bytes: Bytes,
    pub tokens: Tokens,
}

impl From<Bytes> for Chunk {
    fn from(bytes: Bytes) -> Self {
        Self {
            bytes,
            tokens: Tokens::default(),
        }
    }
}

pub struct Report {
    route: String,
    status: StatusCode,
    task: Option<(Arc<Ledger>, Ticket)>,
    usage_ledger: Option<(Arc<UsageLedger>, RecordContext)>,
    expected_bytes: Option<u64>,
    output_bytes: u64,
    tokens: Tokens,
    json_sample: Option<Vec<u8>>,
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
            task,
            usage_ledger: None,
            expected_bytes,
            output_bytes: 0,
            tokens: Tokens::default(),
            json_sample: inspect_json.then(Vec::new),
            eof: false,
            failed: false,
        }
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

    pub fn observe(&mut self, chunk: &Chunk) {
        self.output_bytes = self.output_bytes.saturating_add(chunk.bytes.len() as u64);
        self.tokens.update(chunk.tokens);
        if let Some(sample) = &mut self.json_sample {
            if sample.len() + chunk.bytes.len() <= MAX_JSON_SAMPLE_BYTES {
                sample.extend_from_slice(&chunk.bytes);
            } else {
                self.json_sample = None;
            }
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
        if complete
            && let Some(sample) = &self.json_sample
            && let Ok(body) = serde_json::from_slice::<Value>(sample)
        {
            self.tokens.update(Tokens::from_json(&body));
        }

        if let Some((usage_ledger, ctx)) = &self.usage_ledger {
            usage_ledger.record_completion(
                ctx,
                self.status.as_u16(),
                !complete,
                self.output_bytes,
                self.tokens.input(),
                self.tokens.output(),
            );
        }

        let task = self.task.as_ref().map(|(ledger, ticket)| {
            let (bytes, tokens) = ledger.record_output(*ticket, self.output_bytes, self.tokens);
            json!({"number": ticket.number, "output_bytes": bytes, "model_tokens": tokens.json()})
        });
        let time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        eprintln!(
            "{}",
            json!({
                "event": "response_usage",
                "time_unix_ms": time.as_millis(),
                "route": self.route,
                "status": self.status.as_u16(),
                "output_bytes": self.output_bytes,
                "model_tokens": self.tokens.json(),
                "complete": complete,
                "task": task,
            })
        );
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
}
