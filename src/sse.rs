use std::{
    borrow::Cow,
    collections::{HashMap, HashSet},
    io,
};

use axum::body::Bytes;
use futures_util::{Stream, StreamExt, pin_mut};
use serde_json::Value;

use crate::usage::{Chunk, Tokens};

const MAX_EVENT_BYTES: usize = 1024 * 1024;
const MAX_RESPONSES_ITEMS: usize = 1024;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Default,
    ChatCompletions,
    Messages,
    Responses,
}

#[derive(Default)]
struct ChatState {
    terminated: bool,
}

#[derive(Default)]
struct MessagesState {
    terminated: bool,
}

struct OpenItem {
    kind: String,
    id: Option<String>,
}

#[derive(Default)]
struct ResponsesState {
    created: bool,
    terminated: bool,
    open_items: HashMap<u64, OpenItem>,
    seen_indices: HashSet<u64>,
}

fn valid_json_object(s: &str) -> bool {
    serde_json::from_str::<Value>(s).is_ok_and(|v| v.is_object())
}

fn valid_function_call_item(item: &serde_json::Map<String, Value>) -> bool {
    let call_id = item
        .get("call_id")
        .and_then(Value::as_str)
        .is_some_and(|s| !s.is_empty());
    let name = item
        .get("name")
        .and_then(Value::as_str)
        .is_some_and(|s| !s.is_empty());
    let args = item
        .get("arguments")
        .and_then(Value::as_str)
        .is_some_and(valid_json_object);
    call_id && name && args
}

