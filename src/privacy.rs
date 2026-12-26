//! Optional in-memory privacy redaction and restoration.
//!
//! When enabled (`magpie-rust privacy on`), sensitive values (API keys, private keys,
//! tokens, emails, Luhn-validated payment cards, and checksum-validated ID numbers)
//! are replaced with stable session-scoped placeholders (`{{KIND_xxxxxxxx}}`) before
//! requests leave the gateway, and restored in JSON and SSE responses (including
//! streamed tool-call arguments and cross-protocol bridges).
//!
//! Raw sensitive values live strictly in process memory and are never written to disk,
//! logs, or `/api/status`.

use std::{
    collections::{BTreeMap, HashMap},
    sync::{Arc, Mutex},
    time::{SystemTime, UNIX_EPOCH},
};

use axum::body::Bytes;
use futures_util::{Stream, StreamExt, pin_mut};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::usage::Chunk;

const MAX_PLACEHOLDER_LEN: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SecretKind {
    PrivateKey,
    ApiKey,
    Token,
    Email,
    Card,
    IdNumber,
}

impl SecretKind {
    pub fn tag(self) -> &'static str {
        match self {
            Self::PrivateKey => "PRIVATE_KEY",
            Self::ApiKey => "API_KEY",
            Self::Token => "TOKEN",
            Self::Email => "EMAIL",
            Self::Card => "CARD",
            Self::IdNumber => "ID_NUMBER",
        }
    }
}

#[derive(Default)]
struct VaultInner {
    forward: HashMap<(SecretKind, String), String>,
    reverse: HashMap<String, String>,
    redacted_count: u64,
    restored_count: u64,
    by_kind: BTreeMap<&'static str, u64>,
}

/// Process-local, in-memory-only vault mapping sensitive strings to stable placeholders.
pub struct PrivacyVault {
    salt: [u8; 32],
    inner: Mutex<VaultInner>,
}

impl Default for PrivacyVault {
    fn default() -> Self {
        Self::new()
    }
}

impl PrivacyVault {
    pub fn new() -> Self {
        let mut hasher = Sha256::new();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        hasher.update(now.as_nanos().to_le_bytes());
        hasher.update(std::process::id().to_le_bytes());
        let stack_addr = (&now as *const _) as usize;
        hasher.update(stack_addr.to_le_bytes());
        let boxed = Box::new(0u64);
        let heap_addr = (&*boxed as *const u64) as usize;
        hasher.update(heap_addr.to_le_bytes());
        let salt: [u8; 32] = hasher.finalize().into();
        Self {
            salt,
            inner: Mutex::new(VaultInner::default()),
        }
    }

    /// Returns a stable placeholder for `(kind, raw)` within this session.
    pub fn intern(&self, kind: SecretKind, raw: &str) -> String {
        let mut inner = self.inner.lock().expect("privacy vault poisoned");
        let key = (kind, raw.to_owned());
        if let Some(existing) = inner.forward.get(&key) {
            let ph = existing.clone();
            inner.redacted_count = inner.redacted_count.saturating_add(1);
            *inner.by_kind.entry(kind.tag()).or_insert(0) += 1;
            return ph;
        }
        let mut nonce = 0u32;
        let placeholder = loop {
            let mut hasher = Sha256::new();
            hasher.update(self.salt);
            hasher.update(kind.tag().as_bytes());
            hasher.update(b"\0");
            hasher.update(raw.as_bytes());
            if nonce > 0 {
                hasher.update(nonce.to_le_bytes());
            }
            let digest = hasher.finalize();
            let candidate = format!(
                "{{{{{}_{:02x}{:02x}{:02x}{:02x}}}}}",
                kind.tag(),
                digest[0],
                digest[1],
                digest[2],
                digest[3]
            );
            match inner.reverse.get(&candidate) {
                Some(prev) if prev != raw => nonce = nonce.wrapping_add(1),
                _ => break candidate,
            }
        };
        inner.forward.insert(key, placeholder.clone());
        inner.reverse.insert(placeholder.clone(), raw.to_owned());
        inner.redacted_count = inner.redacted_count.saturating_add(1);
        *inner.by_kind.entry(kind.tag()).or_insert(0) += 1;
        placeholder
    }

    pub fn lookup(&self, placeholder: &str) -> Option<String> {
        let mut inner = self.inner.lock().expect("privacy vault poisoned");
        let val = inner.reverse.get(placeholder).cloned()?;
        inner.restored_count = inner.restored_count.saturating_add(1);
        Some(val)
    }

    pub fn has_entries(&self) -> bool {
        !self
            .inner
            .lock()
            .expect("privacy vault poisoned")
            .reverse
            .is_empty()
    }

    pub fn stats_json(&self, enabled: bool) -> Value {
        let inner = self.inner.lock().expect("privacy vault poisoned");
        json!({
            "enabled": enabled,
            "redacted_count": inner.redacted_count,
            "restored_count": inner.restored_count,
            "unique_values": inner.reverse.len(),
            "by_kind": inner.by_kind,
        })
    }

    /// Redacts sensitive values in a plain text string and returns `(output, count)`.
    pub fn redact_text(&self, input: &str) -> (String, u64) {
        if input.len() < 6 {
            return (input.to_owned(), 0);
        }
        let spans = find_sensitive_spans(input);
        if spans.is_empty() {
            return (input.to_owned(), 0);
        }
        let mut out = String::with_capacity(input.len());
        let mut cursor = 0usize;
        let mut count = 0u64;
        for (start, end, kind) in spans {
            if start < cursor {
                continue;
            }
            out.push_str(&input[cursor..start]);
            let placeholder = self.intern(kind, &input[start..end]);
            out.push_str(&placeholder);
            cursor = end;
            count += 1;
        }
        out.push_str(&input[cursor..]);
        (out, count)
    }

    /// Redacts sensitive strings inside a JSON request body. Returns `(bytes, replacements)`.
    pub fn redact_request_json(&self, body: &Bytes) -> (Bytes, u64) {
        let Ok(mut val) = serde_json::from_slice::<Value>(body) else {
            return (body.clone(), 0);
        };
        let mut total = 0u64;
        self.redact_value(&mut val, None, &mut total);
        if total == 0 {
            return (body.clone(), 0);
        }
        match serde_json::to_vec(&val) {
            Ok(bytes) => (Bytes::from(bytes), total),
            Err(_) => (body.clone(), 0),
        }
    }

    fn redact_value(&self, val: &mut Value, parent_key: Option<&str>, total: &mut u64) {
        match val {
            Value::String(s) => {
                if parent_key.is_some_and(is_structural_key) {
                    return;
                }
                let (redacted, count) = self.redact_text(s);
                if count > 0 {
                    *s = redacted;
                    *total += count;
                }
            }
            Value::Array(items) => {
                for item in items {
                    self.redact_value(item, None, total);
                }
            }
            Value::Object(map) => {
                let is_base64_blob = map.get("type").and_then(Value::as_str) == Some("base64");
                for (k, v) in map.iter_mut() {
                    if is_base64_blob && k == "data" {
                        continue;
                    }
                    self.redact_value(v, Some(k.as_str()), total);
                }
            }
            _ => {}
        }
    }

