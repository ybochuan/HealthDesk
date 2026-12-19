#![windows_subsystem = "windows"]
use serde_json::Value;
use std::{path::PathBuf, sync::Mutex};
use tauri::Manager;

struct Run {
    result: Value,
    bytes: Vec<u8>,
    output: Mutex<Option<PathBuf>>,
}

#[tauri::command]
fn snapshot(state: tauri::State<Run>) -> Value {
    state.result.clone()
}
#[tauri::command]
fn evidence(state: tauri::State<Run>) -> tauri::ipc::Response {
    tauri::ipc::Response::new(state.bytes.clone())
}
#[tauri::command]
fn finish(report: Value, state: tauri::State<Run>, app: tauri::AppHandle) -> Result<(), String> {
    if let Some(path) = state.output.lock().unwrap().take() {
        let body = serde_json::json!({"engine":state.result,"webview":report});
        std::fs::write(path, serde_json::to_vec_pretty(&body).unwrap())
            .map_err(|_| "write failed")?;
        app.exit(if report["ok"] == true { 0 } else { 1 });
    }
    Ok(())
}
fn main() {
    let output = std::env::var_os("HD_P0_RESULT").map(PathBuf::from);
    let headless = output.is_some();
    let (mut result, bytes) = hd_probe::probe().expect("synthetic round trip failed");
    result["test"] = headless.into();
    tauri::Builder::default()
        .manage(Run {
            result,
            bytes,
            output: Mutex::new(output),
        })
        .setup(move |app| {
            if !headless {
                app.get_webview_window("main").unwrap().show()?;
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![snapshot, evidence, finish])
        .run(tauri::generate_context!())
        .expect("runtime failed");
}
