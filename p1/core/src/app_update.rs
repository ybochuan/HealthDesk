//! Explicit, Windows-only program updates. No account details are included in requests.
use serde::Serialize;
use tauri::AppHandle;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Info {
    enabled: bool,
    current_version: String,
    last_attempt: Option<AttemptResult>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AttemptResult {
    target_version: String,
    applied: Option<bool>,
}
#[derive(Serialize)]
pub struct Offer {
    version: String,
    notes: String,
    downloaded: bool,
}
const DISABLED: &str = healthdesk::error_codes::APP_UPDATE_DISABLED;

#[cfg(all(windows, feature = "app-updater"))]
#[path = "app_update_http.rs"]
mod app_update_http;

#[cfg(all(windows, feature = "app-updater"))]
mod candidate {
    use super::{app_update_http, AppHandle, AttemptResult, Info, Offer, DISABLED};
    use healthdesk::{Accounts, Result};
    use healthdesk::app_update_transfer::{DownloadTracker,TransferProgress,receive_package,MAX_PACKAGE};
    use serde::{Deserialize, Serialize};
    use std::{
        fs::{File, OpenOptions},
        os::windows::fs::OpenOptionsExt,
        io::{Read, Write},
        path::{Path, PathBuf},
        sync::{atomic::{AtomicBool, Ordering}, Mutex},
        time::Duration,
    };
    use tauri::{State, Url};
    use tauri_plugin_updater::{Update, UpdaterExt};

    const ID: &str = "dev.healthdesk.updatercandidate";
    const BAD_SOURCE: &str = healthdesk::error_codes::APP_UPDATE_SOURCE;
    const NETWORK: &str = healthdesk::error_codes::APP_UPDATE_NETWORK;
    const BAD_PACKAGE: &str = healthdesk::error_codes::APP_UPDATE_PACKAGE;
    const STALE: &str = healthdesk::error_codes::APP_UPDATE_STALE;
    const BUSY: &str = healthdesk::error_codes::APP_UPDATE_BUSY;
    const SIGN_OUT: &str = healthdesk::error_codes::APP_UPDATE_SIGN_OUT;
    const INSTALL: &str = healthdesk::error_codes::APP_UPDATE_INSTALL;
    const CHANGED: &str = healthdesk::error_codes::APP_UPDATE_CHANGED;

    struct Channel {
        endpoint: Url,
        key: &'static str,
    }
    struct Pending {
        update: Update,
        package: Option<Vec<u8>>,
    }
    /// The lock file stays for reuse; the no-share handle, not the file's existence, is the lock.
    pub struct Runtime {
        channel: Option<Channel>,
        pending: Mutex<Option<Pending>>,
        transfer: DownloadTracker,
        busy: AtomicBool,
        receipt: PathBuf,
        startup_attempt: Option<Receipt>,
        _instance: File,
    }
    // Public program versions only; not a profile operation or an installer success claim.
    #[derive(Serialize, Deserialize)]
    struct Receipt {
        previous: String,
        target: String,
    }
    impl Receipt {
        fn read(path: &Path) -> Option<Self> {
            let mut bytes = Vec::new();
            File::open(path).ok()?.take(1025).read_to_end(&mut bytes).ok()?;
            if bytes.len() > 1024 { return None; }
            let receipt: Self = serde_json::from_slice(&bytes).ok()?;
            (receipt.previous != receipt.target).then_some(receipt)
        }

        fn write(&self, path: &Path) -> Result<()> {
            let tmp = path.with_extension("tmp");
            let mut file = File::create(&tmp).map_err(|_| INSTALL)?;
            serde_json::to_writer(&mut file, self).map_err(|_| INSTALL)?;
            file.flush().map_err(|_| INSTALL)?;
            file.sync_all().map_err(|_| INSTALL)?;
            drop(file);
            std::fs::rename(tmp, path).map_err(|_| INSTALL)
        }

        fn outcome(&self,running:&str)->AttemptResult{
            let applied=if self.target==running{Some(true)}else if self.previous==running{Some(false)}else{None};
            AttemptResult{target_version:self.target.clone(),applied}
        }
    }
    fn same_release(a: &Update, b: &Update) -> bool {
        a.version == b.version && a.download_url == b.download_url && a.signature == b.signature
    }
    struct Operation<'a>(&'a AtomicBool);
    impl Drop for Operation<'_> {
        fn drop(&mut self) {
            self.0.store(false, Ordering::Release);
        }
    }
    fn safe_url(url: &Url) -> bool {
        url.scheme() == "https"
            && url.host_str().is_some()
            && url.username().is_empty()
            && url.password().is_none()
            && url.query().is_none()
            && url.fragment().is_none()
    }
    pub fn validate_identity(app: &AppHandle) -> std::io::Result<()> {
        if app.config().identifier != ID {
            return Err(std::io::Error::other("updater candidate requires its isolated app identifier"));
        }
        Ok(())
    }
    /// GAP-01 isolated smoke mode: updater channel permanently disabled,
    /// no identity requirement, no network path.
    pub fn isolated_root(root: &Path) -> std::io::Result<Runtime> {
        std::fs::create_dir_all(root)?;
        let instance = OpenOptions::new().read(true).write(true).create(true).truncate(false)
            .share_mode(0).open(root.join("candidate-instance.lock"))?;
        Ok(Runtime { channel: None, pending: Mutex::new(None), transfer: DownloadTracker::default(), busy: AtomicBool::new(false), receipt: root.join("program-update-receipt.json"), startup_attempt: None, _instance: instance })
    }
    pub fn candidate_root(app: &AppHandle, root: &Path) -> std::io::Result<Runtime> {
        validate_identity(app)?;
        std::fs::create_dir_all(root)?;
        let instance = OpenOptions::new().read(true).write(true).create(true).truncate(false)
            .share_mode(0).open(root.join("candidate-instance.lock"))?;
        let channel = if cfg!(debug_assertions) { None } else {
            (|| {
                let endpoint = Url::parse(option_env!("HEALTHDESK_APP_UPDATE_ENDPOINT")?).ok()?;
                let key = option_env!("HEALTHDESK_APP_UPDATE_PUBLIC_KEY")?.trim();
                (safe_url(&endpoint) && !key.is_empty()).then_some(Channel { endpoint, key })
            })()
        };
        let receipt = root.join("program-update-receipt.json");
        let startup_attempt = channel.as_ref().and_then(|_| Receipt::read(&receipt));
        Ok(Runtime { channel, pending: Mutex::new(None), transfer: DownloadTracker::default(), busy: AtomicBool::new(false), receipt, startup_attempt, _instance: instance })
    }
    impl Runtime {
        fn begin(&self) -> Result<(&Channel, Operation<'_>)> {
            let channel = self.channel.as_ref().ok_or(DISABLED)?;
            self.busy.compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
                .map_err(|_| BUSY)?;
            Ok((channel, Operation(&self.busy)))
        }
    }
    fn only_signed_out(accounts: &Accounts) -> Result<()> {
        accounts.is_signed_out().then_some(()).ok_or(SIGN_OUT)
    }
    fn check_signed_out(accounts: &Mutex<Accounts>) -> Result<()> {
        let guard = accounts.lock().map_err(|_| BUSY)?;
        only_signed_out(&guard)?;
        crate::OS.available().then_some(()).ok_or(SIGN_OUT)
    }

    async fn fetch_offer(app: &AppHandle, channel: &Channel) -> Result<Option<Update>> {
        let updater = app.updater_builder()
            .endpoints(vec![channel.endpoint.clone()]).map_err(|_| BAD_SOURCE)?
            .pubkey(channel.key)
            .timeout(Duration::from_secs(20))
            .configure_client(|client| client.redirect(reqwest::redirect::Policy::none()))
            .build().map_err(|_| BAD_SOURCE)?;
        let update = updater.check().await.map_err(|_| NETWORK)?;
        if update.as_ref().is_some_and(|offer| !safe_url(&offer.download_url)
            || offer.download_url.origin() != channel.endpoint.origin()) {
            return Err(BAD_SOURCE);
        }
        Ok(update)
    }

    #[tauri::command]
    pub fn app_update_info(app: AppHandle, runtime: State<'_, Runtime>) -> Info {
        let current_version = app.package_info().version.to_string();
        let last_attempt = runtime.startup_attempt.as_ref().map(|receipt| receipt.outcome(&current_version));
        Info { enabled: runtime.channel.is_some(), current_version, last_attempt }
    }

    #[tauri::command]
    pub async fn app_update_check(
        app: AppHandle, runtime: State<'_, Runtime>, accounts: State<'_, Mutex<Accounts>>,
    ) -> healthdesk::CommandResult<Option<Offer>> {
        healthdesk::command_result_async("app_update_check", async move {
        let (channel, _operation) = runtime.begin()?;
        check_signed_out(&accounts)?;
        let stamp=crate::session_stamp().map_err(|_|SIGN_OUT)?;
        // A failed request changes neither the offer nor the verified download.
        let update = fetch_offer(&app, channel).await?;
        let accounts=accounts.lock().map_err(|_|BUSY)?;
        only_signed_out(&accounts)?;crate::check_stamp(stamp).map_err(|_|SIGN_OUT)?;
        let mut pending = runtime.pending.lock().map_err(|_| BUSY)?;
        let Some(update) = update else { *pending = None; return Ok(None) };
        let package = pending.take().filter(|item| same_release(&item.update, &update))
            .and_then(|item| item.package);
        let offer = Offer {
            version: update.version.clone(),
            // Display this as plain text, never HTML or a link.
            notes: update.body.as_deref().unwrap_or("").chars().filter(|c| !c.is_control() || *c == '\n').take(1600).collect(),
            downloaded: package.is_some(),
        };
        *pending = Some(Pending { update, package });
        Ok(Some(offer))
        }).await
    }
    fn get_package(update:&Update,tracker:&DownloadTracker,transfer_id:&str)->Result<Option<Vec<u8>>>{
        if !tracker.active(transfer_id)?{return Ok(None);}
        let http: ureq::Agent = app_update_http::package_http_config().into();
        let response=http.get(update.download_url.as_str()).header("Accept-Encoding", "identity").call();
        if !tracker.active(transfer_id)?{return Ok(None);}
        let mut body=response.map_err(|_|NETWORK)?;
        if body.status().as_u16()!=200 {return Err(NETWORK);}
        let total=body.body().content_length();
        let reader=body.body_mut().with_config().limit(MAX_PACKAGE+1).reader();
        let Some(bytes)=receive_package(reader,tracker,transfer_id,total)? else{return Ok(None);};
        let verified=update.verify(&bytes);
        if !tracker.active(transfer_id)?{return Ok(None);}
        verified.map_err(|_|BAD_PACKAGE)?;
        Ok(Some(bytes))
    }
    #[tauri::command]
    pub fn app_update_transfer_status(runtime:State<'_,Runtime>,accounts:State<'_,Mutex<Accounts>>)->healthdesk::CommandResult<Option<TransferProgress>>{
        healthdesk::command_result("app_update_transfer_status",(||{
            runtime.channel.as_ref().ok_or(DISABLED)?;check_signed_out(&accounts)?;runtime.transfer.status()
        })())
    }
    #[tauri::command]
    pub fn app_update_cancel_download(runtime:State<'_,Runtime>,accounts:State<'_,Mutex<Accounts>>,transfer_id:String)->healthdesk::CommandResult<bool>{
        healthdesk::command_result("app_update_cancel_download",(||{
            runtime.channel.as_ref().ok_or(DISABLED)?;check_signed_out(&accounts)?;runtime.transfer.cancel(&transfer_id)
        })())
    }
    #[tauri::command]
    pub async fn app_update_download(
        runtime: State<'_, Runtime>, accounts: State<'_, Mutex<Accounts>>, expected_version: String,transfer_id:String,
    ) -> healthdesk::CommandResult<bool> {
        healthdesk::command_result_async("app_update_download", async move {
        let (_, _operation) = runtime.begin()?;
        check_signed_out(&accounts)?;
        let stamp=crate::session_stamp().map_err(|_|SIGN_OUT)?;
        let update = {
            let guard = runtime.pending.lock().map_err(|_| BUSY)?;
            let pending = guard.as_ref().filter(|item| item.update.version == expected_version).ok_or(STALE)?;
            if pending.package.is_some() {return Ok(true);}
            pending.update.clone()
        };
        let _lease=runtime.transfer.begin(&transfer_id,&expected_version)?;
        let tracker=runtime.transfer.clone();let worker_id=transfer_id.clone();
        let bytes=tauri::async_runtime::spawn_blocking(move||get_package(&update,&tracker,&worker_id)).await.map_err(|_|NETWORK)??;
        let Some(bytes)=bytes else{return Ok(false)};
        let accounts=accounts.lock().map_err(|_|BUSY)?;
        only_signed_out(&accounts)?;crate::check_stamp(stamp).map_err(|_|SIGN_OUT)?;
        runtime.transfer.publish(&transfer_id,||{
            let mut guard=runtime.pending.lock().map_err(|_|BUSY)?;
            let pending=guard.as_mut().filter(|item|item.update.version==expected_version).ok_or(STALE)?;
            crate::check_stamp(stamp).map_err(|_|SIGN_OUT)?;
            pending.package=Some(bytes);
            if crate::check_stamp(stamp).is_err(){pending.package=None;return Err(SIGN_OUT);}
            Ok(())
        })
        }).await
    }
    #[tauri::command]
    pub async fn app_update_install(
        app: AppHandle, runtime: State<'_, Runtime>, accounts: State<'_, Mutex<Accounts>>, expected_version: String,
    ) -> healthdesk::CommandResult<()> {
        healthdesk::command_result_async("app_update_install", async move {
        let (channel, _operation) = runtime.begin()?;
        check_signed_out(&accounts)?;
        {
            let pending = runtime.pending.lock().map_err(|_| BUSY)?;
            if !pending.as_ref().is_some_and(|item| item.update.version == expected_version && item.package.is_some()) {
                return Err(STALE);
            }
        }
        let stamp=crate::session_stamp().map_err(|_|SIGN_OUT)?;
        // Explicit install rechecks the manifest, but never re-downloads the executable.
        // Network/source errors preserve the verified package without launching it.
        let fresh = fetch_offer(&app, channel).await?;
        // Hold through installer launch, so another command cannot start an authenticated session
        // after the precondition has passed. The Windows updater exits on a successful handoff.
        let accounts = accounts.lock().map_err(|_| BUSY)?;
        only_signed_out(&accounts)?;
        crate::check_stamp(stamp).map_err(|_|SIGN_OUT)?;
        let mut guard = runtime.pending.lock().map_err(|_| BUSY)?;
        let pending = guard.as_ref().ok_or(STALE)?;
        let Some(fresh) = fresh.filter(|offer| same_release(&pending.update, offer)) else {
            *guard = None;
            return Err(CHANGED);
        };
        let bytes = pending.package.as_deref().ok_or(STALE)?;
        let receipt = Receipt { previous: app.package_info().version.to_string(), target: fresh.version.clone() };
        crate::OS.install_after_receipt(
            || receipt.write(&runtime.receipt),
            || crate::check_stamp(stamp).is_ok(),
            SIGN_OUT,
            || fresh.install(bytes).map_err(|_| INSTALL),
        )
        }).await
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn receipt_compares_the_running_version_and_replaces_previous_attempt() {
            let mut seed = [0u8; 8];
            getrandom::fill(&mut seed).unwrap();
            let root = std::env::temp_dir().join(format!("healthdesk-update-receipt-{:016x}", u64::from_le_bytes(seed)));
            std::fs::create_dir(&root).unwrap();
            let path = root.join("receipt.json");
            assert!(Receipt::read(&path).is_none());
            Receipt { previous: "0.1.0".into(), target: "0.2.0".into() }.write(&path).unwrap();
            let attempt = Receipt::read(&path).unwrap();
            assert_eq!(attempt.outcome("0.2.0").applied,Some(true));
            assert_eq!(attempt.outcome("0.1.0").applied,Some(false));
            assert_eq!(attempt.outcome("0.3.0").applied,None);
            Receipt { previous: "0.2.0".into(), target: "0.3.0".into() }.write(&path).unwrap();
            assert_eq!(Receipt::read(&path).unwrap().outcome("0.2.0").target_version, "0.3.0");
            std::fs::write(&path, vec![b'x'; 1025]).unwrap();
            assert!(Receipt::read(&path).is_none());
            std::fs::remove_dir_all(root).unwrap();
        }

        #[test]
        fn update_urls_are_plain_https() {
            assert!(safe_url(&Url::parse("https://updates.example.org/candidate/v1.exe").unwrap()));
            for url in [
                "http://updates.example.org/v1.exe",
                "https://user@updates.example.org/v1.exe",
                "https://updates.example.org/v1.exe?t=1",
                "https://updates.example.org/v1.exe#test",
            ] {
                assert!(!safe_url(&Url::parse(url).unwrap()), "{url}");
            }
        }

        #[test]
        fn update_gate_rejects_a_signed_in_account() {
            let mut seed = [0u8; 8];
            getrandom::fill(&mut seed).unwrap();
            let root = std::env::temp_dir().join(format!("healthdesk-updater-test-{:016x}", u64::from_le_bytes(seed)));
            let mut accounts = Accounts::new(root.clone()).unwrap();
            assert_eq!(only_signed_out(&accounts), Ok(()));
            let family = accounts.authenticate("candidate-user", "synth-pass-2026", true).unwrap();
            assert_eq!(only_signed_out(&accounts), Err(SIGN_OUT));
            accounts.enter(&family.token, &family.members[0].id).unwrap();
            accounts.lock_current();
            assert_eq!(only_signed_out(&accounts), Err(SIGN_OUT));
            accounts.logout();
            assert_eq!(only_signed_out(&accounts), Ok(()));
            drop(accounts);
            std::fs::remove_dir_all(root).unwrap();
        }
    }
}
#[cfg(all(windows, feature = "app-updater"))]
pub use candidate::*;

