//! Gemini GenerateContent API ingress bridge (`/v1beta/models/<model>:generateContent`
//! and `:streamGenerateContent`) translating to Anthropic Messages and OpenAI Chat Completions.

use std::io;

use axum::{
    Json,
    body::Bytes,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use futures_util::{Stream, StreamExt, pin_mut};
use serde_json::{Map, Value as V, json};

use crate::{bridge::BridgeReject, usage};

/// Parses a Gemini GenerateContent path, returning `(model_spec, is_streaming)`.
/// Accepts `/v1beta/models/<model>:streamGenerateContent` and `:generateContent`
/// (as well as `/v1/models/...`). `<model>` may include a provider or group prefix
/// such as `lumina/claude-opus-5-5` or `group/opus`.
pub fn parse_route(path: &str) -> Option<(String, bool)> {
    let rest = path
        .strip_prefix("/v1beta/models/")
        .or_else(|| path.strip_prefix("/v1/models/"))?;
    if let Some(model) = rest.strip_suffix(":streamGenerateContent")
        && !model.is_empty()
    {
        return Some((model.to_owned(), true));
    }
    if let Some(model) = rest.strip_suffix(":generateContent")
        && !model.is_empty()
    {
        return Some((model.to_owned(), false));
    }
    None
}

pub fn error_response(status: StatusCode) -> Response {
    let status_name = match status.as_u16() {
        400 => "INVALID_ARGUMENT",
        401 => "UNAUTHENTICATED",
        403 => "PERMISSION_DENIED",
        404 => "NOT_FOUND",
        429 => "RESOURCE_EXHAUSTED",
        504 => "DEADLINE_EXCEEDED",
        _ => "INTERNAL",
    };
    (
        status,
        [("x-should-retry", "false")],
        Json(json!({
            "error": {
                "code": status.as_u16(),
                "message": format!("Magpie-Rust: Gemini bridge upstream error (HTTP {})", status.as_u16()),
                "status": status_name,
            }
        })),
    )
        .into_response()
}

fn normalize_schema(val: &V) -> V {
    match val {
        V::Object(map) => {
            let mut out = Map::new();
            for (k, v) in map {
                if k == "type"
                    && let Some(s) = v.as_str()
                {
                    let lower = match s {
                        "OBJECT" => "object",
                        "STRING" => "string",
                        "NUMBER" => "number",
                        "INTEGER" => "integer",
                        "BOOLEAN" => "boolean",
                        "ARRAY" => "array",
                        "NULL" => "null",
                        other => other,
                    };
                    out.insert(k.clone(), json!(lower));
                } else {
                    out.insert(k.clone(), normalize_schema(v));
                }
            }
            V::Object(out)
        }
        V::Array(arr) => V::Array(arr.iter().map(normalize_schema).collect()),
        other => other.clone(),
    }
}

fn extract_system_text(obj: &Map<String, V>) -> Option<String> {
    let sys = obj
        .get("systemInstruction")
        .or_else(|| obj.get("system_instruction"))
        .filter(|v| !v.is_null())?;
    let parts = sys.get("parts")?.as_array()?;
    let joined: Vec<&str> = parts
        .iter()
        .filter_map(|p| p.get("text").and_then(V::as_str))
        .filter(|s| !s.is_empty())
        .collect();
    (!joined.is_empty()).then(|| joined.join("\n\n"))
}

fn push_anthropic_blocks(messages: &mut Vec<V>, role: &str, blocks: Vec<V>) {
    if blocks.is_empty() {
        return;
    }
    if let Some(last) = messages.last_mut()
        && last["role"].as_str() == Some(role)
        && let Some(arr) = last["content"].as_array_mut()
    {
        arr.extend(blocks);
        return;
    }
    messages.push(json!({"role": role, "content": blocks}));
}

/// Translates a Gemini GenerateContent request body into an Anthropic `/v1/messages` body.
pub fn to_anthropic_request(
    bytes: &Bytes,
    model: &str,
    streaming: bool,
) -> Result<Bytes, BridgeReject> {
    let invalid = || {
        (
            "invalid_gemini_request",
            "invalid Gemini generateContent JSON",
        )
    };
    let v: V = serde_json::from_slice(bytes).map_err(|_| invalid())?;
    let obj = v.as_object().ok_or_else(invalid)?;

    let mut out = Map::new();
    out.insert("model".into(), json!(model));
    let gen_cfg = obj
        .get("generationConfig")
        .or_else(|| obj.get("generation_config"))
        .and_then(V::as_object);
    let max_tokens = gen_cfg
        .and_then(|c| {
            c.get("maxOutputTokens")
                .or_else(|| c.get("max_output_tokens"))
        })
        .and_then(V::as_u64)
        .filter(|&n| n > 0)
        .unwrap_or(8192);
    out.insert("max_tokens".into(), json!(max_tokens));
    if streaming {
        out.insert("stream".into(), json!(true));
    }
    if let Some(cfg) = gen_cfg {
        if let Some(t) = cfg.get("temperature").and_then(V::as_f64) {
            out.insert("temperature".into(), json!(t));
        }
        if let Some(p) = cfg
            .get("topP")
            .or_else(|| cfg.get("top_p"))
            .and_then(V::as_f64)
            && !out.contains_key("temperature")
        {
            out.insert("top_p".into(), json!(p));
        }
        if let Some(stops) = cfg
            .get("stopSequences")
            .or_else(|| cfg.get("stop_sequences"))
            .and_then(V::as_array)
        {
            let strs: Vec<V> = stops
                .iter()
                .filter_map(V::as_str)
                .map(|s| json!(s))
                .collect();
            if !strs.is_empty() {
                out.insert("stop_sequences".into(), V::Array(strs));
            }
        }
    }

    if let Some(system) = extract_system_text(obj) {
        out.insert("system".into(), json!(system));
    }

    if let Some(tools) = obj.get("tools").and_then(V::as_array) {
        let mut mapped = Vec::new();
        for group in tools {
            if let Some(decls) = group
                .get("functionDeclarations")
                .or_else(|| group.get("function_declarations"))
                .and_then(V::as_array)
            {
                for d in decls {
                    let Some(name) = d.get("name").and_then(V::as_str).filter(|s| !s.is_empty())
                    else {
                        continue;
                    };
                    let raw_schema = d
                        .get("parametersJsonSchema")
                        .or_else(|| d.get("parameters"))
                        .filter(|x| x.is_object());
                    let mut schema = match raw_schema {
                        Some(s) => normalize_schema(s),
                        None => json!({"type": "object", "properties": {}}),
                    };
                    if let Some(s_obj) = schema.as_object_mut()
                        && !s_obj.contains_key("type")
                    {
                        s_obj.insert("type".into(), json!("object"));
                    }
                    let mut tool = json!({"name": name, "input_schema": schema});
                    if let Some(desc) = d.get("description").and_then(V::as_str) {
                        tool["description"] = json!(desc);
                    }
                    mapped.push(tool);
                }
            }
        }
        if !mapped.is_empty() {
            out.insert("tools".into(), V::Array(mapped));
        }
    }

    let contents = obj
        .get("contents")
        .and_then(V::as_array)
        .filter(|a| !a.is_empty())
        .ok_or_else(invalid)?;
    let mut messages = Vec::new();
    let mut call_seq = 0u64;
    let mut pending_call_ids: std::collections::HashMap<String, Vec<String>> =
        std::collections::HashMap::new();

    for content in contents {
        let role = match content.get("role").and_then(V::as_str) {
            Some("model") => "assistant",
            _ => "user",
        };
        let Some(parts) = content.get("parts").and_then(V::as_array) else {
            continue;
        };
        let mut blocks = Vec::new();
        for part in parts {
            if part.get("thought").and_then(V::as_bool) == Some(true) {
                continue;
            }
            if let Some(text) = part.get("text").and_then(V::as_str) {
                if !text.is_empty() {
                    blocks.push(json!({"type": "text", "text": text}));
                }
            } else if let Some(fc) = part
                .get("functionCall")
                .or_else(|| part.get("function_call"))
                .and_then(V::as_object)
            {
                let name = fc.get("name").and_then(V::as_str).unwrap_or("tool");
                let id = fc
                    .get("id")
                    .and_then(V::as_str)
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
                    .unwrap_or_else(|| {
                        call_seq += 1;
                        format!("call_{call_seq}")
                    });
                pending_call_ids
                    .entry(name.to_owned())
                    .or_default()
                    .push(id.clone());
                let args = fc
                    .get("args")
                    .filter(|v| v.is_object())
                    .cloned()
                    .unwrap_or_else(|| json!({}));
                blocks.push(json!({"type": "tool_use", "id": id, "name": name, "input": args}));
            } else if let Some(fr) = part
                .get("functionResponse")
                .or_else(|| part.get("function_response"))
                .and_then(V::as_object)
            {
                let name = fr.get("name").and_then(V::as_str).unwrap_or("tool");
                let id = fr
                    .get("id")
                    .and_then(V::as_str)
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
                    .or_else(|| {
                        pending_call_ids
                            .get_mut(name)
                            .and_then(|q| (!q.is_empty()).then(|| q.remove(0)))
                    })
                    .unwrap_or_else(|| {
                        call_seq += 1;
                        format!("call_{call_seq}")
                    });
                let resp_str = fr
                    .get("response")
                    .map(|r| {
                        if let Some(s) = r.as_str() {
                            s.to_owned()
                        } else {
                            r.to_string()
                        }
                    })
                    .unwrap_or_default();
                blocks.push(json!({
                    "type": "tool_result",
                    "tool_use_id": id,
                    "content": resp_str,
                }));
            } else if let Some(inline) = part
                .get("inlineData")
                .or_else(|| part.get("inline_data"))
                .and_then(V::as_object)
                && let (Some(mime), Some(data)) = (
                    inline
                        .get("mimeType")
                        .or_else(|| inline.get("mime_type"))
                        .and_then(V::as_str),
                    inline.get("data").and_then(V::as_str),
                )
            {
                if mime.starts_with("image/") {
                    blocks.push(json!({
                        "type": "image",
                        "source": {"type": "base64", "media_type": mime, "data": data},
                    }));
                } else if mime == "application/pdf" {
                    blocks.push(json!({
                        "type": "document",
                        "source": {"type": "base64", "media_type": mime, "data": data},
                    }));
                }
            }
        }
        push_anthropic_blocks(&mut messages, role, blocks);
    }

    if messages.is_empty() {
        return Err(invalid());
    }
    out.insert("messages".into(), V::Array(messages));
    Ok(Bytes::from(V::Object(out).to_string()))
}

/// Translates a Gemini GenerateContent request body into an OpenAI `/v1/chat/completions` body.
pub fn to_openai_chat_request(
    bytes: &Bytes,
    model: &str,
    streaming: bool,
) -> Result<Bytes, BridgeReject> {
    let invalid = || {
        (
            "invalid_gemini_request",
            "invalid Gemini generateContent JSON",
        )
    };
    let v: V = serde_json::from_slice(bytes).map_err(|_| invalid())?;
    let obj = v.as_object().ok_or_else(invalid)?;

    let mut out = Map::new();
    out.insert("model".into(), json!(model));
    if streaming {
        out.insert("stream".into(), json!(true));
        out.insert("stream_options".into(), json!({"include_usage": true}));
    }
    let gen_cfg = obj
        .get("generationConfig")
        .or_else(|| obj.get("generation_config"))
        .and_then(V::as_object);
    if let Some(cfg) = gen_cfg {
        if let Some(n) = cfg
            .get("maxOutputTokens")
            .or_else(|| cfg.get("max_output_tokens"))
            .and_then(V::as_u64)
            .filter(|&n| n > 0)
        {
            out.insert("max_tokens".into(), json!(n));
        }
        if let Some(t) = cfg.get("temperature").and_then(V::as_f64) {
            out.insert("temperature".into(), json!(t));
        }
        if let Some(p) = cfg
            .get("topP")
            .or_else(|| cfg.get("top_p"))
            .and_then(V::as_f64)
        {
            out.insert("top_p".into(), json!(p));
        }
    }

    let mut messages = Vec::new();
    if let Some(system) = extract_system_text(obj) {
        messages.push(json!({"role": "system", "content": system}));
    }

    let contents = obj
        .get("contents")
        .and_then(V::as_array)
        .filter(|a| !a.is_empty())
        .ok_or_else(invalid)?;
    let mut call_seq = 0u64;
    let mut pending_call_ids: std::collections::HashMap<String, Vec<String>> =
        std::collections::HashMap::new();

    for content in contents {
        let role = match content.get("role").and_then(V::as_str) {
            Some("model") => "assistant",
            _ => "user",
        };
        let Some(parts) = content.get("parts").and_then(V::as_array) else {
            continue;
        };
        let mut texts = Vec::new();
        let mut tool_calls = Vec::new();
        let mut tool_results = Vec::new();
        for part in parts {
            if part.get("thought").and_then(V::as_bool) == Some(true) {
                continue;
            }
            if let Some(text) = part.get("text").and_then(V::as_str) {
                if !text.is_empty() {
                    texts.push(text.to_owned());
                }
            } else if let Some(fc) = part
                .get("functionCall")
                .or_else(|| part.get("function_call"))
                .and_then(V::as_object)
            {
                let name = fc.get("name").and_then(V::as_str).unwrap_or("tool");
                let id = fc
                    .get("id")
                    .and_then(V::as_str)
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
                    .unwrap_or_else(|| {
                        call_seq += 1;
                        format!("call_{call_seq}")
                    });
                pending_call_ids
                    .entry(name.to_owned())
                    .or_default()
                    .push(id.clone());
                let args = fc
                    .get("args")
                    .map(|a| a.to_string())
                    .unwrap_or_else(|| "{}".into());
                tool_calls.push(json!({
                    "id": id,
                    "type": "function",
                    "function": {"name": name, "arguments": args},
                }));
            } else if let Some(fr) = part
                .get("functionResponse")
                .or_else(|| part.get("function_response"))
                .and_then(V::as_object)
            {
                let name = fr.get("name").and_then(V::as_str).unwrap_or("tool");
                let id = fr
                    .get("id")
                    .and_then(V::as_str)
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
                    .or_else(|| {
                        pending_call_ids
                            .get_mut(name)
                            .and_then(|q| (!q.is_empty()).then(|| q.remove(0)))
                    })
                    .unwrap_or_else(|| {
                        call_seq += 1;
                        format!("call_{call_seq}")
                    });
                let resp_str = fr
                    .get("response")
                    .map(|r| {
                        if let Some(s) = r.as_str() {
                            s.to_owned()
                        } else {
                            r.to_string()
                        }
                    })
                    .unwrap_or_default();
                tool_results.push(json!({
                    "role": "tool",
                    "tool_call_id": id,
                    "content": resp_str,
                }));
            }
        }
        if role == "assistant" {
            let mut msg = Map::new();
            msg.insert("role".into(), json!("assistant"));
            if !texts.is_empty() {
                msg.insert("content".into(), json!(texts.join("\n")));
            } else {
                msg.insert("content".into(), V::Null);
            }
            if !tool_calls.is_empty() {
                msg.insert("tool_calls".into(), V::Array(tool_calls));
            }
            if !texts.is_empty() || msg.contains_key("tool_calls") {
                messages.push(V::Object(msg));
            }
        } else {
            messages.extend(tool_results);
            if !texts.is_empty() {
                messages.push(json!({"role": "user", "content": texts.join("\n")}));
            }
        }
    }

    if let Some(tools) = obj.get("tools").and_then(V::as_array) {
        let mut mapped = Vec::new();
        for group in tools {
            if let Some(decls) = group
                .get("functionDeclarations")
                .or_else(|| group.get("function_declarations"))
                .and_then(V::as_array)
            {
                for d in decls {
                    let Some(name) = d.get("name").and_then(V::as_str).filter(|s| !s.is_empty())
                    else {
                        continue;
                    };
                    let raw_schema = d
                        .get("parametersJsonSchema")
                        .or_else(|| d.get("parameters"))
                        .filter(|x| x.is_object());
                    let schema = match raw_schema {
                        Some(s) => normalize_schema(s),
                        None => json!({"type": "object", "properties": {}}),
                    };
                    let mut func = json!({"name": name, "parameters": schema});
                    if let Some(desc) = d.get("description").and_then(V::as_str) {
                        func["description"] = json!(desc);
                    }
                    mapped.push(json!({"type": "function", "function": func}));
                }
            }
        }
        if !mapped.is_empty() {
            out.insert("tools".into(), V::Array(mapped));
        }
    }

    if messages.is_empty() {
        return Err(invalid());
    }
    out.insert("messages".into(), V::Array(messages));
    Ok(Bytes::from(V::Object(out).to_string()))
}

fn anthropic_stop_to_gemini(stop: Option<&str>) -> &'static str {
    match stop {
        Some("max_tokens") => "MAX_TOKENS",
        _ => "STOP",
    }
}

