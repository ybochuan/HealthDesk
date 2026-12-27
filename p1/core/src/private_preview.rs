use super::{vault, State};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD as B64, Engine};
use healthdesk::{
    PrivateChange, PrivateCredential, PrivateModule, PrivateModuleStatus, Result,
};
use std::sync::{Arc, Mutex};
#[cfg(feature = "private-space-candidate")]
use std::time::Duration;
use std::sync::atomic::{AtomicU64, Ordering};

// Revocation must signal the export worker before it waits for the accounts mutex.
static CARD_EPOCH: AtomicU64 = AtomicU64::new(0);
static LINK_TEST_EPOCH: AtomicU64 = AtomicU64::new(0);

#[cfg(feature = "sexual-health-candidate")]
static B2_EPOCH: AtomicU64 = AtomicU64::new(0);
#[cfg(feature = "private-space-candidate")]
fn epoch(module: PrivateModule) -> &'static AtomicU64 {
    match module {
        PrivateModule::SafetyCard => &CARD_EPOCH,
        PrivateModule::LinkTest => &LINK_TEST_EPOCH,
        #[cfg(feature = "sexual-health-candidate")]
        PrivateModule::SexualHealth => &B2_EPOCH,
    }
}
pub(crate) fn interrupt_all() {
    #[cfg(feature = "sexual-health-candidate")]
    B2_EPOCH.fetch_add(1, Ordering::SeqCst);
    CARD_EPOCH.fetch_add(1, Ordering::SeqCst);
    LINK_TEST_EPOCH.fetch_add(1, Ordering::SeqCst);
}

use zeroize::Zeroizing;
#[cfg(any(feature = "private-space-candidate", feature = "sexual-health-candidate"))]
use healthdesk::PrivateBook;

#[derive(Default)]
#[cfg_attr(not(feature = "private-space-candidate"), allow(dead_code))]
struct Barrier {
    delay_ms: Option<u64>,
    phase: u8,
}

/// Only the smoke-triggered debug build sets `enabled`; the release binary and
/// ordinary debug sessions keep every private preview command locked.
pub struct Preview {
    pub enabled: bool,
    pub v15: bool,
    #[cfg_attr(not(feature = "private-space-candidate"), allow(dead_code))]
    barrier: Arc<Mutex<Barrier>>,
}

impl Preview {
    pub fn new(enabled: bool, v15: bool) -> Self {
        Self {
            enabled,
            v15,
            barrier: Arc::new(Mutex::new(Barrier::default())),
        }
    }
}

type Mode<'a> = tauri::State<'a, Preview>;
const CARD: PrivateModule = PrivateModule::SafetyCard;

fn require_preview(mode: &Mode<'_>) -> Result<()> {
    if cfg!(all(debug_assertions, feature = "private-space-candidate")) && mode.enabled {
        Ok(())
    } else {
        Err(healthdesk::error_codes::PRIVATE_PREVIEW_UNAVAILABLE)
    }
}

#[cfg(feature = "private-space-candidate")]
fn parse_module(code: &str) -> Result<PrivateModule> {
    match code {
        "card" => Ok(PrivateModule::SafetyCard),
        "linktest" => Ok(PrivateModule::LinkTest),
        _ => Err(healthdesk::error_codes::INPUT_INVALID),
    }
}

fn decode(input: &str) -> Result<Zeroizing<[u8; 32]>> {
    // base64 0.21 reserves a full final quartet even for unpadded input.
    let mut decoded = Zeroizing::new([0; 33]);
    if input.len() != 43 || B64.decode_slice(input, decoded.as_mut()) != Ok(32) {
        return Err(healthdesk::error_codes::PRIVATE_CREDENTIAL_INVALID);
    }
    let mut key = Zeroizing::new([0; 32]);
    key.copy_from_slice(&decoded[..32]);
    Ok(key)
}

#[test]
fn recovery_code_round_trip() {
    let key = [0xfb; 32];
    let code = B64.encode(key);
    assert_eq!(*decode(&code).unwrap(), key);
    assert!(decode(&code[..42]).is_err());
    assert!(decode(&"!".repeat(43)).is_err());
}

#[tauri::command]
pub fn preview_enabled(mode: Mode<'_>) -> bool {
    require_preview(&mode).is_ok()
}

