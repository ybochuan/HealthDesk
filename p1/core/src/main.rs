#![windows_subsystem = "windows"]
use base64::{engine::general_purpose::STANDARD, Engine};
use healthdesk::{Accounts, Entry, Family, Result, Session};
use healthdesk::{Change, Decision, LabRow, Report};
use std::sync::Mutex;
use tauri::Manager;
#[tauri::command]
async fn import_pdf(
    state: State<'_>,
    token: String,
    name: String,
    pages: u16,
    data: String,
    candidates: Vec<LabRow>,
) -> Result<Report> {
    if data.len() > 11_184_812 {
        return Err("pdfInvalid");
    }
    let bytes = STANDARD.decode(data).map_err(|_| "pdfInvalid")?;
    vault(&state)?
        .current()?
        .import_pdf(&token, name, pages, bytes, candidates)
}
#[tauri::command]
async fn original_pdf(state: State<'_>, token: String, id: String) -> Result<tauri::ipc::Response> {
    Ok(tauri::ipc::Response::new(
        vault(&state)?.current()?.pdf(&token, &id)?,
    ))
}
#[tauri::command]
async fn review(state: State<'_>, token: String, id: String, decision: Decision) -> Result<Report> {
    vault(&state)?.current()?.review(&token, &id, decision)
}
#[tauri::command]
async fn revise(state: State<'_>, token: String, id: String, change: Change) -> Result<Report> {
    vault(&state)?.current()?.revise(&token, &id, change)
}
#[tauri::command]
async fn edit_daily(
    state: State<'_>,
    token: String,
    edit: healthdesk::Edit,
) -> Result<Vec<healthdesk::Event>> {
    vault(&state)?.current()?.edit_daily(&token, edit)
}
type State<'a> = tauri::State<'a, Mutex<Accounts>>;
fn vault<'a>(state: &'a State<'_>) -> Result<std::sync::MutexGuard<'a, Accounts>> {
    state.lock().map_err(|_| "storage")
}

#[tauri::command]
async fn authenticate(
    state: State<'_>,
    username: String,
    pass: String,
    register: bool,
) -> Result<Family> {
    vault(&state)?.authenticate(&username, &pass, register)
}
#[tauri::command]
async fn enter(state: State<'_>, token: String, member: String) -> Result<Session> {
    vault(&state)?.enter(&token, &member)
}
#[tauri::command]
fn leave(state: State<'_>, token: String) -> Result<Family> {
    vault(&state)?.leave(&token)
}
#[tauri::command]
fn refresh_family(state: State<'_>, token: String) -> Result<Family> {
    vault(&state)?.refresh(&token)
}
#[tauri::command]
async fn add_member(
    state: State<'_>,
    token: String,
    name: String,
    role: String,
    source: String,
    pass: String,
) -> Result<Family> {
    vault(&state)?.add_member(&token, &name, &role, &source, &pass)
}
#[tauri::command]
fn lock(state: State<'_>) -> Result<()> {
    vault(&state)?.logout();
    Ok(())
}
#[tauri::command]
fn touch(state: State<'_>, token: String) -> Result<()> {
    vault(&state)?.touch(&token)
}
#[tauri::command]
async fn add(state: State<'_>, token: String, entry: Entry) -> Result<()> {
    vault(&state)?.current()?.add(&token, entry)
}
#[tauri::command]
async fn backup(state: State<'_>, token: String, pass: String) -> Result<String> {
    vault(&state)?.current()?.backup(&token, &pass)
}
#[tauri::command]
fn backup_folder(state: State<'_>, token: String) -> Result<()> {
    let path = vault(&state)?.folder(&token)?;
    std::process::Command::new("explorer.exe")
        .arg(path)
        .spawn()
        .map_err(|_| "storage")?;
    Ok(())
}
fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let test_id = std::env::var("HEALTHDESK_TEST_ID").ok().filter(|s| {
                cfg!(debug_assertions) && s.len() == 32 && s.bytes().all(|b| b.is_ascii_hexdigit())
            });
            let root = if let Some(id) = test_id {
                std::env::temp_dir().join(format!("healthdesk-e2e-{id}"))
            } else {
                app.get_webview_window("main").ok_or("window")?.show()?;
                app.path().app_local_data_dir()?
            };
            app.manage(Mutex::new(
                Accounts::new(root).map_err(std::io::Error::other)?,
            ));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            authenticate,
            enter,
            leave,
            refresh_family,
            add_member,
            import_pdf,
            original_pdf,
            review,
            revise,
            lock,
            touch,
            add,
            edit_daily,
            backup,
            backup_folder
        ])
        .run(tauri::generate_context!())
        .expect("HealthDesk runtime failed")
}
