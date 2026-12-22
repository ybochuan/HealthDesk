const B2: PrivateModule = PrivateModule::SexualHealth;
fn with_b2<T>(
    state: &State<'_>,
    token: &str,
    f: impl FnOnce(&mut healthdesk::Vault, &dyn Fn() -> bool) -> Result<T>,
) -> Result<T> {
    let generation = B2_EPOCH.load(Ordering::SeqCst);
    let mut accounts = vault(state)?;
    let a = accounts.capture_member(token)?;
    let interrupted = || a.check().is_err() || B2_EPOCH.load(Ordering::SeqCst) != generation;
    if interrupted() {
        return Err(healthdesk::error_codes::PRIVATE_GRANT_EXPIRED);
    }
    let r = f(accounts.current()?, &interrupted)?;
    accounts.revalidate_member(&a)?;
    if interrupted() {
        return Err(healthdesk::error_codes::PRIVATE_GRANT_EXPIRED);
    }
    Ok(r)
}
static B2_INTERRUPT: Mutex<Option<([u8; 32], u64)>> = Mutex::new(None);
#[tauri::command]
pub fn b2_status(
    state: State<'_>,
    token: String,
) -> healthdesk::CommandResult<PrivateModuleStatus> {
    crate::guarded("b2_status", || {
        with_b2(&state, &token, |v, _| v.b2_status(&token))
    })
}
#[tauri::command]
pub fn b2_init(state: State<'_>, token: String, pass: String) -> healthdesk::CommandResult<String> {
    let pass = Zeroizing::new(pass);
    crate::guarded("b2_init", || {
        with_b2(&state, &token, |v, _| {
            Ok(B64.encode(v.private_init(&token, B2, &pass, "")?.as_slice()))
        })
    })
}
#[tauri::command]
pub fn b2_authorize(
    state: State<'_>,
    token: String,
    secret: String,
    recovery: bool,
) -> healthdesk::CommandResult<String> {
    crate::guarded("b2_authorize", || {
        with_b2(&state, &token, |v, _| {
            let g = B2_EPOCH.load(Ordering::SeqCst);
            let nonce =
                with_private_credential(secret, recovery, |c| v.private_authorize(&token, B2, c))?;
            *B2_INTERRUPT
                .lock()
                .map_err(|_| healthdesk::error_codes::INTERNAL_UNAVAILABLE)? =
                Some((safety_fingerprint(&token, &nonce), g));
            Ok(nonce)
        })
    })
}
#[tauri::command]
pub fn b2_view(
    state: State<'_>,
    token: String,
    nonce: String,
) -> healthdesk::CommandResult<PrivateBook> {
    crate::guarded("b2_view", || {
        with_b2(&state, &token, |v, _| v.b2_view(&token, &nonce))
    })
}
#[tauri::command]
pub fn b2_original(
    state: State<'_>, token: String, nonce: String, owner: String, file: String,
) -> healthdesk::CommandResult<tauri::ipc::Response> {
    crate::guarded("b2_original", || {
        with_b2(&state, &token, |v, _| {
            let bytes = v.private_original_grant(&token, B2, &nonce, &owner, &file)?;
            let response = tauri::ipc::Response::new(bytes.to_vec());
            v.validate_private_grant(&token, B2, &nonce)?;
            Ok(response)
        })
    })
}
#[tauri::command]
pub fn b2_summary(
    state: State<'_>,
    token: String,
    nonce: String,
    stamp: String,
    ids: Vec<String>,
    secret: String,
    recovery: bool,
) -> healthdesk::CommandResult<Vec<(String, String)>> {
    crate::guarded("b2_summary", || {
        with_b2(&state, &token, |v, _| {
            with_private_credential(secret, recovery, |c| {
                v.b2_summary(&token, &nonce, &stamp, &ids, c)
            })
        })
    })
}
#[tauri::command]
pub fn b2_prepare_write(
    state: State<'_>,
    token: String,
    nonce: String,
    operation: String,
    change: PrivateChange,
    secret: String,
    recovery: bool,
) -> healthdesk::CommandResult<String> {
    crate::guarded("b2_prepare_write", || {
        with_b2(&state, &token, |v, _| {
            with_private_credential(secret, recovery, |c| {
                v.b2_prepare_write(&token, &nonce, &operation, &change, c)
            })
        })
    })
}
#[tauri::command]
pub fn b2_confirm_write(
    state: State<'_>,
    token: String,
    ticket: String,
    change: PrivateChange,
) -> healthdesk::CommandResult<PrivateBook> {
    crate::guarded("b2_confirm_write", || {
        with_b2(&state, &token, |v, interrupted| {
            v.b2_confirm_write_guarded(&token, &ticket, change, interrupted)
        })
    })
}
#[tauri::command]
pub fn b2_revoke(state: State<'_>, token: String, nonce: String) -> healthdesk::CommandResult<()> {
    crate::guarded("b2_revoke", || {
        {
            let mut mark = B2_INTERRUPT
                .lock()
                .map_err(|_| healthdesk::error_codes::INTERNAL_UNAVAILABLE)?;
            let (expected, g) = mark
                .as_ref()
                .ok_or(healthdesk::error_codes::PRIVATE_GRANT_EXPIRED)?;
            if *expected != safety_fingerprint(&token, &nonce) {
                return Err(healthdesk::error_codes::PRIVATE_GRANT_EXPIRED);
            }
            B2_EPOCH
                .compare_exchange(*g, g.wrapping_add(1), Ordering::SeqCst, Ordering::SeqCst)
                .map_err(|_| healthdesk::error_codes::PRIVATE_GRANT_EXPIRED)?;
            *mark = None;
        }
        with_b2(&state, &token, |v, _| v.private_revoke(&token, B2, &nonce))
    })
}
#[tauri::command]
pub fn b2_set_enabled(
    state: State<'_>,
    token: String,
    enabled: bool,
    secret: String,
    recovery: bool,
) -> healthdesk::CommandResult<()> {
    crate::guarded("b2_set_enabled", || {
        with_b2(&state, &token, |v, _| {
            with_private_credential(secret, recovery, |c| v.b2_set_enabled(&token, enabled, c))?;
            *B2_INTERRUPT
                .lock()
                .map_err(|_| healthdesk::error_codes::INTERNAL_UNAVAILABLE)? = None;
            Ok(())
        })
    })
}