    /// Restores placeholders inside plain text. When `json_escape` is true, replacement
    /// text is escaped for safe splicing inside a JSON string literal (used for streamed
    /// tool-call `arguments` / `partial_json` fragments).
    pub fn restore_text(&self, input: &str, json_escape: bool) -> (String, bool) {
        if !input.contains("{{") || !self.has_entries() {
            return (input.to_owned(), false);
        }
        let mut out = String::with_capacity(input.len());
        let mut cursor = 0usize;
        let mut changed = false;
        while let Some(rel) = input[cursor..].find("{{") {
            let start = cursor + rel;
            out.push_str(&input[cursor..start]);
            if let Some(end_rel) = input[start + 2..].find("}}") {
                let end = start + 2 + end_rel + 2;
                let candidate = &input[start..end];
                if candidate.len() <= MAX_PLACEHOLDER_LEN
                    && is_placeholder_syntax(candidate)
                    && let Some(orig) = self.lookup(candidate)
                {
                    if json_escape {
                        push_json_escaped(&mut out, &orig);
                    } else {
                        out.push_str(&orig);
                    }
                    cursor = end;
                    changed = true;
                    continue;
                }
            }
            out.push_str("{{");
            cursor = start + 2;
        }
        out.push_str(&input[cursor..]);
        (out, changed)
    }

    /// Restores placeholders inside a JSON `Value` in-place.
    pub fn restore_value(&self, val: &mut Value, parent_key: Option<&str>) -> bool {
        if !self.has_entries() {
            return false;
        }
        match val {
            Value::String(s) => {
                if !s.contains("{{") {
                    return false;
                }
                let is_nested_json = matches!(parent_key, Some("arguments" | "partial_json"));
                if is_nested_json && let Ok(mut parsed) = serde_json::from_str::<Value>(s) {
                    if self.restore_value(&mut parsed, None)
                        && let Ok(reencoded) = serde_json::to_string(&parsed)
                    {
                        *s = reencoded;
                        return true;
                    }
                    return false;
                }
                let (restored, changed) = self.restore_text(s, is_nested_json);
                if changed {
                    *s = restored;
                }
                changed
            }
            Value::Array(items) => {
                let mut changed = false;
                for item in items {
                    changed |= self.restore_value(item, None);
                }
                changed
            }
            Value::Object(map) => {
                let mut changed = false;
                for (k, v) in map.iter_mut() {
                    changed |= self.restore_value(v, Some(k.as_str()));
                }
                changed
            }
            _ => false,
        }
    }

    /// Restores placeholders in a complete JSON response body.
    pub fn restore_json_bytes(&self, bytes: &Bytes) -> Bytes {
        if !self.has_entries() || !bytes.windows(2).any(|w| w == b"{{") {
            return bytes.clone();
        }
        let Ok(mut val) = serde_json::from_slice::<Value>(bytes) else {
            return bytes.clone();
        };
        if !self.restore_value(&mut val, None) {
            return bytes.clone();
        }
        serde_json::to_vec(&val)
            .map(Bytes::from)
            .unwrap_or_else(|_| bytes.clone())
    }
}

fn is_structural_key(k: &str) -> bool {
    matches!(
        k,
        "model"
            | "type"
            | "role"
            | "id"
            | "tool_use_id"
            | "call_id"
            | "tool_call_id"
            | "object"
            | "finish_reason"
            | "stop_reason"
            | "media_type"
            | "encoding"
            | "format"
            | "status"
            | "previous_response_id"
            | "conversation"
            | "response_id"
            | "signature"
    )
}

fn push_json_escaped(out: &mut String, text: &str) {
    if let Ok(quoted) = serde_json::to_string(text)
        && quoted.len() >= 2
    {
        out.push_str(&quoted[1..quoted.len() - 1]);
    } else {
        out.push_str(text);
    }
}