#[tauri::command]
pub fn preview_v15_enabled(mode: Mode<'_>) -> bool {
    require_preview(&mode).is_ok() && mode.v15
}

// Legacy single-module preview commands remain for the existing smoke mode.
#[cfg(feature = "private-space-candidate")]
#[tauri::command]
pub fn private_exists(mode: Mode<'_>, state: State<'_>, token: String) -> healthdesk::CommandResult<bool>{
    crate::guarded("private_exists", || -> Result<bool> {
    require_preview(&mode)?;
    vault(&state)?.current()?.has_private(&token)

    })
}

#[cfg(feature = "private-space-candidate")]
#[tauri::command]
pub async fn private_prepare(
    mode: Mode<'_>,
    state: State<'_>,
    token: String,
    pass: String,
    text: String,
) -> healthdesk::CommandResult<String>{
    crate::guarded_async("private_prepare", async move {
    let pass = Zeroizing::new(pass);
    let text = Zeroizing::new(text);
    require_preview(&mode)?;
    let mut accounts=vault(&state)?;
    let authority=accounts.capture_member(&token)?;
    let key=accounts.current()?.prepare_private(&token,CARD,&pass,&text)?;
    let result=B64.encode(key.as_slice());
    accounts.revalidate_member(&authority)?;
    Ok(result)

    }).await
}

#[cfg(feature = "private-space-candidate")]
#[tauri::command]
pub fn private_confirm(
    mode: Mode<'_>,
    state: State<'_>,
    token: String,
    code: String,
) -> healthdesk::CommandResult<()>{
    crate::guarded("private_confirm", || -> Result<()> {
    let code = Zeroizing::new(code);
    require_preview(&mode)?;
    let key = decode(&code)?;
    vault(&state)?.current()?.confirm_private(&token, &key)

    })
}

#[cfg(feature = "private-space-candidate")]
#[tauri::command]
pub async fn private_view(
    mode: Mode<'_>,
    state: State<'_>,
    token: String,
    secret: String,
    recovery: bool,
    change: Option<healthdesk::PrivateChange>,
) -> healthdesk::CommandResult<healthdesk::PrivateBook>{
    crate::guarded_async("private_view", async move {
    let secret = Zeroizing::new(secret);
    require_preview(&mode)?;
    let key;
    let credential = if recovery {
        key = decode(&secret)?;
        PrivateCredential::Recovery(&key)
    } else {
        PrivateCredential::Password(&secret)
    };
    let mut accounts = vault(&state)?;
    let authority=accounts.capture_member(&token)?;
    let book=accounts.current()?.private_book(&token,CARD,credential,change)?;
    accounts.revalidate_member(&authority)?;
    Ok(book)

    }).await
}

#[cfg(feature = "private-space-candidate")]
#[tauri::command]
pub async fn private_original(
    mode: Mode<'_>,
    state: State<'_>,
    token: String,
    secret: String,
    recovery: bool,
    stamp: String,
    owner: String,
    file: String,
) -> healthdesk::CommandResult<String>{
    crate::guarded_async("private_original", async move {
    let secret = Zeroizing::new(secret);
    require_preview(&mode)?;
    let key;
    let credential = if recovery {
        key = decode(&secret)?;
        PrivateCredential::Recovery(&key)
    } else {
        PrivateCredential::Password(&secret)
    };
    let mut accounts=vault(&state)?;
    let authority=accounts.capture_member(&token)?;
    let bytes=accounts.current()?.private_original(&token,CARD,credential,&stamp,&owner,&file)?;
    let result=base64::engine::general_purpose::STANDARD.encode(bytes.as_slice());
    accounts.revalidate_member(&authority)?;
    Ok(result)

    }).await
}

#[cfg(feature = "private-space-candidate")]
#[tauri::command]
pub fn private_close(mode: Mode<'_>, state: State<'_>, token: String) -> healthdesk::CommandResult<()>{
    crate::guarded("private_close", || -> Result<()> {
    require_preview(&mode)?;
    vault(&state)?.current()?.lock_private(&token)

    })
}

