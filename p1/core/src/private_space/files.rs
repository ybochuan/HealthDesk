//! Immutable original bytes. Only random ids and individually sealed blobs
//! live outside the private history. The manifest covers even detached files.
use super::*;
use base64::{engine::general_purpose::STANDARD, Engine};
use image::{codecs::png::PngDecoder, ImageDecoder};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, io::Cursor};

pub(super) const SQL: &str =
    "CREATE TABLE private_files(id TEXT PRIMARY KEY NOT NULL, payload BLOB NOT NULL);";
pub(super) const MAX: usize = 1024 * 1024;
pub(super) const TOTAL: usize = 16 * MAX;
pub(super) const COUNT: usize = 128;
pub(super) type Index = BTreeMap<String, [u8; 32]>;

pub(super) fn index(db: &Connection) -> Result<Index> {
    let mut result = Index::new();
    let mut total = 0;
    let mut q = db
        .prepare("SELECT id,payload FROM private_files")
        .storage()?;
    let mut rows = q.query([]).storage()?;
    while let Some(row) = rows.next().storage()? {
        let id: String = row.get(0).storage()?;
        let data = row.get_ref(1).storage()?.as_blob().map_err(|_| crate::error_codes::INPUT_INVALID)?;
        if !is_id(&id) || !(OVERHEAD + 1..=MAX + OVERHEAD).contains(&data.len()) {
            return Err(crate::error_codes::INPUT_INVALID);
        }
        total += data.len();
        if total > TOTAL
            || result.len() >= 128
            || result.insert(id, Sha256::digest(data).into()).is_some()
        {
            return Err(crate::error_codes::INPUT_INVALID);
        }
    }
    Ok(result)
}

pub(crate) fn copy_files(
    src: &Connection,
    tx: &rusqlite::Transaction<'_>,
    e: &Envelope,
) -> Result<()> {
    if let Some(index) = &e.files {
        let mut get = src
            .prepare("SELECT payload FROM private_files WHERE id=?")
            .storage()?;
        let mut insert = tx
            .prepare("INSERT INTO private_files VALUES(?,?)")
            .storage()?;
        for id in index.keys() {
            let data: Vec<u8> = get.query_row([id], |r| r.get(0)).storage()?;
            insert.execute(params![id, data]).storage()?;
        }
    }
    Ok(())
}

pub(super) fn index_v15(db: &Connection, module: PrivateModule) -> Result<Index> {
    let mut result = Index::new();
    let mut total = 0usize;
    let mut q = db
        .prepare("SELECT id,payload FROM private_objects WHERE module=?")
        .storage()?;
    let mut rows = q.query([module.code()]).storage()?;
    while let Some(row) = rows.next().storage()? {
        let id: String = row.get(0).storage()?;
        let data = row.get_ref(1).storage()?.as_blob().map_err(|_| crate::error_codes::INPUT_INVALID)?;
        if !is_id(&id) || !(OVERHEAD + 1..=MAX + OVERHEAD).contains(&data.len()) {
            return Err(crate::error_codes::INPUT_INVALID);
        }
        total += data.len();
        if total > TOTAL
            || result.len() >= COUNT
            || result.insert(id, Sha256::digest(data).into()).is_some()
        {
            return Err(crate::error_codes::INPUT_INVALID);
        }
    }
    Ok(result)
}

pub(super) fn refs_v15(db: &Connection, module: PrivateModule) -> Result<Index> {
    let mut q = db
        .prepare("SELECT id,digest FROM private_refs WHERE module=?")
        .storage()?;
    let mut rows = q.query([module.code()]).storage()?;
    let mut result = Index::new();
    while let Some(row) = rows.next().storage()? {
        let id: String = row.get(0).storage()?;
        let digest = row.get_ref(1).storage()?.as_blob().map_err(|_| crate::error_codes::INPUT_INVALID)?;
        let digest: [u8; 32] = digest.try_into().map_err(|_| crate::error_codes::INPUT_INVALID)?;
        if !is_id(&id) || result.len() >= COUNT || result.insert(id, digest).is_some() {
            return Err(crate::error_codes::INPUT_INVALID);
        }
    }
    Ok(result)
}

