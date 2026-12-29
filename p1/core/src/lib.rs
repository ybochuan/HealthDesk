//! P1 local, per-profile storage. Only opaque IDs cross the IPC boundary.
use chrono::NaiveDate;
mod accounts;
pub mod error_codes;
pub mod error;
pub use error::{command_result, command_result_async, AppError, CommandResult};
mod body_profile;
pub use body_profile::BodyProfile;
mod private_space;
pub use private_space::{
    SafetyBookView, PrivateBook, PrivateChange, PrivateScope, PrivateCredential, PrivateModule, PrivateModuleStatus,
};
mod staging;
mod alerts;
pub use alerts::{Alerts,ReminderOccurrence,in_delivery_window};
mod daily;
mod export;
mod ordinary_export;
mod follow;
pub use daily::{Edit, Event, DailyGroup};
pub use export::ExportSnapshot;
pub use ordinary_export::{CatalogRequest,PrepareRequest,CommitRequest,CancelRequest,OrdinaryExportCatalog,OrdinaryExportPreview};
pub use follow::{Follow, FollowEvent};
mod ocr;
pub use ocr::{OcrLine, OcrService};
mod activity;
#[cfg(test)]
mod sport_tests;
mod encounter;
mod episode;
mod medication;
mod cabinet;
mod cabinet_links;
mod ingest_contract;
mod ingest_ledger;
mod device_transport;
mod r3_delivery;
#[cfg(any(test,feature="mobile-r3-candidate"))]
pub use accounts::ReceiptCheck;
pub use r3_delivery::{R3Window,R3PendingRow,R3PendingReview,R3Reply};
pub use ingest_ledger::{IngestHistoryRow,IngestReceipt,IngestReceiptRow};
pub use cabinet_links::{CabinetLinkChange,CabinetLinks};
mod shared_cabinet;
mod shared_cabinet_io;
pub use shared_cabinet::{SharedCabinetBook, SharedCabinetChange, SharedCabinetSelection};
mod member_records;
mod lifestyle;
mod oral;
mod meals;
mod body_links;
mod workspace_preferences;
mod desktop_close_policy;
mod settings_support;
#[cfg(test)]
mod h41_egress_tests;
pub mod app_update_transfer;
pub mod network_policy;
mod p4_ai_probe;
mod p4_ai_execution;
mod p4_ai_registry;
mod weather_access;
pub use weather_access::{legacy_weather_access_available,require_legacy_weather_access};
mod p4_weather;
pub use p4_weather::service_owner::{WeatherServiceOwner, WeatherServiceCapabilities, ServiceSelection, ServiceStart, ServiceCancel};
pub use p4_weather::service_legacy::{LegacyStatus,CleanupPrepare,CleanupPreview,CleanupConfirm,CleanupOutcome,CleanupCancel};
#[cfg(any(test,all(windows,debug_assertions,feature="p4-w12-history-candidate")))]
pub use p4_weather::runtime::Owner as WeatherHistoryOwner;
mod p4_weather_history;
use p4_weather_history::transfer::{self as w12_copy,CopyIntent,RequestedScope};
mod p4_weather_providers;
pub use p4_weather_providers::{P4WeatherProviders,P4WeatherProviderChange};
#[cfg(any(test,all(windows,debug_assertions,feature="p4-weather-credentials-candidate")))]
mod p4_weather_credentials;
#[cfg(any(test,all(windows,debug_assertions,any(feature="p4-weather-commercial-live-candidate",feature="p4-weatherapi-live-candidate"))))]
mod p4_weather_commercial;
#[cfg(all(windows,debug_assertions,any(feature="p4-weather-commercial-live-candidate",feature="p4-weatherapi-live-candidate")))]
pub use p4_weather_commercial::P4CommercialWeather;
#[cfg(all(windows,debug_assertions,feature="p4-weather-credentials-candidate"))]
pub use p4_weather_credentials::{WeatherCredentialProvider,WeatherCredentialProfile};
#[cfg(any(test, all(debug_assertions, feature = "p4-forecast-live-candidate")))]
mod p4_weather_live;
#[cfg(all(debug_assertions, feature = "p4-forecast-live-candidate"))]
pub use p4_weather_live::P4ForecastLive;
#[cfg(any(test, all(debug_assertions, feature = "p4-air-live-candidate")))]
mod p4_air_live;
#[cfg(all(debug_assertions, feature = "p4-air-live-candidate"))]
pub use p4_air_live::P4AirLive;
#[cfg(any(test, all(windows, debug_assertions, feature = "p4-location-candidate")))]
mod p4_location_runtime;
#[cfg(all(windows, debug_assertions, feature = "p4-location-candidate"))]
pub use p4_location_runtime::{P4LocationRuntime, P4LocationPreview, P4LocationProposal};
mod p4_device_settings;
mod p4_service_settings;
mod p4_runtime;
pub mod p4_evidence;
mod p4_analysis_output;
mod p4_analysis_preview;
mod p4_analysis_runtime;
pub use p4_analysis_runtime::{P4AnalysisRuntime,P4AnalysisSendPreview,P4AnalysisSendConsent,P4AnalysisResult};
pub use p4_analysis_preview::{P4AnalysisPreviews,P4AnalysisPreview,P4AnalysisConsentReceipt,AnalysisReferenceStamp};
pub use p4_runtime::{P4ProbeRuntime,P4ProbeStage,P4ProbeAction,P4ProbePreview,P4ProbeStatus};
pub use p4_device_settings::{P4DeviceSettings,P4DeviceSettingsChange};
pub use p4_service_settings::{AiProfile,AiProfileDraft};
pub use settings_support::{BackupKind,StorageUsage,Diagnostics,export_diagnostics,diagnostics_folder};
pub use desktop_close_policy::{CloseMode,DesktopClosePolicy};
pub use workspace_preferences::{WorkspacePreferences,WorkspacePreferenceChange};
pub use body_links::{BodyLinks, BodyChange};
pub use meals::{MealBook, MealChange, MealDay};
pub use oral::{OralBook, OralChange, OralDay};
pub use lifestyle::{LifeBook, LifeChange};
pub use member_records::{Collection, RecordChange, RecordBook};
mod reports;
mod routine;
mod sleep;
pub use accounts::{DoseSharing,DeviceRegistry,DeviceScopeInput,PairOffer,Accounts, Family, Member, MemberAuthority, FamilyBackupPreview, FamilyRestoreReceipt, IngestPackagePreview, IngestGroupReview, IngestGroupOutcome};
mod access_context;
pub use access_context::{AccessBarrier, OperationGuard};
use access_context::{live_session, SessionLease, IDLE_LIMIT};
pub use activity::{ActivityChange, ActivityEvent, TcxRequest};
pub use encounter::{EncounterChange, EncounterEvent};
pub use episode::{EpisodeChange, EpisodeEvent};
pub use medication::{MedicationChange, MedicationEvent};
pub use reports::{Change, Decision, LabRow, Report};
pub use routine::{RoutineChange, RoutineEvent};
use rusqlite::{params, Connection, OpenFlags};
use serde::{Deserialize, Serialize};
pub use sleep::{SleepChange, SleepEvent, SleepRequest};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

