//! Explicit, Windows-only program updates. No account details are included in requests.
use serde::Serialize;
use tauri::AppHandle;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Info {
    enabled: bool,
    current_version: String,
}
#[derive(Serialize)]
pub struct Offer {
    version: String,
    notes: String,
}
const DISABLED: &str = "appUpdateDisabled";

#[cfg(all(windows, feature = "app-updater"))]
mod candidate {
    use super::{AppHandle, Info, Offer, DISABLED};
    use healthdesk::{Accounts, Result};
    use std::{
        fs::{File, OpenOptions},
        os::windows::fs::OpenOptionsExt,
        path::Path,
        sync::{atomic::{AtomicBool, Ordering}, Mutex},
        time::Duration,
    };
    use tauri::{Manager, State, Url};
    use tauri_plugin_updater::{Update, UpdaterExt};

    const ID: &str = "dev.healthdesk.updatercandidate";
    const MAX_PACKAGE: u64 = 512 * 1024 * 1024;
    const BAD_SOURCE: &str = "appUpdateSource";
    const NETWORK: &str = "appUpdateNetwork";
    const BAD_PACKAGE: &str = "appUpdatePackage";
    const STALE: &str = "appUpdateStale";
    const BUSY: &str = "appUpdateBusy";
    const SIGN_OUT: &str = "appUpdateSignOut";
    const INSTALL: &str = "appUpdateInstall";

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
        busy: AtomicBool,
        _instance: File,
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
    pub fn candidate_root(app: &AppHandle, root: &Path) -> std::io::Result<Runtime> {
        if app.config().identifier != ID {
            return Err(std::io::Error::other("updater candidate requires its isolated app identifier"));
        }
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
        Ok(Runtime { channel, pending: Mutex::new(None), busy: AtomicBool::new(false), _instance: instance })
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
        only_signed_out(&guard)
    }

    #[tauri::command]
    pub fn app_update_info(app: AppHandle, runtime: State<'_, Runtime>) -> Info {
        Info { enabled: runtime.channel.is_some(), current_version: app.package_info().version.to_string() }
    }
    #[tauri::command]
    pub async fn app_update_check(
        app: AppHandle, runtime: State<'_, Runtime>, accounts: State<'_, Mutex<Accounts>>,
    ) -> Result<Option<Offer>> {
        let (channel, _operation) = runtime.begin()?;
        check_signed_out(&accounts)?;
        *runtime.pending.lock().map_err(|_| BUSY)? = None;
        let updater = app.updater_builder()
            .endpoints(vec![channel.endpoint.clone()]).map_err(|_| BAD_SOURCE)?
            .pubkey(channel.key)
            .timeout(Duration::from_secs(20))
            .configure_client(|client| client.redirect(reqwest::redirect::Policy::none()))
            .build().map_err(|_| BAD_SOURCE)?;
        let Some(update) = updater.check().await.map_err(|_| NETWORK)? else { return Ok(None) };
        check_signed_out(&accounts)?;
        if !safe_url(&update.download_url) || update.download_url.origin() != channel.endpoint.origin() {
            return Err(BAD_SOURCE);
        }
        let offer = Offer {
            version: update.version.clone(),
            // Display this as plain text, never HTML or a link.
            notes: update.body.as_deref().unwrap_or("").chars().filter(|c| !c.is_control() || *c == '\n').take(1600).collect(),
        };
        *runtime.pending.lock().map_err(|_| BUSY)? = Some(Pending { update, package: None });
        Ok(Some(offer))
    }
    fn get_package(update: &Update) -> Result<Vec<u8>> {
        let http: ureq::Agent = ureq::Agent::config_builder().https_only(true)
            .max_redirects(0).timeout_global(Some(Duration::from_secs(300))).build().into();
        let mut body = http.get(update.download_url.as_str()).header("Accept-Encoding", "identity")
            .call().map_err(|_| NETWORK)?;
        if body.status().as_u16() != 200 { return Err(NETWORK); }
        let bytes = body.body_mut().with_config().limit(MAX_PACKAGE).read_to_vec().map_err(|_| NETWORK)?;
        update.verify(&bytes).map_err(|_| BAD_PACKAGE)?;
        Ok(bytes)
    }
    #[tauri::command]
    pub async fn app_update_download(
        runtime: State<'_, Runtime>, accounts: State<'_, Mutex<Accounts>>, expected_version: String,
    ) -> Result<()> {
        let (_, _operation) = runtime.begin()?;
        check_signed_out(&accounts)?;
        let update = {
            let guard = runtime.pending.lock().map_err(|_| BUSY)?;
            let pending = guard.as_ref().filter(|item| item.update.version == expected_version).ok_or(STALE)?;
            if pending.package.is_some() { return Ok(()); }
            pending.update.clone()
        };
        let bytes = tauri::async_runtime::spawn_blocking(move || get_package(&update)).await.map_err(|_| NETWORK)??;
        check_signed_out(&accounts)?;
        let mut guard = runtime.pending.lock().map_err(|_| BUSY)?;
        let pending = guard.as_mut().filter(|item| item.update.version == expected_version).ok_or(STALE)?;
        pending.package = Some(bytes);
        Ok(())
    }
    #[tauri::command]
    pub async fn app_update_install(
        runtime: State<'_, Runtime>, accounts: State<'_, Mutex<Accounts>>, expected_version: String,
    ) -> Result<()> {
        let (_, _operation) = runtime.begin()?;
        // Hold through installer launch, so another command cannot start an authenticated session
        // after the precondition has passed. The Windows updater exits on a successful handoff.
        let accounts = accounts.lock().map_err(|_| BUSY)?;
        only_signed_out(&accounts)?;
        let guard = runtime.pending.lock().map_err(|_| BUSY)?;
        let pending = guard.as_ref().filter(|item| item.update.version == expected_version).ok_or(STALE)?;
        let bytes = pending.package.as_deref().ok_or(STALE)?;
        pending.update.install(bytes).map_err(|_| INSTALL)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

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
    use healthdesk::Result;

    #[tauri::command]
    pub fn app_update_info(app: AppHandle) -> Info {
        Info { enabled: false, current_version: app.package_info().version.to_string() }
    }
    #[tauri::command]
    pub fn app_update_check() -> Result<Option<Offer>> { Err(DISABLED) }
    #[tauri::command]
    pub fn app_update_download() -> Result<()> { Err(DISABLED) }
    #[tauri::command]
    pub fn app_update_install() -> Result<()> { Err(DISABLED) }
}
#[cfg(not(all(windows, feature = "app-updater")))]
pub use disabled::*;