pub(super) fn copy_objects_v15(
    src: &Connection,
    tx: &rusqlite::Transaction<'_>,
    module: PrivateModule,
    index: &Index,
) -> Result<()> {
    let mut get = src
        .prepare("SELECT payload FROM private_objects WHERE module=? AND id=?")
        .storage()?;
    let mut insert = tx
        .prepare("INSERT INTO private_objects VALUES(?,?,?)")
        .storage()?;
    for id in index.keys() {
        let data: Vec<u8> = get
            .query_row(params![module.code(), id], |r| r.get(0))
            .storage()?;
        insert.execute(params![module.code(), id, data]).storage()?;
    }
    Ok(())
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Asset {
    pub id: String,
    pub name: String,
    pub digest: String,
    pub size: usize,
}
fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
fn context(module: PrivateModule, salt: &[u8; 16], owner: &str, id: &str) -> Vec<u8> {
    [
        module.context(b"/png-v14", salt),
        owner.as_bytes().to_vec(),
        id.as_bytes().to_vec(),
    ]
    .concat()
}
fn jpeg(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".jpg") || lower.ends_with(".jpeg") && lower.len() > 5
}
fn valid_name(name: &str) -> bool {
    name.len() <= 255
        && name.len() > 4
        && (name.to_ascii_lowercase().ends_with(".png") || jpeg(name))
        && !name.contains(['/', '\\', ':'])
        && !name.chars().any(char::is_control)
}
pub(crate) fn decode_image(name: &str, data: &str, allow_jpeg: bool) -> Result<Zeroizing<Vec<u8>>> {
        if !valid_name(name) || data.len() > MAX.div_ceil(3) * 4 {
            return Err(crate::error_codes::PRIVATE_FILE_INVALID);
        }
        let bytes = Zeroizing::new(STANDARD.decode(data).map_err(|_| crate::error_codes::PRIVATE_FILE_INVALID)?);
        if bytes.is_empty() || bytes.len() > MAX {
            return Err(crate::error_codes::PRIVATE_FILE_INVALID);
        }
        let mut limits = image::Limits::default();
        limits.max_image_width = Some(2048);
        limits.max_image_height = Some(2048);
        limits.max_alloc = Some(32 * 1024 * 1024);
        if jpeg(name) {
            if !allow_jpeg || !bytes.starts_with(&[0xff, 0xd8])
                || !bytes.ends_with(&[0xff, 0xd9]) {
                return Err(crate::error_codes::PRIVATE_FILE_INVALID);
            }
            let mut reader = image::ImageReader::with_format(Cursor::new(bytes.as_slice()), image::ImageFormat::Jpeg);
            reader.limits(limits);
            let decoder = reader.into_decoder().map_err(|_| crate::error_codes::PRIVATE_FILE_INVALID)?;
            let (w, h) = decoder.dimensions();
            if w == 0 || h == 0 || w > 2048 || h > 2048 || decoder.total_bytes() > 32 * 1024 * 1024 {
                return Err(crate::error_codes::PRIVATE_FILE_INVALID);
            }
            let mut pixels = Zeroizing::new(vec![0; decoder.total_bytes() as usize]);
            decoder.read_image(&mut pixels).map_err(|_| crate::error_codes::PRIVATE_FILE_INVALID)?;
        } else {
        let png = PngDecoder::with_limits(Cursor::new(bytes.as_slice()), limits)
            .map_err(|_| crate::error_codes::PRIVATE_FILE_INVALID)?;
        if png.is_apng().map_err(|_| crate::error_codes::PRIVATE_FILE_INVALID)? || png.total_bytes() > 32 * 1024 * 1024 {
            return Err(crate::error_codes::PRIVATE_FILE_INVALID);
        }
        let mut pixels = Zeroizing::new(vec![0; png.total_bytes() as usize]);
        png.read_image(&mut pixels).map_err(|_| crate::error_codes::PRIVATE_FILE_INVALID)?;
        }
        Ok(bytes)
}

