//! R2 .hdi is a bounded offline carrier for exact R0 bytes, never a credential.
//! No paths, member identities, target selections, JSON recovery or persistence here.
use crate::{error_codes as ec, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::de::{SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, HashSet},
    fmt,
    marker::PhantomData,
};
#[allow(dead_code)] // decode() remains the published R1 oracle compatibility entry.
mod r0 {
    include!("ingest_contract/r0_shared.rs");
}

pub(crate) const MAX_PACKAGE_BYTES: usize = 8 * 1024 * 1024;
const MAX_DECODED: usize = 6 * 1024 * 1024;
const MAX_GROUPS: usize = 8;
const MAX_BATCHES: usize = 16;
#[derive(Clone, Debug)]
pub(crate) struct Group {
    pub(crate) package_id: String,
    pub(crate) slot_id: String,
    pub(crate) slot_label: String,
    pub(crate) claimed_mode: String,
    pub(crate) batch: Value,
    pub(crate) projections: Vec<Value>,
    pub(crate) digest: String,
    pub(crate) wire_digest: String,
}
/// Stop at the first excess element. A compact JSON containing millions of tiny objects
/// cannot allocate a Vec of them before count validation.
struct Bounded<T, const N: usize>(Vec<T>);
impl<'de, T: Deserialize<'de>, const N: usize> Deserialize<'de> for Bounded<T, N> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        struct V<T, const N: usize>(PhantomData<T>);
        impl<'de, T: Deserialize<'de>, const N: usize> Visitor<'de> for V<T, N> {
            type Value = Bounded<T, N>;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "one to {N} entries")
            }
            fn visit_seq<S: SeqAccess<'de>>(
                self,
                mut s: S,
            ) -> std::result::Result<Self::Value, S::Error> {
                let mut out = Vec::new();
                while out.len() < N {
                    match s.next_element()? {
                        Some(t) => out.push(t),
                        None => break,
                    }
                }
                if out.is_empty()
                    || (out.len() == N && s.next_element::<serde::de::IgnoredAny>()?.is_some())
                {
                    return Err(serde::de::Error::custom("invalid count"));
                }
                Ok(Bounded(out))
            }
        }
        d.deserialize_seq(V::<T, N>(PhantomData))
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    envelope_version: u16,
    package_id: String,
    groups: Bounded<WireGroup, MAX_GROUPS>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WireGroup {
    local_slot_id: String,
    alias_hint: String,
    claimed_mode: String,
    batches: Bounded<WireBatch, MAX_BATCHES>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WireBatch {
    sha256: String,
    r0_base64: String,
}
fn hex(s: &str, n: usize) -> bool {
    s.len() == n
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn valid_alias(s: &str) -> bool {
    s.chars().count()<=32 && !s.chars().any(|c|c.is_control()||matches!(c,'\u{061c}'|'\u{200e}'|'\u{200f}'|'\u{2028}'..='\u{202e}'|'\u{2066}'..='\u{2069}'))
}
fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
/// Stable object-key order even when another production crate enables preserve_order.
/// Arrays and original decimal strings are never sorted or reformatted.
pub(crate) fn canonical_bytes(value: &Value) -> Vec<u8> {
    let mut sorted = value.clone();
    sorted.sort_all_objects();
    serde_json::to_vec(&sorted).expect("in-memory JSON Value is serializable")
}
pub(crate) fn read_batch(bytes: &[u8]) -> Result<Value> {
    let mut b = r0::read_batch(bytes).map_err(|_| ec::INPUT_INVALID)?;
    b.sort_all_objects();
    Ok(b)
}
pub(crate) fn validate_batch(bytes: &[u8]) -> Result<(Value, Vec<Value>, String)> {
    project(read_batch(bytes)?)
}

pub(crate) fn validate_device(bytes: &[u8]) -> Result<(Value, Vec<Value>, String)> {
    project(read_history(bytes, true)?)
}

pub(crate) use r0::MANUAL_WEIGHT;

pub(crate) fn read_history(bytes: &[u8], device: bool) -> Result<Value> {
    let mut batch = r0::read_with_policy(bytes, device).map_err(|_| ec::INPUT_INVALID)?;
    batch.sort_all_objects();
    Ok(batch)
}

fn project(b: Value) -> Result<(Value, Vec<Value>, String)> {
    let projections = r0::project_batch(&b)
        .map_err(|_| ec::INPUT_INVALID)?
        .iter()
        .map(|p| p.stored())
        .collect();
    let digest = hash(&canonical_bytes(&b));
    Ok((b, projections, digest))
}
/// Flatten a validated manifest in wire order; same-slot batches share native review
/// context, not one cross-profile transaction. Nothing is returned for a partial input.
pub(crate) fn parse_manifest(bytes: &[u8]) -> Result<Vec<Group>> {
    if bytes.len() > MAX_PACKAGE_BYTES {
        return Err(ec::INPUT_INVALID);
    }
    let input: Manifest = serde_json::from_slice(bytes).map_err(|_| ec::INPUT_INVALID)?;
    if input.envelope_version != 1 || !hex(&input.package_id, 32) {
        return Err(ec::INPUT_INVALID);
    }
    let mut slots = HashSet::new();
    let mut batches = HashSet::new();
    let mut source_slots = HashMap::new();
    let mut sum = 0usize;
    let mut out = Vec::new();
    for g in input.groups.0 {
        if !hex(&g.local_slot_id, 32)
            || !slots.insert(g.local_slot_id.clone())
            || !valid_alias(&g.alias_hint)
            || !matches!(g.claimed_mode.as_str(), "self" | "delegate")
            || g.batches.0.len() > MAX_BATCHES - out.len()
        {
            return Err(ec::INPUT_INVALID);
        }
        for w in g.batches.0 {
            let s = w.r0_base64.as_bytes();
            if !hex(&w.sha256, 64)
                || s.is_empty()
                || s.len() % 4 != 0
                || s.len() > r0::MAX_WIRE_BYTES.div_ceil(3) * 4
            {
                return Err(ec::INPUT_INVALID);
            }
            // Compute decoded size exactly before allocating. STANDARD enforces padding,
            // rejects whitespace/URL variants and non-zero unused bits. Check round-trip too.
            let pad = if s.ends_with(b"==") {
                2
            } else if s.ends_with(b"=") {
                1
            } else {
                0
            };
            let n = (s.len() / 4) * 3 - pad;
            if n > r0::MAX_WIRE_BYTES || n > MAX_DECODED - sum {
                return Err(ec::INPUT_INVALID);
            }
            let raw = STANDARD.decode(s).map_err(|_| ec::INPUT_INVALID)?;
            if raw.len() != n || STANDARD.encode(&raw).as_bytes() != s || hash(&raw) != w.sha256 {
                return Err(ec::INPUT_INVALID);
            }
            sum += n;
            let (batch, projections, digest) = validate_batch(&raw)?;
            let src = &batch["source"];
            let key = (
                src["namespace"]
                    .as_str()
                    .ok_or(ec::INPUT_INVALID)?
                    .to_owned(),
                src["instance"]
                    .as_str()
                    .ok_or(ec::INPUT_INVALID)?
                    .to_owned(),
            );
            if source_slots
                .insert(key.clone(), g.local_slot_id.clone())
                .is_some_and(|old| old != g.local_slot_id)
                || !batches.insert((
                    key,
                    batch["batch_id"]
                        .as_str()
                        .ok_or(ec::INPUT_INVALID)?
                        .to_owned(),
                ))
            {
                return Err(ec::INPUT_INVALID);
            }
            out.push(Group {
                package_id: input.package_id.clone(),
                slot_id: g.local_slot_id.clone(),
                slot_label: g.alias_hint.clone(),
                claimed_mode: g.claimed_mode.clone(),
                batch,
                projections,
                digest,
                wire_digest: w.sha256,
            });
        }
    }
    Ok(out)
}
#[cfg(test)]
mod tests;

#[cfg(test)]
#[test]
fn m3_manual_contract() {
    use serde_json::json;
    let wire = include_bytes!("ingest_contract/m3.json");
    assert!(validate_batch(wire).is_err());
    let (batch, _, digest) = validate_device(wire).unwrap();
    assert_eq!(
        digest,
        "d1fbb55d8fb81ede871e1d90448272f4b9a3e21a9157f9a3ca06424e0d0bcbec"
    );
    let duplicate = String::from_utf8_lossy(wire)
        .replace(r#""revision": 1"#, r#""revision": 1, "revision": 1"#);
    assert!(validate_device(duplicate.as_bytes()).is_err());
    for (path, value) in [
        ("/source/channel", json!("fixture")),
        ("/source/namespace", json!("android.unknown")),
        ("/events/0/revision", Value::Null),
        ("/events/0/revision", json!(0)),
        ("/events/0/op", json!("delete")),
        ("/events/0/payload/at/zone", Value::Null),
        ("/events/0/payload/at/offset_min", json!(0)),
        ("/events/1/identity", batch["events"][0]["identity"].clone()),
    ] {
        let mut bad = batch.clone();
        *bad.pointer_mut(path).unwrap() = value;
        assert!(validate_device(&canonical_bytes(&bad)).is_err());
    }
    let mut bad = batch;
    bad["events"][0]["member"] = json!("other");
    assert!(validate_device(&canonical_bytes(&bad)).is_err());
    assert!(validate_device(&vec![0; r0::MAX_WIRE_BYTES + 1]).is_err());
}
