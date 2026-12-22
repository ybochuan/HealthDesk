impl Vault {
    pub fn b2_summary(
        &mut self,
        token: &str,
        nonce: &str,
        stamp: &str,
        ids: &[String],
        credential: PrivateCredential<'_>,
    ) -> Result<Vec<(String, String)>> {
        let module = PrivateModule::SexualHealth;
        self.validate_private_grant(token, module, nonce)?;
        self.b2_proof(token, credential)?;
        let book = self.b2_view(token, nonce)?;
        if book.stamp() != stamp {
            return Err(crate::error_codes::INPUT_INVALID);
        }
        let rows = book.visit_rows(ids)?;
        self.validate_private_grant(token, module, nonce)?;
        Ok(rows)
    }

    pub fn b2_status(&mut self, token: &str) -> Result<PrivateModuleStatus> {
        let guard = self.operation_guard(token)?;
        let db = self.db(token)?;
        let (exists,disabled)=match member_records::base_version(db)? {
            11 => (false,false),
            15 => db.query_row("SELECT EXISTS(SELECT 1 FROM private_spaces WHERE module=?1),EXISTS(SELECT 1 FROM private_module_state WHERE module=?1)",[PrivateModule::SexualHealth.code()],|r|Ok((r.get(0)?,r.get(1)?))).storage()?,
            _ => return Err(crate::error_codes::PRIVATE_LEGACY_UNSUPPORTED),
        };
        guard.check()?;
        Ok(PrivateModuleStatus {
            code: PrivateModule::SexualHealth.code().into(),
            exists,
            enabled: !disabled,
        })
    }
    /// Recheck the module's independent credential, not the household password or
    /// the read nonce. Do not create/replace a read grant or move its deadline.
    fn b2_proof(&mut self, token: &str, credential: PrivateCredential<'_>) -> Result<()> {
        let guard = self.operation_guard(token)?;
        let module = PrivateModule::SexualHealth;
        let store = snapshot_multi(self.db(token)?)?.ok_or(crate::error_codes::PRIVATE_MISSING)?;
        let e = store
            .spaces
            .get(&module)
            .ok_or(crate::error_codes::PRIVATE_MISSING)?;
        let k = e.unwrap_key(module, credential)?;
        e.book(&k, module)?;
        guard.check()
    }
    pub fn b2_confirm_write_guarded(
        &mut self,
        token: &str,
        ticket: &str,
        change: PrivateChange,
        interrupted: impl Fn() -> bool,
    ) -> Result<PrivateBook> {
        self.validate_session(token)?;
        let a = self
            .active
            .as_ref()
            .ok_or(crate::error_codes::SESSION_LOCKED)?;
        let (nonce, expires) = a
            .private_access
            .writes
            .get(ticket)
            .filter(|t| t.module == PrivateModule::SexualHealth && t.bound_change.is_some())
            .map(|t| (Zeroizing::new(t.grant.clone()), t.expires))
            .ok_or(crate::error_codes::PRIVATE_OPERATION_INVALID)?;
        let result = self.private_confirm_write_guarded(
            token,
            PrivateModule::SexualHealth,
            ticket,
            change,
            &interrupted,
        )?;
        self.validate_private_grant(token, PrivateModule::SexualHealth, &nonce)?;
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
    pub fn b2_set_enabled(
        &mut self,
        token: &str,
        enabled: bool,
        credential: PrivateCredential<'_>,
    ) -> Result<()> {
        self.b2_proof(token, credential)?;
        self.validate_session(token)?;
        if enabled {
            self.private_enable(token, PrivateModule::SexualHealth)?
        } else {
            self.private_disable(token, PrivateModule::SexualHealth)?
        }
        self.active
            .as_mut()
            .ok_or(crate::error_codes::SESSION_LOCKED)?
            .private_access
            .clear_module(PrivateModule::SexualHealth);
        self.validate_session(token)
    }
}