#[cfg(not(all(windows, feature = "app-updater")))]
mod disabled {
    use super::{AppHandle, Info, Offer, DISABLED};

    #[tauri::command]
    pub fn app_update_info(app: AppHandle) -> Info {
        Info { enabled: false, current_version: app.package_info().version.to_string(), last_attempt: None }
    }
    #[tauri::command]
    pub fn app_update_check() -> healthdesk::CommandResult<Option<Offer>> {
        healthdesk::command_result("app_update_check", Err(DISABLED))
    }
    #[tauri::command]
    pub fn app_update_download() -> healthdesk::CommandResult<bool> {
        healthdesk::command_result("app_update_download", Err(DISABLED))
    }
    #[tauri::command]
    pub fn app_update_transfer_status() -> healthdesk::CommandResult<Option<healthdesk::app_update_transfer::TransferProgress>> {
        healthdesk::command_result("app_update_transfer_status", Err(DISABLED))
    }
    #[tauri::command]
    pub fn app_update_cancel_download() -> healthdesk::CommandResult<bool> {
        healthdesk::command_result("app_update_cancel_download", Err(DISABLED))
    }
    #[tauri::command]
    pub fn app_update_install() -> healthdesk::CommandResult<()> {
        healthdesk::command_result("app_update_install", Err(DISABLED))
    }
}
#[cfg(not(all(windows, feature = "app-updater")))]
pub use disabled::*;
