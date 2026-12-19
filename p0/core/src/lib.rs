//! Disposable P0 harness. No user files, no persistent keys, no live records.
use rusqlite::{params, Connection, OpenFlags};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
const PDF: &[u8] = include_bytes!("../../fixtures/sample.pdf");
const MANIFEST: &str = include_str!("../../fixtures/anchors.json");

struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn key() -> Result<String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|_| "rng")?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}
fn hash(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}
fn open(path: &Path, k: &str, create: bool) -> Result<Connection> {
    let db = if create {
        Connection::open(path)?
    } else {
        Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?
    };
    // k is always generated internally, never supplied by the webview.
    db.execute_batch(&format!(
        "PRAGMA key=\"x'{k}'\"; PRAGMA temp_store=MEMORY; PRAGMA foreign_keys=ON;"
    ))?;
    let version: String = db.query_row("PRAGMA cipher_version", [], |r| r.get(0))?;
    if version.is_empty() {
        return Err("missing SQLCipher".into());
    }
    let _: i64 = db.query_row("SELECT count(*) FROM sqlite_master", [], |r| r.get(0))?;
    Ok(db)
}
fn setup(db: &Connection) -> Result<()> {
    db.execute_batch("CREATE TABLE artifact(id TEXT PRIMARY KEY,pdf BLOB NOT NULL);
 CREATE TABLE obs(id INTEGER PRIMARY KEY,artifact TEXT REFERENCES artifact(id),page INTEGER,day TEXT UNIQUE,raw TEXT,unit TEXT,bbox TEXT,UNIQUE(artifact,page));
 CREATE TABLE audit(id INTEGER PRIMARY KEY,obs INTEGER REFERENCES obs(id),action TEXT,old_value TEXT,new_value TEXT);
 CREATE TABLE bp(day TEXT PRIMARY KEY,sys INTEGER,dia INTEGER);
 INSERT INTO bp VALUES ('2026-12-01',118,76),('2026-12-03',120,78);
 PRAGMA user_version=1;")?;
    Ok(())
}
// Only for this known one-result-per-page synthetic template.
fn confirm(db: &mut Connection, manifest: &Value, reviewed: &[usize]) -> Result<()> {
    if manifest["sha256"] != hash(PDF) {
        return Err("source mismatch".into());
    }
    let tx = db.transaction()?;
    tx.execute(
        "INSERT OR IGNORE INTO artifact VALUES (?1,?2)",
        params![hash(PDF), PDF],
    )?;
    for &index in reviewed {
        let row = &manifest["rows"][index];
        let f = &row["fields"];
        if f[2] != "本次" || f[6] != "mmol/L" || row["page"].as_u64() != Some(index as u64 + 1) {
            return Err("review required".into());
        }
        let n=tx.execute("INSERT INTO obs(artifact,page,day,raw,unit,bbox) VALUES(?,?,?,?,?,?) ON CONFLICT(artifact,page) DO NOTHING",
   params![hash(PDF),index+1,f[1].as_str(),f[3].as_str(),f[6].as_str(),row["bbox"].to_string()])?;
        if n == 1 {
            tx.execute(
                "INSERT INTO audit(obs,action,new_value) VALUES(?,'confirm',?)",
                params![tx.last_insert_rowid(), f[3].as_str()],
            )?;
        }
    }
    tx.commit()?;
    Ok(())
}
fn snapshot(db: &Connection) -> Result<Value> {
    let mut q = db.prepare("SELECT page,day,raw,unit,bbox FROM obs ORDER BY page")?;
    let rows = q.query_map([], |r| {
        Ok((
            r.get::<_, u32>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, String>(3)?,
            r.get::<_, String>(4)?,
        ))
    })?;
    let mut obs = vec![];
    for row in rows {
        let (page, date, raw, unit, bbox) = row?;
        obs.push(json!({"page":page,"date":date,"raw":raw,"unit":unit,"bbox":serde_json::from_str::<Value>(&bbox)?}));
    }
    let mut q = db.prepare("SELECT day,sys,dia FROM bp ORDER BY day")?;
    let bp = q
        .query_map([], |r| {
            Ok(json!([
                r.get::<_, String>(0)?,
                r.get::<_, u32>(1)?,
                r.get::<_, u32>(2)?
            ]))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut q = db.prepare("SELECT obs,action,old_value,new_value FROM audit ORDER BY id")?;
    let history = q
        .query_map([], |r| {
            Ok(json!([
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<String>>(2)?,
                r.get::<_, String>(3)?
            ]))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(json!({"obs":obs,"bp":bp,"history":history}))
}
fn export(db: &Connection, to: &Path, k: &str) -> Result<()> {
    if to.exists() {
        return Err("destination exists".into());
    }
    db.execute(
        "ATTACH DATABASE ? AS dest KEY ?",
        params![to.to_str().ok_or("path")?, format!("x'{k}'")],
    )?;
    db.query_row("SELECT sqlcipher_export('dest')", [], |_| Ok(()))?;
    db.execute_batch("PRAGMA dest.user_version=1; DETACH DATABASE dest;")?;
    Ok(())
}
fn check(db: &Connection) -> Result<Vec<u8>> {
    let status: String = db.query_row("PRAGMA integrity_check", [], |r| r.get(0))?;
    let ver: i64 = db.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    if ver != 1
        || status != "ok"
        || db.prepare("PRAGMA foreign_key_check")?.exists([])?
        || db.prepare("PRAGMA cipher_integrity_check")?.exists([])?
    {
        return Err("integrity".into());
    }
    let (id, pdf): (String, Vec<u8>) = db.query_row("SELECT id,pdf FROM artifact", [], |r| {
        Ok((r.get(0)?, r.get(1)?))
    })?;
    if hash(&pdf) != id || pdf != PDF {
        return Err("pdf mismatch".into());
    }
    Ok(pdf)
}
pub fn probe() -> Result<(Value, Vec<u8>)> {
    let path = std::env::temp_dir().join(format!("healthdesk-p0-{}", &key()?[..20]));
    fs::create_dir(&path)?;
    let _guard = Scratch(path.clone());
    let original = path.join("a.db");
    let backup = path.join("backup.db");
    let restored = path.join("restored.db");
    let mut db = open(&original, &key()?, true)?;
    let cipher: String = db.query_row("PRAGMA cipher_version", [], |r| r.get(0))?;
    setup(&db)?;
    let manifest: Value = serde_json::from_str(MANIFEST)?;
    confirm(&mut db, &manifest, &[])?;
    let pending = snapshot(&db)?;
    if pending["obs"] != json!([]) {
        return Err("pending became facts".into());
    }
    // Explicit synthetic reviewer decisions; never applied to user records.
    for _ in 0..3 {
        confirm(&mut db, &manifest, &[0, 1, 2])?;
    }
    db.execute_batch("BEGIN; INSERT INTO audit(obs,action,old_value,new_value) SELECT id,'correct',raw,'5.30' FROM obs WHERE page=2; UPDATE obs SET raw='5.30' WHERE page=2; COMMIT;")?;
    let before = snapshot(&db)?;
    if before["obs"].as_array().map(Vec::len) != Some(3)
        || before["history"].as_array().map(Vec::len) != Some(4)
    {
        return Err("duplicate".into());
    }
    let bk = key()?;
    export(&db, &backup, &bk)?;
    drop(db);
    fs::remove_file(&original)?;
    let bytes = fs::read(&backup)?;
    if bytes.starts_with(b"SQLite format") || bytes.windows(5).any(|v| v == b"%PDF-") {
        return Err("plaintext".into());
    }
    if open(&backup, &key()?, false).is_ok() {
        return Err("wrong key".into());
    }
    let mut corrupt = bytes.clone();
    let middle = corrupt.len() / 2;
    corrupt[middle] ^= 1;
    let bad = path.join("damaged.db");
    fs::write(&bad, corrupt)?;
    if open(&bad, &bk, false).and_then(|c| check(&c)).is_ok() {
        return Err("corrupt accepted".into());
    }
    fs::write(&bad, &bytes[..middle])?;
    if open(&bad, &bk, false).and_then(|c| check(&c)).is_ok() {
        return Err("truncated accepted".into());
    }
    let source = open(&backup, &bk, false)?;
    check(&source)?;
    drop(source);
    // SQLite inherits read-only mode on ATTACH. Export from a private copy.
    let staging = path.join("verified-copy.db");
    fs::copy(&backup, &staging)?;
    let source = open(&staging, &bk, true)?;
    check(&source)?;
    let new_key = key()?;
    export(&source, &restored, &new_key)?;
    drop(source);
    let reopened = open(&restored, &new_key, false)?;
    let pdf = check(&reopened)?;
    let after = snapshot(&reopened)?;
    if before != after {
        return Err("restore mismatch".into());
    }
    Ok((
        json!({"cipher":cipher,"snapshot":after,"sha256":hash(&pdf),"backupBytes":bytes.len(),"pendingCount":0,"imports":3,"negativeChecks":["wrongKey","tamper","truncation"]}),
        pdf,
    ))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn restored_evidence_and_revision() {
        let (v, pdf) = probe().unwrap();
        assert_eq!(pdf, PDF);
        let s = &v["snapshot"];
        assert_eq!(s["obs"][1]["raw"], "5.30");
        assert_eq!(s["history"][3][2], "5.3");
        assert_eq!(s["bp"].as_array().unwrap().len(), 2);
        println!(
            "SQLCipher {} · backup {} bytes · 3 negative controls",
            v["cipher"], v["backupBytes"]
        );
    }
    #[test]
    fn review_is_per_row_and_atomic() {
        let mut db = open(Path::new(":memory:"), &key().unwrap(), true).unwrap();
        setup(&db).unwrap();
        let mut m: Value = serde_json::from_str(MANIFEST).unwrap();
        m["rows"][2]["min_confidence"] = json!(0.02);
        confirm(&mut db, &m, &[0]).unwrap();
        assert_eq!(snapshot(&db).unwrap()["obs"].as_array().unwrap().len(), 1);
        m["rows"][2]["fields"][6] = json!("?");
        assert!(confirm(&mut db, &m, &[1, 2]).is_err());
        assert_eq!(snapshot(&db).unwrap()["obs"].as_array().unwrap().len(), 1);
        m["sha256"] = json!("bad");
        assert!(confirm(&mut db, &m, &[1]).is_err());
    }
}
