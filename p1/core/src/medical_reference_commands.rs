use crate::medical_reference::Catalog;
use crate::medical_reference_update::Updater;
use healthdesk::error_codes as ec;
use serde_json::Value;
use std::sync::{Arc, Mutex, atomic::{AtomicU64,Ordering}};
use tauri::State;

type CmdResult<T> = Result<T, &'static str>;
const UNAVAILABLE: &str = ec::INTERNAL_UNAVAILABLE;
const REVOKED: &str = ec::REFERENCE_UPDATE_REVOKED;
const STALE: &str = ec::REFERENCE_UPDATE_STALE;

#[derive(Clone)]
pub struct ReferenceState(Arc<ReferenceRuntime>);
struct ReferenceRuntime {
    updater: Updater,
    updates: Mutex<()>,
    analysis_generation: AtomicU64,
}

impl ReferenceState {
    pub fn new(updater: Updater) -> Self {
        Self(Arc::new(ReferenceRuntime {
            updater,
            updates: Mutex::new(()),
            analysis_generation: AtomicU64::new(0),
        }))
    }

    // A preview cannot accept a WebView-supplied reference version or a
    // withdrawn pack. Do not wait for an in-flight network update while
    // Accounts is held. In-memory generation closes install/rollback ABA.
    pub(crate) fn analysis_reference_stamp(&self) -> CmdResult<healthdesk::AnalysisReferenceStamp> {
        let _guard=self.0.updates.try_lock().map_err(|_| STALE)?;
        let generation=self.0.analysis_generation.load(Ordering::SeqCst);
        if generation%2!=0 { return Err(STALE); }
        let version=self.read(|cat| Ok(cat.version()))?;
        if self.0.analysis_generation.load(Ordering::SeqCst)!=generation { return Err(STALE); }
        Ok(healthdesk::AnalysisReferenceStamp{version,generation})
    }

    // The full catalog was validated immediately before dispatch. This cheap
    // guard checks the native active version, revocation and monotonic update
    // generation at every I/O, without reopening/hashing the full reference
    // pack. No reference content is included in the request. Delivery is
    // separately preceded by another complete catalog validation.
    pub(crate) fn analysis_reference_live_stamp(&self) -> CmdResult<healthdesk::AnalysisReferenceStamp> {
        let _guard=self.0.updates.try_lock().map_err(|_| STALE)?;
        let generation=self.0.analysis_generation.load(Ordering::SeqCst);
        if generation%2!=0 { return Err(STALE); }
        let status=self.0.updater.status()?;
        if status.revoked { return Err(REVOKED); }
        if status.active_version==0 || self.0.analysis_generation.load(Ordering::SeqCst)!=generation { return Err(STALE); }
        Ok(healthdesk::AnalysisReferenceStamp{version:status.active_version,generation})
    }

    fn update<T>(&self, work: impl FnOnce(&Updater) -> CmdResult<T>) -> CmdResult<T> {
        // Only update operations take this lock. No page query or local status waits for HTTP.
        let _guard = self.0.updates.lock().map_err(|_| UNAVAILABLE)?;
        let before=self.0.analysis_generation.load(Ordering::SeqCst);
        let after=before.checked_add(2).ok_or(STALE)?;
        self.0.analysis_generation.store(before+1,Ordering::SeqCst);
        let _=crate::P4_ANALYSIS_PREVIEWS.invalidate();
        let _=crate::P4_ANALYSIS_RUNTIME.invalidate();
        let result=work(&self.0.updater);
        self.0.analysis_generation.store(after,Ordering::SeqCst);
        result
    }

    fn read<T>(&self, query: impl Fn(&Catalog) -> CmdResult<T>) -> CmdResult<T> {
        let updater = &self.0.updater;
        for _ in 0..3 {
            let before = updater.status()?;
            if before.revoked {
                return Err(REVOKED);
            }
            let result = catalog(updater).and_then(|cat| {
                if cat.version() != before.active_version {
                    return Err(STALE);
                }
                query(&cat)
            });

            // The catalog is an in-memory snapshot of an authenticated, immutable version.
            // A check can revoke it or install/rollback can replace it while the query runs.
            // Do not return results (or stale lookup errors) for an observed transition.
            let after = updater.status()?;
            if after.revoked {
                return Err(REVOKED);
            }
            if before.active_version != after.active_version || matches!(&result, Err(STALE)) {
                continue;
            }
            return result;
        }
        Err(STALE)
    }
}

async fn blocking<T: Send + 'static>(
    state: State<'_, ReferenceState>,
    work: impl FnOnce(&ReferenceState) -> CmdResult<T> + Send + 'static,
) -> CmdResult<T> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || work(&state))
        .await
        .map_err(|_| UNAVAILABLE)?
}

fn catalog(updater: &Updater) -> CmdResult<Catalog> {
    match updater.active_path() {
        Ok(Some(path)) => Catalog::open(&path),
        Ok(None) => Catalog::builtin(),
        Err(error) => Err(error),
    }
}

#[tauri::command]
pub async fn medical_reference_info(state: State<'_, ReferenceState>) -> healthdesk::CommandResult<Value> {
    healthdesk::command_result_async("medical_reference_info", async move {
        blocking(state, |s| s.read(Catalog::metadata)).await
    })
    .await
}

#[tauri::command]
pub async fn medical_reference_search(
    state: State<'_, ReferenceState>,
    query: String,
    category: Option<String>,
    limit: Option<usize>,
    offset: Option<usize>,
) -> healthdesk::CommandResult<Value> {
    healthdesk::command_result_async("medical_reference_search", async move {
        blocking(state, move |s| {
            s.read(|cat| {
                cat.search(
                    &query,
                    category.as_deref(),
                    limit.unwrap_or(24),
                    offset.unwrap_or(0),
                )
            })
        })
        .await
    })
    .await
}

