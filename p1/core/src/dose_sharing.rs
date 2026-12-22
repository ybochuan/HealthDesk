//! Opt-in projections only. Account audit events never contain medication data.
//! A new access epoch (archive/restore) or restored account starts unshared.
use super::*;
use zeroize::Zeroizing;

const ON: &str = "dose-sharing.on";
const OFF: &str = "dose-sharing.off";

#[derive(Serialize)]
pub struct DoseSharing {
    current: Option<Setting>,
    version: String,
    groups: Vec<Group>,
}
#[derive(Serialize)]
struct Setting {
    name: String,
    enabled: bool,
    revision: u32,
}
#[derive(Serialize)]
struct Group {
    name: String,
    rows: Vec<String>,
}

fn permission(db: &Connection, member: &str, epoch: u32) -> Result<(bool, u32)> {
    db.query_row("SELECT COALESCE((SELECT action=?1 FROM events WHERE member_id=?3 AND action IN (?1,?2) AND revision=?4 ORDER BY rowid DESC LIMIT 1),0), count(*) FROM events WHERE member_id=?3 AND action IN (?1,?2)",
        params![ON,OFF,member,epoch],|r|Ok((r.get(0)?,r.get(1)?))).storage()
}

fn snapshot(db: &Connection) -> Result<(String, Vec<(String, u32)>)> {
    let mut q = db
        .prepare("SELECT id,access_epoch,revision FROM members WHERE state='active' ORDER BY id")
        .storage()?;
    let mut rows = q.query([]).storage()?;
    let mut shared = Vec::new();
    let mut digest = Sha256::new();
    while let Some(row) = rows.next().storage()? {
        let id: String = row.get(0).storage()?;
        let epoch: u32 = row.get(1).storage()?;
        let (enabled, revision) = permission(db, &id, epoch)?;
        if enabled {
            digest.update(id.as_bytes());
            digest.update(epoch.to_be_bytes());
            digest.update(revision.to_be_bytes());
            digest.update(row.get::<_, u32>(2).storage()?.to_be_bytes());
            shared.push((id, epoch));
        }
    }
    Ok((digest.finalize().iter().map(|b|format!("{b:02x}")).collect(), shared))
}

impl Accounts {
    pub fn set_dose_sharing(&mut self, token: &str, enabled: bool, expected: u32) -> Result<()> {
        let a = self.capture_member(token)?;
        let s = self.signed()?;
        let tx = immediate(&s.db)?;
        let active:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM members WHERE id=? AND state='active' AND access_epoch=?)",params![a.member,a.epoch],|r|r.get(0)).storage()?;
        if !active {
            return Err(ec::SESSION_LOCKED);
        }
        let (previous, revision) = permission(&tx, &a.member, a.epoch)?;
        if revision != expected {
            return Err(ec::RECORD_REVISION_CONFLICT);
        }
        if previous != enabled {
            audit(
                &tx,
                if enabled { ON } else { OFF },
                &a.actor,
                Some(&a.member),
                Some(a.epoch),
            )?;
        }
        a.check()?;
        tx.commit().storage()?;
        self.revalidate_member(&a)
    }

    pub fn dose_sharing(&mut self, token: &str, records: bool) -> Result<DoseSharing> {
        let (s, g, actor) = self.household(token)?;
        let current = if let Some(m) = &s.member {
            let (enabled, revision) = permission(&s.db, &m.id, m.epoch)?;
            Some(Setting {
                name: actor.member_context_name.ok_or(ec::SESSION_LOCKED)?,
                enabled,
                revision,
            })
        } else {
            None
        };
        let (version, shared) = snapshot(&s.db)?;
        let mut groups = Vec::new();
        if records {
            for (id, epoch) in shared {
                g.check()?;
                let _lease = member_lease(&s.vault, &id, false)?;
                let (member, secret, actual) = active_member(&s.db, &id)?;
                let key = Zeroizing::new(secret);
                if actual != epoch || !permission(&s.db, &id, epoch)?.0 {
                    return Err(ec::RECORD_REVISION_CONFLICT);
                }
                if !s.vault.profile_available(&id)? {
                    return Err(ec::STORAGE_FAILED);
                }
                let db = open(&s.vault.path(&id, false)?, &key, false, true)?;
                let mut rows: Vec<_> = medication::linked_dose_labels(&db)?.into_values().collect();
                rows.sort_unstable_by(|a, b| b.cmp(a));
                let name = if member.label.is_empty() {
                    member.name
                } else {
                    format!("{} ({})", member.name, member.label)
                };
                groups.push(Group { name, rows });
            }
            if snapshot(&s.db)?.0 != version {
                return Err(ec::RECORD_REVISION_CONFLICT);
            }
        }
        g.check()?;
        Ok(DoseSharing {
            current,
            version,
            groups,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sharing_follows_member_and_access_epoch() -> Result<()> {
        let root = std::env::temp_dir().join(format!("hd-dose-share-{}", id()?));
        fs::create_dir(&root).storage()?;
        let result = (|| {
            let mut a = Accounts::new(root.clone())?;
            let f = a.authenticate("Synthetic household", "Synthetic passphrase!", true)?;
            let f = a.add_member(&f.token, "Other", "child", "", "")?;
            let id = &f.members[1].id;
            assert!(a.set_dose_sharing(&f.token, true, 0).is_err());
            let t = a.enter(&f.token, id)?.token;
            assert!(!a.dose_sharing(&t, false)?.current.unwrap().enabled);
            a.set_dose_sharing(&t, true, 0)?;
            assert!(a.set_dose_sharing(&t, false, 0).is_err());
            assert_eq!(a.dose_sharing(&t, true)?.groups.len(), 1);
            let f = a.leave(&t)?;
            assert!(a.set_dose_sharing(&t, false, 1).is_err());
            assert_eq!(a.dose_sharing(&f.token, true)?.groups.len(), 1);
            let me = a.enter(&f.token, &f.self_member_id)?.token;
            assert!(!a.dose_sharing(&me, true)?.current.unwrap().enabled);
            let f = a.leave(&me)?;
            let f = a.change_member_state(&f.token, id, 1, true)?;
            assert!(a.dose_sharing(&f.token, true)?.groups.is_empty());
            let f = a.change_member_state(&f.token, id, 2, false)?;
            assert!(a.dose_sharing(&f.token, true)?.groups.is_empty());
            let t = a.enter(&f.token, id)?.token;
            a.set_dose_sharing(&t, true, 1)?;
            a.set_dose_sharing(&t, false, 2)?;
            assert!(a.dose_sharing(&t, true)?.groups.is_empty());
            Ok(())
        })();
        let _ = fs::remove_dir_all(root);
        result
    }
}
