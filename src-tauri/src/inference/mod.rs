//! Inference engine abstraction.
//!
//! The rest of the app only ever sees `InferenceManager` + the `InferenceBackend`
//! trait. That lets us ship a fast "stub" today and later swap in a real
//! `llama.cpp` implementation without touching the command layer or the UI.

pub mod stub;

use crate::error::Result;
use async_trait::async_trait;
use futures::stream::BoxStream;
use parking_lot::RwLock;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Notify;

/// A chunk of generated text plus an ordinal index.
#[derive(Debug, Clone)]
pub struct Token {
    pub text: String,
    pub index: usize,
}

/// Parameters that shape a single inference request.
#[derive(Debug, Clone)]
pub struct InferenceParams {
    pub prompt: String,
    pub max_tokens: usize,
    pub temperature: f32,
    pub top_p: f32,
}

impl Default for InferenceParams {
    fn default() -> Self {
        Self {
            prompt: String::new(),
            max_tokens: 512,
            temperature: 0.7,
            top_p: 0.95,
        }
    }
}

/// Contract every backend must satisfy. The stub and the llama.cpp engine
/// both plug in here — the rest of the codebase does not care which one is
/// active.
#[async_trait]
pub trait InferenceBackend: Send + Sync {
    /// Loads a GGUF file into memory. Idempotent on the same path.
    async fn load_model(&self, path: PathBuf) -> Result<()>;

    /// Runs a generation and returns a stream of tokens. The stream ends when
    /// the backend hits its stop condition (EOS, max_tokens, etc.).
    async fn stream<'a>(
        &'a self,
        params: InferenceParams,
    ) -> Result<BoxStream<'a, Result<Token>>>;

    /// Human-readable backend id, e.g. "stub", "llama-cpp".
    fn name(&self) -> &'static str;
}

/// Owns the active backend and tracks cancellation for in-flight sessions.
pub struct InferenceManager {
    backend: Arc<dyn InferenceBackend>,
    sessions: RwLock<HashMap<String, Arc<Notify>>>,
}

impl InferenceManager {
    pub fn new(backend: Arc<dyn InferenceBackend>) -> Self {
        Self {
            backend,
            sessions: RwLock::new(HashMap::new()),
        }
    }

    pub fn new_stub() -> Self {
        Self::new(Arc::new(stub::StubBackend::new()))
    }

    pub fn backend(&self) -> Arc<dyn InferenceBackend> {
        self.backend.clone()
    }

    /// Registers a cancellation handle for the given session id.
    pub fn register_session(&self, id: &str) -> Arc<Notify> {
        let notify = Arc::new(Notify::new());
        self.sessions.write().insert(id.to_owned(), notify.clone());
        notify
    }

    /// Signals any in-flight stream for `id` to stop ASAP.
    pub fn cancel(&self, id: &str) {
        if let Some(n) = self.sessions.write().remove(id) {
            n.notify_waiters();
        }
    }

    /// Removes the session record (called by the streamer once it finishes).
    pub fn finish(&self, id: &str) {
        self.sessions.write().remove(id);
    }
}