fn is_placeholder_syntax(s: &str) -> bool {
    let Some(inner) = s.strip_prefix("{{").and_then(|t| t.strip_suffix("}}")) else {
        return false;
    };
    let Some((kind, hex)) = inner.rsplit_once('_') else {
        return false;
    };
    matches!(
        kind,
        "PRIVATE_KEY" | "API_KEY" | "TOKEN" | "EMAIL" | "CARD" | "ID_NUMBER"
    ) && hex.len() >= 8
        && hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Checks if `tail` could be an incomplete prefix of a `{{KIND_hex}}` placeholder.
fn trailing_placeholder_prefix_len(text: &str) -> usize {
    if text.is_empty() {
        return 0;
    }
    let bytes = text.as_bytes();
    let search_start = bytes.len().saturating_sub(MAX_PLACEHOLDER_LEN);
    for i in search_start..bytes.len() {
        if bytes[i] != b'{' {
            continue;
        }
        let suffix = &text[i..];
        if could_be_placeholder_prefix(suffix) {
            return suffix.len();
        }
    }
    0
}

fn could_be_placeholder_prefix(s: &str) -> bool {
    if s.is_empty() || s.len() >= MAX_PLACEHOLDER_LEN {
        return false;
    }
    if s == "{" || s == "{{" {
        return true;
    }
    let Some(rest) = s.strip_prefix("{{") else {
        return false;
    };
    if rest.contains("}}") {
        return false;
    }
    const PREFIXES: &[&str] = &[
        "PRIVATE_KEY_",
        "API_KEY_",
        "TOKEN_",
        "EMAIL_",
        "CARD_",
        "ID_NUMBER_",
    ];
    for prefix in PREFIXES {
        if prefix.starts_with(rest) {
            return true;
        }
        if let Some(after) = rest.strip_prefix(prefix) {
            let trimmed = after.strip_suffix('}').unwrap_or(after);
            if trimmed.len() <= 16
                && trimmed
                    .bytes()
                    .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
            {
                return true;
            }
        }
    }
    false
}

// ---------- Sensitive pattern scanners (zero external regex dependencies) ----------

fn find_sensitive_spans(text: &str) -> Vec<(usize, usize, SecretKind)> {
    let mut spans = Vec::new();
    let bytes = text.as_bytes();
    let n = bytes.len();

    // 1. PEM private keys (highest priority, may span multiple lines).
    let mut pos = 0;
    while let Some(rel) = text[pos..].find("-----BEGIN ") {
        let start = pos + rel;
        let after_begin = start + "-----BEGIN ".len();
        if let Some(header_end_rel) = text[after_begin..].find("-----") {
            let label = &text[after_begin..after_begin + header_end_rel];
            if label.ends_with("PRIVATE KEY") && label.len() <= 32 {
                let end_marker = format!("-----END {label}-----");
                let body_start = after_begin + header_end_rel + 5;
                if let Some(end_rel) = text[body_start..].find(&end_marker) {
                    let end = body_start + end_rel + end_marker.len();
                    spans.push((start, end, SecretKind::PrivateKey));
                    pos = end;
                    continue;
                }
            }
        }
        pos = after_begin;
    }

    // Helper: check if [start, end) overlaps any existing span or existing placeholder.
    let overlaps = |spans: &[(usize, usize, SecretKind)], start: usize, end: usize| -> bool {
        spans.iter().any(|&(s, e, _)| start < e && end > s)
    };

    // 2. Skip existing {{...}} placeholders by recording dummy ranges we check against.
    let mut placeholder_ranges: Vec<(usize, usize)> = Vec::new();
    let mut p = 0;
    while let Some(rel) = text[p..].find("{{") {
        let s = p + rel;
        if let Some(e_rel) = text[s + 2..].find("}}") {
            let e = s + 2 + e_rel + 2;
            if e - s <= MAX_PLACEHOLDER_LEN && is_placeholder_syntax(&text[s..e]) {
                placeholder_ranges.push((s, e));
                p = e;
                continue;
            }
        }
        p = s + 2;
    }
    let in_placeholder = |start: usize, end: usize| -> bool {
        placeholder_ranges
            .iter()
            .any(|&(s, e)| start < e && end > s)
    };

    // 3. API keys & tokens (JWT, Bearer).
    let mut i = 0;
    while i < n {
        if !text.is_char_boundary(i) {
            i += 1;
            continue;
        }
        // JWT: eyJ...\.eyJ...\....
        if bytes[i..].starts_with(b"eyJ")
            && is_token_start_boundary(bytes, i)
            && let Some(end) = match_jwt(bytes, i)
            && !overlaps(&spans, i, end)
            && !in_placeholder(i, end)
        {
            spans.push((i, end, SecretKind::Token));
            i = end;
            continue;
        }
        // Bearer <token>
        if bytes[i..].starts_with(b"Bearer ") && is_word_boundary_before(bytes, i) {
            let tok_start = i + 7;
            let tok_end = scan_token_chars(bytes, tok_start, true);
            if tok_end - tok_start >= 20
                && !overlaps(&spans, tok_start, tok_end)
                && !in_placeholder(tok_start, tok_end)
            {
                let tok_str = &text[tok_start..tok_end];
                if !is_placeholder_syntax(tok_str) {
                    let kind = if match_api_key(bytes, tok_start).is_some() {
                        SecretKind::ApiKey
                    } else {
                        SecretKind::Token
                    };
                    spans.push((tok_start, tok_end, kind));
                    i = tok_end;
                    continue;
                }
            }
        }
        if bytes[i..].starts_with(b"rt_") && is_token_start_boundary(bytes, i) {
            let end = scan_token_chars(bytes, i, false);
            if end - i >= 20 && !overlaps(&spans, i, end) && !in_placeholder(i, end) {
                spans.push((i, end, SecretKind::Token));
                i = end;
                continue;
            }
        }
        // Known API key prefixes
        if is_token_start_boundary(bytes, i)
            && let Some(end) = match_api_key(bytes, i)
            && !overlaps(&spans, i, end)
            && !in_placeholder(i, end)
        {
            spans.push((i, end, SecretKind::ApiKey));
            i = end;
            continue;
        }
        i += 1;
    }

    // 4. Email addresses.
    let mut at_pos = 0;
    while let Some(rel) = text[at_pos..].find('@') {
        let at = at_pos + rel;
        at_pos = at + 1;
        if let Some((start, end)) = match_email_at(bytes, at)
            && !overlaps(&spans, start, end)
            && !in_placeholder(start, end)
        {
            spans.push((start, end, SecretKind::Email));
        }
    }

    // 5. Payment card numbers (Luhn + IIN prefix) and ID numbers (Chinese 18-digit GB 11643, US SSN).
    let mut j = 0;
    while j < n {
        if bytes[j].is_ascii_digit() && is_num_boundary_before(bytes, j) {
            // Try US SSN: NNN-NN-NNNN
            if let Some(end) = match_us_ssn(bytes, j)
                && !overlaps(&spans, j, end)
                && !in_placeholder(j, end)
            {
                spans.push((j, end, SecretKind::IdNumber));
                j = end;
                continue;
            }
            // Try Chinese 18-digit ID (GB 11643-1999)
            if let Some(end) = match_cn_id(bytes, j)
                && !overlaps(&spans, j, end)
                && !in_placeholder(j, end)
            {
                spans.push((j, end, SecretKind::IdNumber));
                j = end;
                continue;
            }
            // Try Luhn-validated payment card (13..=19 digits, optional single space/hyphen separators)
            if let Some(end) = match_payment_card(bytes, j)
                && !overlaps(&spans, j, end)
                && !in_placeholder(j, end)
            {
                spans.push((j, end, SecretKind::Card));
                j = end;
                continue;
            }
        }
        j += 1;
    }

    spans.sort_by_key(|&(start, _, _)| start);
    spans
}

fn is_word_boundary_before(bytes: &[u8], i: usize) -> bool {
    i == 0 || !bytes[i - 1].is_ascii_alphanumeric() && bytes[i - 1] != b'_'
}

fn is_token_start_boundary(bytes: &[u8], i: usize) -> bool {
    i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || matches!(bytes[i - 1], b'_' | b'-' | b'.'))
}

fn is_num_boundary_before(bytes: &[u8], i: usize) -> bool {
    i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_')
}

