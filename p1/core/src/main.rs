#![windows_subsystem = "windows"]
mod desktop_alert;
use base64::{engine::general_purpose::STANDARD, Engine};
use healthdesk::{Accounts, Entry, Family, OcrLine, OcrService, Result, Session};
use healthdesk::{ActivityChange, ActivityEvent};
use healthdesk::{Change, Decision, Follow, FollowEvent, LabRow, Report};
use healthdesk::{EncounterChange, EncounterEvent};
use healthdesk::{EpisodeChange, EpisodeEvent};
use healthdesk::{ExportData, ExportSnapshot};
use healthdesk::{MedicationChange, MedicationEvent};
use healthdesk::{RoutineChange, RoutineEvent};
use healthdesk::{SleepChange, SleepEvent};
use std::sync::{Arc, Mutex};
use tauri::Manager;
#[tauri::command]
async fn import_pdf(
    state: State<'_>,
    token: String,
    name: String,
    pages: u16,
    data: String,
    candidates: Vec<LabRow>,
    ocr_issues: Option<std::collections::BTreeMap<u16, String>>,
) -> Result<Report> {
    if data.len() > 11_184_812 {
        return Err("pdfInvalid");
    }
    let bytes = STANDARD.decode(data).map_err(|_| "pdfInvalid")?;
    vault(&state)?.current()?.import_pdf(
        &token,
        name,
        pages,
        bytes,
        candidates,
        ocr_issues.unwrap_or_default(),
    )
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
#[tauri::command]
async fn refresh_session(state: State<'_>, token: String) -> Result<Session> {
    vault(&state)?.current()?.refresh(&token)
}
#[tauri::command]
async fn ocr_page(
    state: State<'_>,
    service: tauri::State<'_, Arc<Mutex<OcrService>>>,
    token: String,
    data: String,
) -> Result<Vec<OcrLine>> {
    // Only an unlocked member session may submit a page; late results are dropped after lock/switch.
    vault(&state)?.current()?.touch(&token)?;
    if data.len() > 16_000_000 {
        return Err("ocrInput");
    }
    let bytes = STANDARD.decode(data).map_err(|_| "ocrInput")?;
    let service = service.inner().clone();
    let lines = tauri::async_runtime::spawn_blocking(move || {
        let mut ocr = service.lock().map_err(|_| "ocrFailed")?;
        ocr.recognize(&bytes)
    })
    .await
    .map_err(|_| "ocrFailed")??;
    vault(&state)?.current()?.touch(&token)?;
    Ok(lines)
}
#[tauri::command]
async fn follow_up(state: State<'_>, token: String, edit: Follow) -> Result<Vec<FollowEvent>> {
    vault(&state)?.current()?.follow_up(&token, edit)
}
#[tauri::command]
async fn import_daily(state: State<'_>, token: String, rows: Vec<Entry>) -> Result<()> {
    vault(&state)?.current()?.import_daily(&token, rows)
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
    let mut accounts=vault(&state)?;
    let result=accounts.authenticate(&username,&pass,register);
    if result.is_ok(){desktop_alert::clear(false);}
    result
}
#[tauri::command]
async fn enter(state: State<'_>, token: String, member: String) -> Result<Session> {
    let mut accounts=vault(&state)?;
    let session=accounts.enter(&token,&member)?;
    desktop_alert::clear(false);Ok(session)
}
#[tauri::command]
fn leave(state: State<'_>, token: String) -> Result<Family> {
    let mut accounts=vault(&state)?;let family=accounts.leave(&token)?;desktop_alert::clear(false);Ok(family)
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
    let mut accounts=vault(&state)?;accounts.logout();desktop_alert::clear(true);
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
#[tauri::command]
async fn export_snapshot(state: State<'_>, token: String) -> Result<ExportSnapshot> {
    vault(&state)?.current()?.export_snapshot(&token)
}
#[tauri::command]
async fn prepare_export(
    state: State<'_>,
    token: String,
    stamp: String,
    data: ExportData,
) -> Result<String> {
    vault(&state)?
        .current()?
        .prepare_export(&token, &stamp, &data)
}
#[tauri::command]
async fn commit_export(
    state: State<'_>,
    token: String,
    permit: String,
    data: ExportData,
) -> Result<String> {
    vault(&state)?
        .current()?
        .commit_export(&token, &permit, &data)
}
#[tauri::command]
fn export_folder(state: State<'_>, token: String) -> Result<()> {
    let path = vault(&state)?.current()?.export_folder(&token)?;
    std::process::Command::new("explorer.exe")
        .arg(path)
        .spawn()
        .map_err(|_| "storage")?;
    Ok(())
}
#[tauri::command]
async fn save_sleep(
    state: State<'_>,
    token: String,
    change: SleepChange,
) -> Result<Vec<SleepEvent>> {
    vault(&state)?.current()?.save_sleep(&token, change)
}
#[tauri::command]
async fn save_activity(
    state: State<'_>,
    token: String,
    change: ActivityChange,
) -> Result<Vec<ActivityEvent>> {
    vault(&state)?.current()?.save_activity(&token, change)
}
#[tauri::command]
async fn save_routine(
    state: State<'_>,
    token: String,
    change: RoutineChange,
) -> Result<Vec<RoutineEvent>> {
    vault(&state)?.current()?.save_routine(&token, change)
}
#[tauri::command]
async fn save_episode(
    state: State<'_>,
    token: String,
    change: EpisodeChange,
) -> Result<Vec<EpisodeEvent>> {
    vault(&state)?.current()?.save_episode(&token, change)
}
#[tauri::command]
async fn save_encounter(
    state: State<'_>,
    token: String,
    change: EncounterChange,
) -> Result<Vec<EncounterEvent>> {
    vault(&state)?.current()?.save_encounter(&token, change)
}
#[tauri::command]
async fn save_medication(
    state: State<'_>,
    token: String,
    change: MedicationChange,
) -> Result<Vec<MedicationEvent>> {
    vault(&state)?.current()?.save_medication(&token, change)
}
#[tauri::command]
fn read_alerts(state:State<'_>,token:String)->Result<healthdesk::Alerts>{
 vault(&state)?.current()?.read_alerts(&token)
}
#[tauri::command]
fn save_alerts(state:State<'_>,token:String,value:healthdesk::Alerts)->Result<healthdesk::Alerts>{
 let mut accounts=vault(&state)?;
 let result=accounts.current()?.save_alerts(&token,value)?;
 desktop_alert::clear(false);
 Ok(result)
}
#[tauri::command]
fn arm_alerts(state:State<'_>,token:String,version:u32,times:Vec<i64>,english:bool)->Result<()>{
 let mut accounts=vault(&state)?;
 let settings=accounts.current()?.read_alerts(&token)?;
 if settings.version!=version{return Err("revisionConflict");}
 desktop_alert::arm(&settings,times,english)
}
fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let test_id = std::env::var("HEALTHDESK_TEST_ID").ok().filter(|s| {
                cfg!(debug_assertions) && s.len() == 32 && s.bytes().all(|b| b.is_ascii_hexdigit())
            });
            desktop_alert::install(app.get_webview_window("main").ok_or("window")?,test_id.is_some());
            let root = if let Some(id) = test_id {
                std::env::temp_dir().join(format!("healthdesk-e2e-{id}"))
            } else {
                app.get_webview_window("main").ok_or("window")?.show()?;
                app.path().app_local_data_dir()?
            };
            app.manage(Mutex::new(
                Accounts::new(root.clone()).map_err(std::io::Error::other)?,
            ));
            app.manage(Arc::new(Mutex::new(OcrService::new(root))));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            read_alerts,save_alerts,arm_alerts,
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
            import_daily,
            follow_up,
            edit_daily,
            save_sleep,
            save_activity,
            save_routine,
            save_episode,
            save_encounter,
            save_medication,
            refresh_session,
            ocr_page,
            backup,
            export_snapshot,
            prepare_export,
            commit_export,
            export_folder,
            backup_folder
        ])
        .run(tauri::generate_context!())
        .expect("HealthDesk runtime failed")
}
