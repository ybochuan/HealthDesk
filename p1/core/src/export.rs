use super::*;
use crate::error_codes as ec;
use sha2::{Digest, Sha256};
use std::io::Write;

#[derive(Serialize)]
pub struct ExportSnapshot {
    pub session: Session,
    pub stamp: String,
}
#[derive(Deserialize, Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct ExportData {
    pub format: String,
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub scope: String,
}
pub(super) struct Permit {
    nonce: String,
    stamp: String,
    digest: String,
    created: Instant,
}
fn hash(data: &impl Serialize) -> Result<String> {
    Ok(Sha256::digest(serde_json::to_vec(data).storage()?)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}
fn csv_cell(s: &str) -> String {
    let guard = if s
        .trim_start_matches(|c: char| c.is_whitespace() || c.is_control() || c == '\u{feff}')
        .starts_with(['=', '+', '-', '@', '＝', '＋', '－', '＠'])
    {
        "'"
    } else {
        ""
    };
    format!("\"{guard}{}\"", s.replace('"', "\"\""))
}
impl ExportData {
    fn verify(&self) -> Result<()> {
        if !matches!(self.format.as_str(), "csv" | "json" | "print")
            || self.headers.is_empty()
            || self.headers.len() > 32
            || self.rows.is_empty()
            || self.rows.len() > 50000
            || self.rows.iter().any(|r| r.len() != self.headers.len())
            || self.scope.len() > 4 * 1024 * 1024
            || self
                .rows
                .iter()
                .flatten()
                .chain(&self.headers)
                .map(|s| s.len())
                .sum::<usize>()
                > 16 * 1024 * 1024
        {
            return Err(ec::EXPORT_TOO_LARGE);
        }
        Ok(())
    }
    fn bytes(&self) -> Result<Vec<u8>> {
        if self.format == "json" {
            let records: Vec<_> = self
                .rows
                .iter()
                .map(|r| {
                    self.headers
                        .iter()
                        .zip(r)
                        .collect::<std::collections::BTreeMap<_, _>>()
                })
                .collect();
            return serde_json::to_vec_pretty(
                &serde_json::json!({"schema":"HealthDesk/1","records":records}),
            )
            .storage();
        }
        let mut out = String::from("\u{feff}");
        for row in std::iter::once(&self.headers).chain(&self.rows) {
            out.push_str(
                &row.iter()
                    .map(|s| csv_cell(s))
                    .collect::<Vec<_>>()
                    .join(","),
            );
            out.push_str("\r\n");
        }
        Ok(out.into_bytes())
    }
}
// The staging bytes are intentionally in the user-authorized plaintext export
// directory, never among encrypted DB staging artifacts. A hard process kill may
// leave an explicitly named .partial export there; it is not a published export.
struct PendingExport(PathBuf);
impl Drop for PendingExport {
    fn drop(&mut self) { let _ = fs::remove_file(&self.0); }
}
impl Vault {
    pub fn export_snapshot(&mut self, token: &str) -> Result<ExportSnapshot> {
        let guard = self.operation_guard(token)?;
        let session = self.refresh(token)?;
        let stamp=hash(&session)?;
        guard.check()?;
        Ok(ExportSnapshot { stamp, session })
    }
    pub fn prepare_export(
        &mut self,
        token: &str,
        stamp: &str,
        data: &ExportData,
    ) -> Result<String> {
        let guard = self.operation_guard(token)?;
        if self.export_snapshot(token)?.stamp != stamp {
            return Err(ec::EXPORT_CONFIRMATION_EXPIRED);
        }
        data.verify()?;
        let nonce = id()?;
        let digest=hash(data)?;
        guard.check()?;
        self.active.as_mut().ok_or(crate::error_codes::SESSION_LOCKED)?.permit = Some(Permit {
            nonce: nonce.clone(),
            stamp: stamp.into(),
            digest,
            created: Instant::now(),
        });
        Ok(nonce)
    }
    pub fn export_folder(&mut self, token: &str) -> Result<PathBuf> {
        self.db(token)?;
        let folder = self
            .root
            .join("exports")
            .join(&self.active.as_ref().ok_or(crate::error_codes::SESSION_LOCKED)?.profile);
        fs::create_dir_all(&folder).storage()?;
        Ok(folder)
    }
    pub fn commit_export(&mut self, token: &str, nonce: &str, data: &ExportData) -> Result<String> {
        self.commit_export_guarded(token, nonce, data, || false)
    }
    pub fn commit_export_guarded(
        &mut self, token: &str, nonce: &str, data: &ExportData,
        interrupted: impl Fn() -> bool,
    ) -> Result<String> {
        let guard = self.operation_guard(token)?;
        let permit = self
            .active
            .as_mut()
            .ok_or(crate::error_codes::SESSION_LOCKED)?
            .permit
            .take()
            .ok_or(ec::EXPORT_CONFIRMATION_EXPIRED)?;
        if permit.nonce != nonce
            || permit.created.elapsed() > Duration::from_secs(120)
            || permit.digest != hash(data)?
            || permit.stamp != self.export_snapshot(token)?.stamp
        {
            return Err(ec::EXPORT_CONFIRMATION_EXPIRED);
        }
        if data.format == "print" {
            guard.check()?;
            if interrupted() { return Err(ec::SESSION_LOCKED); }
            return Ok(String::new());
        }
        let bytes = zeroize::Zeroizing::new(data.bytes()?);
        self.write_guarded_export(token, &guard, &data.format, &bytes, interrupted)
    }

    // Stage only a new, user-authorized export; no partial data at the final
    // path. Recheck after writing/fsync and again immediately after publication.
    // Ordinary error paths remove our unpublished .partial file. A file already
    // transferred outside the app cannot be recalled.
    pub(super) fn write_guarded_export(
        &mut self, token: &str, guard: &OperationGuard, extension: &str,
        bytes: &[u8], interrupted: impl Fn() -> bool,
    ) -> Result<String> {
        if !matches!(extension, "csv" | "json") { return Err(ec::INPUT_INVALID); }
        let check = || {
            guard.check()?;
            if interrupted() { return Err(ec::SESSION_LOCKED); }
            Ok(())
        };
        check()?;
        let export = id()?;
        let name = format!("HealthDesk-{export}.{extension}");
        let path = self.export_folder(token)?.join(&name);
        let _writer = staging::Writer::acquire(self)?;
        let partial = path.with_extension("partial");
        let mut file=fs::OpenOptions::new().write(true).create_new(true)
            .open(&partial).storage()?;
        let stage=PendingExport(partial);
        let written=file.write_all(bytes).and_then(|_|file.sync_all()).storage();
        drop(file);
        written?;
        check()?;
        staging::publish(&stage.0, &path)?;
        if let Err(error) = check() {
            fs::remove_file(&path).storage()?;
            return Err(error);
        }
        Ok(name)
    }
}

#[cfg(test)]
mod lifecycle_tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn interrupted_export_removes_unpublished_plaintext_and_consumes_permit() -> Result<()> {
        let root = std::env::temp_dir().join(format!("hd-ia2-export-{}", id()?));
        let result = (|| {
            let mut v = Vault::new(root.clone())?;
            let session = v.unlock(None, "Synthetic export pass!")?;
            let token = &session.token;
            let data = ExportData {
                format: "json".into(),
                headers: vec!["Metric".into()],
                rows: vec![vec!["Synthetic".into()]],
                scope: "synthetic".into(),
            };
            let stamp = v.export_snapshot(token)?.stamp;
            let permit = v.prepare_export(token,&stamp,&data)?;
            let folder = v.export_folder(token)?;
            let checks = Cell::new(0);
            // Simulate native lifecycle invalidation at delivery boundary.
            let interrupted = || {
                checks.set(checks.get()+1);
                if checks.get()==2 {
                    let files=fs::read_dir(&folder).unwrap().collect::<std::io::Result<Vec<_>>>().unwrap();
                    assert_eq!(files.len(),1);
                    assert_eq!(files[0].path().extension().and_then(|s| s.to_str()),Some("partial"));
                    assert!(fs::read_to_string(files[0].path()).unwrap().contains("Synthetic"));
                }
                checks.get() >= 2
            };
            assert_eq!(v.commit_export_guarded(token,&permit,&data,interrupted), Err(ec::SESSION_LOCKED));
            assert!(checks.get() >= 2);
            assert!(fs::read_dir(v.export_folder(token)?).storage()?.next().is_none());
            assert!(matches!(v.commit_export(token,&permit,&data),Err(ec::EXPORT_CONFIRMATION_EXPIRED)));
            // No orphan plaintext from our aborted staging operation.
            let staged = root.join(".staging");
            if staged.exists() {
                assert!(fs::read_dir(&staged).storage()?.all(|e| e.is_ok_and(|e|e.file_name()=="writer.lock")));
            }
            Ok(())
        })();
        let _=fs::remove_dir_all(root);
        result
    }
}
