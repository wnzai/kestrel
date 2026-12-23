use std::{collections::HashMap, sync::Mutex};

use axum::http::{HeaderMap, header};

use crate::{digest, usage::Tokens};

pub const HEADER: &str = "x-magpie-task-id";
pub const LEGACY_HEADER: &str = "x-kestrel-task-id";
const CAPACITY: usize = 4096;
type Key = [u8; 32];

pub type Rejection = (&'static str, u64, u64, &'static str);

/// A task's ledger key (ID scoped by client credentials) and its raw ID.
pub type TaskId = (Key, String);

pub fn identify(headers: &HeaderMap) -> Result<Option<TaskId>, ()> {
    let mut values = headers
        .get_all(HEADER)
        .iter()
        .chain(headers.get_all(LEGACY_HEADER).iter());
    let Some(id) = values.next() else {
        return Ok(None);
    };
    let id = id.as_bytes();
    if values.next().is_some()
        || !(1..=64).contains(&id.len())
        || !id
            .iter()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(byte))
    {
        return Err(());
    }
    let label = String::from_utf8_lossy(id).into_owned();
    Ok(Some((digest(&[&credentials(headers), id]), label)))
}

/// Digest of the client credentials: `Authorization` (OpenAI style) and
/// `x-api-key` (Anthropic style).
pub fn credentials(headers: &HeaderMap) -> Key {
    let field = |name| {
        headers
            .get(name)
            .map_or(&[][..], |value: &axum::http::HeaderValue| value.as_bytes())
    };
    digest(&[field(header::AUTHORIZATION.as_str()), field("x-api-key")])
}

#[derive(Default)]
pub struct Ledger {
    tasks: Mutex<HashMap<Key, Totals>>,
}

#[derive(Clone, Copy)]
pub struct Ticket {
    key: Key,
    pub number: usize,
    pub requests: u64,
    pub input_bytes: u64,
}

#[derive(Default)]
struct Totals {
    id: String,
    number: usize,
    requests: u64,
    input_bytes: u64,
    output_bytes: u64,
    tokens: Tokens,
}

impl Ledger {
    pub fn admit(
        &self,
        task: Option<&TaskId>,
        input_bytes: u64,
        max_requests: u64,
        max_bytes: u64,
        check_duplicate: impl FnOnce() -> Result<(), Rejection>,
    ) -> Result<Option<Ticket>, Rejection> {
        let Some((key, id)) = task else {
            check_duplicate()?;
            return Ok(None);
        };
        let key = *key;

        let mut tasks = self.tasks.lock().expect("task ledger poisoned");
        let count = tasks.len();
        let current = tasks.get(&key);
        if current.is_none() && count == CAPACITY {
            return Err((
                "task_tracker_capacity",
                (CAPACITY + 1) as u64,
                CAPACITY as u64,
                "tasks",
            ));
        }
        let requests = current.map_or(1, |task| task.requests + 1);
        if requests > max_requests {
            return Err(("task_requests_exceeded", requests, max_requests, "requests"));
        }
        let input_bytes = current.map_or(input_bytes, |task| task.input_bytes + input_bytes);
        if input_bytes > max_bytes {
            return Err(("task_input_bytes_exceeded", input_bytes, max_bytes, "bytes"));
        }

        check_duplicate()?;
        let task = tasks.entry(key).or_insert_with(|| Totals {
            id: id.clone(),
            number: count + 1,
            ..Totals::default()
        });
        task.requests = requests;
        task.input_bytes = input_bytes;
        Ok(Some(Ticket {
            key,
            number: task.number,
            requests,
            input_bytes,
        }))
    }

    pub fn record_output(&self, ticket: Ticket, bytes: u64, tokens: Tokens) -> (u64, Tokens) {
        let mut tasks = self.tasks.lock().expect("task ledger poisoned");
        let task = tasks.get_mut(&ticket.key).expect("admitted task exists");
        task.output_bytes = task.output_bytes.saturating_add(bytes);
        task.tokens.add(tokens);
        (task.output_bytes, task.tokens)
    }

    /// Per-task usage against the configured limits, oldest task first.
    pub fn snapshot(&self, max_requests: u64, max_bytes: u64) -> Vec<serde_json::Value> {
        let tasks = self.tasks.lock().expect("task ledger poisoned");
        let mut rows: Vec<_> = tasks.values().collect();
        rows.sort_by_key(|task| task.number);
        let budget = |used: u64, limit: u64| serde_json::json!({"used": used, "limit": limit, "remaining": limit.saturating_sub(used)});
        rows.into_iter()
            .map(|task| {
                serde_json::json!({
                    "id": task.id,
                    "number": task.number,
                    "requests": budget(task.requests, max_requests),
                    "input_bytes": budget(task.input_bytes, max_bytes),
                    "output_bytes": task.output_bytes,
                    "model_tokens": task.tokens.json(),
                })
            })
            .collect()
    }
}
