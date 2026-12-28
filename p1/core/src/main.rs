#![windows_subsystem = "windows"]
mod app_update;
mod desktop_alert;
mod window_chrome;
const MAIN_WINDOW: &str = "main";
mod session_runtime;
mod private_preview;
mod medical_reference;
mod medical_reference_commands;
mod medical_reference_update;
use base64::{engine::general_purpose::STANDARD, Engine};
use healthdesk::{Accounts, Entry, Family, OcrLine, OcrService, Result, Session};
use healthdesk::error_codes as ec;
use healthdesk::{ActivityChange, ActivityEvent};
use healthdesk::{Change, Decision, Follow, FollowEvent, LabRow, Report};
use healthdesk::{EncounterChange, EncounterEvent};
use healthdesk::{EpisodeChange, EpisodeEvent};
use healthdesk::{CatalogRequest, PrepareRequest, CommitRequest, CancelRequest, OrdinaryExportCatalog, OrdinaryExportPreview};
use healthdesk::{MedicationChange, MedicationEvent};
use healthdesk::{RoutineChange, RoutineEvent};
use healthdesk::{SleepChange, SleepEvent};
use std::sync::{Arc, Mutex};
use tauri::{Emitter, Manager};
#[tauri::command]
fn desktop_close_policy(window:tauri::WebviewWindow,state:tauri::State<'_,Arc<healthdesk::DesktopClosePolicy>>,mode:Option<healthdesk::CloseMode>)->healthdesk::CommandResult<healthdesk::CloseMode>{
    let result=if window.label()!=MAIN_WINDOW{Err(ec::APP_WINDOW_UNAVAILABLE)}
        else if !OS.available(){Err(ec::SESSION_LOCKED)}
        else if let Some(mode)=mode{state.save(mode)}else{state.read()};
    healthdesk::command_result("desktop_close_policy",result)
}
#[tauri::command]
async fn import_pdf(
    state: State<'_>,
    token: String,
    name: String,
    pages: u16,
    data: String,
    candidates: Vec<LabRow>,
    ocr_issues: Option<std::collections::BTreeMap<u16, String>>,
) -> healthdesk::CommandResult<Report>{
    guarded_async("import_pdf", async move {
    if data.len() > 11_184_812 {
        return Err(ec::REPORT_PDF_INVALID);
    }
    let bytes = STANDARD.decode(data).map_err(|_| ec::REPORT_PDF_INVALID)?;
    vault(&state)?.current()?.import_pdf(
        &token,
        name,
        pages,
        bytes,
        candidates,
        ocr_issues.unwrap_or_default(),
    )

    }).await
}
#[tauri::command]
async fn original_pdf(state: State<'_>, token: String, id: String) -> healthdesk::CommandResult<tauri::ipc::Response>{
    guarded_async("original_pdf", async move {
    Ok(tauri::ipc::Response::new(
        vault(&state)?.current()?.pdf(&token, &id)?,
    ))

    }).await
}
#[tauri::command]
async fn review(state: State<'_>, token: String, id: String, decision: Decision) -> healthdesk::CommandResult<Report>{
    guarded_async("review", async move {
    vault(&state)?.current()?.review(&token, &id, decision)

    }).await
}
#[tauri::command]
async fn revise(state: State<'_>, token: String, id: String, change: Change) -> healthdesk::CommandResult<Report>{
    guarded_async("revise", async move {
    vault(&state)?.current()?.revise(&token, &id, change)

    }).await
}
#[tauri::command]
async fn group_daily(state:State<'_>,token:String,group:healthdesk::DailyGroup)->healthdesk::CommandResult<Vec<healthdesk::Event>> {
    guarded_async("group_daily",async move{
        let mut accounts=vault(&state)?;
        let authority=accounts.capture_member(&token)?;
        let updated=accounts.current()?.group_daily(&token,group)?;
        accounts.revalidate_member(&authority)?;
        Ok(updated)
    }).await
}
#[tauri::command]
async fn edit_daily(
    state: State<'_>,
    token: String,
    edit: healthdesk::Edit,
) -> healthdesk::CommandResult<Vec<healthdesk::Event>>{
    guarded_async("edit_daily", async move {
    let mut accounts=vault(&state)?;
    let authority=accounts.capture_member(&token)?;
    let updated=accounts.current()?.edit_daily(&token,edit)?;
    accounts.revalidate_member(&authority)?;
    Ok(updated)

    }).await
}
#[tauri::command]
async fn body_links(state: State<'_>, token: String, change: Option<healthdesk::BodyChange>) -> healthdesk::CommandResult<healthdesk::BodyLinks> {
    guarded_async("body_links", async move {
        let mut accounts = vault(&state)?;
        let authority = accounts.capture_member(&token)?;
        let result = accounts.current()?.body_links(&token, change)?;
        accounts.revalidate_member(&authority)?;
        Ok(result)
    }).await
}
#[tauri::command]
async fn workspace_preferences(state: State<'_>, token: String, change: Option<healthdesk::WorkspacePreferenceChange>) -> healthdesk::CommandResult<healthdesk::WorkspacePreferences> {
    guarded_async("workspace_preferences", async move {
        let mut accounts = vault(&state)?;
        let authority = accounts.capture_member(&token)?;
        let result = accounts.current()?.workspace_preferences(&token, change)?;
        accounts.revalidate_member(&authority)?;
        Ok(result)
    }).await
}
#[tauri::command]
async fn body_profile(state: State<'_>, token: String, change: Option<healthdesk::BodyProfile>) -> healthdesk::CommandResult<healthdesk::BodyProfile>{
    guarded_async("body_profile", async move {
    vault(&state)?.current()?.body_profile(&token, change)

    }).await
}
#[tauri::command]
async fn refresh_session(state: State<'_>, token: String) -> healthdesk::CommandResult<Session>{
    guarded_async("refresh_session", async move {
    vault(&state)?.current()?.refresh(&token)

    }).await
}
#[tauri::command]
async fn ocr_page(
    state: State<'_>,
    service: tauri::State<'_, Arc<Mutex<OcrService>>>,
    token: String,
    data: String,
) -> healthdesk::CommandResult<Vec<OcrLine>>{
    guarded_async("ocr_page", async move {
    // Only an unlocked member session may submit a page; late results are dropped after lock/switch.
    let authority=vault(&state)?.capture_member(&token)?;
    if data.len() > 16_000_000 {
        return Err(ec::REPORT_OCR_INPUT_INVALID);
    }
    let bytes = STANDARD.decode(data).map_err(|_| ec::REPORT_OCR_INPUT_INVALID)?;
    let service = service.inner().clone();
    let lines = tauri::async_runtime::spawn_blocking(move || {
        let mut ocr = service.lock().map_err(|_| ec::INTERNAL_UNAVAILABLE)?;
        ocr.recognize(&bytes)
    })
    .await
    .map_err(|_| ec::INTERNAL_UNAVAILABLE)??;
    vault(&state)?.revalidate_member(&authority)?;
    Ok(lines)

    }).await
}
#[derive(serde::Serialize)]
struct OcrSupportStatus{loaded:bool}
struct SupportRoot(std::path::PathBuf);
#[tauri::command]
fn settings_last_backup(state:State<'_>,token:String)->healthdesk::CommandResult<Option<u64>>{
    guarded("settings_last_backup",||vault(&state)?.settings_last_backup(&token))
}
#[tauri::command]
async fn settings_storage(state:State<'_>,token:String)->healthdesk::CommandResult<healthdesk::StorageUsage>{
    guarded_async("settings_storage",async move{vault(&state)?.settings_storage(&token)}).await
}
#[tauri::command]
async fn settings_backup_ids(state:State<'_>,token:String,kind:healthdesk::BackupKind)->healthdesk::CommandResult<Vec<String>>{
    guarded_async("settings_backup_ids",async move{vault(&state)?.settings_backup_ids(&token,kind)}).await
}
#[tauri::command]
async fn settings_verify_backup(state:State<'_>,token:String,kind:healthdesk::BackupKind,id:String,pass:String)->healthdesk::CommandResult<()>{
    guarded_async("settings_verify_backup",async move{
        let pass=zeroize::Zeroizing::new(pass);
        vault(&state)?.settings_verify_backup(&token,kind,&id,&pass)
    }).await
}
#[tauri::command]
fn settings_ocr_status(state:State<'_>,service:tauri::State<'_,Arc<Mutex<OcrService>>>,token:String)->healthdesk::CommandResult<OcrSupportStatus>{
    guarded("settings_ocr_status",||{
        let mut a=vault(&state)?;let auth=a.capture_member(&token)?;
        let loaded=service.try_lock().map_err(|_|ec::INTERNAL_UNAVAILABLE)?.loaded();
        a.revalidate_member(&auth)?;Ok(OcrSupportStatus{loaded})
    })
}
#[tauri::command]
async fn settings_ocr_test(state:State<'_>,service:tauri::State<'_,Arc<Mutex<OcrService>>>,token:String)->healthdesk::CommandResult<OcrSupportStatus>{
    guarded_async("settings_ocr_test",async move{
        let auth=vault(&state)?.capture_member(&token)?;
        let service=service.inner().clone();
        tauri::async_runtime::spawn_blocking(move||{
            let mut ocr=service.try_lock().map_err(|_|ec::INTERNAL_UNAVAILABLE)?;
            auth.check()?;ocr.self_test()?;auth.check()?;Ok::<_,&'static str>(auth)
        }).await.map_err(|_|ec::INTERNAL_UNAVAILABLE)?
          .and_then(|auth|vault(&state)?.revalidate_member(&auth))?;
        Ok(OcrSupportStatus{loaded:true})
    }).await
}
#[tauri::command]
async fn settings_diagnostics(state:State<'_>,service:tauri::State<'_,Arc<Mutex<OcrService>>>,token:String)->healthdesk::CommandResult<healthdesk::Diagnostics>{
    guarded_async("settings_diagnostics",async move{
        let mut accounts=vault(&state)?;
        accounts.settings_database_check(&token)?;
        let loaded=service.try_lock().map_err(|_|ec::INTERNAL_UNAVAILABLE)?.loaded();
        Ok(healthdesk::Diagnostics::new(loaded,tauri::webview_version().ok()))
    }).await
}
#[tauri::command]
async fn settings_export_diagnostics(state:State<'_>,service:tauri::State<'_,Arc<Mutex<OcrService>>>,root:tauri::State<'_,SupportRoot>,token:String,preview:healthdesk::Diagnostics)->healthdesk::CommandResult<()>{
    guarded_async("settings_export_diagnostics",async move{
        let stamp=session_stamp()?;
        let mut accounts=vault(&state)?;
        let authority=accounts.capture_member(&token)?;
        accounts.settings_database_check(&token)?;
        let loaded=service.try_lock().map_err(|_|ec::INTERNAL_UNAVAILABLE)?.loaded();
        let report=healthdesk::Diagnostics::new(loaded,tauri::webview_version().ok());
        if preview!=report{return Err(ec::RECORD_STATE_CONFLICT);}
        accounts.revalidate_member(&authority)?;
        healthdesk::export_diagnostics(&root.inner().0,&report,||{check_stamp(stamp)?;authority.check()})
    }).await
}
#[tauri::command]
fn settings_open_diagnostics_folder(state:State<'_>,root:tauri::State<'_,SupportRoot>,token:String)->healthdesk::CommandResult<()>{
    guarded("settings_open_diagnostics_folder",||{
        let stamp=session_stamp()?;let mut a=vault(&state)?;let auth=a.capture_member(&token)?;
        let path=healthdesk::diagnostics_folder(&root.inner().0)?;a.revalidate_member(&auth)?;check_stamp(stamp)?;
        std::process::Command::new("explorer.exe").arg(path).spawn().map_err(|_|ec::STORAGE_FAILED)?;Ok(())
    })
}
#[tauri::command]
fn settings_project_page(state:State<'_>,token:String)->healthdesk::CommandResult<()>{
    guarded("settings_project_page",||{
        let stamp=session_stamp()?;vault(&state)?.validate_member(&token)?;check_stamp(stamp)?;
        std::process::Command::new("explorer.exe").arg("https://github.com/ybochuan/HealthDesk").spawn().map_err(|_|ec::APP_WINDOW_UNAVAILABLE)?;Ok(())
    })
}
#[derive(serde::Serialize)]
#[serde(rename_all="camelCase")]
struct SavedFollow{events:Vec<FollowEvent>,reminders_synced:bool}
#[tauri::command]
async fn follow_up(state: State<'_>, token: String, edit: Follow) -> healthdesk::CommandResult<SavedFollow>{
    guarded_async("follow_up", async move {
    let mut accounts=vault(&state)?;
    let member=accounts.current()?;
    let scheduler=desktop_alert::SettingsUpdate::begin();
    let events=member.follow_up(&token,edit)?;
    let reminders_synced=scheduler.is_ok_and(|guard|sync_saved_plan(&mut accounts,&token,&guard));
    Ok(SavedFollow{events,reminders_synced})

    }).await
}
#[tauri::command]
async fn import_daily(state: State<'_>, token: String, rows: Vec<Entry>) -> healthdesk::CommandResult<()>{
    guarded_async("import_daily", async move {
    let mut accounts=vault(&state)?;
    let authority=accounts.capture_member(&token)?;
    accounts.current()?.import_daily(&token,rows)?;
    accounts.revalidate_member(&authority)

    }).await
}
type State<'a> = tauri::State<'a, Mutex<Accounts>>;
static BARRIER: std::sync::LazyLock<healthdesk::AccessBarrier> =
    std::sync::LazyLock::new(healthdesk::AccessBarrier::new);
static OS: session_runtime::OsGate = session_runtime::OsGate::new();
static P4_WEATHER_SERVICE: std::sync::LazyLock<healthdesk::WeatherServiceOwner> =
    std::sync::LazyLock::new(healthdesk::WeatherServiceOwner::default);
static P4_ANALYSIS_PREVIEWS: std::sync::LazyLock<Arc<healthdesk::P4AnalysisPreviews>> =
    std::sync::LazyLock::new(||Arc::new(healthdesk::P4AnalysisPreviews::default()));
static P4_ANALYSIS_RUNTIME: std::sync::LazyLock<Arc<healthdesk::P4AnalysisRuntime>> =
    std::sync::LazyLock::new(||Arc::new(healthdesk::P4AnalysisRuntime::default()));
#[cfg(all(debug_assertions, feature = "p4-forecast-live-candidate"))]
static P4_FORECAST_LIVE: std::sync::LazyLock<healthdesk::P4ForecastLive> =
    std::sync::LazyLock::new(healthdesk::P4ForecastLive::default);
#[cfg(all(debug_assertions, feature = "p4-air-live-candidate"))]
static P4_AIR_LIVE: std::sync::LazyLock<healthdesk::P4AirLive> =
    std::sync::LazyLock::new(healthdesk::P4AirLive::default);


#[cfg(all(windows, debug_assertions, feature = "p4-location-candidate"))]
static P4_LOCATION: std::sync::LazyLock<Arc<healthdesk::P4LocationRuntime>> =
    std::sync::LazyLock::new(|| Arc::new(healthdesk::P4LocationRuntime::default()));

#[cfg(all(windows,debug_assertions,any(feature="p4-weather-commercial-live-candidate",feature="p4-weatherapi-live-candidate")))]
static P4_COMMERCIAL_WEATHER: std::sync::LazyLock<healthdesk::P4CommercialWeather> = std::sync::LazyLock::new(healthdesk::P4CommercialWeather::default);

#[cfg(all(windows,debug_assertions,feature="p4-w12-history-candidate"))]
static W12_OWNER:std::sync::LazyLock<Mutex<healthdesk::WeatherHistoryOwner>>=std::sync::LazyLock::new(Default::default);

