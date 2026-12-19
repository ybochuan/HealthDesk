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
use tauri::{Manager};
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
    let mut accounts=vault(&state)?;
    let events=accounts.current()?.follow_up(&token,edit)?;
    sync_reminders(&mut accounts,&token)?;
    Ok(events)
}
#[tauri::command]
async fn import_daily(state: State<'_>, token: String, rows: Vec<Entry>) -> Result<()> {
    vault(&state)?.current()?.import_daily(&token, rows)
}
type State<'a> = tauri::State<'a, Mutex<Accounts>>;
fn vault<'a>(state: &'a State<'_>) -> Result<std::sync::MutexGuard<'a, Accounts>> {
    state.lock().map_err(|_| "storage")
}
fn sync_reminders(accounts: &mut Accounts, token: &str) -> Result<()> {
    let (settings, occurrences) = {
        let vault = accounts.current()?;
        (vault.read_alerts(token)?, vault.reminder_occurrences(token)?)
    };
    desktop_alert::arm(&settings, &occurrences)
}

#[tauri::command]
async fn authenticate(
    state: State<'_>,
    username: String,
    pass: String,
    register: bool,
) -> Result<Family> {
    let mut accounts=vault(&state)?;
    // A new login always revokes the old anonymous queue, even if it fails.
    desktop_alert::invalidate();
    accounts.authenticate(&username,&pass,register)
}
#[tauri::command]
async fn enter(state: State<'_>, token: String, member: String) -> Result<Session> {
    let mut accounts=vault(&state)?;
    desktop_alert::invalidate();
    let session=accounts.enter(&token,&member)?;
    sync_reminders(&mut accounts,&session.token)?;
    Ok(session)
}
#[tauri::command]
fn leave(state: State<'_>, token: String) -> Result<Family> {
    let mut accounts=vault(&state)?;desktop_alert::invalidate();let family=accounts.leave(&token)?;Ok(family)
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
    let mut accounts=vault(&state)?;accounts.lock_current();
    Ok(())
}
#[tauri::command]
async fn resume_locked(state: State<'_>, pass: String) -> Result<Session> {
    let mut accounts=vault(&state)?;
    let session=accounts.resume_locked(&pass)?;
    // A scheduler error cannot put the authenticated UI back behind an unusable lock screen.
    let _ = sync_reminders(&mut accounts,&session.token);
    Ok(session)
}
#[tauri::command]
fn logout(state: State<'_>) -> Result<()> {
    let mut accounts=vault(&state)?;
    desktop_alert::invalidate();
    accounts.logout();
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
    let mut accounts = vault(&state)?;
    let events = accounts.current()?.save_routine(&token, change)?;
    sync_reminders(&mut accounts, &token)?;
    Ok(events)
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
 sync_reminders(&mut accounts,&token)?;
 let labels=accounts.current()?.dose_labels(&token,&dose_pending())?;
 desktop_alert::prune_doses(&labels);
 Ok(result)
}
#[tauri::command]
fn arm_alerts(state:State<'_>,token:String,version:u32)->Result<()>{
 let mut accounts=vault(&state)?;
 let (settings,occurrences)={let vault=accounts.current()?;(vault.read_alerts(&token)?,vault.reminder_occurrences(&token)?)};
 if settings.version!=version{return Err("revisionConflict");}
 desktop_alert::arm(&settings,&occurrences)
}
fn dose_pending()->Vec<(String,i64)>{
 desktop_alert::pending().into_iter().filter(|p|p.kind=="medication").map(|p|(p.key,p.at)).collect()
}
#[tauri::command]
fn dose_labels(state:State<'_>,token:String)->Result<std::collections::HashMap<String,String>>{
 vault(&state)?.current()?.dose_labels(&token,&dose_pending())
}
#[tauri::command]
fn pending_alerts(state:State<'_>,token:Option<String>)->Result<Vec<desktop_alert::PendingReminder>>{
 let mut accounts=vault(&state)?;
 if desktop_alert::in_app_only(){
  let Some(token)=token else{return Ok(vec![])};
  accounts.current()?.read_alerts(&token)?;
 }
 Ok(desktop_alert::pending())
}
#[tauri::command]
fn reminder_agenda(state:State<'_>,token:String)->Result<Vec<AgendaItem>>{
 let mut accounts=vault(&state)?;
 let mut sources=accounts.current()?.reminder_sources(&token)?;
 Ok(desktop_alert::scheduled()?.into_iter().filter_map(|item|{
  let (at,source)=sources.remove(&item.key)?;
  (at==item.at).then_some(AgendaItem{item,source})
 }).collect())
}
#[derive(serde::Serialize)]
struct AgendaItem{
 #[serde(flatten)]
 item:desktop_alert::PendingReminder,
 source:String
}
#[tauri::command]
fn reminder_target(state:State<'_>,token:String,key:String)->Result<String>{
 let mut accounts=vault(&state)?;
 let item=desktop_alert::pending().into_iter().chain(desktop_alert::scheduled()?).find(|p|p.key==key).ok_or("revisionConflict")?;
 accounts.current()?.reminder_target(&token,&key,item.at,&item.kind)
}
#[tauri::command]
fn acknowledge_batch(state:State<'_>,token:String,keys:Vec<String>)->Result<()>{
 let mut accounts=vault(&state)?;
 accounts.current()?.read_alerts(&token)?;
 desktop_alert::acknowledge_batch(&keys)
}
#[tauri::command]
fn snooze_alert(state:State<'_>,token:String,key:String,minutes:u32)->Result<i64>{
 let mut accounts=vault(&state)?;
 accounts.current()?.read_alerts(&token)?;
 desktop_alert::snooze(&key,minutes)
}
#[tauri::command]
fn acknowledge_alert(state:State<'_>,token:String,key:String)->Result<()>{
 let mut accounts=vault(&state)?;
 accounts.current()?.read_alerts(&token)?;
 desktop_alert::acknowledge(&key);
 Ok(())
}
#[tauri::command]
fn alert_language(english:bool){desktop_alert::set_language(english);}
#[tauri::command]
fn preview_alert()->Result<()>{desktop_alert::preview()}
#[tauri::command]
async fn sync_alerts(state:State<'_>,token:String)->Result<()>{
    let mut accounts=vault(&state)?;
    sync_reminders(&mut accounts,&token)
}
#[tauri::command]
async fn retime_alerts(state:State<'_>,token:String)->Result<()>{
    let mut accounts=vault(&state)?;
    let (settings,occurrences)={let vault=accounts.current()?;(vault.read_alerts(&token)?,vault.reminder_occurrences(&token)?)};
    desktop_alert::retime(&settings,&occurrences)
}
#[tauri::command]
fn suspend_alerts(){desktop_alert::invalidate();}
fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let test_id = std::env::var("HEALTHDESK_TEST_ID").ok().filter(|s| {
                cfg!(debug_assertions) && s.len() == 32 && s.bytes().all(|b| b.is_ascii_hexdigit())
            });
            let window=app.get_webview_window("main").ok_or("window")?;
            desktop_alert::install(window.clone(),test_id.is_some());
            let show=tauri::menu::MenuItem::with_id(app,"tray-show","打开 HealthDesk",true,None::<&str>)?;
            let quit=tauri::menu::MenuItem::with_id(app,"tray-quit","退出 HealthDesk",true,None::<&str>)?;
            let menu=tauri::menu::Menu::with_items(app,&[&show,&quit])?;
            tauri::tray::TrayIconBuilder::with_id("healthdesk")
                .icon(app.default_window_icon().cloned().ok_or("icon")?)
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app,event| match event.id().as_ref(){
                    "tray-show"=>{if let Some(w)=app.get_webview_window("main"){let _=w.unminimize();let _=w.show();let _=w.set_focus();}}
                    "tray-quit"=>{desktop_alert::invalidate();app.exit(0);}
                    _=>{}
                })
                .on_tray_icon_event(|tray,event|{
                    if let tauri::tray::TrayIconEvent::Click{button:tauri::tray::MouseButton::Left,button_state:tauri::tray::MouseButtonState::Up,..}=event{
                        if let Some(w)=tray.app_handle().get_webview_window("main"){let _=w.unminimize();let _=w.show();let _=w.set_focus();}
                    }
                })
                .build(app)?;
            let hide_window=window.clone();
            window.on_window_event(move |event|{
                if let tauri::WindowEvent::CloseRequested{api,..}=event{
                    if desktop_alert::is_enabled(){api.prevent_close();let _=hide_window.hide();}
                }
            });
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
            read_alerts,save_alerts,arm_alerts,dose_labels,pending_alerts,reminder_agenda,reminder_target,acknowledge_batch,snooze_alert,acknowledge_alert,alert_language,preview_alert,sync_alerts,retime_alerts,suspend_alerts,
            resume_locked,logout,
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
