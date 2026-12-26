//! Native scoped staging. Failure injection is supplied only by test callers.
use super::*;
use crate::{p4_weather::journal, MemberAuthority, Vault};
use rusqlite::Transaction;
use std::path::{Path, PathBuf};

const SOURCE_DIGEST_DOMAIN: &[u8] = b"HealthDesk/member-archive-scope/v2/native-source-selection";

pub(crate) fn fixture_domains(
    db: &Connection,
) -> Result<std::collections::BTreeMap<String, (usize, String)>> {
    transfer::domains(db, &|| Ok(()))
}

// Non-serializable, one-use native selection. This synthetic prepare captures
// the actual authenticated account/member, source facts and explicit scope.
// A source digest including excluded weather never leaves this in-memory proof.
pub(crate) struct Selection {
    authority: MemberAuthority,
    evidence: CoreEvidence,
    source_digest: String,
}
impl Selection {
    pub(crate) fn authority(&self) -> &MemberAuthority {
        &self.authority
    }
    pub(crate) fn backup_id(&self) -> &str {
        &self.evidence.expected.backup
    }
    pub(crate) fn prepare(
        authority: MemberAuthority,
        account: String,
        member: String,
        scope: RequestedScope,
        source: &Connection,
    ) -> Result<Self> {
        let gate = || authority.check();
        gate()?;
        let snapshot = source.unchecked_transaction().storage()?;
        let weather = super::super::layout(&snapshot)?;
        let expected = ExpectedArchive {
            account,
            member,
            backup: crate::id()?,
            family: false,
            created_ms: chrono::Utc::now().timestamp_millis(),
            scope,
            source: if weather {
                SourceWeather::CompleteHistory
            } else {
                SourceWeather::NoWeatherPresent
            },
        };
        let _ = preflight_source(&snapshot, &expected, &gate)?;
        let source_digest =
            hash_domains(SOURCE_DIGEST_DOMAIN, &transfer::domains(&snapshot, &gate)?)?;
        let evidence = CoreEvidence::capture_fixture(&snapshot, &expected, &gate)?;
        snapshot.commit().storage()?;
        gate()?;
        Ok(Self {
            authority,
            evidence,
            source_digest,
        })
    }
}

pub(super) fn preflight_source<'a, 'db, 'expected>(
    snapshot: &'a Transaction<'db>,
    expected: &'expected ExpectedArchive,
    gate: &impl Fn() -> Result<()>,
) -> Result<Option<transfer::PreparedFullCopy<'a, 'expected>>> {
    gate()?;
    check_isolated(snapshot)?;
    reject_legacy_header(snapshot)?;
    check_encrypted_file(snapshot)?;
    if !expected.valid() || expected.source == SourceWeather::PreviouslyOmitted {
        return Err(BAD);
    }
    let weather = super::super::layout(snapshot)?;
    if weather != (expected.source == SourceWeather::CompleteHistory) {
        return Err(BAD);
    }
    if weather {
        let (_, _, kind, pointer) = settings(snapshot)?;
        if kind != 0 || pointer.is_some() {
            return Err(BAD);
        }
        // HealthOnly omits this whole domain, not an invitation to accept a
        // structurally corrupt archive. Revoked current rights are not an
        // integrity failure, and this does not require the Full action grant.
        journal::verify_all(snapshot)?;
    }
    if expected.scope == RequestedScope::Full {
        let intent = transfer::CopyIntent::Backup {
            scope: RequestedScope::Full,
            account: &expected.account,
            member: &expected.member,
            backup: &expected.backup,
            family: expected.family,
        };
        // Use the existing real Full action gate, no Synthetic "true" flag.
        transfer::preflight(snapshot, false, Some(intent), gate)
    } else {
        gate()?;
        Ok(None)
    }
}