impl ResponsesState {
    fn observe(&mut self, event_name: Option<&str>, chunk: &Value) -> Result<(), &'static str> {
        let kind = chunk["type"].as_str().ok_or("invalid_responses_sse")?;
        if let Some(ev) = event_name.filter(|s| !s.is_empty())
            && ev != kind
        {
            return Err("responses_lifecycle_error");
        }
        if self.terminated {
            return Err("responses_lifecycle_error");
        }
        match kind {
            "error" => {
                self.terminated = true;
                Ok(())
            }
            "response.created" => {
                if self.created {
                    return Err("responses_lifecycle_error");
                }
                if !chunk["response"]["id"]
                    .as_str()
                    .is_some_and(|s| !s.is_empty())
                {
                    return Err("invalid_responses_sse");
                }
                self.created = true;
                Ok(())
            }
            "response.in_progress" | "response.queued" => {
                if !self.created {
                    return Err("responses_lifecycle_error");
                }
                Ok(())
            }
            "response.output_item.added" => {
                if !self.created {
                    return Err("responses_lifecycle_error");
                }
                let idx = chunk["output_index"]
                    .as_u64()
                    .ok_or("invalid_responses_sse")?;
                let item = chunk["item"].as_object().ok_or("invalid_responses_sse")?;
                let item_type = item
                    .get("type")
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty())
                    .ok_or("invalid_responses_sse")?;
                if self.seen_indices.len() >= MAX_RESPONSES_ITEMS || !self.seen_indices.insert(idx)
                {
                    return Err("responses_lifecycle_error");
                }
                let item_id = item.get("id").and_then(Value::as_str).map(str::to_owned);
                self.open_items.insert(
                    idx,
                    OpenItem {
                        kind: item_type.to_owned(),
                        id: item_id,
                    },
                );
                Ok(())
            }
            "response.function_call_arguments.delta" | "response.function_call_arguments.done" => {
                if !self.created {
                    return Err("responses_lifecycle_error");
                }
                let idx = chunk["output_index"]
                    .as_u64()
                    .ok_or("invalid_responses_sse")?;
                let open = self
                    .open_items
                    .get(&idx)
                    .ok_or("responses_lifecycle_error")?;
                if open.kind != "function_call" {
                    return Err("responses_lifecycle_error");
                }
                if let (Some(expected), Some(actual)) =
                    (open.id.as_deref(), chunk["item_id"].as_str())
                    && expected != actual
                {
                    return Err("responses_lifecycle_error");
                }
                if kind == "response.function_call_arguments.delta" {
                    if chunk["delta"].as_str().is_none() {
                        return Err("invalid_responses_sse");
                    }
                } else if !chunk["arguments"].as_str().is_some_and(valid_json_object) {
                    return Err("invalid_responses_sse");
                }
                Ok(())
            }
            "response.content_part.added"
            | "response.content_part.done"
            | "response.output_text.delta"
            | "response.output_text.done"
            | "response.output_text.annotation.added"
            | "response.refusal.delta"
            | "response.refusal.done" => {
                if !self.created {
                    return Err("responses_lifecycle_error");
                }
                let idx = chunk["output_index"]
                    .as_u64()
                    .ok_or("invalid_responses_sse")?;
                let open = self
                    .open_items
                    .get(&idx)
                    .ok_or("responses_lifecycle_error")?;
                if open.kind != "message" {
                    return Err("responses_lifecycle_error");
                }
                if let (Some(expected), Some(actual)) =
                    (open.id.as_deref(), chunk["item_id"].as_str())
                    && expected != actual
                {
                    return Err("responses_lifecycle_error");
                }
                Ok(())
            }
            "response.reasoning_summary_part.added"
            | "response.reasoning_summary_part.done"
            | "response.reasoning_summary_text.delta"
            | "response.reasoning_summary_text.done" => {
                if !self.created {
                    return Err("responses_lifecycle_error");
                }
                let idx = chunk["output_index"]
                    .as_u64()
                    .ok_or("invalid_responses_sse")?;
                let open = self
                    .open_items
                    .get(&idx)
                    .ok_or("responses_lifecycle_error")?;
                if open.kind != "reasoning" {
                    return Err("responses_lifecycle_error");
                }
                if let (Some(expected), Some(actual)) =
                    (open.id.as_deref(), chunk["item_id"].as_str())
                    && expected != actual
                {
                    return Err("responses_lifecycle_error");
                }
                Ok(())
            }
            "response.web_search_call.in_progress"
            | "response.web_search_call.searching"
            | "response.web_search_call.completed" => {
                if !self.created {
                    return Err("responses_lifecycle_error");
                }
                let idx = chunk["output_index"]
                    .as_u64()
                    .ok_or("invalid_responses_sse")?;
                let open = self
                    .open_items
                    .get(&idx)
                    .ok_or("responses_lifecycle_error")?;
                if open.kind != "web_search_call" {
                    return Err("responses_lifecycle_error");
                }
                if let (Some(expected), Some(actual)) =
                    (open.id.as_deref(), chunk["item_id"].as_str())
                    && expected != actual
                {
                    return Err("responses_lifecycle_error");
                }
                Ok(())
            }
            "response.output_item.done" => {
                if !self.created {
                    return Err("responses_lifecycle_error");
                }
                let idx = chunk["output_index"]
                    .as_u64()
                    .ok_or("invalid_responses_sse")?;
                let item = chunk["item"].as_object().ok_or("invalid_responses_sse")?;
                let item_type = item
                    .get("type")
                    .and_then(Value::as_str)
                    .ok_or("invalid_responses_sse")?;
                let open = self
                    .open_items
                    .remove(&idx)
                    .ok_or("responses_lifecycle_error")?;
                if open.kind != item_type {
                    return Err("responses_lifecycle_error");
                }
                if let (Some(expected), Some(actual)) =
                    (open.id.as_deref(), item.get("id").and_then(Value::as_str))
                    && expected != actual
                {
                    return Err("responses_lifecycle_error");
                }
                if item_type == "function_call" && !valid_function_call_item(item) {
                    return Err("invalid_responses_sse");
                }
                Ok(())
            }
            "response.completed" => {
                if !self.created || !self.open_items.is_empty() {
                    return Err("responses_lifecycle_error");
                }
                let resp = chunk["response"]
                    .as_object()
                    .ok_or("invalid_responses_sse")?;
                if let Some(status) = resp.get("status").and_then(Value::as_str)
                    && status != "completed"
                {
                    return Err("responses_lifecycle_error");
                }
                if let Some(output) = resp.get("output").and_then(Value::as_array) {
                    for item in output {
                        if let Some(obj) = item.as_object()
                            && obj.get("type").and_then(Value::as_str) == Some("function_call")
                            && !valid_function_call_item(obj)
                        {
                            return Err("invalid_responses_sse");
                        }
                    }
                }
                self.terminated = true;
                Ok(())
            }
            "response.incomplete" | "response.failed" | "response.cancelled" => {
                if !self.created {
                    return Err("responses_lifecycle_error");
                }
                self.terminated = true;
                Ok(())
            }
            other if other.starts_with("response.") => {
                if !self.created {
                    return Err("responses_lifecycle_error");
                }
                Ok(())
            }
            _ => Err("invalid_responses_sse"),
        }
    }
}