// v15 two-module preview: native grants, separate write/export confirmations,
// and debug-only deterministic interruption hooks.
#[cfg(feature = "private-space-candidate")]
#[tauri::command]
pub fn private15_status(
    mode: Mode<'_>,
    state: State<'_>,
    token: String,
) -> healthdesk::CommandResult<Vec<PrivateModuleStatus>>{
    crate::guarded("private15_status", || -> Result<Vec<PrivateModuleStatus>> {
    require_v15_smoke(&mode)?;
    vault(&state)?.current()?.private_status(&token)

    })
}

#[cfg(feature = "private-space-candidate")]
#[tauri::command]
pub fn private15_init(
    mode: Mode<'_>,
    state: State<'_>,
    token: String,
    module: String,
    pass: String,
    text: String,
) -> healthdesk::CommandResult<String>{
    crate::guarded("private15_init", || -> Result<String> {
    require_v15_smoke(&mode)?;
    let module = parse_module(&module)?;
    let pass = Zeroizing::new(pass);
    let text = Zeroizing::new(text);
    let key = vault(&state)?
        .current()?
        .private_init(&token, module, &pass, &text)?;
    Ok(B64.encode(key.as_slice()))

    })
}

#[cfg(feature = "private-space-candidate")]
#[tauri::command]
pub fn private15_authorize(
    mode: Mode<'_>,
    state: State<'_>,
    token: String,
    module: String,
    secret: String,
    recovery: bool,
) -> healthdesk::CommandResult<String>{
    crate::guarded("private15_authorize", || -> Result<String> {
    require_v15_smoke(&mode)?;
    let module = parse_module(&module)?;
    let secret = Zeroizing::new(secret);
    let key;
    let credential = if recovery {
        key = decode(&secret)?;
        PrivateCredential::Recovery(&key)
    } else {
        PrivateCredential::Password(&secret)
    };
    vault(&state)?
        .current()?
        .private_authorize(&token, module, credential)

    })
}

#[cfg(feature = "private-space-candidate")]
#[tauri::command]
pub fn private15_view(
    mode: Mode<'_>,
    state: State<'_>,
    token: String,
    module: String,
    nonce: String,
    peer_nonce: Option<String>,
) -> healthdesk::CommandResult<PrivateBook>{
    crate::guarded("private15_view", || -> Result<PrivateBook> {
    require_v15_smoke(&mode)?;
    let module = parse_module(&module)?;
    vault(&state)?
        .current()?
        .private_view_with_peer(&token, module, &nonce, peer_nonce.as_deref())

    })
}

#[cfg(feature = "private-space-candidate")]
#[tauri::command]
pub async fn private15_original(
    mode: Mode<'_>,
    state: State<'_>,
    token: String,
    module: String,
    nonce: String,
    owner: String,
    file: String,
) -> healthdesk::CommandResult<tauri::ipc::Response>{
    crate::guarded_async("private15_original", async move {
    require_v15_smoke(&mode)?;
    let module = parse_module(&module)?;
    let generation = epoch(module).load(Ordering::SeqCst);
    let (authority,bytes)={
        let mut accounts=vault(&state)?;
        let authority=accounts.capture_member(&token)?;
        let bytes=accounts.current()?.private_original_grant(&token,module,&nonce,&owner,&file)?;
        (authority,bytes)
    };
    let delay = {
        let mut barrier = mode.barrier.lock().map_err(|_| healthdesk::error_codes::INTERNAL_UNAVAILABLE)?;
        barrier.phase = 0;
        barrier.delay_ms
    };
    if let Some(ms) = delay {
        mode.barrier.lock().map_err(|_| healthdesk::error_codes::INTERNAL_UNAVAILABLE)?.phase = 1;
        let shared = mode.barrier.clone();
        let _ = tauri::async_runtime::spawn_blocking(move || {
            std::thread::sleep(Duration::from_millis(ms));
            if let Ok(mut barrier) = shared.lock() {
                barrier.phase = 2;
            }
        })
        .await;
        // Revalidate with a fresh native grant after the simulated slow read.
        // If the grant was revoked, expired, switched or locked meanwhile, the
        // already-read bytes are dropped instead of being returned to the UI.
        let checked=vault(&state).and_then(|mut accounts| {
            accounts.revalidate_member(&authority)?;
            accounts.current()?.private_original_grant(&token,module,&nonce,&owner,&file)?;
            Ok(())
        });
        if let Ok(mut barrier)=mode.barrier.lock(){barrier.phase=3;}
        checked?;
    }
    authority.check()?;
    if epoch(module).load(Ordering::SeqCst) != generation {
        return Err(healthdesk::error_codes::PRIVATE_GRANT_EXPIRED);
    }
    Ok(tauri::ipc::Response::new(bytes.to_vec()))

    }).await
}