pub type Result<T> = std::result::Result<T, &'static str>;
trait Storage<T> {
    fn storage(self) -> Result<T>;
}
impl<T, E> Storage<T> for std::result::Result<T, E> {
    fn storage(self) -> Result<T> {
        self.map_err(|_| error_codes::STORAGE_FAILED)
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub id: String,
    pub kind: String,
    pub date: String,
    pub time: String,
    pub zone: String,
    pub offset: i32,
    pub values: Vec<String>,
    pub context: String,
    pub note: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub batch: Option<String>,
}
#[derive(Serialize)]
pub struct Catalog {
    pub profiles: Vec<String>,
    pub backups: Vec<String>,
}
#[derive(Serialize)]
pub struct Session {
    /// Account entry supplies the current identity; a raw Vault refresh has no family context.
    #[serde(skip_serializing_if="Option::is_none")]
    pub member: Option<Member>,
    pub profile: String,
    pub token: String,
    pub entries: Vec<Entry>,
    pub changes: Vec<Event>,
    pub reports: Vec<Report>,
    pub follows: Vec<FollowEvent>,
    pub sleeps: Vec<SleepEvent>,
    pub activities: Vec<ActivityEvent>,
    pub routines: Vec<RoutineEvent>,
    pub episodes: Vec<EpisodeEvent>,
    pub encounters: Vec<EncounterEvent>,
    pub medications: Vec<MedicationEvent>,
}
struct Opened {
    lease: SessionLease,
    generation: u64,
    db: Connection,
    profile: String,
    token: String,
    last: Instant,
    permit: Option<ordinary_export::Permit>,
    private: Option<private_space::Grant>,
    pending_private: Option<private_space::Pending>,
    private_access: private_space::access::Access,
    #[cfg(all(test, feature = "sport-workbench-candidate"))]
    sport_pending: accounts::accounts_sport::SportPending,
}
impl Opened {
    fn prune_private(&mut self) {
        self.private_access.prune(self.private_access.now());
        if self.private.as_ref().is_some_and(private_space::Grant::expired) {
            self.private=None;
            self.permit=None;
        }
        if self.pending_private.as_ref().is_some_and(private_space::Pending::expired) {
            self.pending_private=None;
        }
    }
}
pub struct Vault {
    barrier: AccessBarrier,
    root: PathBuf,
    active: Option<Opened>,
}

fn id() -> Result<String> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).storage()?;
    Ok(bytes.iter().map(|x| format!("{x:02x}")).collect())
}
fn is_id(v: &str) -> bool {
    v.len() == 32 && v.bytes().all(|c| c.is_ascii_hexdigit())
}
fn valid_pass(v: &str) -> bool {
    v.trim().chars().count() >= 10 && v.len() <= 512 && !v.contains('\0')
}
fn decimal(s: &String) -> bool {
    let mut parts = s.split('.');
    let a = parts.next().unwrap_or_default();
    let b = parts.next();
    (1..=6).contains(&a.len())
        && a.bytes().all(|c| c.is_ascii_digit())
        && b.is_none_or(|b| (1..=4).contains(&b.len()) && b.bytes().all(|c| c.is_ascii_digit()))
        && parts.next().is_none()
}
fn valid(e: &Entry) -> bool {
    is_id(&e.id)
        && e.batch.as_ref().is_none_or(|b|is_id(b)&&e.source.is_some())
        && e.note.chars().count() <= 500
        && e.source.as_ref().is_none_or(|s| {
            (s.starts_with("CSV · ") || s.starts_with("XLSX · "))
                && s.len() <= 1500
                && !s.chars().any(char::is_control)
        })
        && !e.note.contains('\0')
        && e.date.len() == 10
        && NaiveDate::parse_from_str(&e.date, "%Y-%m-%d").is_ok_and(|d| d.to_string() == e.date)
        && e.time.len() == 5
        && chrono::NaiveTime::parse_from_str(&e.time, "%H:%M")
            .is_ok_and(|d| d.format("%H:%M").to_string() == e.time)
        && (-840..=840).contains(&e.offset)
        && !e.zone.is_empty()
        && e.zone.len() <= 96
        && e.values.len() == if e.kind == "bp" { 2 } else { 1 }
        && e.values.iter().all(decimal)
        && match e.kind.as_str() {
            "bp" => ["left", "right", "unknown"].contains(&e.context.as_str()),
            "glucose" => ["fasting", "after", "unknown"].contains(&e.context.as_str()),
            "weight" | "pulse" | "temp" => e.context.is_empty(),
            _ => false,
        }
}
const SCHEMA: &str = include_str!("001.sql");
// Only call after creating the file ourselves: a failed create must not leave an
// empty or half-initialized database behind for the catalog to pick up later.
fn discard_created(path: &Path) {
    for suffix in ["", "-journal", "-wal", "-shm"] {
        let mut name = path.as_os_str().to_owned();
        name.push(suffix);
        let _ = fs::remove_file(name);
    }
}
fn open(path: &Path, pass: &str, create: bool, readonly: bool) -> Result<Connection> {
    let db = encrypted_db(path, pass, create, readonly)?;
    match profile_schema(db, create, readonly) {
        Ok(db) => Ok(db),
        Err(e) => {
            if create {
                discard_created(path);
            }
            Err(e)
        }
    }
}
fn encrypted_db(path: &Path, pass: &str, create: bool, readonly: bool) -> Result<Connection> {
    if !valid_pass(pass) {
        return Err(error_codes::AUTH_PASSWORD_INVALID);
    }
    let flags = if readonly {
        OpenFlags::SQLITE_OPEN_READ_ONLY
    } else {
        OpenFlags::SQLITE_OPEN_READ_WRITE
    };
    if create {
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .storage()?;
    } else if !regular_path(&fs::symlink_metadata(path).storage()?,false)
        || fs::metadata(path).storage()?.len() == 0
    {
        return Err(error_codes::INPUT_INVALID);
    }
    let opened = (|| -> Result<Connection> {
        // A rollback journal appends "-journal" to the database filename. A regular
        // Win32 path can open the database but fail its first write at that boundary.
        // Creation/validation above guarantees the file exists for canonicalize().
        #[cfg(windows)]
        let db = {
            let extended_path = fs::canonicalize(path).storage()?;
            Connection::open_with_flags_and_vfs(extended_path, flags, "win32-longpath")
        }
        .storage()?;
        #[cfg(not(windows))]
        let db = Connection::open_with_flags(path, flags).storage()?;
        // Prefix forces passphrase mode even when input resembles SQLCipher raw-key syntax.
        db.pragma_update(None, "key", format!("HealthDesk-P1:{pass}"))
            .storage()?;
        let cipher: String = db
            .query_row("PRAGMA cipher_version", [], |r| r.get(0))
            .storage()?;
        if cipher.is_empty() {
            return Err(error_codes::STORAGE_FAILED);
        }
        db.execute_batch("PRAGMA temp_store=MEMORY;PRAGMA foreign_keys=ON;PRAGMA trusted_schema=OFF;PRAGMA secure_delete=ON;").storage()?;
        Ok(db)
    })();
    if opened.is_err() && create {
        discard_created(path);
    }
    opened
}
fn profile_schema(db: Connection, create: bool, readonly: bool) -> Result<Connection> {
    // Archive-only v2 is never a live profile or a legacy read/restore source.
    if create {
        p4_weather_history::scope_v2::reject_legacy_header(&db)?;
        db.execute_batch(SCHEMA).storage()?;
    }
    // For an existing encrypted profile, preserve the first authenticated
    // read's input.invalid classification for damaged ciphertext/wrong secret.
    // No existing profile schema or other content is written before the gate.
    let v: i64 = db
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .map_err(|_| error_codes::INPUT_INVALID)?;
    if !create {
        p4_weather_history::scope_v2::reject_legacy_header(&db)?;
    }
    p4_weather_history::layout(&db)?;
    if v == 1 && !readonly {
        db.execute_batch(reports::MIGRATE).storage()?;
    } else if !(1..=15).contains(&v) && !(111..=115).contains(&v) && !(211..=215).contains(&v) && !(311..=315).contains(&v) && !ingest_ledger::marked(v) {
        return Err(error_codes::RESTORE_SCHEMA_UNSUPPORTED);
    }
    member_records::check_schema(&db, v)?;
    cabinet_links::check_schema(&db, v)?;
    ingest_ledger::check_schema(&db, v)?;
    if v < 3 && !readonly {
        db.execute_batch(daily::SQL).storage()?
    }
    if v < 4 && !readonly {
        db.execute_batch(follow::SQL).storage()?
    }
    if v < 5 && !readonly {
        db.execute_batch(sleep::SQL).storage()?
    }
    if v < 6 && !readonly {
        db.execute_batch(activity::SQL).storage()?
    }
    if v < 7 && !readonly {
        db.execute_batch(routine::SQL).storage()?
    }
    if v < 8 && !readonly {
        db.execute_batch(episode::SQL).storage()?
    }
    if v < 9 && !readonly {
        db.execute_batch(encounter::SQL).storage()?
    }
    if v < 10 && !readonly {
        db.execute_batch(medication::SQL).storage()?
    }
    if v < 11 && !readonly {db.execute_batch(alerts::SQL).storage()?}
    Ok(db)
}
fn read(db: &Connection) -> Result<Vec<Entry>> {
    let mut q = db
        .prepare("SELECT id,payload FROM measurements ORDER BY seq DESC")
        .storage()?;
    let mut rows = q.query([]).storage()?;
    let mut data = vec![];
    while let Some(row) = rows.next().storage()? {
        let key: String = row.get(0).storage()?;
        let raw: String = row.get(1).storage()?;
        let entry: Entry = serde_json::from_str(&raw).map_err(|_| error_codes::INPUT_INVALID)?;
        if entry.id != key || !valid(&entry) {
            return Err(error_codes::INPUT_INVALID);
        }
        data.push(entry)
    }
    Ok(data)
}
fn schema_objects(db:&Connection)->Result<Vec<(String,String,String,Option<String>)>>{
    let mut q=db.prepare("SELECT type,name,tbl_name,sql FROM sqlite_schema ORDER BY type,name,tbl_name").storage()?;
    let rows=q.query_map([],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).storage()?;
    let rows:Vec<(String,String,String,Option<String>)>=rows.collect::<rusqlite::Result<_>>().storage()?;
    Ok(rows.into_iter().map(|(t,n,b,ddl)|(t,n,b,ddl.map(|s|s.replace("\r\n","\n")))).collect())
}
fn same_layout(source:&Connection,rebuilt:&Connection)->Result<()>{
    // Detect extra/missing/renamed objects, including triggers/views, against
    // the layout rebuilt by known native domain copiers. Never import arbitrary schema.
    if schema_objects(source)?!=schema_objects(rebuilt)? ||
       source.pragma_query_value(None,"user_version",|r|r.get::<_,i64>(0)).storage()?!=
       rebuilt.pragma_query_value(None,"user_version",|r|r.get::<_,i64>(0)).storage()?{return Err(error_codes::RESTORE_SCHEMA_UNSUPPORTED);}
    Ok(())
}
fn regular_path(m:&fs::Metadata,dir:bool)->bool{
    #[cfg(windows)]
    {use std::os::windows::fs::MetadataExt;if m.file_attributes() & 0x400!=0{return false;}}
    if dir{m.is_dir()}else{m.is_file()}
}
fn verify_copy_layout(source: &Connection, rebuilt: &Connection, allow_legacy: bool) -> Result<()> {
    let version:i64=source.pragma_query_value(None,"user_version",|r|r.get(0)).storage()?;
    if !(1..11).contains(&version) { return same_layout(source,rebuilt); }
    if !allow_legacy {return Err(error_codes::RESTORE_SCHEMA_UNSUPPORTED);}
    // Low-level historical restores ONLY (not a household-menu import). Verify the exact
    // source version with trusted DDL, so upgrading a known v1..10 shape never drops unknown data.
    let expected=Connection::open_in_memory().storage()?;
    expected.execute_batch(SCHEMA).storage()?;
    let chain=[reports::MIGRATE,daily::SQL,follow::SQL,sleep::SQL,activity::SQL,routine::SQL,episode::SQL,encounter::SQL,medication::SQL];
    for migration in chain.iter().take((version-1) as usize) {expected.execute_batch(migration).storage()?;}
    if source.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='body_profiles')",[],|r|r.get::<_,bool>(0)).storage()? {
        expected.execute_batch(body_profile::CREATE).storage()?;
    }
    same_layout(source,&expected)
}
fn verify(db: &Connection) -> Result<()> {
    let ok: String = db
        .query_row("PRAGMA integrity_check", [], |r| r.get(0))
        .storage()?;
    if ok!="ok"||db.prepare("PRAGMA cipher_integrity_check").storage()?.exists([]).storage()?||
 db.prepare("PRAGMA foreign_key_check").storage()?.exists([]).storage()?||
 db.prepare("SELECT 1 FROM measurements m LEFT JOIN audit a ON a.entry_id=m.id WHERE a.entry_id IS NULL OR a.action<>'create'").storage()?.exists([]).storage()?{return Err(error_codes::INPUT_INVALID)}
    Ok(())
}
#[cfg(test)]
fn write(db:&mut Connection, entries:&[Entry]) -> Result<()> {
    write_with_guard(db,entries,||Ok(()))
}
fn write_with_guard(db: &mut Connection, entries: &[Entry], check:impl Fn()->Result<()>) -> Result<()> {
    let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate).storage()?;
    if let Some(batch)=entries.first().and_then(|e|e.batch.as_ref()) {
        let existing=read(&tx)?;
        let prior:Vec<_>=existing.iter().rev().filter(|e|e.batch.as_ref()==Some(batch)).collect();
        if !prior.is_empty() && !prior.into_iter().eq(entries.iter()){
            return Err(error_codes::OPERATION_CONFLICT);
        }
    }
    for entry in entries {
        if !valid(entry) {
            return Err(error_codes::INPUT_INVALID);
        }
        let raw = serde_json::to_string(entry).storage()?;
        let inserted = tx
            .execute(
                "INSERT INTO measurements(id,payload) VALUES(?1,?2) ON CONFLICT(id) DO NOTHING",
                params![entry.id, raw],
            )
            .storage()?;
        if inserted == 1 {
            tx.execute(
                "INSERT INTO audit(entry_id,action) VALUES(?1,'create')",
                [&entry.id],
            )
            .storage()?;
        } else if !tx
            .prepare("SELECT 1 FROM measurements WHERE id=? AND payload=?")
            .storage()?
            .exists(params![entry.id, raw])
            .storage()?
        {
            return Err(error_codes::RESTORE_CONFLICT);
        }
    }
    check()?;
    tx.commit().storage()?;
    check()
}
fn copy_verified(source: &Connection, tmp: &Path, pass: &str, restore: bool) -> Result<()> {
    copy_verified_with_policy(source,tmp,pass,restore,true,None,||Ok(())).map(|_|())
}
fn copy_verified_guarded(source:&Connection,tmp:&Path,pass:&str,restore:bool,gate:impl Fn()->Result<()>) -> Result<()> {
    copy_verified_with_policy(source,tmp,pass,restore,false,None,gate).map(|_|())
}
fn copy_verified_with_policy(source:&Connection,tmp:&Path,pass:&str,restore:bool,allow_legacy:bool,intent:Option<CopyIntent<'_>>,gate:impl Fn()->Result<()>) -> Result<Option<String>> {
    gate()?;
    let snapshot = source.unchecked_transaction().storage()?;
    // Scope/mode, W12 Full authorization and restore manifest must be
    // preflighted before any destination database is created or populated.
    let transfer=w12_copy::preflight(&snapshot,restore,intent,&gate)?;
    let expected = copy_rebuilt_known_core(
        &snapshot,tmp,pass,restore,&gate,
        |path,key|open(path,key,true,false),
        |tx|transfer.as_ref().map(|mode|w12_copy::copy_guarded(tx,mode,&gate)).transpose(),
        |path,key|open(path,key,false,true),
        |check,expected|{
            verify_copy_layout(&snapshot,check,allow_legacy)?;
            if let (Some(mode),Some(expected))=(transfer.as_ref(),expected.as_ref()){
                w12_copy::verify_output(check,mode,expected,&gate)?;
            }
            Ok(())
        },
    )?;
    drop(transfer);
    snapshot.commit().storage()?;
    gate()?;
    Ok(expected)
}