fn openai_finish_to_gemini(finish: Option<&str>) -> &'static str {
    match finish {
        Some("length") => "MAX_TOKENS",
        Some("content_filter") => "SAFETY",
        _ => "STOP",
    }
}

/// Translates a non-streaming Anthropic Messages JSON response into Gemini GenerateContent JSON.
pub async fn from_anthropic_json(resp: reqwest::Response) -> Option<Bytes> {
    let body = resp.bytes().await.ok()?;
    let v: V = serde_json::from_slice(&body).ok()?;
    let mut parts = Vec::new();
    if let Some(content) = v.get("content").and_then(V::as_array) {
        for block in content {
            match block.get("type").and_then(V::as_str) {
                Some("text") => {
                    if let Some(t) = block.get("text").and_then(V::as_str) {
                        parts.push(json!({"text": t}));
                    }
                }
                Some("thinking") => {
                    if let Some(t) = block.get("thinking").and_then(V::as_str) {
                        parts.push(json!({"text": t, "thought": true}));
                    }
                }
                Some("tool_use") => {
                    if let Some(name) = block.get("name").and_then(V::as_str) {
                        let args = block.get("input").cloned().unwrap_or_else(|| json!({}));
                        let mut fc = json!({"name": name, "args": args});
                        if let Some(id) = block.get("id").and_then(V::as_str) {
                            fc["id"] = json!(id);
                        }
                        parts.push(json!({"functionCall": fc}));
                    }
                }
                _ => {}
            }
        }
    }
    let finish = anthropic_stop_to_gemini(v.get("stop_reason").and_then(V::as_str));
    let input_toks = v["usage"]["input_tokens"].as_u64().unwrap_or(0);
    let output_toks = v["usage"]["output_tokens"].as_u64().unwrap_or(0);
    let out = json!({
        "candidates": [{
            "content": {"role": "model", "parts": parts},
            "finishReason": finish,
            "index": 0,
        }],
        "usageMetadata": {
            "promptTokenCount": input_toks,
            "candidatesTokenCount": output_toks,
            "totalTokenCount": input_toks + output_toks,
        },
    });
    Some(Bytes::from(out.to_string()))
}