#[derive(serde::Serialize)]
struct HistoryCapability{read:bool,#[allow(non_snake_case)] saveCandidate:bool}
#[tauri::command]
fn p4_weather_history_available(window:tauri::WebviewWindow)->HistoryCapability{
    let read=window.label()==MAIN_WINDOW && cfg!(all(windows,debug_assertions,feature="p4-w12-history-candidate"));
    #[cfg(all(windows,debug_assertions,feature="p4-w12-history-candidate"))]
    let save=read && healthdesk::WeatherHistoryOwner::fixture_allowed();
    #[cfg(not(all(windows,debug_assertions,feature="p4-w12-history-candidate")))]
    let save=false;
    HistoryCapability{read,saveCandidate:save}
}
#[cfg(all(windows,debug_assertions,feature="p4-w12-history-candidate"))]
#[tauri::command]
fn p4_weather_history(window:tauri::WebviewWindow,state:State<'_>,token:String,view:Option<String>,request:serde_json::Value)->healthdesk::CommandResult<serde_json::Value>{
    guarded("p4_weather_history",||{
        require_p4_settings(&window)?;
        let mut accounts=vault(&state)?;
        let mut owner=W12_OWNER.lock().map_err(|_|ec::INTERNAL_UNAVAILABLE)?;
        owner.dispatch_view(&mut accounts,&token,view.as_deref(),request)
    })
}
fn invalidate_forecast_live() {
    let _=P4_WEATHER_SERVICE.invalidate();
    #[cfg(all(windows,debug_assertions,feature="p4-w12-history-candidate"))]
    if let Ok(mut owner)=W12_OWNER.lock(){owner.invalidate();}
    #[cfg(all(windows,debug_assertions,any(feature="p4-weather-commercial-live-candidate",feature="p4-weatherapi-live-candidate")))]
    P4_COMMERCIAL_WEATHER.invalidate();
    #[cfg(all(windows, debug_assertions, feature = "p4-location-candidate"))]
    P4_LOCATION.invalidate();
    #[cfg(all(debug_assertions, feature = "p4-forecast-live-candidate"))]
    P4_FORECAST_LIVE.invalidate();
    #[cfg(all(debug_assertions, feature = "p4-air-live-candidate"))]
    P4_AIR_LIVE.invalidate();
}
fn prune_forecast_live() {
    P4_WEATHER_SERVICE.prune_expired();
    #[cfg(all(windows,debug_assertions,any(feature="p4-weather-commercial-live-candidate",feature="p4-weatherapi-live-candidate")))]
    P4_COMMERCIAL_WEATHER.prune_expired();
    #[cfg(all(windows, debug_assertions, feature = "p4-location-candidate"))]
    P4_LOCATION.prune_expired();
    #[cfg(all(debug_assertions, feature = "p4-forecast-live-candidate"))]
    P4_FORECAST_LIVE.prune_expired();
    #[cfg(all(debug_assertions, feature = "p4-air-live-candidate"))]
    P4_AIR_LIVE.prune_expired();
}


fn session_stamp() -> Result<u64> {
    let stamp=BARRIER.generation();
    if OS.available() { Ok(stamp) } else { Err(ec::SESSION_LOCKED) }
}
fn check_stamp(stamp:u64) -> Result<()> {
    if OS.available() && BARRIER.generation()==stamp { Ok(()) } else { Err(ec::SESSION_LOCKED) }
}
fn guarded<T>(command:&'static str, work:impl FnOnce()->Result<T>) -> healthdesk::CommandResult<T> {
    healthdesk::command_result(command,(||{
        let stamp=session_stamp()?;
        let result=work()?;
        check_stamp(stamp)?;
        Ok(result)
    })())
}
async fn guarded_async<T>(command:&'static str, work:impl std::future::Future<Output=Result<T>>) -> healthdesk::CommandResult<T> {
    healthdesk::command_result_async(command,async move {
        let stamp=session_stamp()?;
        let result=work.await?;
        check_stamp(stamp)?;
        Ok(result)
    }).await
}
fn cleanup_pending(accounts:&mut Accounts) {
    if OS.take_cleanup() {
        accounts.lock_current();
        let _=P4_ANALYSIS_PREVIEWS.invalidate(); let _=P4_ANALYSIS_RUNTIME.invalidate(); invalidate_forecast_live();
    }
    let _=P4_ANALYSIS_PREVIEWS.prune_expired();
    let _=P4_ANALYSIS_RUNTIME.prune_expired(); prune_forecast_live();
}
fn native_expired(accounts:&mut Accounts)->bool {
    if accounts.expire_if_idle() {
        BARRIER.invalidate();
        private_preview::interrupt_all();
        let _=P4_ANALYSIS_PREVIEWS.invalidate(); let _=P4_ANALYSIS_RUNTIME.invalidate(); invalidate_forecast_live();
        true
    } else { false }
}
fn vault<'a>(state: &'a State<'_>) -> Result<std::sync::MutexGuard<'a, Accounts>> {
    let expected=BARRIER.generation();
    let mut accounts=state.lock().map_err(|_|ec::INTERNAL_UNAVAILABLE)?;
    cleanup_pending(&mut accounts);
    check_stamp(expected)?;
    if native_expired(&mut accounts) {
        drop(accounts);
        desktop_alert::notify_locked();
        return Err(ec::SESSION_LOCKED);
    }
    Ok(accounts)
}
fn delivered_queries(items:&[desktop_alert::PendingReminder])->Vec<(String,String,chrono::NaiveDate)>{
    items.iter().filter_map(|p|p.local_day.map(|day|(p.key.clone(),p.kind.clone(),day))).collect()
}
fn rebuild_reminders(accounts:&mut Accounts,token:&str,settings:&healthdesk::Alerts,scheduler:&desktop_alert::SettingsUpdate)->Result<()>{
    let result=(|| -> Result<()>{
        let generation=desktop_alert::generation()?;
        let member=accounts.current()?;
        let occurrences=member.reminder_occurrences(token)?;
        let verified=member.delivered_reminder_sources(token,&delivered_queries(&desktop_alert::pending()))?
            .into_keys().collect();
        desktop_alert::arm(settings,&occurrences,&verified,generation)
    })();
    if result.is_err(){
        // Fail closed for future deadlines; never delete inbox history on an
        // unsuccessful source lookup. The committed category policy still applies.
        scheduler.fail(settings);
    }
    result
}
// A committed plan is the source of truth. Hold the queue guard through the
// save, then stop stale future deliveries if the reminder settings cannot be read.
fn sync_saved_plan(accounts:&mut Accounts,token:&str,scheduler:&desktop_alert::SettingsUpdate)->bool{
    match accounts.current().and_then(|member|member.read_alerts(token)){
        Ok(settings)=>rebuild_reminders(accounts,token,&settings,scheduler).is_ok(),
        Err(_)=>{desktop_alert::pause_for_clock_change();false}
    }
}
fn sync_reminders(accounts: &mut Accounts, token: &str) -> Result<()> {
    let settings=accounts.current()?.read_alerts(token)?;
    let scheduler=desktop_alert::SettingsUpdate::begin()?;
    rebuild_reminders(accounts,token,&settings,&scheduler)
}

#[tauri::command]
async fn authenticate(
    state: State<'_>,
    username: String,
    pass: String,
    register: bool,
) -> healthdesk::CommandResult<Family>{
    guarded_async("authenticate", async move {
    private_preview::interrupt_all();
    let mut accounts=vault(&state)?;
    let _=P4_ANALYSIS_PREVIEWS.invalidate(); let _=P4_ANALYSIS_RUNTIME.invalidate(); invalidate_forecast_live();
    // A new login always revokes the old anonymous queue, even if it fails.
    desktop_alert::invalidate();
    accounts.authenticate(&username,&pass,register)

    }).await
}
#[tauri::command]
async fn change_account_password(state:State<'_>,token:String,current:String,next:String)->healthdesk::CommandResult<()> {
    guarded_async("change_account_password",async move{
        let mut accounts=vault(&state)?;
        let result=accounts.change_account_password(&token,&current,&next);
        if result.is_ok(){invalidate_member_runtime();}
        result
    }).await
}
fn invalidate_member_runtime(){
    private_preview::interrupt_all();
    desktop_alert::invalidate();
    let _=P4_ANALYSIS_PREVIEWS.invalidate(); let _=P4_ANALYSIS_RUNTIME.invalidate(); invalidate_forecast_live();
}
#[tauri::command]
async fn enter(state: State<'_>, token: String, member: String) -> healthdesk::CommandResult<Session>{
    guarded_async("enter", async move {
    let mut accounts=vault(&state)?;
    let session=accounts.enter_on_transition(&token,&member,invalidate_member_runtime)?;
    let _=sync_reminders(&mut accounts,&session.token);
    Ok(session)

    }).await
}
#[tauri::command]
fn leave(state: State<'_>, token: String) -> healthdesk::CommandResult<Family>{
    guarded("leave", || -> Result<Family> {
    vault(&state)?.leave_on_transition(&token,invalidate_member_runtime)

    })
}
#[tauri::command]
fn refresh_family(state: State<'_>, token: String) -> healthdesk::CommandResult<Family>{
    guarded("refresh_family", || -> Result<Family> {
    vault(&state)?.refresh(&token)

    })
}
#[tauri::command]
async fn add_member(
    state: State<'_>,
    token: String,
    name: String,
    role: String,
    source: String,
    pass: String,
    label: Option<String>,
) -> healthdesk::CommandResult<Family>{
    guarded_async("add_member", async move {
    vault(&state)?.add_member_labeled(&token, &name, &role, &source, &pass,label.as_deref().unwrap_or(""))

    }).await
}
#[tauri::command]
async fn edit_member(state: State<'_>, token: String, id: String, expected_revision:u32,
    name:String, role:String, label:String) -> healthdesk::CommandResult<Family> {
    guarded_async("edit_member", async move {
        vault(&state)?.edit_member(&token,&id,expected_revision,&name,&role,&label)
    }).await
}
#[tauri::command]
async fn change_member_state(state: State<'_>, token: String, id: String,
    expected_revision:u32, archived:bool) -> healthdesk::CommandResult<Family> {
    guarded_async("change_member_state", async move {
        vault(&state)?.change_member_state(&token,&id,expected_revision,archived)
    }).await
}
#[tauri::command]
fn lock(state: State<'_>) -> healthdesk::CommandResult<()>{
    healthdesk::command_result("lock", (|| -> Result<()> {
    private_preview::interrupt_all();
    OS.inhibit(0); BARRIER.invalidate();
    let mut accounts=state.lock().map_err(|_|ec::INTERNAL_UNAVAILABLE)?;
    cleanup_pending(&mut accounts);
    Ok(())

    })())
}
#[tauri::command]
async fn resume_locked(state: State<'_>, pass: String) -> healthdesk::CommandResult<Session>{
    guarded_async("resume_locked", async move {
    let mut accounts=vault(&state)?;
    let session=accounts.resume_locked(&pass)?;
    // A scheduler error cannot put the authenticated UI back behind an unusable lock screen.
    let _ = sync_reminders(&mut accounts,&session.token);
    Ok(session)

    }).await
}
#[tauri::command]
fn logout(state: State<'_>) -> healthdesk::CommandResult<()>{
    healthdesk::command_result("logout", (|| -> Result<()> {
    private_preview::interrupt_all();
    OS.inhibit(0); BARRIER.invalidate();
    let mut accounts=state.lock().map_err(|_|ec::INTERNAL_UNAVAILABLE)?;
    cleanup_pending(&mut accounts);
    desktop_alert::invalidate();
    accounts.logout();
    Ok(())

    })())
}
#[tauri::command]
fn touch(state: State<'_>, token: String, age_ms: Option<u64>) -> healthdesk::CommandResult<()>{
    guarded("touch", || -> Result<()> {
    let received=std::time::Instant::now();
    let age=std::time::Duration::from_millis(age_ms.unwrap_or(0));
    let observed=received.checked_sub(age).ok_or(ec::INPUT_INVALID)?;
    vault(&state)?.touch_at(&token,observed)

    })
}
#[tauri::command]
async fn add(state: State<'_>, token: String, entry: Entry) -> healthdesk::CommandResult<()>{
    guarded_async("add", async move {
    vault(&state)?.current()?.add(&token, entry)

    }).await
}
#[tauri::command]
async fn backup(state: State<'_>, token: String, pass: String) -> healthdesk::CommandResult<String>{
    guarded_async("backup", async move {
    let pass=zeroize::Zeroizing::new(pass);
    vault(&state)?.backup_member_with_receipt(&token,&pass)

    }).await
}
#[tauri::command]
fn backup_folder(state: State<'_>, token: String) -> healthdesk::CommandResult<()>{
    guarded("backup_folder", || -> Result<()> {
    let stamp=session_stamp()?;
    let mut accounts=vault(&state)?;
    let path = accounts.folder(&token)?;
    check_stamp(stamp)?;
    std::process::Command::new("explorer.exe")
        .arg(path)
        .spawn()
        .map_err(|_| ec::STORAGE_FAILED)?;
    Ok(())

    })
}
// Tauri extracts named arguments independently. Reject extra top-level
// fields too, including a legacy raw payload alongside a valid request.
fn export_envelope(body:&tauri::ipc::InvokeBody)->Result<()>{
    match body{
        tauri::ipc::InvokeBody::Json(serde_json::Value::Object(map))
            if map.len()==2 && map.contains_key("token") && map.contains_key("request")=>Ok(()),
        _=>Err(ec::INPUT_INVALID),
    }
}
#[tauri::command]
async fn ordinary_export_catalog(state: State<'_>, envelope:tauri::ipc::Request<'_>, token: String, request: CatalogRequest) -> healthdesk::CommandResult<OrdinaryExportCatalog>{
    guarded_async("ordinary_export_catalog", async move {
    export_envelope(envelope.body())?;
    vault(&state)?.ordinary_export_catalog(&token,&request)
    }).await
}
#[tauri::command]
async fn prepare_export(
    state: State<'_>, envelope:tauri::ipc::Request<'_>, token: String, request: PrepareRequest,
) -> healthdesk::CommandResult<OrdinaryExportPreview>{
    guarded_async("prepare_export", async move {
    export_envelope(envelope.body())?;
    vault(&state)?.prepare_ordinary_export(&token,&request)
    }).await
}
#[tauri::command]
async fn commit_export(
    state: State<'_>, envelope:tauri::ipc::Request<'_>, token: String, request: CommitRequest,
) -> healthdesk::CommandResult<String>{
    guarded_async("commit_export", async move {
    export_envelope(envelope.body())?;
    vault(&state)?.commit_ordinary_export(&token,&request)
    }).await
}
#[tauri::command]
async fn cancel_export(state: State<'_>, envelope:tauri::ipc::Request<'_>, token: String, request: CancelRequest) -> healthdesk::CommandResult<bool>{
    guarded_async("cancel_export", async move {
    export_envelope(envelope.body())?;
    vault(&state)?.cancel_ordinary_export(&token,&request)
    }).await
}
#[tauri::command]
fn export_folder(state: State<'_>, token: String) -> healthdesk::CommandResult<()>{
    guarded("export_folder", || -> Result<()> {
    let mut accounts=vault(&state)?;
    let authority=accounts.capture_member(&token)?;
    let path = accounts.current()?.export_folder(&token)?;
    authority.check()?;
    std::process::Command::new("explorer.exe")
        .arg(path)
        .spawn()
        .map_err(|_| ec::STORAGE_FAILED)?;
    Ok(())

    })
}
#[tauri::command]
async fn change_sleep_sources(
    state: State<'_>,
    token: String,
    expected: usize,
    request: healthdesk::SleepRequest,
) -> healthdesk::CommandResult<Vec<SleepEvent>>{
    guarded_async("change_sleep_sources", async move {
    vault(&state)?.current()?.change_sleep_sources(&token, expected, request)

    }).await
}
#[tauri::command]
async fn save_sleep(
    state: State<'_>,
    token: String,
    change: SleepChange,
) -> healthdesk::CommandResult<Vec<SleepEvent>>{
    guarded_async("save_sleep", async move {
    vault(&state)?.current()?.save_sleep(&token, change)

    }).await
}
#[tauri::command]
async fn change_tcx(
    state: State<'_>, token: String, expected: usize, request: healthdesk::TcxRequest,
) -> healthdesk::CommandResult<Vec<ActivityEvent>>{
    guarded_async("change_tcx", async move {
    vault(&state)?.current()?.change_tcx(&token, expected, request)

    }).await
}
#[tauri::command]
async fn save_activity(
    state: State<'_>,
    token: String,
    change: ActivityChange,
) -> healthdesk::CommandResult<Vec<ActivityEvent>>{
    guarded_async("save_activity", async move {
    vault(&state)?.current()?.save_activity(&token, change)

    }).await
}
#[derive(serde::Serialize)]
#[serde(rename_all="camelCase")]
struct SavedRoutine{events:Vec<RoutineEvent>,reminders_synced:bool}
#[tauri::command]
async fn save_routine(
    state: State<'_>,
    token: String,
    change: RoutineChange,
) -> healthdesk::CommandResult<SavedRoutine>{
    guarded_async("save_routine", async move {
    let mut accounts = vault(&state)?;
    let member=accounts.current()?;
    let scheduler=desktop_alert::SettingsUpdate::begin();
    let events=member.save_routine(&token, change)?;
    let reminders_synced=scheduler.is_ok_and(|guard|sync_saved_plan(&mut accounts,&token,&guard));
    Ok(SavedRoutine{events,reminders_synced})

    }).await
}
#[tauri::command]
async fn save_episode(
    state: State<'_>,
    token: String,
    change: EpisodeChange,
) -> healthdesk::CommandResult<Vec<EpisodeEvent>>{
    guarded_async("save_episode", async move {
    vault(&state)?.current()?.save_episode(&token, change)

    }).await
}
#[tauri::command]
async fn save_encounter(
    state: State<'_>,
    token: String,
    change: EncounterChange,
) -> healthdesk::CommandResult<Vec<EncounterEvent>>{
    guarded_async("save_encounter", async move {
    vault(&state)?.current()?.save_encounter(&token, change)

    }).await
}
#[tauri::command]
async fn oral_lots(state: State<'_>, token: String) -> healthdesk::CommandResult<std::collections::BTreeMap<String,String>> {
    guarded_async("oral_lots", async move {
        vault(&state)?.oral_lots(&token)
    }).await
}
#[tauri::command]
async fn meal_calendar(state: State<'_>, token: String) -> healthdesk::CommandResult<Vec<healthdesk::MealDay>> {
    guarded_async("meal_calendar", async move {
        let mut accounts = vault(&state)?;
        let authority = accounts.capture_member(&token)?;
        let rows = accounts.current()?.meal_calendar(&token)?;
        accounts.revalidate_member(&authority)?;
        Ok(rows)
    }).await
}
#[tauri::command]
async fn meal_records(state: State<'_>, token: String, change: Option<healthdesk::MealChange>) -> healthdesk::CommandResult<healthdesk::MealBook> {
    guarded_async("meal_records", async move {
        let mut accounts = vault(&state)?;
        let authority = accounts.capture_member(&token)?;
        let book = accounts.current()?.meal_records(&token, change)?;
        accounts.revalidate_member(&authority)?;
        Ok(book)
    }).await
}
#[tauri::command]
async fn oral_calendar(state: State<'_>, token: String) -> healthdesk::CommandResult<Vec<healthdesk::OralDay>> {
    guarded_async("oral_calendar", async move {
        let mut accounts = vault(&state)?;
        let authority = accounts.capture_member(&token)?;
        let rows = accounts.current()?.oral_calendar(&token)?;
        accounts.revalidate_member(&authority)?;
        Ok(rows)
    }).await
}
#[tauri::command]
async fn oral_records(state: State<'_>, token: String, change: Option<healthdesk::OralChange>) -> healthdesk::CommandResult<healthdesk::OralBook> {
    guarded_async("oral_records", async move {
        vault(&state)?.oral_records(&token, change)
    }).await
}
#[tauri::command]
async fn lifestyle(state: State<'_>, token: String) -> healthdesk::CommandResult<healthdesk::LifeBook> {
    guarded_async("read_lifestyle", async move {
        let mut accounts = vault(&state)?;
        let authority = accounts.capture_member(&token)?;
        let book = accounts.current()?.lifestyle(&token)?;
        accounts.revalidate_member(&authority)?;
        Ok(book)
    }).await
}
#[tauri::command]
async fn save_lifestyle(state: State<'_>, token: String, change: healthdesk::LifeChange) -> healthdesk::CommandResult<healthdesk::LifeBook> {
    guarded_async("save_lifestyle", async move {
        let mut accounts = vault(&state)?;
        let authority = accounts.capture_member(&token)?;
        let book = accounts.current()?.save_lifestyle(&token, change)?;
        accounts.revalidate_member(&authority)?;
        Ok(book)
    }).await
}
#[tauri::command]
async fn member_book(
    state: State<'_>, token: String, kind: healthdesk::Collection,
) -> healthdesk::CommandResult<healthdesk::RecordBook> {
    guarded_async("member_book", async move {
        vault(&state)?.current()?.member_book(&token, kind)
    }).await
}
#[tauri::command]
async fn save_member_record(
    state: State<'_>, token: String, change: healthdesk::RecordChange, data: Option<String>,
) -> healthdesk::CommandResult<healthdesk::RecordBook> {
    guarded_async("save_member_record", async move {
        vault(&state)?.current()?.save_member_record(&token, change, data)
    }).await
}
#[tauri::command]
async fn read_household_cabinet(state:State<'_>,token:String)->healthdesk::CommandResult<healthdesk::SharedCabinetBook> {
    guarded_async("read_household_cabinet", async move {
        vault(&state)?.read_household_cabinet(&token)
    }).await
}
#[tauri::command]
async fn save_household_cabinet(state:State<'_>,token:String, change:healthdesk::SharedCabinetChange, data:Option<String>)->healthdesk::CommandResult<healthdesk::SharedCabinetBook> {
    guarded_async("save_household_cabinet", async move {
        vault(&state)?.save_household_cabinet(&token,change,data)
    }).await
}
#[tauri::command]
async fn household_cabinet_original(state:State<'_>,token:String, owner:String, file:String)->healthdesk::CommandResult<tauri::ipc::Response> {
    guarded_async("household_cabinet_original", async move {
        vault(&state)?.household_cabinet_original(&token,&owner,&file).map(tauri::ipc::Response::new)
    }).await
}
#[tauri::command]
async fn export_household_cabinet(state:State<'_>,token:String, scope:healthdesk::SharedCabinetSelection)->healthdesk::CommandResult<String> {
    guarded_async("export_household_cabinet", async move {
        vault(&state)?.export_household_cabinet(&token,scope)
    }).await
}
#[tauri::command]
async fn list_household_cabinet_backups(state:State<'_>,token:String)->healthdesk::CommandResult<Vec<String>> {
    guarded_async("list_household_cabinet_backups", async move {
        vault(&state)?.list_household_cabinet_backups(&token)
    }).await
}
#[tauri::command]
async fn backup_household_cabinet(state:State<'_>,token:String, pass:String)->healthdesk::CommandResult<String> {
    guarded_async("backup_household_cabinet", async move {
        vault(&state)?.backup_household_cabinet(&token,&pass)
    }).await
}
#[tauri::command]
async fn restore_household_cabinet(state:State<'_>,token:String, id:String,pass:String)->healthdesk::CommandResult<healthdesk::SharedCabinetBook> {
    guarded_async("restore_household_cabinet", async move {
        vault(&state)?.restore_household_cabinet(&token,&id,&pass)
    }).await
}
#[tauri::command]
fn open_household_cabinet_folder(state:State<'_>,token:String,kind:String)->healthdesk::CommandResult<()> {
    guarded("open_household_cabinet_folder",|| {
        let stamp=session_stamp()?;
        let path=vault(&state)?.household_cabinet_folder(&token,&kind)?;
        check_stamp(stamp)?;
        std::process::Command::new("explorer.exe").arg(path).spawn().map_err(|_|ec::STORAGE_FAILED)?;
        Ok(())
    })
}
#[tauri::command]
fn list_family_backups(state:State<'_>,token:String)->healthdesk::CommandResult<Vec<String>>{
    guarded("list_family_backups",||vault(&state)?.list_family_backups(&token))
}
#[tauri::command]
async fn backup_family(state:State<'_>,token:String,member_ids:Vec<String>,omitted_unavailable:Option<Vec<String>>,pass:String)->healthdesk::CommandResult<String>{
    guarded_async("backup_family",async move{vault(&state)?.backup_family_confirmed(&token,member_ids,&omitted_unavailable.unwrap_or_default(),&pass)}).await
}
#[tauri::command]
async fn preview_family_backup(state:State<'_>,token:String,id:String,pass:String)->healthdesk::CommandResult<healthdesk::FamilyBackupPreview>{
    guarded_async("preview_family_backup",async move{vault(&state)?.preview_family_backup(&token,&id,&pass)}).await
}
#[tauri::command]
async fn restore_family(state:State<'_>,token:String,id:String,pass:String,new_username:String,new_pass:String,expected_digest:String)->healthdesk::CommandResult<healthdesk::FamilyRestoreReceipt>{
    guarded_async("restore_family",async move{vault(&state)?.restore_family(&token,&id,&pass,&new_username,&new_pass,&expected_digest)}).await
}
#[tauri::command]
fn open_family_backup_folder(state:State<'_>,token:String)->healthdesk::CommandResult<()>{
    guarded("open_family_backup_folder",||{
        let stamp=session_stamp()?;
        let mut accounts=vault(&state)?;
        let path=accounts.family_backup_folder(&token)?;
        check_stamp(stamp)?;
        std::process::Command::new("explorer.exe").arg(path).spawn().map_err(|_|ec::STORAGE_FAILED)?;
        Ok(())
    })
}
// R2 file-only IPC. No URL, filesystem path, caller-provided actor or device credential.
#[tauri::command]
async fn ingest_package_preview(state:State<'_>,request:tauri::ipc::Request<'_>)->healthdesk::CommandResult<healthdesk::IngestPackagePreview>{
    guarded_async("ingest_package_preview",async move{
        let tauri::ipc::InvokeBody::Raw(bytes)=request.body() else{return Err(ec::INPUT_INVALID)};
        if bytes.is_empty()||bytes.len()>8*1024*1024{return Err(ec::INPUT_INVALID)}
        let token=request.headers().get("x-healthdesk-token").and_then(|v|v.to_str().ok()).ok_or(ec::SESSION_LOCKED)?;
        vault(&state)?.ingest_package_preview(token,bytes.to_vec())
    }).await
}
#[tauri::command]
async fn ingest_group_prepare(state:State<'_>,token:String,ticket:String,group_id:String,member_id:String,expected_revision:u32)->healthdesk::CommandResult<healthdesk::IngestGroupReview>{
    guarded_async("ingest_group_prepare",async move{vault(&state)?.ingest_group_prepare(&token,&ticket,&group_id,&member_id,expected_revision)}).await
}
#[tauri::command]
async fn ingest_group_commit(state:State<'_>,token:String,ticket:String,review_ticket:String)->healthdesk::CommandResult<healthdesk::IngestGroupOutcome>{
    guarded_async("ingest_group_commit",async move{vault(&state)?.ingest_group_commit(&token,&ticket,&review_ticket)}).await
}
#[tauri::command]
fn cancel_ingest_review(state:State<'_>,token:String,ticket:String,review_ticket:String)->healthdesk::CommandResult<()>{
    guarded("cancel_ingest_review",||vault(&state)?.cancel_ingest_review(&token,&ticket,&review_ticket))
}
#[tauri::command]
fn cancel_ingest_package(state:State<'_>,token:String,ticket:String)->healthdesk::CommandResult<()>{
    guarded("cancel_ingest_package",||vault(&state)?.cancel_ingest_package(&token,&ticket))
}
#[tauri::command]
async fn ingest_history(state:State<'_>,token:String,before:Option<i64>,limit:u32)->healthdesk::CommandResult<Vec<healthdesk::IngestHistoryRow>>{
    guarded_async("ingest_history",async move{vault(&state)?.ingest_history(&token,before,limit)}).await
}
#[tauri::command]
async fn ingest_receipts(state:State<'_>,token:String,before:Option<i64>,limit:u32)->healthdesk::CommandResult<Vec<healthdesk::IngestReceiptRow>>{
    guarded_async("ingest_receipts",async move{vault(&state)?.ingest_receipts(&token,before,limit)}).await
}
// P4 candidate: local preferences and account profile/WinCred management only.
// Build discovery only. No sport business handlers or profile access in SD01.
#[tauri::command]
fn sport_workbench_available(window: tauri::WebviewWindow) -> bool {
    window.label() == MAIN_WINDOW && cfg!(feature = "sport-workbench-candidate")
}

// Register capability discovery even in normal builds, but all business commands reject
// unless this build opted into the fixture-reviewed candidate feature.
#[tauri::command]
fn p4_settings_available(window: tauri::WebviewWindow) -> bool {
    window.label() == MAIN_WINDOW && cfg!(feature = "p4-settings-candidate")
}
#[tauri::command]
fn p4_ai_key_available(window: tauri::WebviewWindow) -> bool {
    p4_settings_available(window) && cfg!(windows)
}
fn require_p4_settings(window: &tauri::WebviewWindow) -> Result<()> {
    if window.label() != MAIN_WINDOW {
        return Err(ec::APP_WINDOW_UNAVAILABLE);
    }
    if !cfg!(feature = "p4-settings-candidate") {
        return Err(ec::AI_PERMISSION_DENIED);
    }
    Ok(())
}
#[tauri::command]
fn p4_device_settings(window:tauri::WebviewWindow,state:State<'_>,token:String,change:Option<healthdesk::P4DeviceSettingsChange>)->healthdesk::CommandResult<healthdesk::P4DeviceSettings>{
    guarded("p4_device_settings",||{
        require_p4_settings(&window)?;
        let changed=change.is_some();
        let result=vault(&state)?.p4_device_settings(&token,change)?;
        if changed { let _=P4_ANALYSIS_PREVIEWS.invalidate(); let _=P4_ANALYSIS_RUNTIME.invalidate(); invalidate_forecast_live(); let _=window.emit("p4-probe-invalidated",()); }
        Ok(result)
    })
}
#[tauri::command]
fn p4_list_ai_profiles(window:tauri::WebviewWindow,state:State<'_>,token:String)->healthdesk::CommandResult<Vec<healthdesk::AiProfile>>{
    guarded("p4_list_ai_profiles",||{
        require_p4_settings(&window)?;
        vault(&state)?.p4_list_ai_profiles(&token)
    })
}
#[tauri::command]
fn p4_save_ai_profile(window:tauri::WebviewWindow,state:State<'_>,token:String,id:Option<String>,expected_revision:u64,draft:healthdesk::AiProfileDraft)->healthdesk::CommandResult<healthdesk::AiProfile>{
    guarded("p4_save_ai_profile",||{
        require_p4_settings(&window)?;
        let result=vault(&state)?.p4_save_ai_profile(&token,id,expected_revision,draft)?;
        let _=P4_ANALYSIS_PREVIEWS.invalidate(); let _=P4_ANALYSIS_RUNTIME.invalidate(); invalidate_forecast_live();
        let _=window.emit("p4-probe-invalidated",());
        Ok(result)
    })
}
#[tauri::command]
fn p4_delete_ai_profile(window:tauri::WebviewWindow,state:State<'_>,token:String,id:String,expected_revision:u64)->healthdesk::CommandResult<()>{
    guarded("p4_delete_ai_profile",||{
        require_p4_settings(&window)?;
        vault(&state)?.p4_delete_ai_profile(&token,&id,expected_revision)?;
        let _=P4_ANALYSIS_PREVIEWS.invalidate(); let _=P4_ANALYSIS_RUNTIME.invalidate(); invalidate_forecast_live();
        let _=window.emit("p4-probe-invalidated",());
        Ok(())
    })
}
#[tauri::command]
fn p4_save_ai_key(window:tauri::WebviewWindow,state:State<'_>,token:String,id:String,expected_revision:u64,expected_key_revision:u64,key:String)->healthdesk::CommandResult<healthdesk::AiProfile>{
    // Consume the incoming UTF-8 allocation immediately. Do not put it in props,
    // DB, logs, diagnostics, or a returned DTO. Tauri IPC/OS transient buffers are not
    // claimed to be completely wiped.
    let secret = zeroize::Zeroizing::new(key.into_bytes());
    guarded("p4_save_ai_key",||{
        require_p4_settings(&window)?;
        if !cfg!(windows) { return Err(ec::INTERNAL_UNAVAILABLE); }
        let result=vault(&state)?.p4_save_ai_key(&token,&id,expected_revision,expected_key_revision,secret)?;
        let _=P4_ANALYSIS_PREVIEWS.invalidate(); let _=P4_ANALYSIS_RUNTIME.invalidate(); invalidate_forecast_live();
        let _=window.emit("p4-probe-invalidated",());
        Ok(result)
    })
}
#[tauri::command]
fn p4_revoke_ai_key(window:tauri::WebviewWindow,state:State<'_>,token:String,id:String,expected_revision:u64,expected_key_revision:u64)->healthdesk::CommandResult<healthdesk::AiProfile>{
    guarded("p4_revoke_ai_key",||{
        require_p4_settings(&window)?;
        if !cfg!(windows) { return Err(ec::INTERNAL_UNAVAILABLE); }
        let result=vault(&state)?.p4_revoke_ai_key(&token,&id,expected_revision,expected_key_revision)?;
        let _=P4_ANALYSIS_PREVIEWS.invalidate(); let _=P4_ANALYSIS_RUNTIME.invalidate(); invalidate_forecast_live();
        let _=window.emit("p4-probe-invalidated",());
        Ok(result)
    })
}
// P4 connection testing has an independent opt-in. The renderer can name a
// saved profile and a fixed stage, never an endpoint, request or credential.
// The native runtime owns preparation, one-use confirmation, and all delivery.
#[tauri::command]
fn p4_probe_available(window:tauri::WebviewWindow)->bool {
    window.label() == MAIN_WINDOW && cfg!(feature = "p4-runtime-candidate")
}
fn require_p4_runtime(window:&tauri::WebviewWindow)->Result<()> {
    require_p4_settings(window)?;
    if !cfg!(feature = "p4-runtime-candidate") { return Err(ec::AI_PERMISSION_DENIED); }
    Ok(())
}
#[tauri::command]
fn p4_probe_prepare(window:tauri::WebviewWindow,state:State<'_>,runtime:tauri::State<'_,healthdesk::P4ProbeRuntime>,token:String,id:String,expected_revision:u64,stage:healthdesk::P4ProbeStage)->healthdesk::CommandResult<healthdesk::P4ProbePreview>{
    guarded("p4_probe_prepare",||{
        require_p4_runtime(&window)?;
        // Run the native OS cleanup/expiry gate, then release Accounts before
        // calling the runtime, which takes its own short, ordered locks.
        drop(vault(&state)?);
        runtime.prepare(state.inner(),&token,&id,expected_revision,stage)
    })
}
#[tauri::command]
async fn p4_probe_start(window:tauri::WebviewWindow,state:State<'_>,token:String,task_id:String,action:healthdesk::P4ProbeAction)->healthdesk::CommandResult<healthdesk::P4ProbeStatus>{
    guarded_async("p4_probe_start",async move{
        require_p4_runtime(&window)?;
        let stamp=session_stamp()?;
        drop(vault(&state)?);
        let app=window.app_handle().clone();
        let work_token=token.clone();
        let work_task_id=task_id.clone();
        let result=tauri::async_runtime::spawn_blocking(move||{
            check_stamp(stamp)?;
            let accounts=app.state::<Mutex<Accounts>>();
            let runtime=app.state::<healthdesk::P4ProbeRuntime>();
            // This callback is safe even at the credential-read boundary:
            // it does not re-enter Accounts or take the runtime owner lock.
            let result=runtime.start(accounts.inner(),&work_token,&work_task_id,action,&||check_stamp(stamp))?;
            check_stamp(stamp)?;
            Ok::<_,&'static str>(result)
        }).await.map_err(|_|ec::INTERNAL_UNAVAILABLE)??;
        // Member switches/foreign account edits can happen while the async
        // worker completion queues for IPC. Revalidate the exact receipt and
        // real token after the await, not a replacement stage or a stale view.
        check_stamp(stamp)?;
        drop(vault(&state)?);
        let runtime=window.app_handle().state::<healthdesk::P4ProbeRuntime>();
        runtime.validate_delivery(state.inner(),&token,&task_id,&result)?;
        check_stamp(stamp)?;
        Ok(result)
    }).await
}
#[tauri::command]
fn p4_probe_cancel(window:tauri::WebviewWindow,state:State<'_>,runtime:tauri::State<'_,healthdesk::P4ProbeRuntime>,token:String,task_id:String)->healthdesk::CommandResult<()>{
    guarded("p4_probe_cancel",||{
        require_p4_runtime(&window)?;
        drop(vault(&state)?);
        runtime.cancel(state.inner(),&token,&task_id)
    })
}
#[tauri::command]
fn p4_probe_status(window:tauri::WebviewWindow,state:State<'_>,runtime:tauri::State<'_,healthdesk::P4ProbeRuntime>,token:String,id:String,expected_revision:u64)->healthdesk::CommandResult<healthdesk::P4ProbeStatus>{
    guarded("p4_probe_status",||{
        require_p4_runtime(&window)?;
        drop(vault(&state)?);
        runtime.status(state.inner(),&token,&id,expected_revision)
    })
}
// E3b-1: a separate local-only candidate. No raw provider input, model
// execution, or persisted analysis is exposed over IPC.
#[tauri::command]
fn p4_analysis_available(window:tauri::WebviewWindow)->bool {
    window.label() == MAIN_WINDOW && cfg!(feature = "p4-evidence-candidate")
}
fn require_p4_evidence(window:&tauri::WebviewWindow)->Result<()> {
    require_p4_settings(window)?;
    if !cfg!(feature = "p4-evidence-candidate") { return Err(ec::AI_PERMISSION_DENIED); }
    Ok(())
}
#[tauri::command]
fn p4_analysis_prepare(window:tauri::WebviewWindow,state:State<'_>,previews:tauri::State<'_,Arc<healthdesk::P4AnalysisPreviews>>,reference:tauri::State<'_,medical_reference_commands::ReferenceState>,token:String,service_id:String,expected_revision:u64,selection:healthdesk::p4_evidence::EvidenceSelection)->healthdesk::CommandResult<healthdesk::P4AnalysisPreview>{
    guarded("p4_analysis_prepare",||{
        require_p4_evidence(&window)?;
        drop(vault(&state)?);
        previews.prepare(state.inner(),&token,&service_id,expected_revision,selection,&||reference.analysis_reference_stamp())
    })
}
#[tauri::command]
fn p4_analysis_confirm(window:tauri::WebviewWindow,state:State<'_>,previews:tauri::State<'_,Arc<healthdesk::P4AnalysisPreviews>>,reference:tauri::State<'_,medical_reference_commands::ReferenceState>,token:String,preview_id:String,digest:String,service_id:String,expected_revision:u64,selection:healthdesk::p4_evidence::EvidenceSelection)->healthdesk::CommandResult<healthdesk::P4AnalysisConsentReceipt>{
    guarded("p4_analysis_confirm",||{
        require_p4_evidence(&window)?;
        drop(vault(&state)?);
        previews.confirm(state.inner(),&token,&preview_id,&digest,&service_id,expected_revision,&selection,&||reference.analysis_reference_stamp())
    })
}
#[tauri::command]
fn p4_analysis_cancel(window:tauri::WebviewWindow,state:State<'_>,previews:tauri::State<'_,Arc<healthdesk::P4AnalysisPreviews>>,token:String,preview_id:String)->healthdesk::CommandResult<()>{
    guarded("p4_analysis_cancel",||{
        require_p4_evidence(&window)?;
        drop(vault(&state)?);
        previews.cancel(state.inner(),&token,&preview_id)
    })
}
// E3b-2: an independently gated actual sensitive-data dispatch. The renderer
// only selects existing facts/profile, confirms the exact native task/digest
// and can cancel. It cannot supply URL, body, headers, provider output or key.
#[tauri::command]
fn p4_analysis_send_available(window:tauri::WebviewWindow)->bool {
    window.label() == MAIN_WINDOW && cfg!(feature = "p4-analysis-transport-candidate")
}
fn require_p4_analysis_transport(window:&tauri::WebviewWindow)->Result<()> {
    require_p4_evidence(window)?;
    if !cfg!(feature = "p4-analysis-transport-candidate") { return Err(ec::AI_PERMISSION_DENIED); }
    Ok(())
}
#[tauri::command]
async fn prepare_p4_analysis_send(window:tauri::WebviewWindow,state:State<'_>,token:String,service_id:String,expected_revision:u64,selection:healthdesk::p4_evidence::EvidenceSelection)->healthdesk::CommandResult<healthdesk::P4AnalysisSendPreview>{
    guarded_async("prepare_p4_analysis_send",async move{
        require_p4_analysis_transport(&window)?;
        let stamp=session_stamp()?;
        drop(vault(&state)?);
        let app=window.app_handle().clone();
        let work_token=token.clone();
        let result=tauri::async_runtime::spawn_blocking(move||{
            check_stamp(stamp)?;
            let accounts=app.state::<Mutex<Accounts>>();
            let probes=app.state::<healthdesk::P4ProbeRuntime>();
            let runtime=app.state::<Arc<healthdesk::P4AnalysisRuntime>>();
            let reference=app.state::<medical_reference_commands::ReferenceState>();
            let result=runtime.prepare(accounts.inner(),probes.inner(),&work_token,&service_id,expected_revision,selection,&||reference.analysis_reference_stamp())?;
            check_stamp(stamp)?;
            Ok::<_,&'static str>(result)
        }).await.map_err(|_|ec::INTERNAL_UNAVAILABLE)??;
        check_stamp(stamp)?;
        drop(vault(&state)?);
        let probes=window.app_handle().state::<healthdesk::P4ProbeRuntime>();
        let runtime=window.app_handle().state::<Arc<healthdesk::P4AnalysisRuntime>>();
        let reference=window.app_handle().state::<medical_reference_commands::ReferenceState>();
        runtime.validate_preview_delivery(state.inner(),probes.inner(),&token,&result,&||reference.analysis_reference_stamp(),&||check_stamp(stamp))?;
        check_stamp(stamp)?;
        Ok(result)
    }).await
}
#[tauri::command]
async fn start_p4_analysis_send(window:tauri::WebviewWindow,state:State<'_>,token:String,task_id:String,digest:String,service_id:String,expected_revision:u64,selection:healthdesk::p4_evidence::EvidenceSelection,consent:healthdesk::P4AnalysisSendConsent)->healthdesk::CommandResult<healthdesk::P4AnalysisResult>{
    guarded_async("start_p4_analysis_send",async move{
        require_p4_analysis_transport(&window)?;
        let stamp=session_stamp()?;
        drop(vault(&state)?);
        let app=window.app_handle().clone();
        let work_token=token.clone();
        let work_task=task_id.clone();
        let result=tauri::async_runtime::spawn_blocking(move||{
            check_stamp(stamp)?;
            let accounts=app.state::<Mutex<Accounts>>();
            let probes=app.state::<healthdesk::P4ProbeRuntime>();
            let runtime=app.state::<Arc<healthdesk::P4AnalysisRuntime>>();
            let reference=app.state::<medical_reference_commands::ReferenceState>();
            // Full native catalog validation once before network, then a cheap
            // generation/version/revocation check at each guard. No reference
            // fragments or thresholds are included in this evidence message.
            let reference_at_start=reference.analysis_reference_stamp()?;
            let live_reference=||{
                let fresh=reference.analysis_reference_live_stamp()?;
                if fresh!=reference_at_start {return Err(ec::REFERENCE_UPDATE_STALE);}
                Ok(fresh)
            };
            let result=runtime.start(accounts.inner(),probes.inner(),&work_token,&work_task,&digest,&service_id,expected_revision,&selection,consent,&live_reference,&||check_stamp(stamp))?;
            check_stamp(stamp)?;
            Ok::<_,&'static str>(result)
        }).await.map_err(|_|ec::INTERNAL_UNAVAILABLE)??;
        check_stamp(stamp)?;
        drop(vault(&state)?);
        let probes=window.app_handle().state::<healthdesk::P4ProbeRuntime>();
        let runtime=window.app_handle().state::<Arc<healthdesk::P4AnalysisRuntime>>();
        let reference=window.app_handle().state::<medical_reference_commands::ReferenceState>();
        runtime.validate_delivery(state.inner(),probes.inner(),&token,&task_id,&result,&||reference.analysis_reference_stamp(),&||check_stamp(stamp))?;
        check_stamp(stamp)?;
        Ok(result)
    }).await
}
#[tauri::command]
fn save_p4_analysis(window:tauri::WebviewWindow,state:State<'_>,runtime:tauri::State<'_,Arc<healthdesk::P4AnalysisRuntime>>,token:String,task_id:String)->healthdesk::CommandResult<i64>{
    guarded("save_p4_analysis",||{
        require_p4_analysis_transport(&window)?;
        let stamp=session_stamp()?;
        let probes=window.app_handle().state::<healthdesk::P4ProbeRuntime>();
        let reference=window.app_handle().state::<medical_reference_commands::ReferenceState>();
        let mut a=vault(&state)?;
        let seq=runtime.save_analysis(&mut a,probes.inner(),&token,&task_id,&||reference.analysis_reference_live_stamp(),&||check_stamp(stamp))?;
        a.validate_member(&token)?;
        check_stamp(stamp)?;
        Ok(seq)
    })
}
#[tauri::command]
fn delete_p4_analysis(window:tauri::WebviewWindow,state:State<'_>,runtime:tauri::State<'_,Arc<healthdesk::P4AnalysisRuntime>>,token:String,seq:i64,delete_ticket:String)->healthdesk::CommandResult<()>{
    guarded("delete_p4_analysis",||{
        require_p4_analysis_transport(&window)?;
        let stamp=session_stamp()?;
        let mut a=vault(&state)?;
        runtime.delete_analysis(&mut a,&token,seq,&delete_ticket,&||check_stamp(stamp))?;
        a.validate_member(&token)?;
        check_stamp(stamp)
    })
}
#[tauri::command]
fn p4_analysis_history(window:tauri::WebviewWindow,state:State<'_>,runtime:tauri::State<'_,Arc<healthdesk::P4AnalysisRuntime>>,token:String,before:i64)->healthdesk::CommandResult<serde_json::Value>{
    guarded("p4_analysis_history",||{
        require_p4_analysis_transport(&window)?;
        let stamp=session_stamp()?;
        let mut a=vault(&state)?;
        let list=runtime.analysis_history(&mut a,&token,before)?;
        check_stamp(stamp)?;
        Ok(list)
    })
}
#[tauri::command]
fn p4_analysis_detail(window:tauri::WebviewWindow,state:State<'_>,runtime:tauri::State<'_,Arc<healthdesk::P4AnalysisRuntime>>,token:String,seq:i64,nonce:Option<String>)->healthdesk::CommandResult<serde_json::Value>{
    guarded("p4_analysis_detail",||{
        require_p4_analysis_transport(&window)?;
        let stamp=session_stamp()?;
        let mut a=vault(&state)?;
        a.validate_member(&token)?;
        let reference=window.app_handle().state::<medical_reference_commands::ReferenceState>();
        let validated=reference.analysis_reference_stamp().ok();
        let active_reference=|| {
            let live=reference.analysis_reference_live_stamp()?;
            if validated!=Some(live) {return Err(healthdesk::error_codes::REFERENCE_UPDATE_STALE);}
            Ok(live)
        };
        runtime.analysis_detail(&mut a,&token,seq,nonce,&active_reference,&||check_stamp(stamp))
    })
}
#[tauri::command]
fn cancel_p4_analysis_send(window:tauri::WebviewWindow,state:State<'_>,runtime:tauri::State<'_,Arc<healthdesk::P4AnalysisRuntime>>,token:String,task_id:String)->healthdesk::CommandResult<()>{
    guarded("cancel_p4_analysis_send",||{
        require_p4_analysis_transport(&window)?;
        drop(vault(&state)?);
        runtime.cancel(state.inner(),&token,&task_id)
    })
}
// R3 candidate UI never accepts a peer credential or arbitrary network request.
#[tauri::command]
fn device_candidate_enabled()->bool { cfg!(feature="mobile-r3-candidate") }
#[cfg(feature="mobile-r3-candidate")]
fn require_device_candidate()->Result<()>{
    if device_candidate_enabled(){Ok(())}else{Err(ec::DEVICE_CANDIDATE_DISABLED)}
}
#[cfg(feature="mobile-r3-candidate")]
#[tauri::command]
fn device_registry(state:State<'_>,token:String)->healthdesk::CommandResult<healthdesk::DeviceRegistry>{
    guarded("device_registry",||{require_device_candidate()?;vault(&state)?.device_registry(&token)})
}
#[cfg(feature="mobile-r3-candidate")]
#[tauri::command]
fn device_pair_begin(state:State<'_>,token:String,scope:healthdesk::DeviceScopeInput)->healthdesk::CommandResult<healthdesk::PairOffer>{
    guarded("device_pair_begin",||{require_device_candidate()?;vault(&state)?.device_pair_begin(&token,scope)})
}
#[cfg(feature="mobile-r3-candidate")]
#[tauri::command]
fn device_pair_approve(state:State<'_>,token:String,pairing_id:String,peer_fingerprint:String)->healthdesk::CommandResult<()>{
    guarded("device_pair_approve",||{require_device_candidate()?;vault(&state)?.device_pair_approve(&token,&pairing_id,&peer_fingerprint)})
}
#[cfg(feature="mobile-r3-candidate")]
#[tauri::command]
fn device_pair_cancel(state:State<'_>,token:String,expected_id:String)->healthdesk::CommandResult<()>{
    guarded("device_pair_cancel",||{require_device_candidate()?;vault(&state)?.device_pair_cancel(&token,&expected_id)})
}
#[cfg(feature="mobile-r3-candidate")]
#[tauri::command]
fn device_binding_change(state:State<'_>,token:String,binding_id:String,expected_generation:u32,action:String)->healthdesk::CommandResult<healthdesk::DeviceRegistry>{
    guarded("device_binding_change",||{require_device_candidate()?;vault(&state)?.device_binding_change(&token,&binding_id,expected_generation,&action)})
}
#[cfg(feature="mobile-r3-candidate")]
#[tauri::command]
async fn r3_local_receipt(state:State<'_>,token:String,query:healthdesk::ReceiptCheck)->healthdesk::CommandResult<Option<healthdesk::IngestReceipt>>{
    guarded_async("r3_local_receipt",async move{require_device_candidate()?;vault(&state)?.r3_local_receipt(&token,query)}).await
}
#[cfg(feature="mobile-r3-candidate")]
#[tauri::command]
fn r3_inbox_list(state:State<'_>,token:String)->healthdesk::CommandResult<Vec<healthdesk::R3PendingRow>>{
    guarded("r3_inbox_list",||{require_device_candidate()?;vault(&state)?.r3_inbox_list(&token)})
}
#[cfg(feature="mobile-r3-candidate")]
#[tauri::command]
fn r3_inbox_review(state:State<'_>,token:String,pending_id:String)->healthdesk::CommandResult<healthdesk::R3PendingReview>{
    guarded("r3_inbox_review",||{require_device_candidate()?;vault(&state)?.r3_inbox_review(&token,&pending_id)})
}
#[cfg(feature="mobile-r3-candidate")]
#[tauri::command]
async fn r3_inbox_confirm(state:State<'_>,token:String,pending_id:String,ticket:String)->healthdesk::CommandResult<healthdesk::R3Reply>{
    guarded_async("r3_inbox_confirm",async move{require_device_candidate()?;vault(&state)?.r3_inbox_confirm(&token,&pending_id,&ticket)}).await
}
#[cfg(feature="mobile-r3-candidate")]
#[tauri::command]
fn r3_inbox_reject(state:State<'_>,token:String,pending_id:String)->healthdesk::CommandResult<()>{
    guarded("r3_inbox_reject",||{require_device_candidate()?;vault(&state)?.r3_inbox_reject(&token,&pending_id)})
}
#[cfg(feature="mobile-r3-candidate")]
#[tauri::command]
fn r3_inbox_cancel(state:State<'_>,token:String,pending_id:String,ticket:String)->healthdesk::CommandResult<()>{
    guarded("r3_inbox_cancel",||{require_device_candidate()?;vault(&state)?.r3_inbox_cancel(&token,&pending_id,&ticket)})
}
#[tauri::command]
async fn dose_sharing(state:State<'_>,token:String,records:bool)->healthdesk::CommandResult<healthdesk::DoseSharing>{
    guarded_async("dose_sharing",async move{vault(&state)?.dose_sharing(&token,records)}).await
}
#[tauri::command]
fn set_dose_sharing(state:State<'_>,token:String,enabled:bool,expected:u32)->healthdesk::CommandResult<()>{
    guarded("set_dose_sharing",||vault(&state)?.set_dose_sharing(&token,enabled,expected))
}
#[tauri::command]
fn cabinet_links(state:State<'_>,token:String)->healthdesk::CommandResult<healthdesk::CabinetLinks>{
    guarded("cabinet_links",||vault(&state)?.cabinet_links(&token))
}
#[tauri::command]
async fn save_cabinet_link(state:State<'_>,token:String,change:healthdesk::CabinetLinkChange)->healthdesk::CommandResult<healthdesk::CabinetLinks>{
    guarded_async("save_cabinet_link",async move{vault(&state)?.save_cabinet_link(&token,change)}).await
}
#[tauri::command]
async fn save_medication(
    state: State<'_>,
    token: String,
    change: MedicationChange,
) -> healthdesk::CommandResult<Vec<MedicationEvent>>{
    guarded_async("save_medication", async move {
    vault(&state)?.current()?.save_medication(&token, change)

    }).await
}
#[tauri::command]
fn read_alerts(state:State<'_>,token:String)-> healthdesk::CommandResult<healthdesk::Alerts>{
    guarded("read_alerts", || -> Result<healthdesk::Alerts> {
 vault(&state)?.current()?.read_alerts(&token)

    })
}
#[derive(serde::Serialize)]
#[serde(rename_all="camelCase")]
struct SavedAlerts{settings:healthdesk::Alerts,reminders_synced:bool}
#[tauri::command]
fn save_alerts(state:State<'_>,token:String,value:healthdesk::Alerts)-> healthdesk::CommandResult<SavedAlerts>{
    guarded("save_alerts", || -> Result<SavedAlerts> {
 let mut accounts=vault(&state)?;
 let vault=accounts.current()?;
 let before=vault.read_alerts(&token)?;
 let scheduler=desktop_alert::SettingsUpdate::begin()?;
 let saved=vault.save_alerts(&token,value)?;
 if before.clock!=saved.clock{scheduler.cancel_follow_snoozes();}
 let synced=rebuild_reminders(&mut accounts,&token,&saved,&scheduler).is_ok();
 Ok(SavedAlerts{settings:saved,reminders_synced:synced})

    })
}
#[tauri::command]
fn arm_alerts(state:State<'_>,token:String,version:u32)-> healthdesk::CommandResult<()>{
    guarded("arm_alerts", || -> Result<()> {
 let mut accounts=vault(&state)?;
 let settings=accounts.current()?.read_alerts(&token)?;
 if settings.version!=version{return Err(ec::RECORD_REVISION_CONFLICT);}
 sync_reminders(&mut accounts,&token)

    })
}
fn dose_pending()->Vec<(String,chrono::NaiveDate)>{
 desktop_alert::pending().into_iter().filter(|p|p.kind=="medication").filter_map(|p|p.local_day.map(|day|(p.key,day))).collect()
}
#[tauri::command]
fn dose_labels(state:State<'_>,token:String)-> healthdesk::CommandResult<std::collections::HashMap<String,String>>{
    guarded("dose_labels", || -> Result<std::collections::HashMap<String,String>> {
 vault(&state)?.current()?.dose_labels_on(&token,&dose_pending())

    })
}
#[tauri::command]
fn pending_alerts(state:State<'_>,token:String)-> healthdesk::CommandResult<Vec<desktop_alert::PendingReminder>>{
    guarded("pending_alerts", || -> Result<Vec<desktop_alert::PendingReminder>> {
 let mut accounts=vault(&state)?;
 accounts.current()?.read_alerts(&token)?;
 Ok(desktop_alert::pending())

    })
}
#[tauri::command]
fn locked_alert_status()->bool{desktop_alert::locked_has_reminders()}
#[tauri::command]
fn reminder_agenda(state:State<'_>,token:String)-> healthdesk::CommandResult<Vec<AgendaItem>>{
    guarded("reminder_agenda", || -> Result<Vec<AgendaItem>> {
 let mut accounts=vault(&state)?;
 let member=accounts.current()?;
 let settings=member.read_alerts(&token)?;
 if !settings.enabled||!(settings.follow||settings.medication||settings.routine){return Ok(vec![])}
 let items=desktop_alert::agenda_items()?;
 let sources=member.reminder_sources(&token)?;
 let delivered=member.delivered_reminder_sources(&token,&delivered_queries(&items))?;
 Ok(items.into_iter().filter_map(|item|{
  let source=desktop_alert::resolve_agenda_source(&item,&sources,&delivered)?;
  Some(AgendaItem{item,source})
 }).collect())

    })
}
#[derive(serde::Serialize)]
struct AgendaItem{
 #[serde(flatten)]
 item:desktop_alert::PendingReminder,
 source:String
}
#[tauri::command]
fn reminder_target(state:State<'_>,token:String,key:String)-> healthdesk::CommandResult<String>{
    guarded("reminder_target", || -> Result<String> {
 let mut accounts=vault(&state)?;
 let item=desktop_alert::pending().into_iter().chain(desktop_alert::scheduled()?).find(|p|p.key==key).ok_or(ec::RECORD_STATE_CONFLICT)?;
 accounts.current()?.reminder_target_on(&token,&key,item.at,&item.kind,item.local_day)

    })
}
#[tauri::command]
fn acknowledge_batch(state:State<'_>,token:String,keys:Vec<String>)-> healthdesk::CommandResult<()>{
    guarded("acknowledge_batch", || -> Result<()> {
 let mut accounts=vault(&state)?;
 accounts.current()?.read_alerts(&token)?;
 desktop_alert::acknowledge_batch(&keys)

    })
}
#[tauri::command]
fn snooze_alert(state:State<'_>,token:String,key:String,minutes:u32)-> healthdesk::CommandResult<i64>{
    guarded("snooze_alert", || -> Result<i64> {
 let mut accounts=vault(&state)?;
 accounts.current()?.read_alerts(&token)?;
 desktop_alert::snooze(&key,minutes)

    })
}
#[tauri::command]
fn acknowledge_alert(state:State<'_>,token:String,key:String)-> healthdesk::CommandResult<()>{
    guarded("acknowledge_alert", || -> Result<()> {
 let mut accounts=vault(&state)?;
 accounts.current()?.read_alerts(&token)?;
 desktop_alert::acknowledge(&key);
 Ok(())

    })
}
#[tauri::command]
fn alert_language(english:bool){desktop_alert::set_language(english);}
#[tauri::command]
fn preview_alert()-> healthdesk::CommandResult<()>{
    healthdesk::command_result("preview_alert", (|| -> Result<()> {desktop_alert::preview()
    })())
}
#[tauri::command]
async fn sync_alerts(state:State<'_>,token:String,only_pending:Option<bool>)-> healthdesk::CommandResult<()>{
    guarded_async("sync_alerts", async move {
    let mut accounts=vault(&state)?;
    // Under the same account lock as manual sync: a delayed automatic
    // request cannot rebuild (or pause) a queue another action recovered.
    if only_pending==Some(true)&&!desktop_alert::needs_rebuild()?{return Ok(())}
    sync_reminders(&mut accounts,&token)

    }).await
}
#[tauri::command]
async fn retime_alerts(state:State<'_>,token:String)-> healthdesk::CommandResult<()>{
    guarded_async("retime_alerts", async move {
    let mut accounts=vault(&state)?;
    let settings=match accounts.current().and_then(|member|member.read_alerts(&token)){
        Ok(settings)=>settings,
        Err(error)=>{
            // Expiry can transition the account to a same-profile lock during this call.
            // Do not let a stale renderer token pause a different unlocked profile.
            if accounts.is_locked_profile()||error!=healthdesk::error_codes::SESSION_LOCKED{desktop_alert::pause_for_clock_change();}
            return Err(error);
        }
    };
    let scheduler=desktop_alert::SettingsUpdate::begin()?;
    desktop_alert::pause_for_clock_change();
    rebuild_reminders(&mut accounts,&token,&settings,&scheduler)

    }).await
}
#[tauri::command]
fn suspend_alerts(state:State<'_>)-> healthdesk::CommandResult<()>{
    healthdesk::command_result("suspend_alerts", (|| -> Result<()> {
    let accounts=vault(&state)?;
    if accounts.is_locked_profile(){desktop_alert::pause_for_clock_change();}
    Ok(())

    })())
}
// First-party service discovery is local-only; actual requests remain unavailable.
// These deny-only command shapes deliberately cannot reach a synthetic grant,
// old provider transport, or member archive. The real owner is integrated only
// for revocation/cleanup pending signed service and shared error-code review.
#[tauri::command]
fn p4_weather_service_capabilities(window:tauri::WebviewWindow)->healthdesk::WeatherServiceCapabilities{
    P4_WEATHER_SERVICE.capabilities(window.label()==MAIN_WINDOW)
}
fn require_weather_service_window(window:&tauri::WebviewWindow)->Result<()>{
    if window.label()!=MAIN_WINDOW{return Err(ec::APP_WINDOW_UNAVAILABLE);}
    Ok(())
}
#[tauri::command]
fn p4_weather_service_prepare(window:tauri::WebviewWindow,state:State<'_>,token:String,request:healthdesk::ServiceSelection)->healthdesk::CommandResult<()>{
    guarded("p4_weather_service_prepare",||{
        require_weather_service_window(&window)?;
        let mut accounts=vault(&state)?;
        let authority=accounts.capture_member(&token)?;
        let guard=accounts.current()?.operation_guard(&token)?;
        accounts.revalidate_member(&authority)?;
        P4_WEATHER_SERVICE.prepare(&guard,request)
    })
}
#[tauri::command]
fn p4_weather_service_start(window:tauri::WebviewWindow,state:State<'_>,token:String,request:healthdesk::ServiceStart)->healthdesk::CommandResult<()>{
    guarded("p4_weather_service_start",||{
        require_weather_service_window(&window)?;
        let mut accounts=vault(&state)?;
        let authority=accounts.capture_member(&token)?;
        let guard=accounts.current()?.operation_guard(&token)?;
        accounts.revalidate_member(&authority)?;
        P4_WEATHER_SERVICE.start(&guard,request)
    })
}
#[tauri::command]
fn p4_weather_service_cancel(window:tauri::WebviewWindow,state:State<'_>,token:String,request:healthdesk::ServiceCancel)->healthdesk::CommandResult<()>{
    guarded("p4_weather_service_cancel",||{
        require_weather_service_window(&window)?;
        let mut accounts=vault(&state)?;
        let authority=accounts.capture_member(&token)?;
        let guard=accounts.current()?.operation_guard(&token)?;
        accounts.revalidate_member(&authority)?;
        P4_WEATHER_SERVICE.cancel(&guard,request)
    })
}

// Old weather credential metadata only. The new migration actions cannot
// mint or execute real cleanup; the coordinated route cutover is separate.
#[tauri::command]
fn p4_weather_legacy_status(window:tauri::WebviewWindow,state:State<'_>,token:String)->healthdesk::CommandResult<healthdesk::LegacyStatus>{
    guarded("p4_weather_legacy_status",||{
        require_weather_service_window(&window)?;
        vault(&state)?.p4_weather_legacy_status(&token)
    })
}
#[tauri::command]
fn p4_weather_legacy_prepare(window:tauri::WebviewWindow,state:State<'_>,token:String,request:healthdesk::CleanupPrepare)->healthdesk::CommandResult<healthdesk::CleanupPreview>{
    guarded("p4_weather_legacy_prepare",||{
        require_weather_service_window(&window)?;
        vault(&state)?.p4_weather_legacy_prepare(&token,request)
    })
}
#[tauri::command]
fn p4_weather_legacy_confirm(window:tauri::WebviewWindow,state:State<'_>,token:String,request:healthdesk::CleanupConfirm)->healthdesk::CommandResult<healthdesk::CleanupOutcome>{
    guarded("p4_weather_legacy_confirm",||{
        require_weather_service_window(&window)?;
        vault(&state)?.p4_weather_legacy_confirm(&token,request)
    })
}
#[tauri::command]
fn p4_weather_legacy_cancel(window:tauri::WebviewWindow,state:State<'_>,token:String,request:healthdesk::CleanupCancel)->healthdesk::CommandResult<()>{
    guarded("p4_weather_legacy_cancel",||{
        require_weather_service_window(&window)?;
        vault(&state)?.p4_weather_legacy_cancel(&token,request)
    })
}


// Provider directory is a local preference, not a grant or a provider connection.
#[tauri::command]
fn p4_weather_providers_available(window:tauri::WebviewWindow)->bool {
    window.label() == MAIN_WINDOW && cfg!(all(debug_assertions, feature = "p4-weather-providers-candidate"))
}
#[cfg(all(debug_assertions, feature = "p4-weather-providers-candidate"))]
#[tauri::command]
fn p4_weather_providers(window:tauri::WebviewWindow,state:State<'_>,token:String,change:Option<healthdesk::P4WeatherProviderChange>)->healthdesk::CommandResult<healthdesk::P4WeatherProviders> {
    guarded("p4_weather_providers",||{
        require_p4_settings(&window)?;
        let changed=change.is_some();
        let mut accounts=vault(&state)?;
        let result=accounts.p4_weather_providers(&token,change)?;
        // The new durable choice and retirement of old scoped work are
        // serialized with prepare/start/delivery in the same Accounts lock.
        if changed { invalidate_forecast_live(); }
        drop(accounts);
        if changed { let _=window.emit("p4-probe-invalidated",()); }
        Ok(result)
    })
}

// Separate candidate: account/install-scoped local weather credential management.
// It does not activate a provider, grant a request, or return a Key.
#[tauri::command]
fn p4_weather_credentials_available(window:tauri::WebviewWindow)->bool {
    healthdesk::legacy_weather_access_available() && window.label() == MAIN_WINDOW && cfg!(all(windows,debug_assertions,feature="p4-weather-credentials-candidate"))
}
#[cfg(all(windows,debug_assertions,feature="p4-weather-credentials-candidate"))]
#[tauri::command]
fn p4_weather_credential(window:tauri::WebviewWindow,state:State<'_>,token:String,provider:healthdesk::WeatherCredentialProvider)->healthdesk::CommandResult<healthdesk::WeatherCredentialProfile>{
    guarded("p4_weather_credential",||{
        healthdesk::require_legacy_weather_access()?;require_p4_settings(&window)?;
        vault(&state)?.p4_weather_credential(&token,provider)
    })
}
#[cfg(all(windows,debug_assertions,feature="p4-weather-credentials-candidate"))]
#[tauri::command]
fn p4_save_weather_credential_host(window:tauri::WebviewWindow,state:State<'_>,token:String,provider:healthdesk::WeatherCredentialProvider,expected_revision:u64,host:String)->healthdesk::CommandResult<healthdesk::WeatherCredentialProfile>{
    guarded("p4_save_weather_credential_host",||{
        healthdesk::require_legacy_weather_access()?;require_p4_settings(&window)?;
        let mut accounts=vault(&state)?;
        let result=accounts.p4_save_weather_credential_host(&token,provider,expected_revision,&host)?;
        invalidate_forecast_live(); drop(accounts);
        let _=window.emit("p4-weather-credential-invalidated",());
        Ok(result)
    })
}
#[cfg(all(windows,debug_assertions,feature="p4-weather-credentials-candidate"))]
#[tauri::command]
fn p4_save_weather_credential_key(window:tauri::WebviewWindow,state:State<'_>,token:String,provider:healthdesk::WeatherCredentialProvider,expected_revision:u64,expected_key_revision:u64,key:String)->healthdesk::CommandResult<healthdesk::WeatherCredentialProfile>{
    // No Debug/error echoes, or URL containing the secret; native store owns this buffer.
    let secret=zeroize::Zeroizing::new(key.into_bytes());
    guarded("p4_save_weather_credential_key",||{
        healthdesk::require_legacy_weather_access()?;require_p4_settings(&window)?;
        let mut accounts=vault(&state)?;
        let result=accounts.p4_save_weather_credential_key(&token,provider,expected_revision,expected_key_revision,secret)?;
        invalidate_forecast_live(); drop(accounts);
        let _=window.emit("p4-weather-credential-invalidated",());
        Ok(result)
    })
}
#[cfg(all(windows,debug_assertions,feature="p4-weather-credentials-candidate"))]
#[tauri::command]
fn p4_revoke_weather_credential_key(window:tauri::WebviewWindow,state:State<'_>,token:String,provider:healthdesk::WeatherCredentialProvider,expected_revision:u64,expected_key_revision:u64)->healthdesk::CommandResult<healthdesk::WeatherCredentialProfile>{
    guarded("p4_revoke_weather_credential_key",||{
        healthdesk::require_legacy_weather_access()?;require_p4_settings(&window)?;
        let mut accounts=vault(&state)?;
        let result=accounts.p4_revoke_weather_credential_key(&token,provider,expected_revision,expected_key_revision)?;
        invalidate_forecast_live(); drop(accounts);
        let _=window.emit("p4-weather-credential-invalidated",());
        Ok(result)
    })
}

// Commercial first-hop authorization is separate from anonymous weather and AI.
#[tauri::command]
fn p4_commercial_weather_available(window:tauri::WebviewWindow)->bool {
    healthdesk::legacy_weather_access_available() && window.label()==MAIN_WINDOW && cfg!(all(windows,debug_assertions,any(feature="p4-weather-commercial-live-candidate",feature="p4-weatherapi-live-candidate")))
}
#[tauri::command]
fn p4_commercial_weather_products(window:tauri::WebviewWindow)->serde_json::Value {
    #[cfg(all(windows,debug_assertions,any(feature="p4-weather-commercial-live-candidate",feature="p4-weatherapi-live-candidate")))]
    if healthdesk::legacy_weather_access_available() && window.label()==MAIN_WINDOW { return healthdesk::P4CommercialWeather::products(); }
    let _=window;
    serde_json::json!({"qweather":[],"weatherapi":[]})
}
#[cfg(all(windows,debug_assertions,any(feature="p4-weather-commercial-live-candidate",feature="p4-weatherapi-live-candidate")))]
#[tauri::command]
fn p4_commercial_weather_quota_status(window:tauri::WebviewWindow,state:State<'_>,token:String)->healthdesk::CommandResult<serde_json::Value>{
    guarded("p4_commercial_weather_quota_status",||{
        healthdesk::require_legacy_weather_access()?;require_p4_settings(&window)?;let stamp=session_stamp()?;drop(vault(&state)?);
        P4_COMMERCIAL_WEATHER.quota_status(state.inner(),&token,&||check_stamp(stamp))
    })
}
#[cfg(all(windows,debug_assertions,any(feature="p4-weather-commercial-live-candidate",feature="p4-weatherapi-live-candidate")))]
#[tauri::command]
fn activate_p4_commercial_weather_quota(window:tauri::WebviewWindow,state:State<'_>,token:String,expected_revision:u64,expected_provider_revision:u64,confirmed:bool)->healthdesk::CommandResult<serde_json::Value>{
    guarded("activate_p4_commercial_weather_quota",||{
        healthdesk::require_legacy_weather_access()?;require_p4_settings(&window)?;let stamp=session_stamp()?;drop(vault(&state)?);
        P4_COMMERCIAL_WEATHER.activate(state.inner(),&token,expected_revision,expected_provider_revision,confirmed,&||check_stamp(stamp))
    })
}
#[cfg(all(windows,debug_assertions,any(feature="p4-weather-commercial-live-candidate",feature="p4-weatherapi-live-candidate")))]
#[tauri::command]
fn prepare_p4_commercial_weather(window:tauri::WebviewWindow,state:State<'_>,token:String,expected_revision:u64,expected_provider_revision:u64,product:Option<String>)->healthdesk::CommandResult<serde_json::Value>{
    guarded("prepare_p4_commercial_weather",||{
        healthdesk::require_legacy_weather_access()?;require_p4_settings(&window)?;let stamp=session_stamp()?;drop(vault(&state)?);
        P4_COMMERCIAL_WEATHER.prepare(state.inner(),&token,expected_revision,expected_provider_revision,product.as_deref(),&||check_stamp(stamp))
    })
}
#[cfg(all(windows,debug_assertions,any(feature="p4-weather-commercial-live-candidate",feature="p4-weatherapi-live-candidate")))]
#[tauri::command]
async fn start_p4_commercial_weather(window:tauri::WebviewWindow,state:State<'_>,token:String,ticket:String,confirmed:bool)->healthdesk::CommandResult<serde_json::Value>{
    guarded_async("start_p4_commercial_weather",async move{
        healthdesk::require_legacy_weather_access()?;require_p4_settings(&window)?;let stamp=session_stamp()?;drop(vault(&state)?);
        let app=window.app_handle().clone();let run_token=token.clone();let run_ticket=ticket.clone();
        let value=tauri::async_runtime::spawn_blocking(move||{
            check_stamp(stamp)?;let accounts=app.state::<Mutex<Accounts>>();
            P4_COMMERCIAL_WEATHER.start(accounts.inner(),&run_token,&run_ticket,confirmed,&||check_stamp(stamp))
        }).await.map_err(|_|ec::INTERNAL_UNAVAILABLE)??;
        check_stamp(stamp)?;drop(vault(&state)?);
        P4_COMMERCIAL_WEATHER.validate_delivery(state.inner(),&token,&ticket,&||check_stamp(stamp))?;
        Ok(value)
    }).await
}
#[cfg(all(windows,debug_assertions,any(feature="p4-weather-commercial-live-candidate",feature="p4-weatherapi-live-candidate")))]
#[tauri::command]
fn cancel_p4_commercial_weather(window:tauri::WebviewWindow,state:State<'_>,token:String,ticket:String)->healthdesk::CommandResult<()>{
    guarded("cancel_p4_commercial_weather",||{
        require_p4_settings(&window)?;let stamp=session_stamp()?;drop(vault(&state)?);
        P4_COMMERCIAL_WEATHER.cancel(state.inner(),&token,&ticket,&||check_stamp(stamp))
    })
}

// Public transient weather is opt-in debug only. Capability is a compile gate,
// not a network permission. No IPC can supply arbitrary geography or endpoint.
#[tauri::command]
fn p4_weather_live_available(window:tauri::WebviewWindow)->bool {
    healthdesk::legacy_weather_access_available() && window.label() == MAIN_WINDOW && cfg!(all(debug_assertions, feature = "p4-forecast-live-candidate"))
}
#[cfg(all(debug_assertions, feature = "p4-forecast-live-candidate"))]
#[tauri::command]
fn prepare_p4_weather_live(window:tauri::WebviewWindow,state:State<'_>,token:String,expected_revision:u64)->healthdesk::CommandResult<serde_json::Value> {
    guarded("prepare_p4_weather_live",||{
        healthdesk::require_legacy_weather_access()?;require_p4_settings(&window)?;
        let stamp=session_stamp()?;
        drop(vault(&state)?);
        P4_FORECAST_LIVE.prepare(state.inner(),&token,expected_revision,&||check_stamp(stamp))
    })
}
#[cfg(all(debug_assertions, feature = "p4-forecast-live-candidate"))]
#[tauri::command]
async fn start_p4_weather_live(window:tauri::WebviewWindow,state:State<'_>,token:String,ticket:String,confirmed:bool)->healthdesk::CommandResult<serde_json::Value> {
    guarded_async("start_p4_weather_live",async move{
        healthdesk::require_legacy_weather_access()?;require_p4_settings(&window)?;
        let stamp=session_stamp()?;
        drop(vault(&state)?);
        let app=window.app_handle().clone();
        let run_token=token.clone();
        let run_ticket=ticket.clone();
        let result=tauri::async_runtime::spawn_blocking(move||{
            check_stamp(stamp)?;
            let accounts=app.state::<Mutex<Accounts>>();
            P4_FORECAST_LIVE.start(accounts.inner(),&run_token,&run_ticket,confirmed,&||check_stamp(stamp))
        }).await.map_err(|_|ec::INTERNAL_UNAVAILABLE)??;
        check_stamp(stamp)?;
        drop(vault(&state)?);
        P4_FORECAST_LIVE.validate_delivery(state.inner(),&token,&ticket,&||check_stamp(stamp))?;
        Ok(result)
    }).await
}
#[cfg(all(debug_assertions, feature = "p4-forecast-live-candidate"))]
#[tauri::command]
fn cancel_p4_weather_live(window:tauri::WebviewWindow,state:State<'_>,token:String,ticket:String)->healthdesk::CommandResult<()> {
    guarded("cancel_p4_weather_live",||{
        require_p4_settings(&window)?;
        drop(vault(&state)?);
        P4_FORECAST_LIVE.cancel(state.inner(),&token,&ticket)
    })
}


// True OS location only in an explicitly enabled debug Windows candidate.
// No command accepts position coordinates or alters selected weather city.
#[tauri::command]
fn p4_location_available(window:tauri::WebviewWindow)->bool {
    window.label()==MAIN_WINDOW && cfg!(all(windows,debug_assertions,feature="p4-location-candidate"))
}
#[cfg(all(windows,debug_assertions,feature="p4-location-candidate"))]
#[tauri::command]
fn prepare_p4_location(window:tauri::WebviewWindow,state:State<'_>,token:String,expected_revision:u64)->healthdesk::CommandResult<healthdesk::P4LocationPreview>{
    guarded("prepare_p4_location",||{
        require_p4_settings(&window)?;
        let stamp=session_stamp()?;
        vault(&state)?.validate_member(&token)?;
        P4_LOCATION.prepare(state.inner(),&token,expected_revision,stamp,&||check_stamp(stamp))
    })
}
#[cfg(all(windows,debug_assertions,feature="p4-location-candidate"))]
#[tauri::command]
async fn start_p4_location(window:tauri::WebviewWindow,state:State<'_>,token:String,ticket:String,confirmed:bool)->healthdesk::CommandResult<healthdesk::P4LocationProposal>{
    guarded_async("start_p4_location",async move{
        require_p4_settings(&window)?;
        if !confirmed {return Err(ec::AI_PERMISSION_DENIED);}
        let stamp=session_stamp()?;
        vault(&state)?.validate_member(&token)?;
        let runtime=Arc::clone(&P4_LOCATION);
        let win=window.clone();let work_token=token.clone();let work_ticket=ticket.clone();
        let proposal=tauri::async_runtime::spawn_blocking(move||{
            let guard:Arc<dyn Fn()->Result<()>+Send+Sync>=Arc::new(move||check_stamp(stamp));
            runtime.run_windows(win,work_token,work_ticket,stamp,guard)
        }).await.map_err(|_|ec::INTERNAL_UNAVAILABLE)??;
        // Keep the native status-change watcher through this final check, and
        // do not use any current replacement settings for a stale proposal.
        let copy=proposal.clone();let runtime=Arc::clone(&P4_LOCATION);
        let work_token=token.clone();
        tauri::async_runtime::spawn_blocking(move||{
            let guard:Arc<dyn Fn()->Result<()>+Send+Sync>=Arc::new(move||check_stamp(stamp));
            runtime.finish_windows_delivery(window,work_token,ticket,stamp,copy,guard)
        }).await.map_err(|_|ec::INTERNAL_UNAVAILABLE)??;
        check_stamp(stamp)?;
        let mut accounts=vault(&state)?;
        accounts.validate_member(&token)?;
        // Read current device revision again just before IPC. Save remains
        // an explicit normal settings action, with its existing CAS.
        let current=accounts.p4_device_settings(&token,None)?;
        proposal.check_current(&current)?;
        Ok(proposal)
    }).await
}
#[cfg(all(windows,debug_assertions,feature="p4-location-candidate"))]
#[tauri::command]
fn cancel_p4_location(window:tauri::WebviewWindow,state:State<'_>,token:String,ticket:String)->healthdesk::CommandResult<()> {
    guarded("cancel_p4_location",||{
        require_p4_settings(&window)?;
        let stamp=session_stamp()?;
        drop(vault(&state)?);
        P4_LOCATION.cancel(state.inner(),&token,&ticket,stamp)
    })
}

// Public transient air quality is opt-in debug only. Capability is a compile gate,
// not a network permission. No IPC can supply arbitrary geography or endpoint.
#[tauri::command]
fn p4_air_live_available(window:tauri::WebviewWindow)->bool {
    healthdesk::legacy_weather_access_available() && window.label() == MAIN_WINDOW && cfg!(all(debug_assertions, feature = "p4-air-live-candidate"))
}
#[cfg(all(debug_assertions, feature = "p4-air-live-candidate"))]
#[tauri::command]
fn prepare_p4_air_live(window:tauri::WebviewWindow,state:State<'_>,token:String,expected_revision:u64)->healthdesk::CommandResult<serde_json::Value> {
    guarded("prepare_p4_air_live",||{
        healthdesk::require_legacy_weather_access()?;require_p4_settings(&window)?;
        let stamp=session_stamp()?;
        drop(vault(&state)?);
        P4_AIR_LIVE.prepare(state.inner(),&token,expected_revision,&||check_stamp(stamp))
    })
}
#[cfg(all(debug_assertions, feature = "p4-air-live-candidate"))]
#[tauri::command]
async fn start_p4_air_live(window:tauri::WebviewWindow,state:State<'_>,token:String,ticket:String,confirmed:bool)->healthdesk::CommandResult<serde_json::Value> {
    guarded_async("start_p4_air_live",async move{
        healthdesk::require_legacy_weather_access()?;require_p4_settings(&window)?;
        let stamp=session_stamp()?;
        drop(vault(&state)?);
        let app=window.app_handle().clone();
        let run_token=token.clone();
        let run_ticket=ticket.clone();
        let result=tauri::async_runtime::spawn_blocking(move||{
            check_stamp(stamp)?;
            let accounts=app.state::<Mutex<Accounts>>();
            P4_AIR_LIVE.start(accounts.inner(),&run_token,&run_ticket,confirmed,&||check_stamp(stamp))
        }).await.map_err(|_|ec::INTERNAL_UNAVAILABLE)??;
        check_stamp(stamp)?;
        drop(vault(&state)?);
        P4_AIR_LIVE.validate_delivery(state.inner(),&token,&ticket,&||check_stamp(stamp))?;
        Ok(result)
    }).await
}
#[cfg(all(debug_assertions, feature = "p4-air-live-candidate"))]
#[tauri::command]
fn cancel_p4_air_live(window:tauri::WebviewWindow,state:State<'_>,token:String,ticket:String)->healthdesk::CommandResult<()> {
    guarded("cancel_p4_air_live",||{
        require_p4_settings(&window)?;
        drop(vault(&state)?);
        P4_AIR_LIVE.cancel(state.inner(),&token,&ticket)
    })
}

#[cfg(all(debug_assertions, feature = "p4-forecast-smoke"))]
#[tauri::command]
fn p4_forecast_smoke(window: tauri::WebviewWindow, state: State<'_>, token: String)
    -> healthdesk::CommandResult<serde_json::Value>
{
    guarded("p4_forecast_smoke", || {
        require_p4_settings(&window)?;
        vault(&state)?.p4_forecast_smoke(&token)
    })
}

#[cfg(all(debug_assertions, feature = "p4-forecast-live-candidate", feature = "p4-forecast-smoke"))]
compile_error!("Build live weather and synthetic weather smoke separately");

fn main() {
    // GAP-01 batch 1: explicit isolated data root for release smoke runs.
    // Parse and validate before Tauri exists; any failure exits without
    // touching the daily root or profile. No argument means daily behavior.
    let isolated=match session_runtime::parse_isolated_root_arg(std::env::args_os().skip(1)){
        Ok(None)=>None,
        Ok(Some(path))=>match session_runtime::validate_isolated_root(&path,&std::env::temp_dir()){
            Ok(value)=>Some(value),
            Err(_)=>{eprintln!("HealthDesk isolated data root rejected.");std::process::exit(1);}
        },
        Err(_)=>{eprintln!("HealthDesk isolated data root rejected.");std::process::exit(1);}
    };
    #[allow(unused_mut)]
    let mut isolated_lease=None;
    if let Some(iso)=&isolated{
        match session_runtime::RootLease::acquire(&iso.root){
            Ok(lease)=>isolated_lease=Some(lease),
            Err(_)=>{eprintln!("HealthDesk isolated data root is already in use.");std::process::exit(1);}
        }
        // Pin the WebView2 profile inside the isolated root, ignoring any
        // inherited override, before Tauri/WinRT workers exist.
        std::env::set_var("WEBVIEW2_USER_DATA_FOLDER",&iso.profile);
        eprintln!("HealthDesk isolated smoke mode: data root is isolated from the daily profile.");
    }
    // Invalid opt-ins must exit BEFORE Tauri constructs a window or browser
    // environment. Checking only in .setup can already touch a daily profile.
    #[cfg(all(windows,debug_assertions,any(feature="p4-weather-commercial-live-candidate",feature="p4-weatherapi-live-candidate",feature="p4-location-candidate",feature="p4-w12-history-candidate")))]
    if isolated.is_some(){eprintln!("HealthDesk isolated mode cannot combine with debug candidates.");std::process::exit(1);}
    #[cfg(all(windows,debug_assertions,any(feature="p4-weather-commercial-live-candidate",feature="p4-weatherapi-live-candidate",feature="p4-location-candidate",feature="p4-w12-history-candidate")))]
    let (candidate_paths,candidate_lease)=match (||->std::io::Result<_>{
        let id=std::env::var("HEALTHDESK_TEST_ID").ok();
        #[cfg(any(feature="p4-weather-commercial-live-candidate",feature="p4-weatherapi-live-candidate"))]
        session_runtime::commercial_candidate_gate(id.as_deref(),std::env::var("HEALTHDESK_COMMERCIAL_WEATHER_CANDIDATE").ok().as_deref())?;
        #[cfg(feature="p4-location-candidate")]
        session_runtime::location_candidate_gate(id.as_deref(),std::env::var("HEALTHDESK_LOCATION_CANDIDATE").ok().as_deref())?;
        #[cfg(feature="p4-w12-history-candidate")]
        session_runtime::w12_candidate_gate(id.as_deref(),std::env::var("HEALTHDESK_W12_CANDIDATE").ok().as_deref())?;
        let id=id.ok_or_else(||std::io::Error::other("Weather candidate requires an isolated debug run"))?;
        let daily=session_runtime::windows_daily_data_root()?;
        let override_path=std::env::var_os("WEBVIEW2_USER_DATA_FOLDER").map(std::path::PathBuf::from);
        let paths=session_runtime::weather_candidate_paths(&std::env::temp_dir(),&daily,&id,override_path.as_deref())?;
        // Claim the same root before opening its separate browser profile.
        let lease=session_runtime::RootLease::acquire(&paths.root)?;
        // Microsoft WebView2 permits an environment override over the API
        // user-data folder. Pin it to the verified directory before any
        // Tauri/WinRT worker exists; never inherit arbitrary override paths.
        std::env::set_var("WEBVIEW2_USER_DATA_FOLDER",&paths.profile);
        Ok((paths,lease))
    })(){
        Ok(value)=>value,
        Err(_)=>{eprintln!("HealthDesk weather candidate requires an isolated debug run.");std::process::exit(1);}
    };
    let context=tauri::generate_context!();
    #[cfg(all(windows,debug_assertions,any(feature="p4-weather-commercial-live-candidate",feature="p4-weatherapi-live-candidate",feature="p4-location-candidate",feature="p4-w12-history-candidate")))]
    let context={
        let mut context=context;
        let windows=&mut context.config_mut().app.windows;
        if windows.len()!=1||windows[0].label!=MAIN_WINDOW{std::process::exit(1);}
        // WindowConfig paths are relative. Suppress config auto-creation and
        // use the documented absolute-path WebviewWindowBuilder in setup.
        windows[0].create=false;
        windows[0].visible=false;
        windows[0].data_directory=None;
        context
    };
    let context=if isolated.is_some(){
        let mut context=context;
        let windows=&mut context.config_mut().app.windows;
        if windows.len()!=1||windows[0].label!=MAIN_WINDOW{std::process::exit(1);}
        windows[0].create=false;
        windows[0].visible=false;
        windows[0].data_directory=None;
        context
    }else{context};
    let builder = tauri::Builder::default();
    // Isolated smoke runs never load the updater plugin or its network path.
    #[cfg(all(windows, feature = "app-updater"))]
    let builder = if isolated.is_none(){builder.plugin(tauri_plugin_updater::Builder::new().build())}else{builder};
    builder
        .setup(move |app| {
            // HEALTHDESK_TEST_ID stays debug-only and is ignored entirely in
            // isolated mode; it never selects a root in a release build.
            let test_id = if isolated.is_some(){None}else{std::env::var("HEALTHDESK_TEST_ID").ok().filter(|s| {
                cfg!(debug_assertions) && s.len() == 32 && s.bytes().all(|b| b.is_ascii_hexdigit())
            })};
            // A commercial candidate must never mutate the daily installation identity or Key.
            #[cfg(all(windows,debug_assertions,any(feature="p4-weather-commercial-live-candidate",feature="p4-weatherapi-live-candidate")))]
            session_runtime::commercial_candidate_gate(test_id.as_deref(),std::env::var("HEALTHDESK_COMMERCIAL_WEATHER_CANDIDATE").ok().as_deref())?;
            // A location-only candidate must likewise avoid the daily root.
            // Combined builds require both independent opt-in flags.
            #[cfg(all(windows,debug_assertions,feature="p4-location-candidate"))]
            session_runtime::location_candidate_gate(test_id.as_deref(),std::env::var("HEALTHDESK_LOCATION_CANDIDATE").ok().as_deref())?;
            // A smoke executable must never fall back to the daily data root.
            #[cfg(feature = "p4-forecast-smoke")]
            if test_id.is_none() || std::env::var("HEALTHDESK_SMOKE_MODE").as_deref() != Ok("p4-forecast-smoke") {
                return Err(std::io::Error::other("Forecast smoke requires an isolated debug run").into());
            }
            #[cfg(all(windows,debug_assertions,any(feature="p4-weather-commercial-live-candidate",feature="p4-weatherapi-live-candidate",feature="p4-location-candidate",feature="p4-w12-history-candidate")))]
            let window={
                // Also reject overlap with the config-specific app root in
                // case the runner built this candidate with another identifier.
                let configured=app.path().app_local_data_dir()?;
                session_runtime::commercial_candidate_root(&candidate_paths.root,&configured)?;
                session_runtime::commercial_candidate_root(&candidate_paths.profile,&configured)?;
                let config=&app.config().app.windows[0];
                tauri::WebviewWindowBuilder::from_config(app.handle(),config)?
                    .data_directory(candidate_paths.profile.clone()).build()?
            };
            #[cfg(not(all(windows,debug_assertions,any(feature="p4-weather-commercial-live-candidate",feature="p4-weatherapi-live-candidate",feature="p4-location-candidate",feature="p4-w12-history-candidate"))))]
            let window=if let Some(iso)=&isolated{
                session_runtime::isolated_root_not_daily(&iso.root,&app.path().app_local_data_dir()?)?;
                session_runtime::isolated_root_not_daily(&iso.profile,&app.path().app_local_data_dir()?)?;
                let config=&app.config().app.windows[0];
                tauri::WebviewWindowBuilder::from_config(app.handle(),config)?
                    .data_directory(iso.profile.clone())
                    .title("HealthDesk · 隔离冒烟").build()?
            }else{
                app.get_webview_window(MAIN_WINDOW).ok_or(ec::APP_WINDOW_UNAVAILABLE)?
            };
            #[cfg(windows)]
            {
                use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Settings4;
                use windows_core::Interface;
                let handle = app.handle().clone();
                window.with_webview(move |view| {
                    // Apply before the hidden window is shown. HTML autocomplete alone
                    // does not prevent WebView2 from persisting health form values.
                    let result = unsafe {
                        view.controller().CoreWebView2()
                            .and_then(|web| web.Settings())
                            .and_then(|settings| settings.cast::<ICoreWebView2Settings4>())
                            .and_then(|settings| {
                                settings.SetIsGeneralAutofillEnabled(false)?;
                                settings.SetIsPasswordAutosaveEnabled(false)
                            })
                    };
                    if result.is_err() {
                        handle.exit(1);
                    }
                })?;
            }
            #[cfg(all(windows, feature = "app-updater"))]
            if isolated.is_none(){app_update::validate_identity(app.handle())?;}
            let root=if let Some(iso)=&isolated{
                iso.root.clone()
            }else if let Some(id)=&test_id {
                std::env::temp_dir().join(format!("healthdesk-e2e-{id}"))
            } else { app.path().app_local_data_dir()? };
            #[cfg(all(windows,debug_assertions,any(feature="p4-weather-commercial-live-candidate",feature="p4-weatherapi-live-candidate")))]
            let root=session_runtime::commercial_candidate_root(&root,&app.path().app_local_data_dir()?)?;
            #[cfg(all(windows,debug_assertions,feature="p4-location-candidate"))]
            let root=session_runtime::location_candidate_root(&root,&app.path().app_local_data_dir()?)?;
            #[cfg(all(windows,debug_assertions,feature="p4-w12-history-candidate"))]
            let root=session_runtime::commercial_candidate_root(&root,&app.path().app_local_data_dir()?)?;
            // Claim the root before initializing accounts, starting Shell callbacks, or displaying UI.
            #[cfg(all(windows,debug_assertions,any(feature="p4-weather-commercial-live-candidate",feature="p4-weatherapi-live-candidate",feature="p4-location-candidate",feature="p4-w12-history-candidate")))]
            let lease={
                if root!=candidate_paths.root{return Err(std::io::Error::other("Weather candidate root changed").into());}
                candidate_lease
            };
            #[cfg(not(all(windows,debug_assertions,any(feature="p4-weather-commercial-live-candidate",feature="p4-weatherapi-live-candidate",feature="p4-location-candidate",feature="p4-w12-history-candidate"))))]
            let lease=match isolated_lease.take(){
                Some(lease)=>lease,
                None=>session_runtime::RootLease::acquire(&root).map_err(|_|{
                    if test_id.is_none(){desktop_alert::report_instance_unavailable();}
                    std::io::Error::other("HealthDesk cannot open this data root exclusively.")
                })?,
            };
            app.manage(lease);
            #[cfg(all(windows,debug_assertions,feature="p4-w12-history-candidate"))]
            healthdesk::WeatherHistoryOwner::initialize_isolated(&root).map_err(std::io::Error::other)?;
            let close_policy=Arc::new(healthdesk::DesktopClosePolicy::new(&root));
            app.manage(close_policy.clone());
            #[cfg(all(windows, feature = "app-updater"))]
            app.manage(if isolated.is_some(){
                app_update::isolated_root(&root)?
            }else{
                app_update::candidate_root(app.handle(), &root)?
            });
            app.manage(Mutex::new(Accounts::new_with_barrier(root.clone(),BARRIER.clone()).map_err(std::io::Error::other)?));
            app.manage(healthdesk::P4ProbeRuntime::default());
            app.manage(Arc::clone(&P4_ANALYSIS_PREVIEWS));
            app.manage(Arc::clone(&P4_ANALYSIS_RUNTIME));
            desktop_alert::install(window.clone(),test_id.is_some()||isolated.is_some())?;
            desktop_alert::watch_lock(&window)?;
            let smoke_mode = std::env::var("HEALTHDESK_SMOKE_MODE").ok();
            let preview = test_id.is_some() && matches!(smoke_mode.as_deref(),Some("private-space"|"private-v15"));
            let preview_v15 = preview && smoke_mode.as_deref()==Some("private-v15");
            app.manage(private_preview::Preview::new(preview,preview_v15));
            let show=tauri::menu::MenuItem::with_id(app,"tray-show","打开 HealthDesk",true,None::<&str>)?;
            let quit=tauri::menu::MenuItem::with_id(app,"tray-quit","退出 HealthDesk",true,None::<&str>)?;
            let menu=tauri::menu::Menu::with_items(app,&[&show,&quit])?;
            tauri::tray::TrayIconBuilder::with_id("healthdesk")
                .icon(app.default_window_icon().cloned().ok_or(ec::APP_ICON_MISSING)?)
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app,event| match event.id().as_ref(){
                    "tray-show"=>{if let Some(w)=app.get_webview_window("main"){let _=w.unminimize();let _=w.show();let _=w.set_focus();}}
                    "tray-quit"=>{
                        OS.inhibit(0); BARRIER.invalidate(); private_preview::interrupt_all();
                        let _=P4_WEATHER_SERVICE.invalidate();
                        desktop_alert::invalidate(); app.exit(0);
                    }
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
                    if close_policy.should_hide(desktop_alert::is_enabled()){
                        api.prevent_close();
                        desktop_alert::request_lock(&hide_window,0);
                        let _=hide_window.hide();
                    } else {
                        OS.inhibit(0); BARRIER.invalidate(); private_preview::interrupt_all(); let _=P4_WEATHER_SERVICE.invalidate(); desktop_alert::invalidate();
                    }
                }
            });
            window_chrome::prepare_hidden_auth(&window);
            if test_id.is_none(){window.show()?;}
            #[cfg(all(windows,debug_assertions,any(feature="p4-weather-commercial-live-candidate",feature="p4-weatherapi-live-candidate")))]
            if std::env::var("HEALTHDESK_COMMERCIAL_WEATHER_INTERACTIVE").as_deref()==Ok("1"){window.show()?;}
            #[cfg(all(windows,debug_assertions,feature="p4-location-candidate"))]
            if std::env::var("HEALTHDESK_LOCATION_INTERACTIVE").as_deref()==Ok("1"){window.show()?;}
            app.manage(medical_reference_commands::ReferenceState::new(medical_reference_update::Updater::new(
                root.join("medical-reference-updates"),
                medical_reference::Catalog::builtin().map(|catalog| catalog.version()).unwrap_or(0),
            )));
            app.manage(SupportRoot(root.clone()));
            app.manage(Arc::new(Mutex::new(OcrService::new(root))));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            window_chrome::set_window_surface,desktop_close_policy,
            app_update::app_update_info, app_update::app_update_check, app_update::app_update_download, app_update::app_update_install, app_update::app_update_transfer_status, app_update::app_update_cancel_download,
            medical_reference_commands::medical_reference_info, medical_reference_commands::medical_reference_search, medical_reference_commands::medical_reference_detail,
            medical_reference_commands::medical_update_status, medical_reference_commands::medical_update_check, medical_reference_commands::medical_update_install, medical_reference_commands::medical_update_rollback,
            private_preview::b2_candidate_enabled,
            #[cfg(feature = "sexual-health-candidate")]
            private_preview::b2_status,
            #[cfg(feature = "sexual-health-candidate")]
            private_preview::b2_init,
            #[cfg(feature = "sexual-health-candidate")]
            private_preview::b2_authorize,
            #[cfg(feature = "sexual-health-candidate")]
            private_preview::b2_view,
            #[cfg(feature = "sexual-health-candidate")]
            private_preview::b2_summary,
            #[cfg(feature = "sexual-health-candidate")]
            private_preview::b2_original,
            #[cfg(feature = "sexual-health-candidate")]
            private_preview::b2_prepare_write,
            #[cfg(feature = "sexual-health-candidate")]
            private_preview::b2_confirm_write,
            #[cfg(feature = "sexual-health-candidate")]
            private_preview::b2_revoke,
            #[cfg(feature = "sexual-health-candidate")]
            private_preview::b2_set_enabled,
            private_preview::safety_candidate_enabled,
            private_preview::safety_status,
            private_preview::safety_init,
            private_preview::safety_authorize,
            private_preview::safety_view,
            private_preview::safety_original,
            private_preview::safety_prepare_write,
            private_preview::safety_confirm_write,
            private_preview::safety_prepare_export,
            private_preview::safety_confirm_export,
            private_preview::safety_revoke,
            private_preview::safety_set_enabled,
            private_preview::preview_enabled, private_preview::preview_v15_enabled,
            #[cfg(feature = "private-space-candidate")]
            private_preview::private_exists,
            #[cfg(feature = "private-space-candidate")]
            private_preview::private_prepare,
            #[cfg(feature = "private-space-candidate")]
            private_preview::private_confirm,
            #[cfg(feature = "private-space-candidate")]
            private_preview::private_view,
            #[cfg(feature = "private-space-candidate")]
            private_preview::private_original,
            #[cfg(feature = "private-space-candidate")]
            private_preview::private_close,
            #[cfg(feature = "private-space-candidate")]
            private_preview::private15_status,
            #[cfg(feature = "private-space-candidate")]
            private_preview::private15_init,
            #[cfg(feature = "private-space-candidate")]
            private_preview::private15_authorize,
            #[cfg(feature = "private-space-candidate")]
            private_preview::private15_view,
            #[cfg(feature = "private-space-candidate")]
            private_preview::private15_original,
            #[cfg(feature = "private-space-candidate")]
            private_preview::private15_prepare_write,
            #[cfg(feature = "private-space-candidate")]
            private_preview::private15_confirm_write,
            #[cfg(feature = "private-space-candidate")]
            private_preview::private15_prepare_export,
            #[cfg(feature = "private-space-candidate")]
            private_preview::private15_confirm_export,
            #[cfg(feature = "private-space-candidate")]
            private_preview::private15_revoke,
            #[cfg(feature = "private-space-candidate")]
            private_preview::private15_disable,
            #[cfg(feature = "private-space-candidate")]
            private_preview::private15_enable,
            #[cfg(all(feature = "private-space-candidate", debug_assertions))]
            private_preview::private15_test_barrier,
            #[cfg(all(feature = "private-space-candidate", debug_assertions))]
            private_preview::private15_test_status,
            #[cfg(all(feature = "private-space-candidate", debug_assertions))]
            private_preview::private15_test_advance,
            #[cfg(all(feature = "private-space-candidate", debug_assertions))]
            private_preview::private15_test_hook,
            read_alerts,save_alerts,arm_alerts,dose_labels,pending_alerts,locked_alert_status,reminder_agenda,reminder_target,acknowledge_batch,snooze_alert,acknowledge_alert,alert_language,preview_alert,sync_alerts,retime_alerts,suspend_alerts,
            resume_locked,logout,
            authenticate,
            change_account_password,
            enter,
            leave,
            refresh_family,
            add_member,
            edit_member,
            change_member_state,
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
            group_daily,
            save_sleep,
            change_sleep_sources,
            sport_workbench_available,
            save_activity,
            change_tcx,
            save_routine,
            save_episode,
            save_encounter,
            oral_lots,
            meal_calendar,
            meal_records,
            oral_calendar,
            oral_records,
            lifestyle,
            save_lifestyle,
            member_book,
            save_member_record,
            read_household_cabinet,
            save_household_cabinet,
            household_cabinet_original,
            export_household_cabinet,
            list_household_cabinet_backups,
            backup_household_cabinet,
            restore_household_cabinet,
            open_household_cabinet_folder,
            list_family_backups,
            backup_family,
            preview_family_backup,
            restore_family,
            open_family_backup_folder,
            #[cfg(all(debug_assertions, feature = "p4-forecast-smoke"))]
            p4_forecast_smoke,
            p4_weather_history_available,
            #[cfg(all(windows,debug_assertions,feature="p4-w12-history-candidate"))]
            p4_weather_history,
            p4_weather_service_capabilities,
            p4_weather_service_prepare,
            p4_weather_service_start,
            p4_weather_service_cancel,
            p4_weather_legacy_status,
            p4_weather_legacy_prepare,
            p4_weather_legacy_confirm,
            p4_weather_legacy_cancel,
            p4_weather_providers_available,
            #[cfg(all(debug_assertions, feature = "p4-weather-providers-candidate"))]
            p4_weather_providers,
            p4_weather_credentials_available,
            p4_commercial_weather_available,
            p4_commercial_weather_products,
            #[cfg(all(windows,debug_assertions,any(feature="p4-weather-commercial-live-candidate",feature="p4-weatherapi-live-candidate")))]
            p4_commercial_weather_quota_status,
            #[cfg(all(windows,debug_assertions,any(feature="p4-weather-commercial-live-candidate",feature="p4-weatherapi-live-candidate")))]
            activate_p4_commercial_weather_quota,
            #[cfg(all(windows,debug_assertions,any(feature="p4-weather-commercial-live-candidate",feature="p4-weatherapi-live-candidate")))]
            prepare_p4_commercial_weather,
            #[cfg(all(windows,debug_assertions,any(feature="p4-weather-commercial-live-candidate",feature="p4-weatherapi-live-candidate")))]
            start_p4_commercial_weather,
            #[cfg(all(windows,debug_assertions,any(feature="p4-weather-commercial-live-candidate",feature="p4-weatherapi-live-candidate")))]
            cancel_p4_commercial_weather,
            #[cfg(all(windows,debug_assertions,feature="p4-weather-credentials-candidate"))]
            p4_weather_credential,
            #[cfg(all(windows,debug_assertions,feature="p4-weather-credentials-candidate"))]
            p4_save_weather_credential_host,
            #[cfg(all(windows,debug_assertions,feature="p4-weather-credentials-candidate"))]
            p4_save_weather_credential_key,
            #[cfg(all(windows,debug_assertions,feature="p4-weather-credentials-candidate"))]
            p4_revoke_weather_credential_key,
            p4_weather_live_available,
            #[cfg(all(debug_assertions, feature = "p4-forecast-live-candidate"))]
            prepare_p4_weather_live,
            #[cfg(all(debug_assertions, feature = "p4-forecast-live-candidate"))]
            start_p4_weather_live,
            #[cfg(all(debug_assertions, feature = "p4-forecast-live-candidate"))]
            cancel_p4_weather_live,
            p4_location_available,
            #[cfg(all(windows,debug_assertions,feature="p4-location-candidate"))]
            prepare_p4_location,
            #[cfg(all(windows,debug_assertions,feature="p4-location-candidate"))]
            start_p4_location,
            #[cfg(all(windows,debug_assertions,feature="p4-location-candidate"))]
            cancel_p4_location,
            p4_air_live_available,
            #[cfg(all(debug_assertions, feature = "p4-air-live-candidate"))]
            prepare_p4_air_live,
            #[cfg(all(debug_assertions, feature = "p4-air-live-candidate"))]
            start_p4_air_live,
            #[cfg(all(debug_assertions, feature = "p4-air-live-candidate"))]
            cancel_p4_air_live,
            p4_settings_available,p4_ai_key_available,p4_device_settings,p4_list_ai_profiles,p4_save_ai_profile,p4_delete_ai_profile,p4_save_ai_key,p4_revoke_ai_key,
            p4_probe_available,p4_probe_prepare,p4_probe_start,p4_probe_cancel,p4_probe_status,
            p4_analysis_available,p4_analysis_prepare,p4_analysis_confirm,p4_analysis_cancel,
            save_p4_analysis,delete_p4_analysis,p4_analysis_history,p4_analysis_detail,
            p4_analysis_send_available,prepare_p4_analysis_send,start_p4_analysis_send,cancel_p4_analysis_send,
            device_candidate_enabled,
            #[cfg(feature="mobile-r3-candidate")]
            device_registry,
            #[cfg(feature="mobile-r3-candidate")]
            device_pair_begin,
            #[cfg(feature="mobile-r3-candidate")]
            device_pair_approve,
            #[cfg(feature="mobile-r3-candidate")]
            device_pair_cancel,
            #[cfg(feature="mobile-r3-candidate")]
            device_binding_change,
            #[cfg(feature="mobile-r3-candidate")]
            r3_local_receipt,
            #[cfg(feature="mobile-r3-candidate")]
            r3_inbox_list,
            #[cfg(feature="mobile-r3-candidate")]
            r3_inbox_review,
            #[cfg(feature="mobile-r3-candidate")]
            r3_inbox_confirm,
            #[cfg(feature="mobile-r3-candidate")]
            r3_inbox_reject,
            #[cfg(feature="mobile-r3-candidate")]
            r3_inbox_cancel,
            ingest_package_preview,
            ingest_group_prepare,
            ingest_group_commit,
            cancel_ingest_review,
            cancel_ingest_package,
            ingest_history,
            ingest_receipts,
            dose_sharing, set_dose_sharing,
            cabinet_links,
            save_cabinet_link,
            save_medication,
            refresh_session,
            body_links,
            workspace_preferences,
            body_profile,
            ocr_page,
            settings_last_backup,settings_storage,settings_backup_ids,settings_verify_backup,settings_ocr_status,settings_ocr_test,settings_diagnostics,settings_export_diagnostics,settings_open_diagnostics_folder,settings_project_page,
            backup,
            ordinary_export_catalog,
            prepare_export,
            commit_export,
            cancel_export,
            export_folder,
            backup_folder
        ])
        .run(context)
        .expect("HealthDesk runtime failed")
}

#[cfg(test)]
#[test]
fn ordinary_ipc_rejects_mixed_old_fields_even_with_a_valid_request() {
    use tauri::ipc::InvokeBody;
    let mut body=serde_json::json!({"token":"synthetic","request":{"permit":"a".repeat(32),"digest":"b".repeat(64)}});
    assert!(export_envelope(&InvokeBody::Json(body.clone())).is_ok());
    for key in ["data","headers","rows","scope","stamp","permit","weather_context"]{
        body[key]=serde_json::json!([]);
        assert!(export_envelope(&InvokeBody::Json(body.clone())).is_err());
        body.as_object_mut().unwrap().remove(key);
    }
}
