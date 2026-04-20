use crate::error::Result;
use crate::inference::InferenceParams;
use crate::AppState;
use futures::StreamExt;
use serde::Serialize;
use std::time::Instant;
use tauri::{AppHandle, Emitter, State};

const EVT_TOKEN: &str = "inference://token";
const EVT_DONE: &str = "inference://done";
const EVT_ERROR: &str = "inference://error";

#[derive(Clone, Serialize)]
struct TokenEvent {
    session_id: String,
    token: String,
    index: usize,
}

#[derive(Clone, Serialize)]
struct DoneEvent {
    session_id: String,
    total_tokens: usize,
    elapsed_ms: u128,
}

#[derive(Clone, Serialize)]
struct ErrorEvent {
    session_id: String,
    message: String,
}

/// Spawns an async task that streams tokens for `session_id` until the backend
/// completes or the frontend calls `cancel_inference`. The command itself
/// returns immediately — the real work happens on the async runtime.
#[tauri::command]
pub async fn start_inference(
    app: AppHandle,
    state: State<'_, AppState>,
    session_id: String,
    prompt: String,
) -> Result<()> {
    let manager = state.inference.clone();
    let backend = manager.backend();
    let cancel = manager.register_session(&session_id);

    let params = InferenceParams {
        prompt,
        ..Default::default()
    };

    tauri::async_runtime::spawn(async move {
        let started = Instant::now();
        let sid = session_id.clone();

        let mut stream = match backend.stream(params).await {
            Ok(s) => s,
            Err(e) => {
                let _ = app.emit(
                    EVT_ERROR,
                    ErrorEvent {
                        session_id: sid,
                        message: e.to_string(),
                    },
                );
                return;
            }
        };

        let mut total = 0usize;
        loop {
            tokio::select! {
                biased;
                _ = cancel.notified() => {
                    tracing::debug!(%sid, "inference cancelled");
                    break;
                }
                next = stream.next() => match next {
                    Some(Ok(tok)) => {
                        total += 1;
                        let _ = app.emit(EVT_TOKEN, TokenEvent {
                            session_id: sid.clone(),
                            token: tok.text,
                            index: tok.index,
                        });
                    }
                    Some(Err(e)) => {
                        let _ = app.emit(EVT_ERROR, ErrorEvent {
                            session_id: sid.clone(),
                            message: e.to_string(),
                        });
                        manager.finish(&sid);
                        return;
                    }
                    None => break,
                },
            }
        }

        let _ = app.emit(
            EVT_DONE,
            DoneEvent {
                session_id: sid.clone(),
                total_tokens: total,
                elapsed_ms: started.elapsed().as_millis(),
            },
        );
        manager.finish(&sid);
    });

    Ok(())
}

#[tauri::command]
pub async fn cancel_inference(
    state: State<'_, AppState>,
    session_id: String,
) -> Result<()> {
    state.inference.cancel(&session_id);
    Ok(())
}