#[tauri::command]
pub async fn medical_reference_detail(
    state: State<'_, ReferenceState>,
    id: String,
) -> healthdesk::CommandResult<Value> {
    healthdesk::command_result_async("medical_reference_detail", async move {
        blocking(state, move |s| s.read(|cat| cat.detail(&id))).await
    })
    .await
}

#[tauri::command]
pub async fn medical_update_status(state: State<'_, ReferenceState>) -> healthdesk::CommandResult<Value> {
    healthdesk::command_result_async("medical_update_status", async move {
        blocking(state, |s| {
            serde_json::to_value(s.0.updater.status()?).map_err(|_| UNAVAILABLE)
        })
        .await
    })
    .await
}

#[tauri::command]
pub async fn medical_update_check(
    state: State<'_, ReferenceState>,
    consent: bool,
) -> healthdesk::CommandResult<Value> {
    healthdesk::command_result_async("medical_update_check", async move {
        blocking(state, move |s| {
            s.update(|updater| serde_json::to_value(updater.check(consent)?).map_err(|_| UNAVAILABLE))
        })
        .await
    })
    .await
}

#[tauri::command]
pub async fn medical_update_install(
    state: State<'_, ReferenceState>,
    consent: bool,
    expected_version: u32,
) -> healthdesk::CommandResult<Value> {
    healthdesk::command_result_async("medical_update_install", async move {
        blocking(state, move |s| {
            s.update(|updater| {
                serde_json::to_value(updater.install(consent, expected_version)?)
                    .map_err(|_| UNAVAILABLE)
            })
        })
        .await
    })
    .await
}

#[tauri::command]
pub async fn medical_update_rollback(
    state: State<'_, ReferenceState>,
    expected_version: u32,
    expected_active_version:u32,
) -> healthdesk::CommandResult<Value> {
    healthdesk::command_result_async("medical_update_rollback", async move {
        blocking(state, move |s| {
            s.update(|updater| {
                serde_json::to_value(updater.rollback_expected(expected_active_version,expected_version)?).map_err(|_| UNAVAILABLE)
            })
        })
        .await
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;
    use std::{fs, path::PathBuf, sync::mpsc, thread, time::Duration};

    struct Temp(PathBuf);
    impl Temp {
        fn new() -> Self {
            let mut nonce = [0u8; 16];
            getrandom::fill(&mut nonce).unwrap();
            let id = nonce.iter().map(|b| format!("{b:02x}")).collect::<String>();
            let dir = std::env::temp_dir().join(format!("hd-catalog-read-{id}"));
            fs::create_dir(&dir).unwrap();
            Self(dir)
        }
        fn updater(&self) -> (ReferenceState, u32) {
            let version = Catalog::builtin().unwrap().version();
            (
                ReferenceState::new(Updater::new(self.0.clone(), version)),
                version,
            )
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_paused_update_must_not_block_offline_lookup_and_status() {
        let temp = Temp::new();
        let (state, version) = temp.updater();
        let (started, running) = mpsc::channel();
        let (resume, held) = mpsc::channel();
        let online = state.clone();
        let pending = thread::spawn(move || {
            online.update(|_| {
                // These two channels stand in for a pause during the HTTPS request.
                started.send(()).unwrap();
                held.recv().unwrap();
                Ok(())
            })
        });
        running.recv().unwrap();

        let (done, read) = mpsc::channel();
        let lookup = thread::spawn(move || {
            let result = state.read(|cat| {
                let row = cat.search("", None, 1, 0)?;
                assert_eq!(row["items"].as_array().unwrap().len(), 1);
                Ok(cat.version())
            });
            done.send((result, state.0.updater.status().map(|s| s.active_version)))
                .unwrap();
        });
        let result = read.recv_timeout(Duration::from_secs(2));
        resume.send(()).unwrap();
        pending.join().unwrap().unwrap();
        lookup.join().unwrap();
        assert_eq!(result.unwrap(), (Ok(version), Ok(version)));
        assert!(!temp.0.join("state.sqlite").exists());
    }

    #[test]
    fn drops_result_if_active_version_is_revoked_during_read() {
        let temp = Temp::new();
        let (state, version) = temp.updater();
        let (started, running) = mpsc::channel();
        let (resume, held) = mpsc::channel();
        let reader = state.clone();
        let pending = thread::spawn(move || {
            reader.read(|cat| {
                let result = cat.search("", None, 1, 0);
                started.send(()).unwrap();
                held.recv().unwrap();
                result
            })
        });
        running.recv().unwrap();

        // Mimic the committed withdrawal of the builtin version, after signature
        // and freshness validation. Manifest verification has separate tests.
        state.update(|_| {
            let db = Connection::open(temp.0.join("state.sqlite")).unwrap();
            db.execute_batch("CREATE TABLE head(id INTEGER PRIMARY KEY, seq INTEGER NOT NULL, latest INTEGER NOT NULL, manifest TEXT NOT NULL, active INTEGER NOT NULL);
                              CREATE TABLE revoked(version INTEGER PRIMARY KEY);").unwrap();
            let tx = db.unchecked_transaction().unwrap();
            tx.execute("INSERT INTO head VALUES (1,1,1,'synthetic',?1)",[version]).unwrap();
            tx.execute("INSERT INTO revoked VALUES(?1)",[version]).unwrap();
            tx.commit().unwrap();
            Ok(())
        }).unwrap();
        resume.send(()).unwrap();
        assert_eq!(pending.join().unwrap(), Err(REVOKED));
        assert_eq!(state.read(Catalog::metadata), Err(REVOKED));
    }
}
