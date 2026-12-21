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
impl Vault {
    pub fn export_snapshot(&mut self, token: &str) -> Result<ExportSnapshot> {
        let session = self.refresh(token)?;
        Ok(ExportSnapshot {
            stamp: hash(&session)?,
            session,
        })
    }
    pub fn prepare_export(
        &mut self,
        token: &str,
        stamp: &str,
        data: &ExportData,
    ) -> Result<String> {
        if self.export_snapshot(token)?.stamp != stamp {
            return Err(ec::EXPORT_CONFIRMATION_EXPIRED);
        }
        data.verify()?;
        let nonce = id()?;
        self.active.as_mut().ok_or(crate::error_codes::SESSION_LOCKED)?.permit = Some(Permit {
            nonce: nonce.clone(),
            stamp: stamp.into(),
            digest: hash(data)?,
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
        self.db(token)?;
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
            return Ok(String::new());
        }
        let bytes = data.bytes()?;
        let name = format!("HealthDesk-{}.{}", id()?, data.format);
        let path = self.export_folder(token)?.join(&name);
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .storage()?;
        if file
            .write_all(&bytes)
            .and_then(|_| file.sync_all())
            .is_err()
        {
            drop(file);
            let _ = fs::remove_file(path);
            return Err(ec::STORAGE_FAILED);
        }
        Ok(name)
    }
}
