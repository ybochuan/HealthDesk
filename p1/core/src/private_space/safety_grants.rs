// Candidate surface: never select a caller-supplied module. The debug-only
// two-module protocol is intentionally not a source of candidate authority.
impl Vault {
    pub fn safety_status(&mut self, token: &str) -> Result<PrivateModuleStatus> {
        let guard = self.operation_guard(token)?;
        let db = self.db(token)?;
        let (exists,disabled)=match member_records::base_version(db)? {
            11 => (false,false),
            15 => db.query_row("SELECT EXISTS(SELECT 1 FROM private_spaces WHERE module=?1),EXISTS(SELECT 1 FROM private_module_state WHERE module=?1)",[PrivateModule::SafetyCard.code()],|r|Ok((r.get(0)?,r.get(1)?))).storage()?,
            _ => return Err(crate::error_codes::PRIVATE_LEGACY_UNSUPPORTED),
        };
        guard.check()?;
        Ok(PrivateModuleStatus {
            code: PrivateModule::SafetyCard.code().into(),
            exists,
            enabled: !disabled,
        })
    }
    /// Recheck the module's independent credential, not the household password or
    /// the read nonce. Do not create/replace a read grant or move its deadline.
    fn safety_proof(&mut self, token: &str, credential: PrivateCredential<'_>) -> Result<()> {
        let guard = self.operation_guard(token)?;
        let module = PrivateModule::SafetyCard;
        let store = snapshot_multi(self.db(token)?)?.ok_or(crate::error_codes::PRIVATE_MISSING)?;
        let e = store
            .spaces
            .get(&module)
            .ok_or(crate::error_codes::PRIVATE_MISSING)?;
        let k = e.unwrap_key(module, credential)?;
        e.book(&k, module)?;
        guard.check()
    }
    pub fn safety_view(&mut self, token: &str, nonce: &str) -> Result<SafetyBookView> {
        let view = self
            .read_book_native(token, PrivateModule::SafetyCard, nonce)?
            .safety_projection();
        self.validate_private_grant(token, PrivateModule::SafetyCard, nonce)?;
        Ok(view)
    }
    pub fn safety_original(
        &mut self,
        token: &str,
        nonce: &str,
        owner: &str,
        file: &str,
    ) -> Result<Zeroizing<Vec<u8>>> {
        let module = PrivateModule::SafetyCard;
        if !self
            .read_book_native(token, module, nonce)?
            .candidate_owns_file(owner, file)
        {
            return Err(crate::error_codes::INPUT_INVALID);
        }
        self.private_original_grant(token, module, nonce, owner, file)
    }
    pub fn safety_prepare_write(
        &mut self,
        token: &str,
        nonce: &str,
        operation: &str,
        change: &PrivateChange,
        credential: PrivateCredential<'_>,
    ) -> Result<String> {
        let module = PrivateModule::SafetyCard;
        // No test peer access even if the caller knows a debug peer nonce.
        if !change.peer_stamp.is_empty()
            || !change.peer_nonce.is_empty()
            || change.target.starts_with("peer:")
        {
            return Err(crate::error_codes::INPUT_INVALID);
        }
        self.validate_private_grant(token, module, nonce)?;
        self.safety_proof(token, credential)?;
        let live = self.read_book_native(token, module, nonce)?;
        live.check_safety_change(change)?;
        self.bind_private_write(token,module,nonce,operation,change)
    }
    fn bind_private_write(&mut self,token:&str,module:PrivateModule,nonce:&str,operation:&str,change:&PrivateChange)->Result<String>{
        let payload = Zeroizing::new(serde_json::to_vec(change).storage()?);
        let tag: [u8; 32] = Sha256::digest(payload.as_slice()).into();
        let ticket = self.private_prepare_write(token, module, nonce, operation)?;
        let a = self
            .active
            .as_mut()
            .ok_or(crate::error_codes::SESSION_LOCKED)?;
        let w = a
            .private_access
            .writes
            .get_mut(&ticket)
            .ok_or(crate::error_codes::PRIVATE_OPERATION_INVALID)?;
        w.bound_change = Some(tag);
        a.private_access
            .writes
            .retain(|id, t| t.module != module || id == &ticket);
        self.validate_private_grant(token, module, nonce)?;
        Ok(ticket)
    }
    #[cfg(feature = "sexual-health-candidate")]
    pub fn b2_view(&mut self, token:&str, nonce:&str) -> Result<PrivateBook> {
        let module = PrivateModule::SexualHealth;
        let book = self.read_book_native(token, module, nonce)?;
        self.validate_private_grant(token,module,nonce)?;
        Ok(book)
    }

