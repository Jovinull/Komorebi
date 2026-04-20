//! A zero-weight stand-in for the real llama.cpp backend.
//!
//! Exists so the whole IPC pipeline (command → stream → events → UI) can be
//! exercised end-to-end before any binary dependencies are pulled in. Its
//! token cadence is intentionally human-readable (~22ms per token).

use super::{InferenceBackend, InferenceParams, Token};
use crate::error::Result;
use async_trait::async_trait;
use futures::stream::{self, BoxStream, StreamExt};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

pub struct StubBackend {
    loaded: AtomicBool,
}

impl StubBackend {
    pub fn new() -> Self {
        Self {
            loaded: AtomicBool::new(false),
        }
    }
}

#[async_trait]
impl InferenceBackend for StubBackend {
    async fn load_model(&self, path: PathBuf) -> Result<()> {
        tracing::info!(?path, "stub backend: pretend-loading GGUF");
        tokio::time::sleep(Duration::from_millis(120)).await;
        self.loaded.store(true, Ordering::SeqCst);
        Ok(())
    }

    async fn stream<'a>(
        &'a self,
        params: InferenceParams,
    ) -> Result<BoxStream<'a, Result<Token>>> {
        let reply = synth_reply(&params.prompt);
        let tokens = tokenize(&reply);
        let s = stream::iter(tokens.into_iter().enumerate()).then(|(i, text)| async move {
            tokio::time::sleep(Duration::from_millis(22)).await;
            Ok(Token { text, index: i })
        });
        Ok(s.boxed())
    }

    fn name(&self) -> &'static str {
        "stub"
    }
}

/// Whitespace-preserving tokenizer — keeps spaces/newlines attached to the
/// preceding word so the frontend can concatenate naively.
fn tokenize(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for c in s.chars() {
        cur.push(c);
        if c.is_whitespace() {
            out.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn synth_reply(prompt: &str) -> String {
    format!(
        "I'm Komorebi's stub inference engine — the real llama.cpp backend \
         isn't wired up yet, but the IPC pipeline is alive and streaming.\n\n\
         Your prompt was: \"{p}\"\n\n\
         When the GGUF loader lands, this exact stream contract (session_id, \
         token index, elapsed time) stays the same. That is the point of the \
         stub: prove the architecture before paying for the weights.",
        p = prompt.trim()
    )
}