/// Translates a non-streaming OpenAI Chat Completions JSON response into Gemini GenerateContent JSON.
pub async fn from_openai_chat_json(resp: reqwest::Response) -> Option<Bytes> {
    let body = resp.bytes().await.ok()?;
    let v: V = serde_json::from_slice(&body).ok()?;
    let choice = v.get("choices")?.as_array()?.first()?;
    let msg = choice.get("message")?;
    let mut parts = Vec::new();
    if let Some(text) = msg.get("content").and_then(V::as_str)
        && !text.is_empty()
    {
        parts.push(json!({"text": text}));
    }
    if let Some(calls) = msg.get("tool_calls").and_then(V::as_array) {
        for call in calls {
            if let Some(func) = call.get("function")
                && let Some(name) = func.get("name").and_then(V::as_str)
            {
                let args: V = func
                    .get("arguments")
                    .and_then(V::as_str)
                    .and_then(|s| serde_json::from_str(s).ok())
                    .unwrap_or_else(|| json!({}));
                let mut fc = json!({"name": name, "args": args});
                if let Some(id) = call.get("id").and_then(V::as_str) {
                    fc["id"] = json!(id);
                }
                parts.push(json!({"functionCall": fc}));
            }
        }
    }
    let finish = openai_finish_to_gemini(choice.get("finish_reason").and_then(V::as_str));
    let input_toks = v["usage"]["prompt_tokens"].as_u64().unwrap_or(0);
    let output_toks = v["usage"]["completion_tokens"].as_u64().unwrap_or(0);
    let out = json!({
        "candidates": [{
            "content": {"role": "model", "parts": parts},
            "finishReason": finish,
            "index": 0,
        }],
        "usageMetadata": {
            "promptTokenCount": input_toks,
            "candidatesTokenCount": output_toks,
            "totalTokenCount": input_toks + output_toks,
        },
    });
    Some(Bytes::from(out.to_string()))
}