fn is_num_boundary_after(bytes: &[u8], end: usize) -> bool {
    end >= bytes.len() || !(bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_')
}

fn scan_token_chars(bytes: &[u8], start: usize, allow_extra: bool) -> usize {
    let mut i = start;
    while i < bytes.len() {
        let b = bytes[i];
        let ok = b.is_ascii_alphanumeric()
            || matches!(b, b'_' | b'-')
            || (allow_extra && matches!(b, b'.' | b'+' | b'/' | b'=' | b'~'));
        if !ok {
            break;
        }
        i += 1;
    }
    i
}

fn match_api_key(bytes: &[u8], start: usize) -> Option<usize> {
    let rest = &bytes[start..];
    // (prefix, min_total_len, allow_dots)
    const PREFIXES: &[(&[u8], usize, bool)] = &[
        (b"sk-ant-", 24, false),
        (b"sk-proj-", 24, false),
        (b"sk-svcacct-", 24, false),
        (b"sk-admin-", 24, false),
        (b"sk-or-v1-", 24, false),
        (b"sk_live_", 20, false),
        (b"sk_test_", 20, false),
        (b"pk_live_", 20, false),
        (b"pk_test_", 20, false),
        (b"rk_live_", 20, false),
        (b"rk_test_", 20, false),
        (b"github_pat_", 30, false),
        (b"ghp_", 24, false),
        (b"gho_", 24, false),
        (b"ghu_", 24, false),
        (b"ghs_", 24, false),
        (b"ghr_", 24, false),
        (b"glpat-", 20, false),
        (b"xoxb-", 20, false),
        (b"xoxp-", 20, false),
        (b"xoxa-", 20, false),
        (b"xoxr-", 20, false),
        (b"xoxs-", 20, false),
        (b"hf_", 24, false),
        (b"gsk_", 24, false),
        (b"npm_", 24, false),
        (b"pypi-", 24, false),
        (b"SG.", 36, true),
        (b"sk-", 20, false),
    ];
    for &(prefix, min_len, allow_dots) in PREFIXES {
        if rest.starts_with(prefix) {
            let end = if allow_dots {
                let mut k = start;
                while k < bytes.len()
                    && (bytes[k].is_ascii_alphanumeric() || matches!(bytes[k], b'_' | b'-' | b'.'))
                {
                    k += 1;
                }
                k
            } else {
                scan_token_chars(bytes, start, false)
            };
            if end - start >= min_len {
                // For generic `sk-`, ensure the suffix has at least one digit or length >= 24
                // so normal hyphenated words never match.
                if prefix == b"sk-" {
                    let suffix = &bytes[start + 3..end];
                    let has_digit = suffix.iter().any(u8::is_ascii_digit);
                    if !has_digit && suffix.len() < 24 {
                        return None;
                    }
                }
                return Some(end);
            }
        }
    }
    // AWS access key ID: AKIA or ASIA + 16 uppercase alphanumeric chars = 20 chars exact
    if (rest.starts_with(b"AKIA") || rest.starts_with(b"ASIA")) && rest.len() >= 20 {
        let candidate = &rest[..20];
        if candidate
            .iter()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
            && is_num_boundary_after(bytes, start + 20)
        {
            return Some(start + 20);
        }
    }
    // Google API Key: AIza + 35 chars
    if rest.starts_with(b"AIza") && rest.len() >= 39 {
        let end = scan_token_chars(bytes, start, false);
        if end - start == 39 {
            return Some(end);
        }
    }
    None
}

fn match_jwt(bytes: &[u8], start: usize) -> Option<usize> {
    let is_b64 = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_');
    let mut i = start;
    while i < bytes.len() && is_b64(bytes[i]) {
        i += 1;
    }
    if i - start < 10 || i >= bytes.len() || bytes[i] != b'.' {
        return None;
    }
    let seg2_start = i + 1;
    if !bytes[seg2_start..].starts_with(b"eyJ") {
        return None;
    }
    i = seg2_start;
    while i < bytes.len() && is_b64(bytes[i]) {
        i += 1;
    }
    if i - seg2_start < 10 || i >= bytes.len() || bytes[i] != b'.' {
        return None;
    }
    let seg3_start = i + 1;
    i = seg3_start;
    while i < bytes.len() && is_b64(bytes[i]) {
        i += 1;
    }
    if i - seg3_start < 10 {
        return None;
    }
    Some(i)
}

fn match_email_at(bytes: &[u8], at: usize) -> Option<(usize, usize)> {
    if at == 0 || at + 3 >= bytes.len() {
        return None;
    }
    let is_local =
        |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'%' | b'+' | b'-');
    let mut start = at;
    while start > 0 && is_local(bytes[start - 1]) {
        start -= 1;
    }
    let local = &bytes[start..at];
    if local.is_empty()
        || local.len() > 64
        || local[0] == b'.'
        || local[local.len() - 1] == b'.'
        || local.windows(2).any(|w| w == b"..")
    {
        return None;
    }
    // Check domain
    let mut end = at + 1;
    while end < bytes.len()
        && (bytes[end].is_ascii_alphanumeric() || matches!(bytes[end], b'.' | b'-'))
    {
        end += 1;
    }
    // Strip trailing dot (e.g. sentence-ending period "user@example.com.")
    while end > at + 1 && bytes[end - 1] == b'.' {
        end -= 1;
    }
    let domain = &bytes[at + 1..end];
    if domain.len() < 4 || domain.len() > 253 || !domain.contains(&b'.') {
        return None;
    }
    let labels: Vec<&[u8]> = domain.split(|&b| b == b'.').collect();
    if labels.len() < 2 {
        return None;
    }
    for label in &labels {
        if label.is_empty()
            || label.len() > 63
            || label[0] == b'-'
            || label[label.len() - 1] == b'-'
        {
            return None;
        }
    }
    let tld = labels[labels.len() - 1];
    if tld.len() < 2 || tld.len() > 24 || !tld.iter().all(u8::is_ascii_alphabetic) {
        return None;
    }
    // Avoid matching `@` in package versions or paths preceded by `/` without whitespace/quote
    if start > 0 && bytes[start - 1] == b'@' {
        return None;
    }
    Some((start, end))
}

fn match_us_ssn(bytes: &[u8], start: usize) -> Option<usize> {
    if start + 11 > bytes.len() {
        return None;
    }
    let s = &bytes[start..start + 11];
    if s[3] != b'-' || s[6] != b'-' {
        return None;
    }
    if !is_num_boundary_after(bytes, start + 11) {
        return None;
    }
    let digits = [s[0], s[1], s[2], s[4], s[5], s[7], s[8], s[9], s[10]];
    if !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    let area = (s[0] - b'0') as u16 * 100 + (s[1] - b'0') as u16 * 10 + (s[2] - b'0') as u16;
    let group = (s[4] - b'0') as u16 * 10 + (s[5] - b'0') as u16;
    let serial = (s[7] - b'0') as u16 * 1000
        + (s[8] - b'0') as u16 * 100
        + (s[9] - b'0') as u16 * 10
        + (s[10] - b'0') as u16;
    if area == 0 || area == 666 || area >= 900 || group == 0 || serial == 0 {
        return None;
    }
    Some(start + 11)
}

fn match_cn_id(bytes: &[u8], start: usize) -> Option<usize> {
    if start + 18 > bytes.len() {
        return None;
    }
    let s = &bytes[start..start + 18];
    if !is_num_boundary_after(bytes, start + 18) {
        return None;
    }
    if !s[..17].iter().all(u8::is_ascii_digit) {
        return None;
    }
    let check_char = s[17].to_ascii_uppercase();
    if !(check_char.is_ascii_digit() || check_char == b'X') {
        return None;
    }
    let province = (s[0] - b'0') * 10 + (s[1] - b'0');
    if !((11..=65).contains(&province) || matches!(province, 71 | 81 | 82)) {
        return None;
    }
    let year = (s[6] - b'0') as u16 * 1000
        + (s[7] - b'0') as u16 * 100
        + (s[8] - b'0') as u16 * 10
        + (s[9] - b'0') as u16;
    let month = (s[10] - b'0') * 10 + (s[11] - b'0');
    let day = (s[12] - b'0') * 10 + (s[13] - b'0');
    if !(1900..=2099).contains(&year) || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    const WEIGHTS: [u32; 17] = [7, 9, 10, 5, 8, 4, 2, 1, 6, 3, 7, 9, 10, 5, 8, 4, 2];
    const CHECKS: &[u8; 11] = b"10X98765432";
    let sum: u32 = s[..17]
        .iter()
        .zip(WEIGHTS)
        .map(|(&b, w)| (b - b'0') as u32 * w)
        .sum();
    if CHECKS[(sum % 11) as usize] != check_char {
        return None;
    }
    Some(start + 18)
}

