// Candidate wire contract. The generic private book remains available to debug
// callers and storage migrations; it is never serialized by a candidate command.
use super::*;

#[derive(Serialize)]
pub struct SafetyBookView {
    stamp: String,
    records: Vec<SafetyRecordView>,
    attached: Vec<String>,
}
#[derive(Serialize)]
struct SafetyRecordView {
    id: String,
    revisions: Vec<SafetyRevisionView>,
}
#[derive(Serialize)]
struct SafetyRevisionView {
    action: Action,
    at: Option<String>,
    reason: String,
    card: SafetyCard,
    #[serde(skip_serializing_if = "Option::is_none")]
    file: Option<files::Asset>,
}

impl PrivateBook {
    fn cards(&self) -> impl Iterator<Item = &Record> {
        self.records
            .iter()
            .filter(|r| r.revisions.first().is_some_and(|v| v.card.is_some()))
    }
    pub(in crate::private_space) fn safety_projection(&self) -> SafetyBookView {
        let cards: Vec<_> = self.cards().collect();
        let attached = self
            .active_assets()
            .into_iter()
            .filter(|(owner, _)| cards.iter().any(|r| r.id == *owner))
            .map(|(_, f)| f.id)
            .collect();
        let records = cards
            .into_iter()
            .map(|r| {
                let owned: HashSet<_> = r
                    .revisions
                    .iter()
                    .filter_map(|v| v.file.as_ref())
                    .map(|f| f.id.as_str())
                    .collect();
                SafetyRecordView {
                    id: r.id.clone(),
                    revisions: r
                        .revisions
                        .iter()
                        .filter(|v| !matches!(v.action, Action::Link | Action::Unlink))
                        .filter_map(|v| {
                            Some(SafetyRevisionView {
                                action: v.action,
                                at: v.at.clone(),
                                reason: v.reason.clone(),
                                card: v.card.as_ref()?.for_candidate(|id| owned.contains(id)),
                                file: v.file.clone(),
                            })
                        })
                        .collect(),
                }
            })
            .collect();
        SafetyBookView {
            stamp: self.stamp.clone(),
            records,
            attached,
        }
    }
    pub(in crate::private_space) fn candidate_owns_file(&self, owner: &str, id: &str) -> bool {
        self.cards().any(|r| r.id == owner) && self.find_asset(owner, id).is_some()
    }
    pub(in crate::private_space) fn check_safety_scope(&self, s: &PrivateScope) -> Result<()> {
        if self.stamp != s.stamp {
            return Err(crate::error_codes::RECORD_REVISION_CONFLICT);
        }
        let owners: HashSet<_> = self
            .cards()
            .filter(|r| self.active(&r.id))
            .map(|r| r.id.as_str())
            .collect();
        let files: HashSet<_> = self
            .active_assets()
            .into_iter()
            .filter(|(owner, _)| owners.contains(owner.as_str()))
            .map(|(_, f)| f.id)
            .collect();
        if !s.reviewed
            || s.bodies
                .iter()
                .chain(&s.history)
                .any(|id| !owners.contains(id.as_str()))
            || s.files.iter().any(|id| !files.contains(id))
        {
            return Err(crate::error_codes::INPUT_INVALID);
        }
        Ok(())
    }
    pub(in crate::private_space) fn check_safety_change(&self, c: &PrivateChange) -> Result<()> {
        if self.stamp != c.stamp {
            return Err(crate::error_codes::RECORD_REVISION_CONFLICT);
        }
        let owner = self.cards().find(|r| r.id == c.id);
        let latest = owner.and_then(|r| r.revisions.last());
        let active = latest.is_some_and(|v| v.action != Action::Void);
        let active_file =
            |id: &str| self.attached.iter().any(|f| f == id) && self.candidate_owns_file(&c.id, id);
        let no_file = c.data.is_empty() && c.name.is_empty();
        let no_extras = c.replace.is_empty()
            && c.peer_nonce.is_empty()
            && c.peer_stamp.is_empty()
            && c.text.is_empty();
        let card_ok = c.card.as_ref().is_some_and(|card| {
            card.valid()
                && card.evidence().all(|id| {
                    self.candidate_owns_file(&c.id, id)
                        && (active_file(id)
                            || latest
                                .and_then(|v| v.card.as_ref())
                                .is_some_and(|old| old.evidence().any(|prior| prior == id)))
                })
        });
        let allow = no_extras
            && match c.action {
                Action::Create => {
                    c.id.is_empty()
                        && c.reason.is_empty()
                        && card_ok
                        && self.cards().next().is_none()
                        && c.target.is_empty()
                        && no_file
                }
                Action::Edit => {
                    active && valid_text(&c.reason) && card_ok && c.target.is_empty() && no_file
                }
                Action::Attach => {
                    active
                        && valid_text(&c.reason)
                        && c.card.is_none()
                        && c.target.is_empty()
                        && !c.name.is_empty()
                        && !c.data.is_empty()
                }
                Action::Detach => {
                    active
                        && valid_text(&c.reason)
                        && c.card.is_none()
                        && active_file(&c.target)
                        && no_file
                }
                Action::Void => {
                    active
                        && valid_text(&c.reason)
                        && c.card.is_none()
                        && c.target.is_empty()
                        && no_file
                }
                Action::Restore => {
                    latest.is_some_and(|v| v.action == Action::Void)
                        && valid_text(&c.reason)
                        && c.card.is_none()
                        && c.target.is_empty()
                        && no_file
                }
                Action::Link | Action::Unlink => false,
            };
        if allow {
            Ok(())
        } else {
            Err(crate::error_codes::INPUT_INVALID)
        }
    }
}