pub fn validated(
    upstream: impl Stream<Item = reqwest::Result<Bytes>> + Send,
    mode: Mode,
    report_error: impl Fn(&'static str) + Send,
) -> impl Stream<Item = Result<Chunk, io::Error>> + Send {
    async_stream::try_stream! {
        pin_mut!(upstream);
        let mut event = Vec::new();
        let mut tools_seen = HashSet::new();
        let mut chat = ChatState::default();
        let mut messages = MessagesState::default();
        let mut responses = ResponsesState::default();
        let mut pending_cr = false;
        let mut line_is_empty = true;

        loop {
            let next = upstream.next().await;
            let eof = next.is_none();
            let chunk = match next {
                Some(Ok(chunk)) => chunk,
                Some(Err(err)) => {
                    report_error("upstream_body_error");
                    Err(io::Error::other(err))?
                }
                None => Bytes::new(),
            };
            // A CR at a chunk boundary is kept pending so CRLF stays in the same event.
            for byte in chunk.iter().copied().map(Some).chain(eof.then_some(None)) {
                if pending_cr && byte != Some(b'\n') {
                    if line_is_empty {
                        yield finish_event(&mut event, mode, &mut tools_seen, &mut chat, &mut messages, &mut responses, &report_error)?;
                    }
                    line_is_empty = true;
                }
                pending_cr = byte == Some(b'\r');
                let Some(byte) = byte else { break };
                event.push(byte);
                if event.len() > MAX_EVENT_BYTES {
                    let reason = "sse_event_too_large";
                    report_error(reason);
                    Err(io::Error::other(reason))?;
                }
                match byte {
                    b'\n' => {
                        if line_is_empty {
                            yield finish_event(&mut event, mode, &mut tools_seen, &mut chat, &mut messages, &mut responses, &report_error)?;
                        }
                        line_is_empty = true;
                    }
                    b'\r' => {}
                    _ => line_is_empty = false,
                }
            }
            if eof {
                match mode {
                    Mode::Responses => {
                        if !event.is_empty() || !responses.terminated {
                            let reason = "incomplete_responses_stream";
                            report_error(reason);
                            Err(io::Error::other(reason))?;
                        }
                    }
                    Mode::Messages => {
                        if !event.is_empty() || !messages.terminated {
                            let reason = "incomplete_messages_stream";
                            report_error(reason);
                            Err(io::Error::other(reason))?;
                        }
                    }
                    Mode::ChatCompletions => {
                        if !event.is_empty() || !chat.terminated {
                            let reason = "incomplete_chat_stream";
                            report_error(reason);
                            Err(io::Error::other(reason))?;
                        }
                    }
                    Mode::Default => {
                        if !event.is_empty() {
                            yield Chunk::from(Bytes::from(event));
                        }
                    }
                }
                break;
            }
        }
    }
}

fn finish_event(
    event: &mut Vec<u8>,
    mode: Mode,
    tools_seen: &mut HashSet<u64>,
    chat: &mut ChatState,
    messages: &mut MessagesState,
    responses: &mut ResponsesState,
    report_error: &impl Fn(&'static str),
) -> io::Result<Chunk> {
    let event = Bytes::from(std::mem::take(event));
    // Fast path: avoid heap allocation when an SSE event carries a single `data:` line.
    let mut data: Option<Cow<'_, [u8]>> = None;
    let mut event_name = None;
    let fields = event.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&event);
    for line in fields.split(|byte| matches!(byte, b'\r' | b'\n')) {
        if let Some(value) = line.strip_prefix(b"event:") {
            let trimmed = value.strip_prefix(b" ").unwrap_or(value);
            match std::str::from_utf8(trimmed) {
                Ok(name) => event_name = Some(name),
                Err(_) if mode == Mode::Responses => {
                    let reason = "invalid_responses_sse";
                    report_error(reason);
                    return Err(io::Error::other(reason));
                }
                Err(_) => {}
            }
        } else if let Some(value) = line.strip_prefix(b"data:") {
            let trimmed = value.strip_prefix(b" ").unwrap_or(value);
            match &mut data {
                None => data = Some(Cow::Borrowed(trimmed)),
                Some(existing) => {
                    let buf = existing.to_mut();
                    buf.push(b'\n');
                    buf.extend_from_slice(trimmed);
                }
            }
        }
    }
    let data = data.as_deref().unwrap_or(&[]);
    if mode == Mode::Responses {
        if data.is_empty() || (responses.terminated && data == b"[DONE]") {
            return Ok(event.into());
        }
        let Ok(chunk) = serde_json::from_slice::<Value>(data) else {
            let reason = "invalid_responses_sse";
            report_error(reason);
            return Err(io::Error::other(reason));
        };
        if let Err(reason) = responses.observe(event_name, &chunk) {
            report_error(reason);
            return Err(io::Error::other(reason));
        }
        let completed_response = matches!(
            chunk.get("type").and_then(Value::as_str),
            Some("response.completed" | "response.incomplete")
        )
        .then(|| chunk.get("response").cloned())
        .flatten();
        let tokens = Tokens::from_json(&chunk);
        return Ok(Chunk {
            bytes: event,
            tokens,
            completed_response,
            parsed: Some(chunk),
        });
    }
    if mode == Mode::Messages {
        if matches!(event_name, Some("message_stop" | "error")) {
            messages.terminated = true;
        }
        let Ok(chunk) = serde_json::from_slice::<Value>(data) else {
            return Ok(event.into());
        };
        if matches!(
            chunk.get("type").and_then(Value::as_str),
            Some("message_stop" | "error")
        ) {
            messages.terminated = true;
        }
        let tokens = Tokens::from_json(&chunk);
        return Ok(Chunk {
            bytes: event,
            tokens,
            completed_response: None,
            parsed: Some(chunk),
        });
    }
    if mode == Mode::ChatCompletions {
        if data == b"[DONE]" {
            chat.terminated = true;
            return Ok(event.into());
        }
        if matches!(event_name, Some("error")) {
            chat.terminated = true;
        }
    }
    let Ok(chunk) = serde_json::from_slice::<Value>(data) else {
        return Ok(event.into());
    };
    if mode == Mode::ChatCompletions && chunk.get("error").is_some_and(|v| !v.is_null()) {
        chat.terminated = true;
    }
    if let Some(choices) = chunk["choices"].as_array() {
        for choice in choices {
            let index = choice["index"].as_u64().unwrap_or(0);
            if choice["delta"]["tool_calls"]
                .as_array()
                .is_some_and(|calls| {
                    calls.iter().any(|call| {
                        [
                            &call["id"],
                            &call["function"]["name"],
                            &call["function"]["arguments"],
                        ]
                        .iter()
                        .any(|field| field.as_str().is_some_and(|text| !text.is_empty()))
                    })
                })
            {
                tools_seen.insert(index);
            }
            if choice["finish_reason"] == "tool_calls" && !tools_seen.remove(&index) {
                let reason = "empty_tool_calls";
                report_error(reason);
                return Err(io::Error::other(reason));
            }
            if mode == Mode::ChatCompletions
                && choice
                    .get("finish_reason")
                    .and_then(Value::as_str)
                    .is_some_and(|s| !s.is_empty())
            {
                chat.terminated = true;
            }
        }
    }
    let tokens = Tokens::from_json(&chunk);
    Ok(Chunk {
        bytes: event,
        tokens,
        completed_response: None,
        parsed: Some(chunk),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    async fn run_responses(
        chunks: Vec<reqwest::Result<Bytes>>,
    ) -> (Vec<Bytes>, Option<&'static str>) {
        let reported = Arc::new(Mutex::new(None));
        let reported_c = Arc::clone(&reported);
        let stream = validated(
            futures_util::stream::iter(chunks),
            Mode::Responses,
            move |reason| {
                *reported_c.lock().unwrap() = Some(reason);
            },
        );
        let mut out = Vec::new();
        let mut saw_err = false;
        pin_mut!(stream);
        while let Some(item) = stream.next().await {
            match item {
                Ok(chunk) => out.push(chunk.bytes),
                Err(_) => {
                    saw_err = true;
                    break;
                }
            }
        }
        let reason = *reported.lock().unwrap();
        assert_eq!(saw_err, reason.is_some());
        (out, reason)
    }

    #[tokio::test]
    async fn responses_sse_accepts_complete_lifecycle_and_rejects_truncation_or_violations() {
        let created = Bytes::from_static(
            b"event: response.created\ndata: {\"type\":\"response.created\",\"response\":{\"id\":\"resp_1\",\"status\":\"in_progress\"}}\n\n",
        );
        let added = Bytes::from_static(
            b"event: response.output_item.added\ndata: {\"type\":\"response.output_item.added\",\"output_index\":0,\"item\":{\"type\":\"function_call\",\"id\":\"fc_1\",\"call_id\":\"c1\",\"name\":\"f\",\"arguments\":\"\",\"status\":\"in_progress\"}}\n\n",
        );
        let delta = Bytes::from_static(
            b"event: response.function_call_arguments.delta\ndata: {\"type\":\"response.function_call_arguments.delta\",\"output_index\":0,\"item_id\":\"fc_1\",\"delta\":\"{\\\"a\\\":1}\"}\n\n",
        );
        let done_ok = Bytes::from_static(
            b"event: response.output_item.done\ndata: {\"type\":\"response.output_item.done\",\"output_index\":0,\"item\":{\"type\":\"function_call\",\"id\":\"fc_1\",\"call_id\":\"c1\",\"name\":\"f\",\"arguments\":\"{\\\"a\\\":1}\",\"status\":\"completed\"}}\n\n",
        );
        let completed = Bytes::from_static(
            b"event: response.completed\ndata: {\"type\":\"response.completed\",\"response\":{\"id\":\"resp_1\",\"status\":\"completed\",\"output\":[{\"type\":\"function_call\",\"id\":\"fc_1\",\"call_id\":\"c1\",\"name\":\"f\",\"arguments\":\"{\\\"a\\\":1}\",\"status\":\"completed\"}]}}\n\n",
        );

        // Complete valid lifecycle passes.
        let (out, err) = run_responses(vec![
            Ok(created.clone()),
            Ok(added.clone()),
            Ok(delta.clone()),
            Ok(done_ok.clone()),
            Ok(completed.clone()),
        ])
        .await;
        assert!(err.is_none());
        assert_eq!(out.len(), 5);

        // Truncated before response.completed fails with incomplete_responses_stream.
        let (_, err) = run_responses(vec![
            Ok(created.clone()),
            Ok(added.clone()),
            Ok(delta.clone()),
        ])
        .await;
        assert_eq!(err, Some("incomplete_responses_stream"));

        // response.completed while output item is still open fails.
        let (_, err) = run_responses(vec![
            Ok(created.clone()),
            Ok(added.clone()),
            Ok(completed.clone()),
        ])
        .await;
        assert_eq!(err, Some("responses_lifecycle_error"));

        // Event before response.created fails.
        let (_, err) = run_responses(vec![Ok(added.clone())]).await;
        assert_eq!(err, Some("responses_lifecycle_error"));

        // Malformed function_call arguments JSON fails.
        let bad_done = Bytes::from_static(
            b"event: response.output_item.done\ndata: {\"type\":\"response.output_item.done\",\"output_index\":0,\"item\":{\"type\":\"function_call\",\"id\":\"fc_1\",\"call_id\":\"c1\",\"name\":\"f\",\"arguments\":\"{\",\"status\":\"completed\"}}\n\n",
        );
        let (_, err) =
            run_responses(vec![Ok(created.clone()), Ok(added.clone()), Ok(bad_done)]).await;
        assert_eq!(err, Some("invalid_responses_sse"));

        // Event after response.completed fails.
        let (_, err) = run_responses(vec![
            Ok(created),
            Ok(added),
            Ok(done_ok),
            Ok(completed),
            Ok(delta),
        ])
        .await;
        assert_eq!(err, Some("responses_lifecycle_error"));
    }

    async fn run_messages(
        chunks: Vec<reqwest::Result<Bytes>>,
    ) -> (Vec<Bytes>, Option<&'static str>) {
        let reported = Arc::new(Mutex::new(None));
        let reported_c = Arc::clone(&reported);
        let stream = validated(
            futures_util::stream::iter(chunks),
            Mode::Messages,
            move |reason| {
                *reported_c.lock().unwrap() = Some(reason);
            },
        );
        let mut out = Vec::new();
        let mut saw_err = false;
        pin_mut!(stream);
        while let Some(item) = stream.next().await {
            match item {
                Ok(chunk) => out.push(chunk.bytes),
                Err(_) => {
                    saw_err = true;
                    break;
                }
            }
        }
        let reason = *reported.lock().unwrap();
        assert_eq!(saw_err, reason.is_some());
        (out, reason)
    }

    #[tokio::test]
    async fn messages_sse_accepts_complete_or_error_and_rejects_truncation() {
        let start = Bytes::from_static(
            b"event: message_start\ndata: {\"type\":\"message_start\",\"message\":{\"id\":\"msg_1\",\"usage\":{\"input_tokens\":10,\"output_tokens\":1}}}\n\n",
        );
        let delta = Bytes::from_static(
            b"event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"hi\"}}\n\n",
        );
        let stop =
            Bytes::from_static(b"event: message_stop\ndata: {\"type\":\"message_stop\"}\n\n");
        let err_ev = Bytes::from_static(
            b"event: error\ndata: {\"type\":\"error\",\"error\":{\"type\":\"overloaded_error\",\"message\":\"Overloaded\"}}\n\n",
        );

        let (out, err) = run_messages(vec![Ok(start.clone()), Ok(delta.clone()), Ok(stop)]).await;
        assert!(err.is_none());
        assert_eq!(out.len(), 3);

        let (out, err) = run_messages(vec![Ok(start.clone()), Ok(err_ev)]).await;
        assert!(err.is_none());
        assert_eq!(out.len(), 2);

        // Clean EOF after 2 chunks without message_stop fails with incomplete_messages_stream.
        let (out, err) = run_messages(vec![Ok(start.clone()), Ok(delta.clone())]).await;
        assert_eq!(err, Some("incomplete_messages_stream"));
        assert_eq!(out.len(), 2);

        // Mid-event truncation fails with incomplete_messages_stream.
        let partial = Bytes::from_static(b"event: content_block_delta\ndata: {\"type\":\"content");
        let (_, err) = run_messages(vec![Ok(start), Ok(partial)]).await;
        assert_eq!(err, Some("incomplete_messages_stream"));
    }

    async fn run_chat(chunks: Vec<reqwest::Result<Bytes>>) -> (Vec<Bytes>, Option<&'static str>) {
        let reported = Arc::new(Mutex::new(None));
        let reported_c = Arc::clone(&reported);
        let stream = validated(
            futures_util::stream::iter(chunks),
            Mode::ChatCompletions,
            move |reason| {
                *reported_c.lock().unwrap() = Some(reason);
            },
        );
        let mut out = Vec::new();
        let mut saw_err = false;
        pin_mut!(stream);
        while let Some(item) = stream.next().await {
            match item {
                Ok(chunk) => out.push(chunk.bytes),
                Err(_) => {
                    saw_err = true;
                    break;
                }
            }
        }
        let reason = *reported.lock().unwrap();
        assert_eq!(saw_err, reason.is_some());
        (out, reason)
    }

    #[tokio::test]
    async fn chat_sse_accepts_finish_reason_or_done_and_rejects_truncation() {
        let first = Bytes::from_static(
            b"data: {\"id\":\"chatcmpl_1\",\"object\":\"chat.completion.chunk\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"content\":\"Hel\"},\"finish_reason\":null}]}\n\n",
        );
        let finish = Bytes::from_static(
            b"data: {\"id\":\"chatcmpl_1\",\"object\":\"chat.completion.chunk\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"lo\"},\"finish_reason\":\"stop\"}]}\n\n",
        );
        let usage = Bytes::from_static(
            b"data: {\"id\":\"chatcmpl_1\",\"object\":\"chat.completion.chunk\",\"choices\":[],\"usage\":{\"prompt_tokens\":10,\"completion_tokens\":2,\"total_tokens\":12}}\n\n",
        );
        let done = Bytes::from_static(b"data: [DONE]\n\n");

        // Full stream with finish_reason + usage + [DONE] passes.
        let (out, err) = run_chat(vec![
            Ok(first.clone()),
            Ok(finish.clone()),
            Ok(usage.clone()),
            Ok(done.clone()),
        ])
        .await;
        assert!(err.is_none());
        assert_eq!(out.len(), 4);

        // Stream ending with finish_reason (without [DONE]) passes.
        let (out, err) = run_chat(vec![Ok(first.clone()), Ok(finish)]).await;
        assert!(err.is_none());
        assert_eq!(out.len(), 2);

        // Stream ending with [DONE] passes.
        let (out, err) = run_chat(vec![Ok(first.clone()), Ok(done)]).await;
        assert!(err.is_none());
        assert_eq!(out.len(), 2);

        // Clean EOF after first delta chunk without finish_reason or [DONE] fails.
        let (out, err) = run_chat(vec![Ok(first.clone())]).await;
        assert_eq!(err, Some("incomplete_chat_stream"));
        assert_eq!(out.len(), 1);

        // Mid-event truncation fails with incomplete_chat_stream.
        let partial = Bytes::from_static(b"data: {\"id\":\"chatcmpl_1\",\"choices\":[{\"delta\":");
        let (_, err) = run_chat(vec![Ok(first), Ok(partial)]).await;
        assert_eq!(err, Some("incomplete_chat_stream"));
    }
}
