//! Opt-in local interprocess control. No administrative routes on the proxy.
use super::*;
use std::path::Path;
use tokio::sync::watch;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Gate {
    pub mode: &'static str,
    epoch: u64,
}

fn read(dir: &Path) -> Gate {
    let closed = Gate {
        mode: "open",
        epoch: 0,
    };
    let Ok(text) = std::fs::read_to_string(dir.join("magpie-rust.gate"))
        .or_else(|_| crate::legacy::read_legacy_gate(dir).ok_or(()))
    else {
        return closed;
    };
    let Some((mode, epoch)) = text.trim().split_once(' ') else {
        return closed;
    };
    let Ok(epoch) = epoch.parse() else {
        return closed;
    };
    match mode {
        "active" => Gate {
            mode: "active",
            epoch,
        },
        "paused" => Gate {
            mode: "paused",
            epoch,
        },
        _ => Gate {
            mode: "open",
            epoch,
        },
    }
}

pub fn watch(dir: &Path) -> watch::Receiver<Gate> {
    let (tx, rx) = watch::channel(read(dir));
    let dir = dir.to_owned();
    tokio::spawn(async move {
        while !tx.is_closed() {
            tokio::time::sleep(Duration::from_millis(100)).await;
            let current = read(&dir);
            tx.send_if_modified(|state| {
                if *state == current {
                    return false;
                }
                *state = current;
                true
            });
        }
    });
    rx
}

fn blocked(mode: &str) -> Response {
    let mut response=(StatusCode::SERVICE_UNAVAILABLE,[("x-should-retry","false")],Json(json!({
        "type":"error","error":{"type":"api_error","message":format!("Magpie-Rust gateway is {mode}")}
    }))).into_response();
    response
        .extensions_mut()
        .insert(status::Rejected("gateway_blocked"));
    response
}

pub async fn forward(state: Arc<Gateway>, request: Request) -> Response {
    let Some(mut rx) = state.gate.clone() else {
        return proxy(State(state), request).await;
    };
    let gate = *rx.borrow_and_update();
    if gate.mode != "active" {
        return blocked(gate.mode);
    }
    // An epoch change also cancels requests when resume follows a trip rapidly.
    let mut trip = Box::pin(async move {
        let _ = rx
            .wait_for(|v| v.mode == "open" || v.epoch != gate.epoch)
            .await;
    });
    let response = tokio::select! {
        biased;
        _=&mut trip=>return blocked("open"),
        r=proxy(State(state),request)=>r,
    };
    response.map(|body| {
        Body::from_stream(async_stream::stream! {
            let mut data=body.into_data_stream();
            loop{
                tokio::select!{
                    biased;
                    _=&mut trip=>{
                        yield Err(axum::Error::new(std::io::Error::other("circuit opened")));
                        break;
                    }
                    next=data.next()=>match next{
                        Some(item)=>yield item,
                        None=>break,
                    }
                }
            }
        })
    })
}
