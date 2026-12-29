use super::*;
use crate::error_codes as ec;
use sha2::{Digest, Sha256};
use std::io::Write;

#[derive(Serialize)]
pub struct ExportSnapshot {
    pub session: Session,
    pub stamp: String,
    #[cfg(all(test, feature = "sport-workbench-candidate"))]
    #[serde(skip)]
    pub(crate) sport_heads: std::collections::BTreeMap<String,(String,String,i64)>,
}
fn hash(data: &impl Serialize) -> Result<String> {
    Ok(Sha256::digest(serde_json::to_vec(data).storage()?)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}
pub(super) fn csv_cell(s: &str) -> String {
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
impl Vault {
    pub fn export_snapshot(&mut self, token: &str) -> Result<ExportSnapshot> {
        let guard = self.operation_guard(token)?;
        let session = self.refresh(token)?;
        let stamp=hash(&session)?;
        #[cfg(all(test, feature = "sport-workbench-candidate"))]
        let sport_heads=self.sport_export_heads(token,&session)?;
        #[cfg(all(test, feature = "sport-workbench-candidate"))]
        let stamp=if sport_heads.is_empty(){stamp}else{hash(&(&stamp,&sport_heads))?};
        guard.check()?;
        Ok(ExportSnapshot {
            stamp, session,
            #[cfg(all(test, feature = "sport-workbench-candidate"))]
            sport_heads,
        })
    }
    pub fn export_folder(&mut self, token: &str) -> Result<PathBuf> {
        let guard=self.operation_guard(token)?;
        let folder = self
            .root
            .join("exports")
            .join(&self.active.as_ref().ok_or(crate::error_codes::SESSION_LOCKED)?.profile);
        fs::create_dir_all(&folder).storage()?;
        staging::recover_plaintext_stages(&folder)?;
        guard.check()?;
        Ok(folder)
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
        let dir=path.parent().ok_or(ec::INPUT_INVALID)?;
        let (stage,mut file)=staging::PlaintextStage::new(dir,&export)?;
        let written=(||{
            for chunk in bytes.chunks(64*1024) {check()?;file.write_all(chunk).storage()?;}
            file.sync_all().storage()
        })();
        drop(file);
        written?;
        check()?;
        stage.finish(&path)?;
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
            let mut a=Accounts::new(root.clone())?;
            let m=a.authenticate("Synthetic lifecycle export","Synthetic export pass!",true)?;
            let session=a.enter(&m.token,&m.self_member_id)?;
            let token=&session.token;
            let entry:Entry=serde_json::from_value(serde_json::json!({"id":id()?,"kind":"weight","date":"2026-12-18","time":"08:00","zone":"UTC","offset":0,"values":["61.20"],"context":"","note":"Synthetic"})).storage()?;
            a.current()?.add(token,entry.clone())?;
            let stamp=a.current()?.export_snapshot(token)?.stamp;
            let data:crate::PrepareRequest=serde_json::from_value(serde_json::json!({"stamp":stamp,"selection":{"schemaVersion":1,"locale":"en","format":"json","from":entry.date,"to":entry.date,"categories":["weight"],"selected":[{"ref":{"kind":"daily","id":entry.id,"revision":1},"optionalFields":["note"]}],"includeMemberName":false}})).storage()?;
            let permit=a.prepare_ordinary_export(token,&data)?;
            let commit:crate::CommitRequest=serde_json::from_value(serde_json::json!({"permit":permit.permit,"digest":permit.digest})).storage()?;
            let folder=a.current()?.export_folder(token)?;
            let vault_root=a.current()?.root.clone();
            let checks = Cell::new(0);
            // Simulate native lifecycle invalidation at delivery boundary.
            let interrupted = || {
                checks.set(checks.get()+1);
                if checks.get()==3 {
                    let files=fs::read_dir(&folder).unwrap().collect::<std::io::Result<Vec<_>>>().unwrap();
                    assert_eq!(files.len(),1);
                    assert!(files[0].file_type().unwrap().is_dir());
                    assert!(fs::read_to_string(files[0].path().join("output.partial")).unwrap().contains("Synthetic"));
                }
                checks.get() >= 3
            };
            assert_eq!(a.commit_ordinary_export_guarded(token,&commit,interrupted), Err(ec::SESSION_LOCKED));
            assert!(checks.get() >= 3);
            assert!(fs::read_dir(a.current()?.export_folder(token)?).storage()?.next().is_none());
            assert!(matches!(a.commit_ordinary_export(token,&commit),Err(ec::EXPORT_CONFIRMATION_EXPIRED)));
            // No orphan plaintext from our aborted staging operation.
            let staged = vault_root.join(".staging");
            if staged.exists() {
                assert!(fs::read_dir(&staged).storage()?.all(|e| e.is_ok_and(|e|e.file_name()=="writer.lock")));
            }
            Ok(())
        })();
        let _=fs::remove_dir_all(root);
        result
    }
}
