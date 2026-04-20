//! Komorebi — library entry point.
//!
//! This crate is deliberately split into narrow modules:
//!   * `commands`  — thin Tauri IPC handlers (no logic).
//!   * `inference` — LLM backends (stub today, llama.cpp next).
//!   * `models`    — GGUF catalog + download.
//!   * `mcp`       — Model Context Protocol scaffold.
//!   * `error`     — idiomatic `Result<T, Error>` boundary type.
//!
//! Handlers stay dumb on purpose: they deserialize args, delegate to a
//! backend, and emit events. Business logic belongs in the modules below.

pub mod commands;
pub mod error;
pub mod inference;
pub mod mcp;
pub mod models;

use inference::InferenceManager;
use std::sync::Arc;

/// Shared, app-wide state injected into every Tauri command via `State`.
pub struct AppState {
    pub inference: Arc<InferenceManager>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,komorebi_lib=debug".into()),
        )
        .init();

    // Today: stub backend. Later: swap in the llama.cpp-backed engine.
    let inference = Arc::new(InferenceManager::new_stub());

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(AppState { inference })
        .invoke_handler(tauri::generate_handler![
            commands::inference::start_inference,
            commands::inference::cancel_inference,
            commands::models::list_models,
            commands::models::load_model,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
