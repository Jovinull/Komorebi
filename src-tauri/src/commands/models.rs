use crate::error::Result;
use crate::models::{ModelInfo, ModelRegistry};
use crate::AppState;
use std::path::PathBuf;
use tauri::State;

#[tauri::command]
pub async fn list_models(_state: State<'_, AppState>) -> Result<Vec<ModelInfo>> {
    Ok(ModelRegistry::default().catalog())
}

/// Loads a GGUF file into the active backend. For now, `model_id` is resolved
/// into a local path under `models/`. Future work: query the registry for the
/// file, download if missing, then hand off to the backend.
#[tauri::command]
pub async fn load_model(state: State<'_, AppState>, model_id: String) -> Result<()> {
    let path: PathBuf = PathBuf::from("models").join(format!("{model_id}.gguf"));
    state.inference.backend().load_model(path).await
}