fn match_payment_card(bytes: &[u8], start: usize) -> Option<usize> {
    let mut digits = Vec::with_capacity(20);
    let mut i = start;
    let mut last_was_sep = false;
    let mut sep_char: Option<u8> = None;
    while i < bytes.len() && digits.len() <= 20 {
        let b = bytes[i];
        if b.is_ascii_digit() {
            digits.push(b - b'0');
            last_was_sep = false;
            i += 1;
        } else if matches!(b, b' ' | b'-') && !last_was_sep && !digits.is_empty() {
            // Require consistent separator if one was already used, and next byte must be a digit.
            if sep_char.is_some_and(|prev| prev != b) {
                break;
            }
            if i + 1 >= bytes.len() || !bytes[i + 1].is_ascii_digit() {
                break;
            }
            sep_char = Some(b);
            last_was_sep = true;
            i += 1;
        } else {
            break;
        }
    }
    if digits.len() < 13 || digits.len() > 19 {
        return None;
    }
    if !is_num_boundary_after(bytes, i) {
        return None;
    }
    if !valid_card_iin(&digits) || !luhn_valid(&digits) {
        return None;
    }
    Some(i)
}

fn valid_card_iin(d: &[u8]) -> bool {
    let len = d.len();
    let d1 = d[0];
    let d2 = d[0] * 10 + d[1];
    let d3 = d2 as u16 * 10 + d[2] as u16;
    let d4 = d3 * 10 + d[3] as u16;
    // Visa
    if d1 == 4 && matches!(len, 13 | 16 | 19) {
        return true;
    }
    // Mastercard
    if ((51..=55).contains(&d2) || (2221..=2720).contains(&d4)) && len == 16 {
        return true;
    }
    // Amex
    if matches!(d2, 34 | 37) && len == 15 {
        return true;
    }
    // Discover
    if (d4 == 6011 || (644..=649).contains(&d3) || d2 == 65) && matches!(len, 16 | 19) {
        return true;
    }
    // UnionPay
    if d2 == 62 && (16..=19).contains(&len) {
        return true;
    }
    // JCB
    if (3528..=3589).contains(&d4) && (16..=19).contains(&len) {
        return true;
    }
    // Diners Club
    if ((300..=305).contains(&d3) || matches!(d2, 36 | 38)) && matches!(len, 14 | 16) {
        return true;
    }
    false
}

fn luhn_valid(digits: &[u8]) -> bool {
    let mut sum = 0u32;
    let mut double = false;
    for &d in digits.iter().rev() {
        let mut v = d as u32;
        if double {
            v *= 2;
            if v > 9 {
                v -= 9;
            }
        }
        sum += v;
        double = !double;
    }
    #[allow(clippy::manual_is_multiple_of)]
    {
        sum % 10 == 0
    }
}

// ---------- SSE streaming restoration ----------

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum SlotKey {
    AnthropicText(u64),
    AnthropicThinking(u64),
    AnthropicJson(u64),
    OpenAiContent(u64),
    OpenAiToolArgs(u64, u64),
    ResponsesText(u64, u64),
    ResponsesFnArgs(u64),
    GeminiText(u64, u64),
}

struct PendingSlot {
    buf: String,
    is_json_fragment: bool,
    template_event: Option<String>,
    template_json: Value,
}

pub struct SseRestorer {
    vault: Arc<PrivacyVault>,
    slots: HashMap<SlotKey, PendingSlot>,
}

impl SseRestorer {
    pub fn new(vault: Arc<PrivacyVault>) -> Self {
        Self {
            vault,
            slots: HashMap::new(),
        }
    }

    /// Processes a chunk of one or more SSE events and returns restored SSE bytes.
    pub fn process_chunk(&mut self, bytes: &Bytes) -> Bytes {
        if !self.vault.has_entries() && self.slots.is_empty() {
            return bytes.clone();
        }
        let Ok(text) = std::str::from_utf8(bytes) else {
            return bytes.clone();
        };
        let mut output = String::with_capacity(text.len());
        for event in split_sse_events(text) {
            self.process_event(event, &mut output);
        }
        Bytes::from(output)
    }

    /// Flushes any buffered trailing text (e.g. an unmatched `{{...` at stream EOF).
    pub fn flush_all(&mut self) -> Option<Bytes> {
        if self.slots.is_empty() {
            return None;
        }
        let mut output = String::new();
        let keys: Vec<SlotKey> = self.slots.keys().cloned().collect();
        for key in keys {
            self.flush_slot(&key, &mut output);
        }
        if output.is_empty() {
            None
        } else {
            Some(Bytes::from(output))
        }
    }

    fn flush_slot(&mut self, key: &SlotKey, output: &mut String) {
        let Some(slot) = self.slots.remove(key) else {
            return;
        };
        if slot.buf.is_empty() {
            return;
        }
        let (restored, _) = self.vault.restore_text(&slot.buf, slot.is_json_fragment);
        let mut json_val = slot.template_json;
        set_slot_delta(&mut json_val, key, &restored);
        emit_sse_event(output, slot.template_event.as_deref(), &json_val);
    }

    fn flush_matching(&mut self, predicate: impl Fn(&SlotKey) -> bool, output: &mut String) {
        let keys: Vec<SlotKey> = self
            .slots
            .keys()
            .filter(|k| predicate(k))
            .cloned()
            .collect();
        for key in keys {
            self.flush_slot(&key, output);
        }
    }

    fn feed_slot(
        &mut self,
        key: SlotKey,
        incoming: &str,
        is_json_fragment: bool,
        event_name: Option<&str>,
        template_json: &Value,
    ) -> String {
        let combined = if let Some(slot) = self.slots.get_mut(&key) {
            let mut s = std::mem::take(&mut slot.buf);
            s.push_str(incoming);
            s
        } else {
            incoming.to_owned()
        };
        let (restored, _) = self.vault.restore_text(&combined, is_json_fragment);
        let hold_len = trailing_placeholder_prefix_len(&restored);
        if hold_len > 0 {
            let split_at = restored.len() - hold_len;
            let emit = restored[..split_at].to_owned();
            let hold = restored[split_at..].to_owned();
            let entry = self.slots.entry(key).or_insert_with(|| PendingSlot {
                buf: String::new(),
                is_json_fragment,
                template_event: event_name.map(str::to_owned),
                template_json: template_json.clone(),
            });
            entry.buf = hold;
            entry.template_event = event_name.map(str::to_owned);
            entry.template_json = template_json.clone();
            emit
        } else {
            self.slots.remove(&key);
            restored
        }
    }