impl Asset {
    pub(super) fn validate(&self, module: Option<PrivateModule>) -> bool {
        is_id(&self.id)
            && valid_name(&self.name)
            && (!jpeg(&self.name) || module == Some(PrivateModule::LinkTest))
            && (1..=MAX).contains(&self.size)
            && self.digest.len() == 64
    }
    pub(super) fn prepare(
        module: PrivateModule,
        key: &Key,
        salt: &[u8; 16],
        owner: &str,
        name: &str,
        data: &str,
    ) -> Result<(Self, Vec<u8>)> {
        let bytes = decode_image(name, data, module == PrivateModule::LinkTest)?;
        let id = id()?;
        let payload = seal(key, &context(module, salt, owner, &id), &bytes)?;
        Ok((
            Self {
                id,
                name: name.into(),
                size: bytes.len(),
                digest: digest(&bytes),
            },
            payload,
        ))
    }
    pub(super) fn insert(&self, tx: &rusqlite::Transaction<'_>, data: &[u8]) -> Result<()> {
        let (count, used): (usize, usize) = tx
            .query_row(
                "SELECT count(*),coalesce(sum(length(payload)),0) FROM private_files",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .storage()?;
        if count >= COUNT || used.saturating_add(data.len()) > TOTAL {
            return Err(crate::error_codes::PRIVATE_FULL);
        }
        tx.execute(
            "INSERT INTO private_files VALUES(?,?)",
            params![self.id, data],
        )
        .storage()?;
        Ok(())
    }
    pub(super) fn load(
        &self,
        db: &Connection,
        module: PrivateModule,
        key: &Key,
        salt: &[u8; 16],
        owner: &str,
    ) -> Result<Zeroizing<Vec<u8>>> {
        let data: Vec<u8> = db
            .query_row(
                "SELECT payload FROM private_files WHERE id=?",
                [&self.id],
                |r| r.get(0),
            )
            .storage()?;
        let bytes = unseal(key, &context(module, salt, owner, &self.id), &data)?;
        if self.size != bytes.len() || self.digest != digest(&bytes) {
            return Err(crate::error_codes::INPUT_INVALID);
        }
        Ok(bytes)
    }

    pub(super) fn insert_v15(
        &self,
        tx: &rusqlite::Transaction<'_>,
        module: PrivateModule,
        data: &[u8],
    ) -> Result<()> {
        let (count, used): (usize, usize) = tx
            .query_row(
                "SELECT count(*),coalesce(sum(length(payload)),0) FROM private_objects WHERE module=?",
                [module.code()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .storage()?;
        if count >= COUNT || used.saturating_add(data.len()) > TOTAL {
            return Err(crate::error_codes::PRIVATE_FULL);
        }
        tx.execute(
            "INSERT INTO private_objects VALUES(?,?,?)",
            params![module.code(), self.id, data],
        )
        .storage()?;
        Ok(())
    }

    pub(super) fn load_v15(
        &self,
        db: &Connection,
        module: PrivateModule,
        key: &Key,
        salt: &[u8; 16],
        owner: &str,
    ) -> Result<Zeroizing<Vec<u8>>> {
        let data: Vec<u8> = db
            .query_row(
                "SELECT payload FROM private_objects WHERE module=? AND id=?",
                params![module.code(), self.id],
                |r| r.get(0),
            )
            .storage()?;
        let bytes = unseal(key, &context(module, salt, owner, &self.id), &data)?;
        if self.size != bytes.len() || self.digest != digest(&bytes) {
            return Err(crate::error_codes::INPUT_INVALID);
        }
        Ok(bytes)
    }
}