fn sse_data_json(event: &[u8]) -> Option<V> {
    let text = std::str::from_utf8(event).ok()?;
    let mut data = String::new();
    for line in text.lines() {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if let Some(rest) = line.strip_prefix("data:") {
            if !data.is_empty() {
                data.push('\n');
            }
            data.push_str(rest.strip_prefix(' ').unwrap_or(rest));
        }
    }
    if data.is_empty() || data == "[DONE]" {
        return None;
    }
    serde_json::from_str(&data).ok()
}

/// Translates a validated Anthropic Messages SSE stream into Gemini `alt=sse` chunks.
pub fn from_anthropic_stream(
    events: impl Stream<Item = Result<usage::Chunk, io::Error>> + Send + 'static,
) -> impl Stream<Item = Result<usage::Chunk, io::Error>> + Send + 'static {
    async_stream::stream! {
        pin_mut!(events);
        let mut input_tokens = 0u64;
        let mut output_tokens = 0u64;
        let mut stop_reason: Option<String> = None;
        let mut active_tool: Option<(String, String, String)> = None; // (id, name, json_buf)

        while let Some(item) = events.next().await {
            let mut chunk = match item {
                Ok(c) => c,
                Err(e) => {
                    yield Err(e);
                    return;
                }
            };
            let tokens = chunk.tokens;
            if let Some(i) = tokens.input() {
                input_tokens = i;
            }
            if let Some(o) = tokens.output() {
                output_tokens = o;
            }
            let Some(v) = chunk.parsed.take().or_else(|| sse_data_json(&chunk.bytes)) else {
                continue;
            };
            match v.get("type").and_then(V::as_str) {
                Some("message_start") => {
                    if let Some(i) = v["message"]["usage"]["input_tokens"].as_u64() {
                        input_tokens = i;
                    }
                    if let Some(o) = v["message"]["usage"]["output_tokens"].as_u64() {
                        output_tokens = o;
                    }
                }
                Some("content_block_start") => {
                    let cb = &v["content_block"];
                    if cb.get("type").and_then(V::as_str) == Some("tool_use")
                        && let Some(name) = cb.get("name").and_then(V::as_str)
                    {
                        let id = cb.get("id").and_then(V::as_str).unwrap_or("").to_owned();
                        active_tool = Some((id, name.to_owned(), String::new()));
                    }
                }
                Some("content_block_delta") => {
                    let delta = &v["delta"];
                    match delta.get("type").and_then(V::as_str) {
                        Some("text_delta") => {
                            if let Some(text) = delta.get("text").and_then(V::as_str)
                                && !text.is_empty()
                            {
                                let payload = json!({
                                    "candidates": [{
                                        "content": {"role": "model", "parts": [{"text": text}]},
                                        "index": 0,
                                    }]
                                });
                                yield Ok(usage::Chunk::from(Bytes::from(format!(
                                    "data: {payload}\n\n"
                                ))));
                            }
                        }
                        Some("thinking_delta") => {
                            if let Some(text) = delta.get("thinking").and_then(V::as_str)
                                && !text.is_empty()
                            {
                                let payload = json!({
                                    "candidates": [{
                                        "content": {"role": "model", "parts": [{"text": text, "thought": true}]},
                                        "index": 0,
                                    }]
                                });
                                yield Ok(usage::Chunk::from(Bytes::from(format!(
                                    "data: {payload}\n\n"
                                ))));
                            }
                        }
                        Some("input_json_delta") => {
                            if let Some((_, _, buf)) = active_tool.as_mut()
                                && let Some(part) = delta.get("partial_json").and_then(V::as_str)
                            {
                                buf.push_str(part);
                            }
                        }
                        _ => {}
                    }
                }
                Some("content_block_stop") => {
                    if let Some((id, name, buf)) = active_tool.take() {
                        let args: V = if buf.trim().is_empty() {
                            json!({})
                        } else {
                            serde_json::from_str(&buf).unwrap_or_else(|_| json!({}))
                        };
                        let mut fc = json!({"name": name, "args": args});
                        if !id.is_empty() {
                            fc["id"] = json!(id);
                        }
                        let payload = json!({
                            "candidates": [{
                                "content": {"role": "model", "parts": [{"functionCall": fc}]},
                                "index": 0,
                            }]
                        });
                        yield Ok(usage::Chunk::from(Bytes::from(format!(
                            "data: {payload}\n\n"
                        ))));
                    }
                }
                Some("message_delta") => {
                    if let Some(sr) = v["delta"]["stop_reason"].as_str() {
                        stop_reason = Some(sr.to_owned());
                    }
                    if let Some(o) = v["usage"]["output_tokens"].as_u64() {
                        output_tokens = o;
                    }
                }
                Some("message_stop") => {
                    let finish = anthropic_stop_to_gemini(stop_reason.as_deref());
                    let payload = json!({
                        "candidates": [{
                            "content": {"role": "model", "parts": []},
                            "finishReason": finish,
                            "index": 0,
                        }],
                        "usageMetadata": {
                            "promptTokenCount": input_tokens,
                            "candidatesTokenCount": output_tokens,
                            "totalTokenCount": input_tokens + output_tokens,
                        },
                    });
                    yield Ok(usage::Chunk {
                        bytes: Bytes::from(format!("data: {payload}\n\n")),
                        tokens,
                        completed_response: None,
                        parsed: None,
                    });
                }
                _ => {}
            }
        }
    }
}