    fn process_event(&mut self, raw_event: &str, output: &mut String) {
        let Some((event_name, data_str)) = parse_sse_event(raw_event) else {
            output.push_str(raw_event);
            return;
        };
        let trimmed_data = data_str.trim();
        if trimmed_data.is_empty() || trimmed_data == "[DONE]" {
            // Flush all pending slots before [DONE].
            if trimmed_data == "[DONE]" {
                self.flush_matching(|_| true, output);
            }
            output.push_str(raw_event);
            return;
        }
        let Ok(mut json_val) = serde_json::from_str::<Value>(trimmed_data) else {
            output.push_str(raw_event);
            return;
        };

        // 1. Anthropic Messages SSE
        if let Some(ev_type) = json_val
            .get("type")
            .and_then(Value::as_str)
            .map(str::to_owned)
        {
            match ev_type.as_str() {
                "content_block_delta" => {
                    let index = json_val["index"].as_u64().unwrap_or(0);
                    let delta_type = json_val["delta"]["type"]
                        .as_str()
                        .unwrap_or_default()
                        .to_owned();
                    let slot_info = match delta_type.as_str() {
                        "text_delta" => json_val["delta"]["text"]
                            .as_str()
                            .map(|s| (SlotKey::AnthropicText(index), s.to_owned(), false)),
                        "thinking_delta" => json_val["delta"]["thinking"]
                            .as_str()
                            .map(|s| (SlotKey::AnthropicThinking(index), s.to_owned(), false)),
                        "input_json_delta" => json_val["delta"]["partial_json"]
                            .as_str()
                            .map(|s| (SlotKey::AnthropicJson(index), s.to_owned(), true)),
                        _ => None,
                    };
                    if let Some((key, incoming, is_json)) = slot_info {
                        let emit = self.feed_slot(
                            key.clone(),
                            &incoming,
                            is_json,
                            event_name.as_deref(),
                            &json_val,
                        );
                        if emit.is_empty() && !incoming.is_empty() {
                            return;
                        }
                        set_slot_delta(&mut json_val, &key, &emit);
                        emit_sse_event(output, event_name.as_deref(), &json_val);
                        return;
                    }
                }
                "content_block_stop" => {
                    let index = json_val["index"].as_u64().unwrap_or(0);
                    self.flush_matching(
                        |k| {
                            matches!(
                                k,
                                SlotKey::AnthropicText(i)
                                    | SlotKey::AnthropicThinking(i)
                                    | SlotKey::AnthropicJson(i)
                                    if *i == index
                            )
                        },
                        output,
                    );
                }
                "message_stop" | "message_delta" => {
                    self.flush_matching(
                        |k| {
                            matches!(
                                k,
                                SlotKey::AnthropicText(_)
                                    | SlotKey::AnthropicThinking(_)
                                    | SlotKey::AnthropicJson(_)
                            )
                        },
                        output,
                    );
                }
                // 2. OpenAI Responses SSE
                "response.output_text.delta" => {
                    let out_idx = json_val["output_index"].as_u64().unwrap_or(0);
                    let part_idx = json_val["content_index"].as_u64().unwrap_or(0);
                    if let Some(incoming) = json_val["delta"].as_str().map(str::to_owned) {
                        let key = SlotKey::ResponsesText(out_idx, part_idx);
                        let emit = self.feed_slot(
                            key.clone(),
                            &incoming,
                            false,
                            event_name.as_deref(),
                            &json_val,
                        );
                        if emit.is_empty() && !incoming.is_empty() {
                            return;
                        }
                        set_slot_delta(&mut json_val, &key, &emit);
                        emit_sse_event(output, event_name.as_deref(), &json_val);
                        return;
                    }
                }
                "response.function_call_arguments.delta" => {
                    let out_idx = json_val["output_index"].as_u64().unwrap_or(0);
                    if let Some(incoming) = json_val["delta"].as_str().map(str::to_owned) {
                        let key = SlotKey::ResponsesFnArgs(out_idx);
                        let emit = self.feed_slot(
                            key.clone(),
                            &incoming,
                            true,
                            event_name.as_deref(),
                            &json_val,
                        );
                        if emit.is_empty() && !incoming.is_empty() {
                            return;
                        }
                        set_slot_delta(&mut json_val, &key, &emit);
                        emit_sse_event(output, event_name.as_deref(), &json_val);
                        return;
                    }
                }
                "response.output_text.done"
                | "response.function_call_arguments.done"
                | "response.output_item.done"
                | "response.completed"
                | "response.incomplete" => {
                    let out_idx = json_val["output_index"].as_u64();
                    self.flush_matching(
                        |k| match (k, out_idx) {
                            (
                                SlotKey::ResponsesText(i, _) | SlotKey::ResponsesFnArgs(i),
                                Some(t),
                            ) => *i == t,
                            (SlotKey::ResponsesText(_, _) | SlotKey::ResponsesFnArgs(_), None) => {
                                true
                            }
                            _ => false,
                        },
                        output,
                    );
                }
                _ => {}
            }
        }

        // 3. OpenAI Chat Completions SSE
        if json_val.get("choices").and_then(Value::as_array).is_some() {
            let mut suppressed_all = true;
            let mut touched_delta = false;
            let num_choices = json_val["choices"].as_array().map_or(0, Vec::len);
            for ci in 0..num_choices {
                let choice_idx = json_val["choices"][ci]["index"]
                    .as_u64()
                    .unwrap_or(ci as u64);
                let has_finish = !json_val["choices"][ci]["finish_reason"].is_null();
                if has_finish {
                    self.flush_matching(
                        |k| {
                            matches!(
                                k,
                                SlotKey::OpenAiContent(c) | SlotKey::OpenAiToolArgs(c, _)
                                    if *c == choice_idx
                            )
                        },
                        output,
                    );
                    suppressed_all = false;
                }
                if let Some(incoming) = json_val["choices"][ci]["delta"]["content"]
                    .as_str()
                    .map(str::to_owned)
                    && !incoming.is_empty()
                {
                    touched_delta = true;
                    let key = SlotKey::OpenAiContent(choice_idx);
                    let mut tmpl = json_val.clone();
                    tmpl["choices"] = json!([{
                        "index": choice_idx,
                        "delta": { "content": "" },
                        "finish_reason": Value::Null,
                    }]);
                    let emit = self.feed_slot(key, &incoming, false, event_name.as_deref(), &tmpl);
                    json_val["choices"][ci]["delta"]["content"] = json!(emit);
                    if !emit.is_empty() {
                        suppressed_all = false;
                    }
                }
                let tc_len = json_val["choices"][ci]["delta"]["tool_calls"]
                    .as_array()
                    .map_or(0, Vec::len);
                for ti in 0..tc_len {
                    let has_id_or_name = json_val["choices"][ci]["delta"]["tool_calls"][ti]
                        .get("id")
                        .is_some_and(|v| !v.is_null())
                        || json_val["choices"][ci]["delta"]["tool_calls"][ti]["function"]
                            .get("name")
                            .is_some_and(|v| !v.is_null());
                    if has_id_or_name {
                        suppressed_all = false;
                    }
                    let tool_idx = json_val["choices"][ci]["delta"]["tool_calls"][ti]["index"]
                        .as_u64()
                        .unwrap_or(ti as u64);
                    if let Some(incoming) =
                        json_val["choices"][ci]["delta"]["tool_calls"][ti]["function"]["arguments"]
                            .as_str()
                            .map(str::to_owned)
                        && !incoming.is_empty()
                    {
                        touched_delta = true;
                        let key = SlotKey::OpenAiToolArgs(choice_idx, tool_idx);
                        let mut tmpl = json_val.clone();
                        tmpl["choices"] = json!([{
                            "index": choice_idx,
                            "delta": {
                                "tool_calls": [{
                                    "index": tool_idx,
                                    "function": { "arguments": "" }
                                }]
                            },
                            "finish_reason": Value::Null,
                        }]);
                        let emit =
                            self.feed_slot(key, &incoming, true, event_name.as_deref(), &tmpl);
                        json_val["choices"][ci]["delta"]["tool_calls"][ti]["function"]["arguments"] =
                            json!(emit);
                        if !emit.is_empty() {
                            suppressed_all = false;
                        }
                    }
                }
            }
            if !json_val.get("usage").is_none_or(Value::is_null) {
                suppressed_all = false;
            }
            if touched_delta {
                if suppressed_all {
                    return;
                }
                emit_sse_event(output, event_name.as_deref(), &json_val);
                return;
            }
        }

        // 4. Gemini SSE (`candidates[].content.parts[].text`)
        if json_val
            .get("candidates")
            .and_then(Value::as_array)
            .is_some()
        {
            let mut touched_text = false;
            let mut suppressed_all = true;
            let c_len = json_val["candidates"].as_array().map_or(0, Vec::len);
            for ci in 0..c_len {
                let has_finish = !json_val["candidates"][ci]["finishReason"].is_null();
                if has_finish {
                    self.flush_matching(
                        |k| matches!(k, SlotKey::GeminiText(c, _) if *c == ci as u64),
                        output,
                    );
                    suppressed_all = false;
                }
                let p_len = json_val["candidates"][ci]["content"]["parts"]
                    .as_array()
                    .map_or(0, Vec::len);
                for pi in 0..p_len {
                    if let Some(incoming) =
                        json_val["candidates"][ci]["content"]["parts"][pi]["text"]
                            .as_str()
                            .map(str::to_owned)
                        && !incoming.is_empty()
                    {
                        touched_text = true;
                        let key = SlotKey::GeminiText(ci as u64, pi as u64);
                        let mut tmpl = json_val.clone();
                        tmpl["candidates"] = json!([{
                            "content": { "role": "model", "parts": [{ "text": "" }] }
                        }]);
                        let emit =
                            self.feed_slot(key, &incoming, false, event_name.as_deref(), &tmpl);
                        json_val["candidates"][ci]["content"]["parts"][pi]["text"] = json!(emit);
                        if !emit.is_empty() {
                            suppressed_all = false;
                        }
                    } else if json_val["candidates"][ci]["content"]["parts"][pi]
                        .get("functionCall")
                        .is_some()
                    {
                        self.vault.restore_value(
                            &mut json_val["candidates"][ci]["content"]["parts"][pi],
                            None,
                        );
                        suppressed_all = false;
                    }
                }
            }
            if !json_val.get("usageMetadata").is_none_or(Value::is_null) {
                suppressed_all = false;
            }
            if touched_text {
                if suppressed_all {
                    return;
                }
                emit_sse_event(output, event_name.as_deref(), &json_val);
                return;
            }
        }

        // Fallback: restore any complete placeholders in non-delta JSON SSE events
        if self.vault.restore_value(&mut json_val, None) {
            emit_sse_event(output, event_name.as_deref(), &json_val);
        } else {
            output.push_str(raw_event);
        }
    }
}

