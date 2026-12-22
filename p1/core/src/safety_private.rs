// Included by private_preview.rs; the public candidate never accepts a module
// name, peer grant, arbitrary path, mock time or interruption hook from the UI.
fn require_safety_candidate() -> Result<()> {
    if cfg!(feature = "safety-card-candidate") {
        Ok(())
    } else {
        Err(healthdesk::error_codes::PRIVATE_PREVIEW_UNAVAILABLE)
    }
}
fn with_safety<T>(
    state: &State<'_>,
    token: &str,
    f: impl FnOnce(&mut healthdesk::Vault, &dyn Fn() -> bool) -> Result<T>,
) -> Result<T> {
    require_safety_candidate()?;
    let generation = CARD_EPOCH.load(Ordering::SeqCst);
    let mut accounts = vault(state)?;
    let a = accounts.capture_member(token)?;
    let interrupted = || a.check().is_err() || CARD_EPOCH.load(Ordering::SeqCst) != generation;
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
fn with_private_credential<T>(
    input: String,
    recovery: bool,
    f: impl FnOnce(PrivateCredential<'_>) -> Result<T>,
) -> Result<T> {
    let secret = Zeroizing::new(input);
    if recovery {
        let key = decode(&secret)?;
        f(PrivateCredential::Recovery(&key))
    } else {
        f(PrivateCredential::Password(&secret))
    }
}
// Allow a legitimate close to interrupt publication even while the accounts
// mutex is held by a long plaintext export. A wrong token/nonce cannot cancel
// another member's work. Only a fingerprint survives; system lock advances its epoch.
static SAFETY_INTERRUPT: Mutex<Option<([u8; 32], u64)>> = Mutex::new(None);
fn safety_fingerprint(token: &str, nonce: &str) -> [u8; 32] {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update((token.len() as u64).to_le_bytes());
    h.update(token.as_bytes());
    h.update(nonce.as_bytes());
    h.finalize().into()
}
#[tauri::command]
pub fn safety_candidate_enabled() -> bool {
    cfg!(feature = "safety-card-candidate")
}
#[tauri::command]
pub fn safety_status(
    state: State<'_>,
    token: String,
) -> healthdesk::CommandResult<PrivateModuleStatus> {
    crate::guarded("safety_status", || {
        with_safety(&state, &token, |v, _| v.safety_status(&token))
    })
}
#[tauri::command]
pub fn safety_init(
    state: State<'_>,
    token: String,
    pass: String,
) -> healthdesk::CommandResult<String> {
    let pass = Zeroizing::new(pass);
    crate::guarded("safety_init", || {
        with_safety(&state, &token, |v, _| {
            Ok(B64.encode(v.private_init(&token, CARD, &pass, "")?.as_slice()))
        })
    })
}
#[tauri::command]
pub fn safety_authorize(
    state: State<'_>,
    token: String,
    secret: String,
    recovery: bool,
) -> healthdesk::CommandResult<String> {
    crate::guarded("safety_authorize", || {
        with_safety(&state, &token, |v, _| {
            let g = CARD_EPOCH.load(Ordering::SeqCst);
            let nonce = with_private_credential(secret, recovery, |c| {
                v.private_authorize(&token, CARD, c)
            })?;
            *SAFETY_INTERRUPT
                .lock()
                .map_err(|_| healthdesk::error_codes::INTERNAL_UNAVAILABLE)? =
                Some((safety_fingerprint(&token, &nonce), g));
            Ok(nonce)
        })
    })
}
#[tauri::command]
pub fn safety_view(
    state: State<'_>,
    token: String,
    nonce: String,
) -> healthdesk::CommandResult<healthdesk::SafetyBookView> {
    crate::guarded("safety_view", || {
        with_safety(&state, &token, |v, _| v.safety_view(&token, &nonce))
    })
}
#[tauri::command]
pub fn safety_original(
    state: State<'_>,
    token: String,
    nonce: String,
    owner: String,
    file: String,
) -> healthdesk::CommandResult<tauri::ipc::Response> {
    crate::guarded("safety_original", || {
        with_safety(&state, &token, |v, _| {
            let b = v.safety_original(&token, &nonce, &owner, &file)?;
            let response = tauri::ipc::Response::new(b.to_vec());
            v.validate_private_grant(&token, CARD, &nonce)?;
            Ok(response)
        })
    })
}
#[tauri::command]
pub fn safety_prepare_write(
    state: State<'_>,
    token: String,
    nonce: String,
    operation: String,
    change: PrivateChange,
    secret: String,
    recovery: bool,
) -> healthdesk::CommandResult<String> {
    crate::guarded("safety_prepare_write", || {
        with_safety(&state, &token, |v, _| {
            with_private_credential(secret, recovery, |c| {
                v.safety_prepare_write(&token, &nonce, &operation, &change, c)
            })
        })
    })
}
#[tauri::command]
pub fn safety_confirm_write(
    state: State<'_>,
    token: String,
    ticket: String,
    change: PrivateChange,
) -> healthdesk::CommandResult<healthdesk::SafetyBookView> {
    crate::guarded("safety_confirm_write", || {
        with_safety(&state, &token, |v, interrupted| {
            v.safety_confirm_write_guarded(&token, &ticket, change, interrupted)
        })
    })
}
#[tauri::command]
pub fn safety_prepare_export(
    state: State<'_>,
    token: String,
    nonce: String,
    operation: String,
    scope: healthdesk::PrivateScope,
    secret: String,
    recovery: bool,
) -> healthdesk::CommandResult<String> {
    crate::guarded("safety_prepare_export", || {
        with_safety(&state, &token, |v, _| {
            with_private_credential(secret, recovery, |c| {
                v.safety_prepare_export(&token, &nonce, &operation, scope, c)
            })
        })
    })
}
#[tauri::command]
pub async fn safety_confirm_export(
    state: State<'_>,
    token: String,
    permit: String,
) -> healthdesk::CommandResult<String> {
    crate::guarded_async("safety_confirm_export", async move {
        with_safety(&state, &token, |v, interrupted| {
            v.safety_confirm_export_guarded(&token, &permit, interrupted)
        })
    })
    .await
}
#[tauri::command]
pub fn safety_revoke(
    state: State<'_>,
    token: String,
    nonce: String,
) -> healthdesk::CommandResult<()> {
    crate::guarded("safety_revoke", || {
        require_safety_candidate()?;
        {
            let mut mark = SAFETY_INTERRUPT
                .lock()
                .map_err(|_| healthdesk::error_codes::INTERNAL_UNAVAILABLE)?;
            let (expected, g) = mark
                .as_ref()
                .ok_or(healthdesk::error_codes::PRIVATE_GRANT_EXPIRED)?;
            if *expected != safety_fingerprint(&token, &nonce) {
                return Err(healthdesk::error_codes::PRIVATE_GRANT_EXPIRED);
            }
            CARD_EPOCH
                .compare_exchange(*g, g.wrapping_add(1), Ordering::SeqCst, Ordering::SeqCst)
                .map_err(|_| healthdesk::error_codes::PRIVATE_GRANT_EXPIRED)?;
            *mark = None;
        }
        with_safety(&state, &token, |v, _| {
            v.private_revoke(&token, CARD, &nonce)
        })
    })
}
#[tauri::command]
pub fn safety_set_enabled(
    state: State<'_>,
    token: String,
    enabled: bool,
    secret: String,
    recovery: bool,
) -> healthdesk::CommandResult<()> {
    crate::guarded("safety_set_enabled", || {
        with_safety(&state, &token, |v, _| {
            with_private_credential(secret, recovery, |c| {
                v.safety_set_enabled(&token, enabled, c)
            })?;
            *SAFETY_INTERRUPT
                .lock()
                .map_err(|_| healthdesk::error_codes::INTERNAL_UNAVAILABLE)? = None;
            Ok(())
        })
    })
}