// Only an actual validated, closed, synced v2 staged file can produce this
// one-use completion proof. No serialized scope token, source weather hash or
// transfer permission is handed to a recipient.
pub(crate) struct StageProof {
    pub(crate) backup_id: String,
    evidence: CoreEvidence,
    pub(crate) file_digest: String,
    header_digest: String,
    included_digest: String,
    owned_stage: PathBuf,
    owned_destination: PathBuf,
}
impl StageProof {
    pub(super) fn build(
        path: &Path,
        destination: &Path,
        pass: &str,
        evidence: CoreEvidence,
        gate: &impl Fn() -> Result<()>,
    ) -> Result<Self> {
        let file_digest = transfer::file_hash(path, gate)?;
        let db = crate::encrypted_db(path, pass, false, true)?;
        let m = read_metadata(&db, &evidence, gate)?;
        let header_digest = manifest_hash(&serde_json::to_string(&m).storage()?);
        drop(db);
        if transfer::file_hash(path, gate)? != file_digest {
            return Err(BAD);
        }
        Ok(Self {
            backup_id: m.backup_id,
            evidence,
            file_digest,
            header_digest,
            included_digest: m.included_member_digest,
            owned_stage: path.to_owned(),
            owned_destination: destination.to_owned(),
        })
    }
    pub(crate) fn binding(&self) -> super::Binding {
        super::Binding::new(self.evidence.expected.clone(), self.header_digest.clone())
    }
    pub(crate) fn verify(
        &self,
        path: &Path,
        pass: &str,
        gate: &impl Fn() -> Result<()>,
    ) -> Result<()> {
        gate()?;
        if (path != self.owned_stage && path != self.owned_destination)
            || self.backup_id != self.evidence.expected.backup
            || transfer::file_hash(path, gate)? != self.file_digest
        {
            return Err(BAD);
        }
        let db = crate::encrypted_db(path, pass, false, true)?;
        let m = read_metadata(&db, &self.evidence, gate)?;
        if manifest_hash(&serde_json::to_string(&m).storage()?) != self.header_digest
            || m.included_member_digest != self.included_digest
        {
            return Err(BAD);
        }
        drop(db);
        if transfer::file_hash(path, gate)? != self.file_digest {
            return Err(BAD);
        }
        gate()
    }
}

// Actual fault-injection hooks compiled only in tests; no public/production
// route takes a callback, staging path, arbitrary SQL or raw scope authority.
pub(crate) enum Checkpoint<'a> {
    Destination(&'a Connection),
    Writing,
    Verified(&'a Path),
    Ready(&'a Path),
}

pub(crate) fn confirm(
    vault: &mut Vault,
    token: &str,
    selection: Selection,
    requested: RequestedScope,
    pass: &str,
    bind: impl FnOnce(&StageProof) -> Result<()>,
    checkpoint: &impl Fn(Checkpoint<'_>) -> Result<()>,
) -> Result<StageProof> {
    let Selection {
        authority,
        evidence,
        source_digest,
    } = selection;
    let gate = || authority.check();
    gate()?;
    if requested != evidence.expected.scope || !crate::valid_pass(pass) {
        return Err(ec::INPUT_INVALID);
    }
    let name = evidence.expected.backup.clone();
    let dest = vault.path(&name, true)?;
    let writer = crate::staging::Writer::acquire(vault)?;
    let stage = writer.stage(&name, false)?;
    {
        let source = vault.db(token)?;
        let snapshot = source.unchecked_transaction().storage()?;
        let full = preflight_source(&snapshot, &evidence.expected, &gate)?;
        let all = transfer::domains(&snapshot, &gate)?;
        if hash_domains(SOURCE_DIGEST_DOMAIN, &all)? != source_digest {
            return Err(BAD);
        }
        let weather = super::super::layout(&snapshot)?;
        evidence.check_core(&snapshot, false, weather, &partition(&all).0)?;
        // No target file created until type/scope/source/lease preflight passes.
        crate::copy_rebuilt_known_core(
            &snapshot,
            &stage.path,
            pass,
            false,
            &gate,
            |path, key| {
                let out = crate::open(path, key, true, false)?;
                checkpoint(Checkpoint::Destination(&out))?;
                gate()?;
                Ok(out)
            },
            |tx| {
                if let Some(mode) = full.as_ref() {
                    // Real existing closed fixed weather table copier, backed
                    // by native Full preflight, not duplicate import logic.
                    transfer::rebuild_full_weather(tx, mode, &gate)?;
                } else if weather {
                    // Never copy a single weather row/link/event or source
                    // digest to the staged HealthOnly target.
                    super::super::create(tx)?;
                }
                seal_fixture(tx, &evidence, evidence.expected.clone(), &gate)?;
                checkpoint(Checkpoint::Writing)?;
                gate()
            },
            |path, key| crate::encrypted_db(path, key, false, true),
            |db, &()| read_metadata(db, &evidence, &gate).map(|_| ()),
        )?;
        drop(full);
        snapshot.commit().storage()?;
    }
    stage.sync()?;
    gate()?;
    let proof = StageProof::build(&stage.path, &dest, pass, evidence, &gate)?;
    checkpoint(Checkpoint::Verified(&stage.path))?;
    proof.verify(&stage.path, pass, &gate)?;
    checkpoint(Checkpoint::Ready(&stage.path))?;
    // Re-read exact authenticated bytes and the still-live guard. Bind before publication.
    proof.verify(&stage.path, pass, &gate)?;
    bind(&proof)?;
    proof.verify(&stage.path, pass, &gate)?;
    gate()?;
    stage.finish(&dest)?;
    proof.verify(&dest, pass, &gate)?;
    Ok(proof)
}