#[cfg(feature = "private-space-candidate")]
#[tauri::command]
pub fn private15_prepare_write(
    mode: Mode<'_>,
    state: State<'_>,
    token: String,
    module: String,
    nonce: String,
    operation: String,
) -> healthdesk::CommandResult<String>{
    crate::guarded("private15_prepare_write", || -> Result<String> {
    require_v15_smoke(&mode)?;
    let module = parse_module(&module)?;
    vault(&state)?
        .current()?
        .private_prepare_write(&token, module, &nonce, &operation)

    })
}

#[cfg(feature = "private-space-candidate")]
#[tauri::command]
pub fn private15_confirm_write(
    mode: Mode<'_>,
    state: State<'_>,
    token: String,
    module: String,
    ticket: String,
    change: PrivateChange,
) -> healthdesk::CommandResult<PrivateBook>{
    crate::guarded("private15_confirm_write", || -> Result<PrivateBook> {
    require_v15_smoke(&mode)?;
    let module = parse_module(&module)?;
    let generation=epoch(module).load(Ordering::SeqCst);
    let mut accounts=vault(&state)?;
    let authority=accounts.capture_member(&token)?;
    accounts.current()?.private_confirm_write_guarded(&token,module,&ticket,change,|| {
        authority.check().is_err() || epoch(module).load(Ordering::SeqCst)!=generation
    })

    })
}

#[cfg(feature = "private-space-candidate")]
#[tauri::command]
pub fn private15_prepare_export(
    mode: Mode<'_>,
    state: State<'_>,
    token: String,
    module: String,
    nonce: String,
    operation: String,
    scope: healthdesk::PrivateScope,
) -> healthdesk::CommandResult<String>{
    crate::guarded("private15_prepare_export", || -> Result<String> {
    require_v15_smoke(&mode)?;
    let module = parse_module(&module)?;
    vault(&state)?
        .current()?
        .private_prepare_selected(&token, module, &nonce, &operation, scope)

    })
}

#[cfg(feature = "private-space-candidate")]
#[tauri::command]
pub async fn private15_confirm_export(
    mode: Mode<'_>,
    state: State<'_>,
    token: String,
    module: String,
    permit: String,
) -> healthdesk::CommandResult<String>{
    crate::guarded_async("private15_confirm_export", async move {
    require_v15_smoke(&mode)?;
    let module = parse_module(&module)?;
    let generation = epoch(module).load(Ordering::SeqCst);
    let authority=vault(&state)?.capture_member(&token)?;
    let delay = {
        let mut barrier = mode.barrier.lock().map_err(|_| healthdesk::error_codes::INTERNAL_UNAVAILABLE)?;
        barrier.phase = 0;
        barrier.delay_ms
    };
    if let Some(ms) = delay {
        mode.barrier.lock().map_err(|_| healthdesk::error_codes::INTERNAL_UNAVAILABLE)?.phase = 1;
        let shared = mode.barrier.clone();
        let _ = tauri::async_runtime::spawn_blocking(move || {
            std::thread::sleep(Duration::from_millis(ms));
            if let Ok(mut barrier) = shared.lock() {
                barrier.phase = 2;
            }
        })
        .await;
    }
    let result = vault(&state).and_then(|mut accounts| {
        accounts.revalidate_member(&authority)?;
        accounts
            .current()?
            .private_confirm_guarded(&token, module, &permit, || {
                authority.check().is_err() || epoch(module).load(Ordering::SeqCst) != generation
            })
    });
    if delay.is_some() {
        if let Ok(mut barrier) = mode.barrier.lock() {
            barrier.phase = 3;
        }
    }
    result

    }).await
}