// Rebuild the same fixed, native core domains for every verified copy. The
// calling owner must pin and authenticate the source transaction and supply
// its exact extension-layout/proof check; no renderer or user SQL can enter.
fn copy_rebuilt_known_core<T>(
    source:&Connection,tmp:&Path,pass:&str,restore:bool,
    gate:&impl Fn()->Result<()>,
    create:impl FnOnce(&Path,&str)->Result<Connection>,
    extend:impl FnOnce(&rusqlite::Transaction<'_>)->Result<T>,
    reopen:impl FnOnce(&Path,&str)->Result<Connection>,
    verify_extension:impl FnOnce(&Connection,&T)->Result<()>,
)->Result<T>{
    verify(source)?;
    gate()?;
    let entries = read(source)?;
    // Rebuild a known schema. Never copy triggers or views from a supplied database.
    let mut out = create(tmp, pass)?;
    let tx = out.transaction().storage()?;
    for e in entries.iter().rev() {
        gate()?;
        let created: String = source
            .query_row("SELECT created FROM audit WHERE entry_id=?", [&e.id], |r| {
                r.get(0)
            })
            .storage()?;
        tx.execute(
            "INSERT INTO measurements(id,payload) VALUES(?,?)",
            params![e.id, serde_json::to_string(e).storage()?],
        )
        .storage()?;
        tx.execute(
            "INSERT INTO audit(entry_id,action,created) VALUES(?,'create',?)",
            params![e.id, created],
        )
        .storage()?;
    }
    gate()?;
    let reports = reports::list(source, Some(&tx))?;
    gate()?;
    let changes = daily::list(source, &entries, Some(&tx))?;
    gate()?;
    let follows = follow::list(source, Some(&tx))?;
    gate()?;
    let sleeps = sleep::list(source, Some(&tx))?;
    gate()?;
    let activities = activity::list(source, Some(&tx))?;
    gate()?;
    p4_analysis_runtime::archive::copy(source,&tx,&gate)?;
    let sizes = body_profile::history(source, Some(&tx))?;
    gate()?;
    let routines = routine::list(source, Some(&tx))?;
    gate()?;
    let episodes = episode::list(source, Some(&tx))?;
    gate()?;
    let encounters = encounter::list(source, Some(&tx))?;
    gate()?;
    let mut alerts = alerts::load(source, Some(&tx))?;
    if restore {
        alerts::disable_after_restore(&tx)?;
        alerts.enabled = false;
    }
    #[cfg(test)]
    tests::interrupt_copy("writing");
    gate()?;
    let medications = medication::list(source, Some(&tx))?;
    gate()?;
    let private = private_space::snapshot_any(source)?;
    if let Some(store) = &private {
        private_space::install_store(&tx, store)?;
        private_space::copy_store_files(source, &tx, store)?;
    }
    gate()?;
    let records = member_records::copy(source, Some(&tx))?;
    let links = cabinet_links::copy(source, Some(&tx))?;
    let ingest = ingest_ledger::copy_guarded(source, Some(&tx), &gate)?;
    let expected=extend(&tx)?;
    gate()?;
    tx.commit().storage()?;
    drop(out);
    gate()?;
    let check = reopen(tmp, pass)?;
    verify(&check)?;
    verify_extension(&check,&expected)?;
    gate()?;
    if read(&check)? != entries
        || body_profile::history(&check, None)? != sizes
        || member_records::copy(&check, None)? != records
        || cabinet_links::copy(&check, None)? != links
        || ingest_ledger::copy_guarded(&check,None,&gate)? != ingest
        || private_space::snapshot_any(&check)? != private
        || sleep::list(&check, None)? != sleeps
        || activity::list(&check, None)? != activities
        || routine::list(&check, None)? != routines
        || episode::list(&check, None)? != episodes
        || encounter::list(&check, None)? != encounters
        || alerts::load(&check, None)? != alerts
        || medication::list(&check, None)? != medications
        || follow::list(&check, None)? != follows
        || reports::list(&check, None)? != reports
        || daily::list(&check, &entries, None)? != changes
    {
        return Err(error_codes::INPUT_INVALID);
    }
    for report in reports {
        gate()?;
        reports::check_copy(source, &check, &report.id)?;
    }
    gate()?;
    drop(check);
    gate()?;
    Ok(expected)
}

impl Vault {
    pub fn new(root: PathBuf) -> Result<Self> {
        Self::with_barrier(root, AccessBarrier::default())
    }
    fn with_barrier(root: PathBuf, barrier: AccessBarrier) -> Result<Self> {
        fs::create_dir_all(&root).storage()?;
        if !regular_path(&fs::symlink_metadata(&root).storage()?,true){return Err(error_codes::STORAGE_FAILED);}
        fs::create_dir_all(root.join("profiles")).storage()?;
        fs::create_dir_all(root.join("backups")).storage()?;
        let vault = Self { root, active: None, barrier };
        vault.backups()?;
        if vault.root.join(".staging").is_dir() {
            if let Ok(writer) = staging::Writer::acquire(&vault) {
                writer.recover(&vault, None,||Ok(()))?;
            }
        }
        Ok(vault)
    }
    pub fn backups(&self) -> Result<PathBuf> {
        let dir=self.root.join("backups");
        for path in [&self.root,&dir] {
            if !regular_path(&fs::symlink_metadata(path).storage()?,true){return Err(error_codes::STORAGE_FAILED);}
        }
        Ok(dir)
    }
    fn path(&self, name: &str, backup: bool) -> Result<PathBuf> {
        if !is_id(name) {
            return Err(error_codes::INPUT_INVALID);
        }
        Ok(if backup {
            self.backups()?.join(format!("{name}.hdb"))
        } else {
            self.root.join("profiles").join(format!("{name}.db"))
        })
    }
    pub(crate) fn profile_available(&self, id: &str) -> Result<bool> {
        let path=self.path(id,false)?;
        let dir=fs::symlink_metadata(self.root.join("profiles")).storage()?;
        if !regular_path(&dir,true) {return Err(error_codes::STORAGE_FAILED);}
        match fs::symlink_metadata(path) {
            Ok(m)=>Ok(regular_path(&m,false)&&m.len()>0),
            Err(e) if e.kind()==std::io::ErrorKind::NotFound=>Ok(false),
            Err(_)=>Err(error_codes::STORAGE_FAILED),
        }
    }
    fn list_vault_files(root: &Path, ext: &str) -> Result<Vec<String>> {
            let mut all = vec![];
            for e in fs::read_dir(root).storage()? {
                let e = e.storage()?;
                let file = e.file_name();
                let name = file.to_string_lossy();
                if let Some(k) = name.strip_suffix(ext).filter(|k| is_id(k)) {
                    let meta=fs::symlink_metadata(e.path()).storage()?;
                    if regular_path(&meta,false) {all.push((meta.modified().storage()?, k.to_owned()));}
                }
            }
            all.sort_by(|a, b| b.cmp(a));
            Ok(all.into_iter().map(|(_, id)| id).collect())
        }
    pub(crate) fn backup_ids(&self) -> Result<Vec<String>> { Self::list_vault_files(&self.backups()?, ".hdb") }
    pub fn catalog(&self) -> Result<Catalog> {
        Ok(Catalog {
            profiles: Self::list_vault_files(&self.root.join("profiles"), ".db")?,
            backups: self.backup_ids()?,
        })
    }
    pub fn lock(&mut self) {
        self.active = None
    }
    pub fn unlock(&mut self, profile: Option<String>, pass: &str) -> Result<Session> {
        self.lock();
        let generation=self.barrier.generation();
        let create = profile.is_none();
        let name = match profile {
            Some(p) => p,
            None => id()?,
        };
        let path = self.path(&name, false)?;
        let db = open(&path, pass, create, false)?;
        let entries = read(&db)?;
        let changes = daily::list(&db, &entries, None)?;
        let reports = reports::list(&db, None)?;
        let follows = follow::list(&db, None)?;
        let sleeps = sleep::list(&db, None)?;
        let activities = activity::list(&db, None)?;
        let routines = routine::list(&db, None)?;
        let episodes = episode::list(&db, None)?;
        let encounters = encounter::list(&db, None)?;
        let medications = medication::list(&db, None)?;
        let token = id()?;
        if self.barrier.generation()!=generation {return Err(error_codes::SESSION_LOCKED);}
        self.active = Some(Opened {
            generation,lease:live_session(),
            db,
            profile: name.clone(),
            token: token.clone(),
            last: Instant::now(),
            permit: None,
            private: None,
            pending_private: None,
            private_access: Default::default(),
            #[cfg(all(test, feature = "sport-workbench-candidate"))]
            sport_pending: Default::default(),
        });
        Ok(Session {
            member: None,
            profile: name,
            token,
            entries,
            changes,
            reports,
            follows,
            sleeps,
            activities,
            routines,
            episodes,
            encounters,
            medications,
        })
    }
    fn invalid_at(&self, now:Instant) -> bool {
        self.active.as_ref().is_none_or(|a| now.saturating_duration_since(a.last)>=IDLE_LIMIT
            || a.generation!=self.barrier.generation())
    }
    fn checked(&mut self,token:&str) -> Result<&mut Opened> {
        if self.invalid_at(Instant::now()) {
            self.lock();
            return Err(error_codes::SESSION_LOCKED);
        }
        let active=self.active.as_mut().filter(|a| a.token==token).ok_or(error_codes::SESSION_LOCKED)?;
        active.prune_private();
        #[cfg(all(test, feature = "sport-workbench-candidate"))]
        active.sport_pending.prune();
        Ok(active)
    }
    /// Non-renewing checks for business reads/writes, timers and result delivery.
    pub fn validate_session(&mut self,token:&str) -> Result<()> {
        self.checked(token).map(|_| ())
    }
    pub fn operation_guard_ref(&self,token:&str)->Result<OperationGuard> {
        let active=self.active.as_ref().filter(|a|a.token==token).ok_or(error_codes::SESSION_LOCKED)?;
        let op=active.lease.guard(self.barrier.clone(),active.generation,active.last+IDLE_LIMIT);
        op.check()?;
        Ok(op)
    }
    pub fn operation_guard(&mut self,token:&str) -> Result<OperationGuard> {
        self.validate_session(token)?;
        self.operation_guard_ref(token)
    }
    fn db(&mut self, token: &str) -> Result<&mut Connection> {
        Ok(&mut self.checked(token)?.db)
    }
    /// Sole explicit activity route for a standalone vault.
    pub fn touch(&mut self, token: &str) -> Result<()> {
        self.checked(token)?.last=Instant::now();
        Ok(())
    }
    /// Re-read the active profile for a still-valid session, e.g. after a revision conflict.
    pub fn refresh(&mut self, token: &str) -> Result<Session> {
        let guard=self.operation_guard(token)?;
        let (
            entries,
            changes,
            reports,
            follows,
            sleeps,
            activities,
            routines,
            episodes,
            encounters,
            medications,
        ) = {
            let db = self.db(token)?;
            let entries = read(db)?;
            let changes = daily::list(db, &entries, None)?;
            let reports = reports::list(db, None)?;
            (
                entries,
                changes,
                reports,
                follow::list(db, None)?,
                sleep::list(db, None)?,
                activity::list(db, None)?,
                routine::list(db, None)?,
                episode::list(db, None)?,
                encounter::list(db, None)?,
                medication::list(db, None)?,
            )
        };
        let profile = self
            .active
            .as_ref()
            .filter(|s| s.token == token)
            .map(|s| s.profile.clone())
            .ok_or(error_codes::SESSION_LOCKED)?;
        guard.check()?;
        Ok(Session {
            member: None,
            profile,
            token: token.to_owned(),
            entries,
            changes,
            reports,
            follows,
            sleeps,
            activities,
            routines,
            episodes,
            encounters,
            medications,
        })
    }
    pub fn add(&mut self, token: &str, entry: Entry) -> Result<()> {
        if entry.source.is_some() {
            return Err(error_codes::INPUT_INVALID);
        }
        let guard=self.operation_guard(token)?;
        daily::check_times(std::slice::from_ref(&entry))?;
        write_with_guard(self.db(token)?, &[entry],||guard.check())
    }
    pub fn import_daily(&mut self, token: &str, rows: Vec<Entry>) -> Result<()> {
        let guard=self.operation_guard(token)?;
        let db = self.db(token)?;
        if rows.is_empty() || rows.len() > 2000 || rows.iter().any(|e| e.source.is_none() || e.batch.is_none() || e.batch!=rows[0].batch)
            || rows.iter().map(|e|&e.id).collect::<std::collections::HashSet<_>>().len()!=rows.len() {
            return Err(error_codes::INPUT_INVALID);
        }
        daily::check_times(&rows)?;
        write_with_guard(db,&rows,||guard.check())
    }
    pub fn backup(&mut self, token: &str, pass: &str) -> Result<String> {
        self.backup_scoped(token,pass,None,|_,_| Ok(()))
    }
    fn backup_scoped(&mut self,token:&str,pass:&str,source:Option<(&str,&str)>,before_publish:impl FnOnce(&str,&Path)->Result<()>)->Result<String>{
        let name = id()?;
        let guard=self.operation_guard(token)?;
        self.backups()?;
        let writer = staging::Writer::acquire(self)?;
        let stage = writer.stage(&name, false)?;
        let intent=source.map(|(account,member)| CopyIntent::Backup{scope:RequestedScope::Full,account,member,backup:&name,family:false});
        copy_verified_with_policy(self.db(token)?,&stage.path,pass,false,false,intent,||guard.check())?;
        stage.sync()?;
        guard.check()?;
        // A scoped caller may durably bind the exact staged bytes before publication.
        before_publish(&name,&stage.path)?;
        #[cfg(test)]
        tests::interrupt_copy("backup-bound");
        guard.check()?;
        // Recheck the parent after the potentially long verified copy, not just at start.
        stage.finish(&self.path(&name,true)?)?;
        if let Err(error)=guard.check() {
            fs::remove_file(self.path(&name,true)?).storage()?;
            return Err(error);
        }
        Ok(name)
    }
    pub fn restore(&mut self, name: &str, pass: &str, new_pass: &str) -> Result<String> {
        if self.active.is_some() {
            return Err(error_codes::SESSION_LOCKED);
        }
        let source = open(&self.path(name, true)?, pass, false, true)?;
        let target = id()?;
        let path = self.path(&target, false)?;
        let writer = staging::Writer::acquire(self)?;
        let stage = writer.stage(&target, false)?;
        copy_verified(&source, &stage.path, new_pass, true)?;
        stage.sync()?;
        #[cfg(test)]
        tests::interrupt_copy("verified");
        stage.finish(&path)?;
        Ok(target)
    }
}
#[cfg(test)]
mod tests;

#[cfg(test)]
#[path = "pre_p5_perf_tests.rs"]
mod pre_p5_perf;
