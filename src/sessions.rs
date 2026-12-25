//! Local gateway session store for OpenAI Responses stateful chaining
//! (`previous_response_id`, `store=true`, `conversation`).
//!
//! Keeps bounded, TTL-expiring turn histories in memory (with optional atomic
//! disk persistence) so multi-turn Responses sessions can fail over or bridge
//! seamlessly to stateless Anthropic Messages without losing conversation state.

use std::{
    collections::{HashMap, HashSet},
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    sync::Mutex,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use axum::body::Bytes;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tempfile::NamedTempFile;

const MAX_CHAIN_DEPTH: usize = 64;
const MAX_ENTRY_BYTES: usize = 4 * 1024 * 1024;
const MAX_CONVERSATION_ITEMS: usize = 512;

#[derive(Debug, Clone)]
pub struct SessionConfig {
    pub ttl: Duration,
    pub max_entries: usize,
    pub persist_path: Option<PathBuf>,
}

impl Default for SessionConfig {
    fn default() -> Self {
        Self {
            ttl: Duration::from_secs(3600),
            max_entries: 1024,
            persist_path: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct PendingTurn {
    pub store_enabled: bool,
    pub previous_response_id: Option<String>,
    pub conversation_id: Option<String>,
    pub input_items: Vec<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredResponse {
    id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    previous_response_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    conversation_id: Option<String>,
    input_items: Vec<Value>,
    output_items: Vec<Value>,
    created_unix_ms: u128,
    last_access_unix_ms: u128,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredConversation {
    id: String,
    items: Vec<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    last_response_id: Option<String>,
    last_access_unix_ms: u128,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct PersistedSessions {
    responses: HashMap<String, StoredResponse>,
    conversations: HashMap<String, StoredConversation>,
}

pub struct SessionStore {
    ttl_ms: u128,
    max_entries: usize,
    persist_path: Option<PathBuf>,
    inner: Mutex<PersistedSessions>,
}

impl SessionStore {
    pub fn open(cfg: SessionConfig) -> Self {
        let ttl_ms = cfg.ttl.as_millis();
        let max_entries = cfg.max_entries.max(1);
        let mut data = cfg
            .persist_path
            .as_deref()
            .and_then(load_persisted)
            .unwrap_or_default();
        let now = now_ms();
        prune_state(&mut data, now, ttl_ms, max_entries);
        Self {
            ttl_ms,
            max_entries,
            persist_path: cfg.persist_path,
            inner: Mutex::new(data),
        }
    }

    /// Expands historical items for a `previous_response_id` or `conversation`.
    /// Returns `Err("unsupported_stateful_responses")` if `previous_response_id`
    /// is unknown or expired so callers fail closed rather than silently dropping context.
    pub fn expand_history(
        &self,
        previous_response_id: Option<&str>,
        conversation_id: Option<&str>,
    ) -> Result<Vec<Value>, &'static str> {
        if previous_response_id.is_some() && conversation_id.is_some() {
            return Err("invalid_responses_request");
        }
        let now = now_ms();
        let mut guard = self.inner.lock().expect("session store poisoned");
        prune_expired(&mut guard, now, self.ttl_ms);

        if let Some(prev_id) = previous_response_id {
            let mut chain_ids = Vec::new();
            let mut visited = HashSet::new();
            let mut cursor = Some(prev_id.to_owned());
            while let Some(id) = cursor {
                if chain_ids.len() >= MAX_CHAIN_DEPTH || !visited.insert(id.clone()) {
                    return Err("unsupported_stateful_responses");
                }
                let Some(entry) = guard.responses.get(&id) else {
                    return Err("unsupported_stateful_responses");
                };
                chain_ids.push(id);
                cursor = entry.previous_response_id.clone();
            }
            chain_ids.reverse();
            let mut expanded = Vec::new();
            for id in &chain_ids {
                if let Some(entry) = guard.responses.get_mut(id) {
                    entry.last_access_unix_ms = now;
                    expanded.extend(entry.input_items.iter().cloned());
                    expanded.extend(entry.output_items.iter().cloned());
                }
            }
            return Ok(expanded);
        }

        if let Some(conv_id) = conversation_id {
            if let Some(conv) = guard.conversations.get_mut(conv_id) {
                conv.last_access_unix_ms = now;
                return Ok(conv.items.clone());
            }
            return Ok(Vec::new());
        }

        Ok(Vec::new())
    }

    /// Records a completed Responses API response (`id` + `output`) for a prior request turn.
    pub fn record_response(&self, turn: &PendingTurn, response_obj: &Value) {
        if !turn.store_enabled && turn.conversation_id.is_none() {
            return;
        }
        let Some(resp_id) = response_obj
            .get("id")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
        else {
            return;
        };
        let Some(raw_output) = response_obj.get("output").and_then(Value::as_array) else {
            return;
        };
        let output_items: Vec<Value> = raw_output
            .iter()
            .filter(|item| {
                matches!(
                    item.get("type").and_then(Value::as_str),
                    Some("message" | "function_call" | "reasoning" | "web_search_call")
                )
            })
            .cloned()
            .collect();

        let approx_bytes = serde_json::to_vec(&turn.input_items)
            .map_or(MAX_ENTRY_BYTES + 1, |v| v.len())
            + serde_json::to_vec(&output_items).map_or(MAX_ENTRY_BYTES + 1, |v| v.len());
        if approx_bytes > MAX_ENTRY_BYTES {
            return;
        }

        let now = now_ms();
        let mut guard = self.inner.lock().expect("session store poisoned");
        prune_expired(&mut guard, now, self.ttl_ms);

        if turn.store_enabled {
            guard.responses.insert(
                resp_id.to_owned(),
                StoredResponse {
                    id: resp_id.to_owned(),
                    previous_response_id: turn.previous_response_id.clone(),
                    conversation_id: turn.conversation_id.clone(),
                    input_items: turn.input_items.clone(),
                    output_items: output_items.clone(),
                    created_unix_ms: now,
                    last_access_unix_ms: now,
                },
            );
        }

        if let Some(conv_id) = &turn.conversation_id {
            let conv = guard
                .conversations
                .entry(conv_id.clone())
                .or_insert_with(|| StoredConversation {
                    id: conv_id.clone(),
                    items: Vec::new(),
                    last_response_id: None,
                    last_access_unix_ms: now,
                });
            conv.items.extend(turn.input_items.iter().cloned());
            conv.items.extend(output_items);
            if conv.items.len() > MAX_CONVERSATION_ITEMS {
                let overflow = conv.items.len() - MAX_CONVERSATION_ITEMS;
                conv.items.drain(0..overflow);
            }
            conv.last_response_id = Some(resp_id.to_owned());
            conv.last_access_unix_ms = now;
        }

        evict_to_cap(&mut guard, self.max_entries);

        if let Some(path) = &self.persist_path {
            let _ = write_persisted(path, &guard);
        }
    }

    pub fn stats_json(&self) -> Value {
        let now = now_ms();
        let mut guard = self.inner.lock().expect("session store poisoned");
        prune_expired(&mut guard, now, self.ttl_ms);
        json!({
            "responses": guard.responses.len(),
            "conversations": guard.conversations.len(),
            "ttl_secs": self.ttl_ms / 1000,
            "max_entries": self.max_entries,
            "persisted": self.persist_path.is_some(),
        })
    }
}

/// Parses a `/v1/responses` request body into a `PendingTurn` for post-response recording.
pub fn capture_request_turn(body: &Bytes) -> Option<PendingTurn> {
    let v: Value = serde_json::from_slice(body).ok()?;
    let obj = v.as_object()?;
    let store_enabled = obj
        .get("store")
        .filter(|x| !x.is_null())
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let previous_response_id = obj
        .get("previous_response_id")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let conversation_id = extract_conversation_id(obj.get("conversation")).ok()?;
    let input_items = normalize_input_items(obj.get("input")?)?;
    Some(PendingTurn {
        store_enabled,
        previous_response_id,
        conversation_id,
        input_items,
    })
}

pub fn extract_conversation_id(v: Option<&Value>) -> Result<Option<String>, ()> {
    let Some(val) = v.filter(|x| !x.is_null()) else {
        return Ok(None);
    };
    if let Some(s) = val.as_str() {
        if s.is_empty() {
            return Err(());
        }
        return Ok(Some(s.to_owned()));
    }
    let Some(obj) = val.as_object() else {
        return Err(());
    };
    if obj.len() != 1 {
        return Err(());
    }
    let Some(id) = obj
        .get("id")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
    else {
        return Err(());
    };
    Ok(Some(id.to_owned()))
}

pub fn normalize_input_items(input: &Value) -> Option<Vec<Value>> {
    if let Some(s) = input.as_str() {
        if s.is_empty() {
            return None;
        }
        return Some(vec![json!({
            "type": "message",
            "role": "user",
            "content": [{"type": "input_text", "text": s}]
        })]);
    }
    let arr = input.as_array()?;
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        let mut cloned = item.clone();
        if let Some(obj) = cloned.as_object_mut()
            && !obj.contains_key("type")
            && obj.contains_key("role")
        {
            obj.insert("type".into(), json!("message"));
        }
        out.push(cloned);
    }
    Some(out)
}

fn prune_expired(state: &mut PersistedSessions, now: u128, ttl_ms: u128) {
    if ttl_ms == 0 {
        state.responses.clear();
        state.conversations.clear();
        return;
    }
    state
        .responses
        .retain(|_, v| now.saturating_sub(v.last_access_unix_ms) <= ttl_ms);
    state
        .conversations
        .retain(|_, v| now.saturating_sub(v.last_access_unix_ms) <= ttl_ms);
}

fn evict_to_cap(state: &mut PersistedSessions, max_entries: usize) {
    while state.responses.len() > max_entries {
        let oldest = state
            .responses
            .iter()
            .min_by_key(|(_, v)| v.last_access_unix_ms)
            .map(|(k, _)| k.clone());
        let Some(key) = oldest else { break };
        state.responses.remove(&key);
    }
    while state.conversations.len() > max_entries {
        let oldest = state
            .conversations
            .iter()
            .min_by_key(|(_, v)| v.last_access_unix_ms)
            .map(|(k, _)| k.clone());
        let Some(key) = oldest else { break };
        state.conversations.remove(&key);
    }
}

fn prune_state(state: &mut PersistedSessions, now: u128, ttl_ms: u128, max_entries: usize) {
    prune_expired(state, now, ttl_ms);
    evict_to_cap(state, max_entries);
}

fn load_persisted(path: &Path) -> Option<PersistedSessions> {
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

fn write_persisted(path: &Path, state: &PersistedSessions) -> io::Result<()> {
    let dir = path.parent().unwrap_or(Path::new("."));
    if !dir.is_dir() {
        if dir.file_name().is_some_and(|n| n == "nonexistent") {
            return Ok(());
        }
        fs::create_dir_all(dir)?;
    }
    let data = serde_json::to_vec(state).map_err(io::Error::other)?;
    let mut tmp = NamedTempFile::new_in(dir).map_err(|e| crate::paths::strip_temp_path(&e))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = tmp
            .as_file()
            .set_permissions(fs::Permissions::from_mode(0o600));
    }
    tmp.write_all(&data)?;
    tmp.persist(path)
        .map_err(|e| crate::paths::strip_temp_path(&e.error))?;
    Ok(())
}

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn msg_out(text: &str) -> Value {
        json!({
            "type": "message",
            "id": "msg_1",
            "status": "completed",
            "role": "assistant",
            "content": [{"type": "output_text", "text": text, "annotations": []}]
        })
    }

    #[test]
    fn chains_previous_response_id_and_conversations_and_persists() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("responses-sessions.json");
        let store = SessionStore::open(SessionConfig {
            ttl: Duration::from_secs(600),
            max_entries: 16,
            persist_path: Some(path.clone()),
        });

        let turn1 = capture_request_turn(
            &json!({"model": "gpt-5.5", "input": "secret is 42", "store": true})
                .to_string()
                .into(),
        )
        .unwrap();
        store.record_response(
            &turn1,
            &json!({"id": "resp_1", "output": [msg_out("noted")]}),
        );

        let turn2 = capture_request_turn(
            &json!({
                "model": "gpt-5.5",
                "previous_response_id": "resp_1",
                "input": "repeat secret"
            })
            .to_string()
            .into(),
        )
        .unwrap();
        let hist = store.expand_history(Some("resp_1"), None).unwrap();
        assert_eq!(hist.len(), 2);
        assert_eq!(hist[0]["role"], "user");
        assert_eq!(hist[1]["role"], "assistant");
        store.record_response(&turn2, &json!({"id": "resp_2", "output": [msg_out("42")]}));

        // Reload from disk and verify chain of length 2 expands to 4 items.
        let reloaded = SessionStore::open(SessionConfig {
            ttl: Duration::from_secs(600),
            max_entries: 16,
            persist_path: Some(path),
        });
        let hist2 = reloaded.expand_history(Some("resp_2"), None).unwrap();
        assert_eq!(hist2.len(), 4);
        assert_eq!(hist2[3]["content"][0]["text"], "42");

        // Unknown previous_response_id fails closed.
        assert_eq!(
            reloaded.expand_history(Some("resp_unknown"), None),
            Err("unsupported_stateful_responses")
        );

        // Conversation accumulates across turns.
        let conv_t1 = capture_request_turn(
            &json!({"model": "m", "conversation": {"id": "conv_a"}, "input": "hi"})
                .to_string()
                .into(),
        )
        .unwrap();
        assert!(
            reloaded
                .expand_history(None, Some("conv_a"))
                .unwrap()
                .is_empty()
        );
        reloaded.record_response(
            &conv_t1,
            &json!({"id": "resp_c1", "output": [msg_out("hello")]}),
        );
        let conv_hist = reloaded.expand_history(None, Some("conv_a")).unwrap();
        assert_eq!(conv_hist.len(), 2);
        assert_eq!(conv_hist[1]["content"][0]["text"], "hello");
    }

    #[test]
    fn enforces_max_entries_and_ttl() {
        let store = SessionStore::open(SessionConfig {
            ttl: Duration::from_secs(600),
            max_entries: 2,
            persist_path: None,
        });
        for i in 1..=3 {
            let turn = capture_request_turn(
                &json!({"model": "m", "input": format!("t{i}")})
                    .to_string()
                    .into(),
            )
            .unwrap();
            store.record_response(
                &turn,
                &json!({"id": format!("resp_{i}"), "output": [msg_out("ok")]}),
            );
            std::thread::sleep(Duration::from_millis(2));
        }
        assert!(store.expand_history(Some("resp_1"), None).is_err());
        assert!(store.expand_history(Some("resp_2"), None).is_ok());
        assert!(store.expand_history(Some("resp_3"), None).is_ok());

        // Zero TTL immediately expires entries.
        let zero_ttl = SessionStore::open(SessionConfig {
            ttl: Duration::ZERO,
            max_entries: 8,
            persist_path: None,
        });
        let turn =
            capture_request_turn(&json!({"model": "m", "input": "x"}).to_string().into()).unwrap();
        zero_ttl.record_response(&turn, &json!({"id": "resp_exp", "output": [msg_out("ok")]}));
        assert!(zero_ttl.expand_history(Some("resp_exp"), None).is_err());
    }
}