#[cfg(feature = "private-space-candidate")]
#[tauri::command]
pub fn private15_revoke(
    mode: Mode<'_>,
    state: State<'_>,
    token: String,
    module: String,
    nonce: String,
) -> healthdesk::CommandResult<()>{
    crate::guarded("private15_revoke", || -> Result<()> {
    require_v15_smoke(&mode)?;
    let module = parse_module(&module)?;
    epoch(module).fetch_add(1, Ordering::SeqCst);
    vault(&state)?.current()?.private_revoke(&token, module, &nonce)

    })
}

#[cfg(feature = "private-space-candidate")]
#[tauri::command]
pub fn private15_disable(
    mode: Mode<'_>,
    state: State<'_>,
    token: String,
    module: String,
) -> healthdesk::CommandResult<()>{
    crate::guarded("private15_disable", || -> Result<()> {
    require_v15_smoke(&mode)?;
    let module = parse_module(&module)?;
    epoch(module).fetch_add(1, Ordering::SeqCst);
    vault(&state)?.current()?.private_disable(&token, module)

    })
}

#[cfg(feature = "private-space-candidate")]
#[tauri::command]
pub fn private15_enable(
    mode: Mode<'_>,
    state: State<'_>,
    token: String,
    module: String,
) -> healthdesk::CommandResult<()>{
    crate::guarded("private15_enable", || -> Result<()> {
    require_v15_smoke(&mode)?;
    let module = parse_module(&module)?;
    vault(&state)?.current()?.private_enable(&token, module)

    })
}

#[cfg(all(feature = "private-space-candidate", debug_assertions))]
#[tauri::command]
pub fn private15_test_barrier(mode: Mode<'_>, delay_ms: Option<u64>) -> healthdesk::CommandResult<Option<u64>>{
    healthdesk::command_result("private15_test_barrier", (|| -> Result<Option<u64>> {
    require_v15_smoke(&mode)?;
    let mut barrier = mode.barrier.lock().map_err(|_| healthdesk::error_codes::INTERNAL_UNAVAILABLE)?;
    barrier.delay_ms = delay_ms.map(|ms| ms.min(30_000));
    barrier.phase = 0;
    Ok(barrier.delay_ms)

    })())
}

#[cfg(all(feature = "private-space-candidate", debug_assertions))]
#[tauri::command]
pub fn private15_test_status(mode: Mode<'_>) -> healthdesk::CommandResult<u8>{
    healthdesk::command_result("private15_test_status", (|| -> Result<u8> {
    require_v15_smoke(&mode)?;
    Ok(mode.barrier.lock().map_err(|_| healthdesk::error_codes::INTERNAL_UNAVAILABLE)?.phase)

    })())
}

#[cfg(all(feature = "private-space-candidate", debug_assertions))]
#[tauri::command]
pub fn private15_test_advance(
    mode: Mode<'_>,
    state: State<'_>,
    token: String,
    seconds: u64,
) -> healthdesk::CommandResult<()>{
    crate::guarded("private15_test_advance", || -> Result<()> {
    require_v15_smoke(&mode)?;
    vault(&state)?.current()?.private_test_advance(&token, seconds)

    })
}

#[cfg(all(feature = "private-space-candidate", debug_assertions))]
#[tauri::command]
pub fn private15_test_hook(
    mode: Mode<'_>,
    state: State<'_>,
    token: String,
    operation: String,
    point: String,
    fault: String,
    after: u32,
) -> healthdesk::CommandResult<()>{
    crate::guarded("private15_test_hook", || -> Result<()> {
    require_v15_smoke(&mode)?;
    vault(&state)?
        .current()?
        .private_hook(&token, &operation, &point, &fault, after)

    })
}


#[cfg(feature = "private-space-candidate")]
fn require_v15_smoke(mode:&Mode<'_>)->Result<()> {
    require_preview(mode)?;
    if mode.v15 {Ok(())}else{Err(healthdesk::error_codes::PRIVATE_PREVIEW_UNAVAILABLE)}
}
include!("safety_private.rs");

#[tauri::command]
pub fn b2_candidate_enabled() -> bool {
    cfg!(feature = "sexual-health-candidate")
}
#[cfg(feature = "sexual-health-candidate")]
include!("b2_private.rs");