fn set_slot_delta(val: &mut Value, key: &SlotKey, text: &str) {
    match key {
        SlotKey::AnthropicText(_) => val["delta"]["text"] = json!(text),
        SlotKey::AnthropicThinking(_) => val["delta"]["thinking"] = json!(text),
        SlotKey::AnthropicJson(_) => val["delta"]["partial_json"] = json!(text),
        SlotKey::OpenAiContent(_) => val["choices"][0]["delta"]["content"] = json!(text),
        SlotKey::OpenAiToolArgs(_, _) => {
            val["choices"][0]["delta"]["tool_calls"][0]["function"]["arguments"] = json!(text);
        }
        SlotKey::ResponsesText(_, _) | SlotKey::ResponsesFnArgs(_) => val["delta"] = json!(text),
        SlotKey::GeminiText(_, _) => {
            val["candidates"][0]["content"]["parts"][0]["text"] = json!(text);
        }
    }
}

fn split_sse_events(text: &str) -> Vec<&str> {
    let mut events = Vec::new();
    let bytes = text.as_bytes();
    let mut start = 0usize;
    let mut i = 0usize;
    while i < bytes.len() {
        if i + 1 < bytes.len() && bytes[i] == b'\n' && bytes[i + 1] == b'\n' {
            events.push(&text[start..i + 2]);
            start = i + 2;
            i += 2;
        } else if i + 3 < bytes.len()
            && bytes[i] == b'\r'
            && bytes[i + 1] == b'\n'
            && bytes[i + 2] == b'\r'
            && bytes[i + 3] == b'\n'
        {
            events.push(&text[start..i + 4]);
            start = i + 4;
            i += 4;
        } else {
            i += 1;
        }
    }
    if start < bytes.len() {
        events.push(&text[start..]);
    }
    events
}

fn parse_sse_event(raw: &str) -> Option<(Option<String>, String)> {
    let mut event_name = None;
    let mut data = String::new();
    let mut saw_data = false;
    for line in raw.lines() {
        let line = line.strip_prefix('\u{feff}').unwrap_or(line);
        if let Some(ev) = line.strip_prefix("event:") {
            event_name = Some(ev.trim().to_owned());
        } else if let Some(d) = line.strip_prefix("data:") {
            if saw_data {
                data.push('\n');
            }
            data.push_str(d.strip_prefix(' ').unwrap_or(d));
            saw_data = true;
        }
    }
    saw_data.then_some((event_name, data))
}

fn emit_sse_event(out: &mut String, event_name: Option<&str>, data: &Value) {
    if let Some(ev) = event_name {
        out.push_str("event: ");
        out.push_str(ev);
        out.push('\n');
    }
    out.push_str("data: ");
    if let Ok(encoded) = serde_json::to_string(data) {
        out.push_str(&encoded);
    }
    out.push_str("\n\n");
}

