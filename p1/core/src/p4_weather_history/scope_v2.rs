//! Archive-only scope metadata namespace. Legacy readers/copiers must reject it,
//! not infer Full from the absence of the old W12 bundle.
use crate::{error_codes as ec, Result, Storage};
use rusqlite::Connection;

const BAD: &str = ec::RESTORE_SCHEMA_UNSUPPORTED;

fn main_reserved(db: &Connection) -> Result<bool> {
    db.prepare("SELECT 1 FROM main.sqlite_schema
        WHERE lower(name) GLOB 'member_archive_scope_*'
           OR lower(tbl_name) GLOB 'member_archive_scope_*'")
        .storage()?.exists([]).storage()
}

fn temp_reserved(db: &Connection) -> Result<bool> {
    db.prepare("SELECT 1 FROM temp.sqlite_schema
        WHERE lower(name) GLOB 'member_archive_scope_*'
           OR lower(tbl_name) GLOB 'member_archive_scope_*'")
        .storage()?.exists([]).storage()
}

/// This candidate intentionally has no v2 archive copy/restore route. Both
/// ordinary live profiles and every legacy Full reader fail closed even if a
/// scope header's bytes or its case/future version otherwise look valid.
pub(crate) fn reject_legacy_header(db: &Connection) -> Result<()> {
    if main_reserved(db)? || temp_reserved(db)? {
        return Err(BAD);
    }
    Ok(())
}
