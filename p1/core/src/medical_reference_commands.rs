use crate::medical_reference::Catalog;
use crate::medical_reference_update::Updater;
use serde_json::Value;
use std::sync::{Arc, Mutex};
use tauri::State;

pub type ReferenceState = Arc<Mutex<Updater>>;
type CmdResult<T> = Result<T, &'static str>;

async fn blocking<T: Send + 'static>(
    state: State<'_, ReferenceState>,
    work: impl FnOnce(&mut Updater) -> CmdResult<T> + Send + 'static,
) -> CmdResult<T> {
    let state = Arc::clone(state.inner());
    tauri::async_runtime::spawn_blocking(move || {
        let mut updater = state.lock().map_err(|_| "referenceUnavailable")?;
        work(&mut updater)
    }).await.map_err(|_| "referenceUnavailable")?
}

fn catalog(updater: &Updater) -> CmdResult<Catalog> {
    match updater.active_path() {
        Ok(Some(path)) => Catalog::open(&path),
        Ok(None) => Catalog::builtin(),
        Err(error) => Err(error),
    }
}

#[tauri::command]
pub async fn medical_reference_info(state: State<'_, ReferenceState>) -> CmdResult<Value> {
    blocking(state, |updater| catalog(updater)?.metadata()).await
}

#[tauri::command]
pub async fn medical_reference_search(
    state: State<'_, ReferenceState>, query: String, category: Option<String>, limit: Option<usize>, offset: Option<usize>,
) -> CmdResult<Value> {
    blocking(state, move |updater| {
        catalog(updater)?.search(&query, category.as_deref(), limit.unwrap_or(24), offset.unwrap_or(0))
    }).await
}

#[tauri::command]
pub async fn medical_reference_detail(state: State<'_, ReferenceState>, id: String) -> CmdResult<Value> {
    blocking(state, move |updater| {
        catalog(updater)?.detail(&id)
    }).await
}

#[tauri::command]
pub async fn medical_update_status(state: State<'_, ReferenceState>) -> CmdResult<Value> {
    blocking(state, |updater| serde_json::to_value(updater.status()?).map_err(|_| "referenceUnavailable")).await
}

#[tauri::command]
pub async fn medical_update_check(state: State<'_, ReferenceState>, consent: bool) -> CmdResult<Value> {
    blocking(state, move |updater| serde_json::to_value(updater.check(consent)?).map_err(|_| "referenceUnavailable")).await
}

#[tauri::command]
pub async fn medical_update_install(state: State<'_, ReferenceState>, consent: bool, expected_version: u32) -> CmdResult<Value> {
    blocking(state, move |updater| serde_json::to_value(updater.install(consent, expected_version)?).map_err(|_| "referenceUnavailable")).await
}

#[tauri::command]
pub async fn medical_update_rollback(state: State<'_, ReferenceState>, expected_version: u32) -> CmdResult<Value> {
    blocking(state, move |updater| serde_json::to_value(updater.rollback(expected_version)?).map_err(|_| "referenceUnavailable")).await
}