/// Wraps an SSE `Chunk` stream to restore redacted placeholders across chunk boundaries.
pub fn restore_sse_stream<E>(
    stream: impl Stream<Item = Result<Chunk, E>> + Send + 'static,
    vault: Arc<PrivacyVault>,
) -> impl Stream<Item = Result<Chunk, E>> + Send + 'static
where
    E: Send + 'static,
{
    async_stream::stream! {
        let mut restorer = SseRestorer::new(Arc::clone(&vault));
        pin_mut!(stream);
        while let Some(item) = stream.next().await {
            match item {
                Ok(mut chunk) => {
                    chunk.bytes = restorer.process_chunk(&chunk.bytes);
                    if let Some(resp) = &mut chunk.completed_response {
                        vault.restore_value(resp, None);
                    }
                    if !chunk.bytes.is_empty() || chunk.completed_response.is_some() || chunk.tokens.input().is_some() || chunk.tokens.output().is_some() {
                        yield Ok(chunk);
                    }
                }
                Err(err) => {
                    if let Some(flushed) = restorer.flush_all() {
                        yield Ok(Chunk::from(flushed));
                    }
                    yield Err(err);
                    return;
                }
            }
        }
        if let Some(flushed) = restorer.flush_all() {
            yield Ok(Chunk::from(flushed));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_oauth_refresh_tokens_in_text() {
        let vault = PrivacyVault::new();
        let input = "refresh_token=rt_CANARY_OAUTH_REFRESH_TOKEN_a1b2-c3";
        let (redacted, count) = vault.redact_text(input);
        assert_eq!(count, 1);
        assert!(redacted.starts_with("refresh_token={{TOKEN_"));
        assert_eq!(vault.restore_text(&redacted, false).0, input);
    }

    #[test]
    fn redacts_and_restores_all_secret_types_with_stable_placeholders() {
        let vault = PrivacyVault::new();
        let pem =
            "-----BEGIN RSA PRIVATE KEY-----\nMIIEpAIBAAKCAQEAtest\n-----END RSA PRIVATE KEY-----";
        let key = "sk-ant-api03-1234567890abcdef1234567890abcdef";
        let jwt = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.dozjgNryP4J3jVmNHl0w5N_XgL0n3I9PlFUP0THsR8U";
        let email = "alice.smith@example.com";
        // Valid Luhn Visa test card number
        let card = "4111-1111-1111-1111";
        // Valid GB 11643-1999 test ID (11010519491231002X)
        let cn_id = "11010519491231002X";
        // Valid US SSN format
        let ssn = "123-45-6789";

        let input =
            format!("Key={key} Email={email} Card={card} CN={cn_id} SSN={ssn} JWT={jwt} PEM={pem}");
        let (redacted1, count1) = vault.redact_text(&input);
        assert_eq!(count1, 7, "redacted1={redacted1}");
        for secret in [key, email, card, cn_id, ssn, jwt, pem] {
            assert!(!redacted1.contains(secret), "leaked {secret}");
        }
        assert!(redacted1.contains("{{API_KEY_"));
        assert!(redacted1.contains("{{EMAIL_"));
        assert!(redacted1.contains("{{CARD_"));
        assert!(redacted1.contains("{{ID_NUMBER_"));
        assert!(redacted1.contains("{{TOKEN_"));
        assert!(redacted1.contains("{{PRIVATE_KEY_"));

        // Stable placeholders on second call (prompt cache friendly).
        let (redacted2, count2) = vault.redact_text(&input);
        assert_eq!(count2, 7);
        assert_eq!(redacted1, redacted2);

        // Full round-trip restoration.
        let (restored, changed) = vault.restore_text(&redacted1, false);
        assert!(changed);
        assert_eq!(restored, input);
    }

    #[test]
    fn skips_invalid_luhn_and_invalid_cn_id_checksums() {
        let vault = PrivacyVault::new();
        // Invalid Luhn (last digit changed 1 -> 2) and invalid CN ID check digit (X -> 0)
        let input = "not-a-card 4111-1111-1111-1112 and bad-id 110105194912310020 and pkg@1.2.3";
        let (redacted, count) = vault.redact_text(input);
        assert_eq!(count, 0, "unexpected redaction: {redacted}");
        assert_eq!(redacted, input);
    }

    #[test]
    fn sse_restorer_handles_split_placeholders_in_text_and_tool_args() {
        let vault = Arc::new(PrivacyVault::new());
        let (redacted_key, _) = vault.redact_text("sk-test-1234567890abcdef123456");
        let (redacted_pem, _) = vault
            .redact_text("-----BEGIN PRIVATE KEY-----\nLINE1\nLINE2\n-----END PRIVATE KEY-----");
        // Split placeholder into 3 fragments across Anthropic text_delta events
        let p1 = &redacted_key[..4];
        let p2 = &redacted_key[4..12];
        let p3 = &redacted_key[12..];

        let mut restorer = SseRestorer::new(Arc::clone(&vault));
        let mut combined = String::new();
        for frag in [format!("Key: {p1}"), p2.to_owned(), format!("{p3}!")] {
            let ev = format!(
                "event: content_block_delta\ndata: {}\n\n",
                json!({"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":frag}})
            );
            let out = restorer.process_chunk(&Bytes::from(ev));
            combined.push_str(std::str::from_utf8(&out).unwrap());
        }
        let stop =
            "event: content_block_stop\ndata: {\"type\":\"content_block_stop\",\"index\":0}\n\n";
        let out = restorer.process_chunk(&Bytes::from(stop));
        combined.push_str(std::str::from_utf8(&out).unwrap());

        let mut text = String::new();
        for ev in split_sse_events(&combined) {
            if let Some((_, data)) = parse_sse_event(ev)
                && let Ok(v) = serde_json::from_str::<Value>(&data)
                && let Some(t) = v["delta"]["text"].as_str()
            {
                text.push_str(t);
            }
        }
        assert_eq!(text, "Key: sk-test-1234567890abcdef123456!");

        // Split PEM placeholder inside OpenAI tool_calls arguments stream and verify valid JSON!
        let mid = redacted_pem.len() / 2;
        let mut args_json = String::new();
        for frag in [
            format!("{{\"pem\":\"{}", &redacted_pem[..mid]),
            format!("{}\"}}", &redacted_pem[mid..]),
        ] {
            let ev = format!(
                "data: {}\n\n",
                json!({"choices":[{"index":0,"delta":{"tool_calls":[{"index":0,"function":{"arguments":frag}}]},"finish_reason":null}]})
            );
            let out = restorer.process_chunk(&Bytes::from(ev));
            for part in split_sse_events(std::str::from_utf8(&out).unwrap()) {
                if let Some((_, data)) = parse_sse_event(part)
                    && let Ok(v) = serde_json::from_str::<Value>(&data)
                    && let Some(a) =
                        v["choices"][0]["delta"]["tool_calls"][0]["function"]["arguments"].as_str()
                {
                    args_json.push_str(a);
                }
            }
        }
        let parsed: Value =
            serde_json::from_str(&args_json).expect("restored tool args must be valid JSON");
        assert_eq!(
            parsed["pem"].as_str().unwrap(),
            "-----BEGIN PRIVATE KEY-----\nLINE1\nLINE2\n-----END PRIVATE KEY-----"
        );
    }
}