    #[cfg(feature = "sexual-health-candidate")]
    pub fn b2_prepare_write(&mut self,token:&str,nonce:&str,operation:&str,change:&PrivateChange,credential:PrivateCredential<'_>)->Result<String>{
        let module=PrivateModule::SexualHealth;
        self.validate_private_grant(token,module,nonce)?;
        let guard=self.operation_guard(token)?;
        let store=snapshot_multi(self.db(token)?)?.ok_or(crate::error_codes::PRIVATE_MISSING)?;
        let envelope=store.spaces.get(&module).ok_or(crate::error_codes::PRIVATE_MISSING)?;
        let key=envelope.unwrap_key(module,credential)?;
        let book=envelope.book(&key,module)?;
        guard.check()?;
        if change.stamp!=book.stamp() || change.card.is_some()
            || !change.peer_nonce.is_empty() || !change.peer_stamp.is_empty() || !change.replace.is_empty()
            || (change.action != history::Action::Detach && !change.target.is_empty())
            || (change.action != history::Action::Attach && (!change.name.is_empty() || !change.data.is_empty())) {
            return Err(crate::error_codes::INPUT_INVALID);
        }
        match change.action {
            history::Action::Create|history::Action::Edit => {
                let event = super::sexual_health::Event::decode(change.text.as_bytes(),chrono::Local::now().date_naive())?;
                if change.action == history::Action::Edit && book.b2_section(&change.id)? != event.section {
                    return Err(crate::error_codes::INPUT_INVALID);
                }
            }
            history::Action::Attach | history::Action::Detach if change.text.is_empty()
                && book.active(&change.id) && book.b2_section(&change.id)? == 4 => {
                if change.action == history::Action::Attach {
                    if change.data.is_empty() || change.data.len() > 1_398_104 || change.name.is_empty() {
                        return Err(crate::error_codes::INPUT_INVALID);
                    }
                } else if !book.active_assets().iter().any(|(owner,asset)| owner == &change.id && asset.id == change.target) {
                    return Err(crate::error_codes::INPUT_INVALID);
                }
            }
            history::Action::Void|history::Action::Restore if change.text.is_empty()=>(),
            _=>return Err(crate::error_codes::INPUT_INVALID),
        }
        self.bind_private_write(token,module,nonce,operation,change)
    }
    pub fn safety_confirm_write_guarded(
        &mut self,
        token: &str,
        ticket: &str,
        change: PrivateChange,
        interrupted: impl Fn() -> bool,
    ) -> Result<SafetyBookView> {
        self.validate_session(token)?;
        let a = self
            .active
            .as_ref()
            .ok_or(crate::error_codes::SESSION_LOCKED)?;
        let (nonce, expires) = a
            .private_access
            .writes
            .get(ticket)
            .filter(|t| t.module == PrivateModule::SafetyCard && t.bound_change.is_some())
            .map(|t| (Zeroizing::new(t.grant.clone()), t.expires))
            .ok_or(crate::error_codes::PRIVATE_OPERATION_INVALID)?;
        let result = self
            .private_confirm_write_guarded(
                token,
                PrivateModule::SafetyCard,
                ticket,
                change,
                &interrupted,
            )?
            .safety_projection();
        self.validate_private_grant(token, PrivateModule::SafetyCard, &nonce)?;
        if interrupted()
            || self
                .active
                .as_ref()
                .ok_or(crate::error_codes::SESSION_LOCKED)?
                .private_access
                .now()
                >= expires
        {
            return Err(crate::error_codes::PRIVATE_GRANT_EXPIRED);
        }
        Ok(result)
    }
    pub fn safety_prepare_export(
        &mut self,
        token: &str,
        nonce: &str,
        operation: &str,
        scope: PrivateScope,
        credential: PrivateCredential<'_>,
    ) -> Result<String> {
        let module = PrivateModule::SafetyCard;
        self.validate_private_grant(token, module, nonce)?;
        self.safety_proof(token, credential)?;
        self.read_book_native(token, module, nonce)?
            .check_safety_scope(&scope)?;
        let id = self.private_prepare_selected(token, module, nonce, operation, scope)?;
        let a = self
            .active
            .as_mut()
            .ok_or(crate::error_codes::SESSION_LOCKED)?;
        a.private_access
            .exports
            .get_mut(&id)
            .ok_or(crate::error_codes::PRIVATE_OPERATION_INVALID)?
            .credential_confirmed = true;
        a.private_access
            .exports
            .retain(|key, p| p.module != module || key == &id);
        self.validate_private_grant(token, module, nonce)?;
        Ok(id)
    }
    pub fn safety_confirm_export_guarded(
        &mut self,
        token: &str,
        permit: &str,
        interrupted: impl Fn() -> bool,
    ) -> Result<String> {
        self.validate_session(token)?;
        if !self
            .active
            .as_ref()
            .ok_or(crate::error_codes::SESSION_LOCKED)?
            .private_access
            .exports
            .get(permit)
            .is_some_and(|p| p.module == PrivateModule::SafetyCard && p.credential_confirmed)
        {
            return Err(crate::error_codes::EXPORT_ALREADY_USED);
        }
        let result =
            self.private_confirm_guarded(token, PrivateModule::SafetyCard, permit, interrupted);
        if let Some(a) = self.active.as_mut() {
            a.private_access.exports.remove(permit);
        }
        result
    }
    pub fn safety_set_enabled(
        &mut self,
        token: &str,
        enabled: bool,
        credential: PrivateCredential<'_>,
    ) -> Result<()> {
        self.safety_proof(token, credential)?;
        self.validate_session(token)?;
        if enabled {
            self.private_enable(token, PrivateModule::SafetyCard)?
        } else {
            self.private_disable(token, PrivateModule::SafetyCard)?
        }
        self.active
            .as_mut()
            .ok_or(crate::error_codes::SESSION_LOCKED)?
            .private_access
            .clear_module(PrivateModule::SafetyCard);
        self.validate_session(token)
    }
}