/// Translates a validated OpenAI Chat Completions SSE stream into Gemini `alt=sse` chunks.
pub fn from_openai_chat_stream(
    events: impl Stream<Item = Result<usage::Chunk, io::Error>> + Send + 'static,
) -> impl Stream<Item = Result<usage::Chunk, io::Error>> + Send + 'static {
    async_stream::stream! {
        pin_mut!(events);
        let mut input_tokens = 0u64;
        let mut output_tokens = 0u64;
        let mut finish_reason: Option<String> = None;
        let mut tool_bufs: std::collections::BTreeMap<u64, (String, String, String)> =
            std::collections::BTreeMap::new();

        while let Some(item) = events.next().await {
            let mut chunk = match item {
                Ok(c) => c,
                Err(e) => {
                    yield Err(e);
                    return;
                }
            };
            let tokens = chunk.tokens;
            if let Some(i) = tokens.input() {
                input_tokens = i;
            }
            if let Some(o) = tokens.output() {
                output_tokens = o;
            }
            let Some(v) = chunk.parsed.take().or_else(|| sse_data_json(&chunk.bytes)) else {
                continue;
            };
            if let Some(u) = v.get("usage").filter(|x| x.is_object()) {
                if let Some(i) = u["prompt_tokens"].as_u64() {
                    input_tokens = i;
                }
                if let Some(o) = u["completion_tokens"].as_u64() {
                    output_tokens = o;
                }
            }
            if let Some(choice) = v.get("choices").and_then(V::as_array).and_then(|a| a.first()) {
                let delta = &choice["delta"];
                if let Some(text) = delta.get("content").and_then(V::as_str)
                    && !text.is_empty()
                {
                    let payload = json!({
                        "candidates": [{
                            "content": {"role": "model", "parts": [{"text": text}]},
                            "index": 0,
                        }]
                    });
                    yield Ok(usage::Chunk::from(Bytes::from(format!(
                        "data: {payload}\n\n"
                    ))));
                }
                if let Some(tcs) = delta.get("tool_calls").and_then(V::as_array) {
                    for tc in tcs {
                        let idx = tc.get("index").and_then(V::as_u64).unwrap_or(0);
                        let entry = tool_bufs.entry(idx).or_default();
                        if let Some(id) = tc.get("id").and_then(V::as_str) {
                            entry.0 = id.to_owned();
                        }
                        if let Some(name) = tc["function"]["name"].as_str() {
                            entry.1.push_str(name);
                        }
                        if let Some(args) = tc["function"]["arguments"].as_str() {
                            entry.2.push_str(args);
                        }
                    }
                }
                if let Some(fr) = choice.get("finish_reason").and_then(V::as_str) {
                    finish_reason = Some(fr.to_owned());
                }
            }
        }

        for (_, (id, name, buf)) in tool_bufs {
            if name.is_empty() {
                continue;
            }
            let args: V = serde_json::from_str(&buf).unwrap_or_else(|_| json!({}));
            let mut fc = json!({"name": name, "args": args});
            if !id.is_empty() {
                fc["id"] = json!(id);
            }
            let payload = json!({
                "candidates": [{
                    "content": {"role": "model", "parts": [{"functionCall": fc}]},
                    "index": 0,
                }]
            });
            yield Ok(usage::Chunk::from(Bytes::from(format!(
                "data: {payload}\n\n"
            ))));
        }
        let finish = openai_finish_to_gemini(finish_reason.as_deref());
        let payload = json!({
            "candidates": [{
                "content": {"role": "model", "parts": []},
                "finishReason": finish,
                "index": 0,
            }],
            "usageMetadata": {
                "promptTokenCount": input_tokens,
                "candidatesTokenCount": output_tokens,
                "totalTokenCount": input_tokens + output_tokens,
            },
        });
        yield Ok(usage::Chunk::from(Bytes::from(format!(
            "data: {payload}\n\n"
        ))));
    }
}
