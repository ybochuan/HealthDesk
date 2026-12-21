// Synthetic v15 acceptance coverage: independent modules, original assets,
// one-time exports, expiry and interrupted confirmation paths.
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Value};
use PrivateCredential::*;

const CARD_V15: PrivateModule = PrivateModule::SafetyCard;
const LINK_TEST_V15: PrivateModule = PrivateModule::LinkTest;
const V15_OTHER_PASS: &str = "Synthetic-linktest-private!";

fn v15_change_json(
    book: &Value,
    action: &str,
    id: &str,
    text: &str,
    target: &str,
    name: &str,
    data: &[u8],
) -> Value {
    json!({
        "stamp": book["stamp"],
        "action": action,
        "id": id,
        "text": text,
        "reason": if action == "create" { "" } else { "Synthetic change" },
        "target": target,
        "name": name,
        "data": STANDARD.encode(data)
    })
}

fn v15_change(value: &Value) -> PrivateChange {
    serde_json::from_value(value.clone()).unwrap()
}

fn v15_view(v: &mut Vault, token: &str, module: PrivateModule, nonce: &str) -> Result<Value> {
    serde_json::to_value(v.private_view(token, module, nonce)?).storage()
}

fn v15_apply(
    v: &mut Vault,
    token: &str,
    module: PrivateModule,
    nonce: &str,
    operation: &str,
    change: &Value,
) -> Result<Value> {
    let ticket = v.private_prepare_write(token, module, nonce, operation)?;
    serde_json::to_value(v.private_confirm_write(token, module, &ticket, v15_change(change))?)
        .storage()
}
fn v15_exports(root: &Path, profile: &str) -> Vec<String> {
    let dir = root.join("exports").join(profile);
    match fs::read_dir(dir) {
        Ok(entries) => entries
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect(),
        Err(_) => Vec::new(),
    }
}

fn v15_png(width: u32, height: u32, color: u8) -> Vec<u8> {
    use image::ImageEncoder;
    let mut bytes = Vec::new();
    image::codecs::png::PngEncoder::new(&mut bytes)
        .write_image(
            &vec![color; (width * height * 3) as usize],
            width,
            height,
            image::ExtendedColorType::Rgb8,
        )
        .unwrap();
    bytes
}

#[test]
fn private_v15_modules_originals_and_idempotent_writes() -> Result<()> {
    let dir = folder();
    let mut v = Vault::new(dir.0.clone())?;
    let session = v.unlock(None, PASS)?;
    let t = session.token.clone();
    let profile = session.profile.clone();
    let ordinary_before = serde_json::to_string(&v.refresh(&t)?).storage()?;
    let text_s = format!("Synthetic-card-{}", id()?);
    let text_m = format!("Synthetic-linktest-{}", id()?);
    let rec_s = v.private_init(&t, CARD_V15, PRIVATE_PASS, &text_s)?;
    let rec_m = v.private_init(&t, LINK_TEST_V15, V15_OTHER_PASS, &text_m)?;
    assert!(matches!(
        v.private_init(&t, CARD_V15, PRIVATE_PASS, "replacement"),
        Err(crate::error_codes::PRIVATE_EXISTS)
    ));
    assert!(matches!(
        v.private_authorize(&t, CARD_V15, Password(V15_OTHER_PASS)),
        Err(crate::error_codes::PRIVATE_CREDENTIAL_INVALID)
    ));
    assert!(matches!(
        v.private_authorize(&t, CARD_V15, Recovery(&[0; 32])),
        Err(crate::error_codes::PRIVATE_CREDENTIAL_INVALID)
    ));
    let nonce_s = v.private_authorize(&t, CARD_V15, Password(PRIVATE_PASS))?;
    let nonce_m = v.private_authorize(&t, LINK_TEST_V15, Password(V15_OTHER_PASS))?;
    assert_eq!(v.private_read(&t, CARD_V15, &nonce_s)?.as_str(), text_s);
    assert_eq!(v.private_read(&t, LINK_TEST_V15, &nonce_m)?.as_str(), text_m);
    assert!(v.private_read(&t, CARD_V15, &nonce_m).is_err());
    assert!(v.private_read(&t, LINK_TEST_V15, &nonce_s).is_err());
    assert!(v.private_view(&t, CARD_V15, &nonce_m).is_err());
    assert!(v
        .private_original_grant(&t, CARD_V15, &nonce_m, &id()?, &id()?)
        .is_err());
    assert_eq!(
        serde_json::to_string(&v.refresh(&t)?).storage()?,
        ordinary_before
    );

    let book0 = v15_view(&mut v, &t, CARD_V15, &nonce_s)?;
    let create_json = v15_change_json(
        &book0,
        "create",
        "",
        "Synthetic card record one",
        "",
        "",
        &[],
    );
    let ticket = v.private_prepare_write(&t, CARD_V15, &nonce_s, "op-create-1")?;
    let book1 = serde_json::to_value(v.private_confirm_write(
        &t,
        CARD_V15,
        &ticket,
        v15_change(&create_json),
    )?)
    .storage()?;
    assert_eq!(book1["records"].as_array().unwrap().len(), 2);
    let owner = book1["records"][1]["id"].as_str().unwrap().to_owned();
    // A consumed confirmation ticket cannot be replayed directly.
    assert!(matches!(
        v.private_confirm_write(&t, CARD_V15, &ticket, v15_change(&create_json)),
        Err(crate::error_codes::PRIVATE_OPERATION_INVALID)
    ));
    // Repeating the operation ID with the same request returns the first result.
    let ticket = v.private_prepare_write(&t, CARD_V15, &nonce_s, "op-create-1")?;
    let replay = serde_json::to_value(v.private_confirm_write(
        &t,
        CARD_V15,
        &ticket,
        v15_change(&create_json),
    )?)
    .storage()?;
    assert_eq!(replay, book1);
    assert_eq!(
        v15_view(&mut v, &t, CARD_V15, &nonce_s)?["records"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    // Reusing an operation ID for different content is rejected without a write.
    let different = v15_change_json(
        &book0,
        "create",
        "",
        "Different synthetic text",
        "",
        "",
        &[],
    );
    let ticket = v.private_prepare_write(&t, CARD_V15, &nonce_s, "op-create-1")?;
    assert!(matches!(
        v.private_confirm_write(&t, CARD_V15, &ticket, v15_change(&different)),
        Err(crate::error_codes::OPERATION_CONFLICT)
    ));
    assert_eq!(
        v15_view(&mut v, &t, CARD_V15, &nonce_s)?["records"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    // A new operation ID with a new stamp creates a second record.
    let second_create = v15_change_json(
        &book1,
        "create",
        "",
        "Synthetic card record two",
        "",
        "",
        &[],
    );
    let book2 = v15_apply(
        &mut v,
        &t,
        CARD_V15,
        &nonce_s,
        "op-create-2",
        &second_create,
    )?;
    assert_eq!(book2["records"].as_array().unwrap().len(), 3);

    let p1 = synthetic_png(11);
    let p2 = synthetic_png(29);
    let attach1 = v15_change_json(&book2, "attach", &owner, "", "", "same.png", &p1);
    let book3 = v15_apply(&mut v, &t, CARD_V15, &nonce_s, "op-attach-1", &attach1)?;
    assert_eq!(book3["attached"].as_array().unwrap().len(), 1);
    let file1 = book3["attached"][0].as_str().unwrap().to_owned();
    assert_eq!(
        *v.private_original_grant(&t, CARD_V15, &nonce_s, &owner, &file1)?,
        p1
    );
    assert!(matches!(
        v.private_original_grant(&t, CARD_V15, &nonce_s, &id()?, &file1),
        Err(crate::error_codes::PRIVATE_GRANT_EXPIRED)
    ));
    assert!(v
        .private_original_grant(&t, LINK_TEST_V15, &nonce_s, &owner, &file1)
        .is_err());

    // Same record, same bytes under a different name: rejected by digest, no state change.
    let before_duplicate = private_space::snapshot_multi(v.db(&t)?)?.unwrap();
    let duplicate = v15_change_json(&book3, "attach", &owner, "", "", "renamed.png", &p1);
    let ticket = v.private_prepare_write(&t, CARD_V15, &nonce_s, "op-attach-dup")?;
    assert!(matches!(
        v.private_confirm_write(&t, CARD_V15, &ticket, v15_change(&duplicate)),
        Err(crate::error_codes::PRIVATE_DUPLICATE)
    ));
    assert!(private_space::snapshot_multi(v.db(&t)?)?.unwrap() == before_duplicate);

    let attach2 = v15_change_json(&book3, "attach", &owner, "", "", "second.png", &p2);
    let book4 = v15_apply(&mut v, &t, CARD_V15, &nonce_s, "op-attach-2", &attach2)?;
    assert_eq!(book4["attached"].as_array().unwrap().len(), 2);
    let file2 = book4["attached"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .find(|id| *id != file1)
        .unwrap()
        .to_owned();
    assert_eq!(
        *v.private_original_grant(&t, CARD_V15, &nonce_s, &owner, &file1)?,
        p1
    );
    assert_eq!(
        *v.private_original_grant(&t, CARD_V15, &nonce_s, &owner, &file2)?,
        p2
    );

    // Detaching only changes the current attachment; the old version still owns P1.
    let detach = v15_change_json(&book4, "detach", &owner, "", &file1, "", &[]);
    let book5 = v15_apply(&mut v, &t, CARD_V15, &nonce_s, "op-detach-1", &detach)?;
    assert_eq!(book5["attached"], json!([file2]));
    assert_eq!(
        *v.private_original_grant(&t, CARD_V15, &nonce_s, &owner, &file1)?,
        p1
    );
    // Void makes the record and its originals unavailable; restore returns to P2.
    let void = v15_change_json(&book5, "void", &owner, "", "", "", &[]);
    let book6 = v15_apply(&mut v, &t, CARD_V15, &nonce_s, "op-void-1", &void)?;
    assert_eq!(book6["attached"], json!([]));
    assert!(v
        .private_original_grant(&t, CARD_V15, &nonce_s, &owner, &file2)
        .is_err());
    assert!(v
        .private_original_grant(&t, CARD_V15, &nonce_s, &owner, &file1)
        .is_err());
    let restore = v15_change_json(&book6, "restore", &owner, "", "", "", &[]);
    let book7 = v15_apply(&mut v, &t, CARD_V15, &nonce_s, "op-restore-1", &restore)?;
    assert_eq!(book7["attached"], json!([file2]));
    assert_eq!(
        *v.private_original_grant(&t, CARD_V15, &nonce_s, &owner, &file2)?,
        p2
    );
    assert_eq!(
        *v.private_original_grant(&t, CARD_V15, &nonce_s, &owner, &file1)?,
        p1
    );

    // Module M has its own history and object namespace, even for the same bytes/name.
    let m0 = v15_view(&mut v, &t, LINK_TEST_V15, &nonce_m)?;
    assert_eq!(m0["records"].as_array().unwrap().len(), 1);
    let m_create = v15_change_json(
        &m0,
        "create",
        "",
        "Synthetic linktest record one",
        "",
        "",
        &[],
    );
    let m1 = v15_apply(
        &mut v,
        &t,
        LINK_TEST_V15,
        &nonce_m,
        "linktest-create-1",
        &m_create,
    )?;
    let m_owner = m1["records"][1]["id"].as_str().unwrap().to_owned();
    let m_attach = v15_change_json(&m1, "attach", &m_owner, "", "", "same.png", &p1);
    let m2 = v15_apply(
        &mut v,
        &t,
        LINK_TEST_V15,
        &nonce_m,
        "linktest-attach-1",
        &m_attach,
    )?;
    let m_file = m2["attached"][0].as_str().unwrap().to_owned();
    assert_ne!(m_file, file1);
    assert_eq!(
        *v.private_original_grant(&t, LINK_TEST_V15, &nonce_m, &m_owner, &m_file)?,
        p1
    );
    assert!(v
        .private_original_grant(&t, CARD_V15, &nonce_s, &m_owner, &m_file)
        .is_err());
    assert!(v
        .private_original_grant(&t, LINK_TEST_V15, &nonce_m, &owner, &file1)
        .is_err());
    assert_eq!(v.private_read(&t, LINK_TEST_V15, &nonce_m)?.as_str(), text_m);
    let raw: Vec<u8> = v
        .db(&t)?
        .query_row(
            "SELECT payload FROM private_objects WHERE module='card' AND id=?",
            [&file1],
            |row| row.get(0),
        )
        .storage()?;
    assert!(!raw.windows(8).any(|window| window == &p1[..8]));
    assert!(!contains_marker(&dir.0, "same.png"));
    assert!(!contains_marker(&dir.0, &text_s));

    // Reopening the profile preserves v15 format and records; old grants do not survive.
    v.lock();
    let reopened = v.unlock(Some(profile), PASS)?;
    let t = reopened.token.clone();
    assert!(matches!(
        v.private_read(&t, CARD_V15, &nonce_s),
        Err(crate::error_codes::PRIVATE_GRANT_EXPIRED)
    ));
    let nonce_s2 = v.private_authorize(&t, CARD_V15, Recovery(&rec_s))?;
    let nonce_m2 = v.private_authorize(&t, LINK_TEST_V15, Recovery(&rec_m))?;
    assert_eq!(v15_view(&mut v, &t, CARD_V15, &nonce_s2)?, book7);
    assert_eq!(v15_view(&mut v, &t, LINK_TEST_V15, &nonce_m2)?, m2);
    assert_eq!(
        *v.private_original_grant(&t, CARD_V15, &nonce_s2, &owner, &file2)?,
        p2
    );
    assert_eq!(
        *v.private_original_grant(&t, LINK_TEST_V15, &nonce_m2, &m_owner, &m_file)?,
        p1
    );
    // Revoking one module does not affect the other; a wrong nonce cannot revoke.
    assert!(matches!(
        v.private_revoke(&t, CARD_V15, &nonce_m2),
        Err(crate::error_codes::PRIVATE_GRANT_EXPIRED)
    ));
    v.private_revoke(&t, CARD_V15, &nonce_s2)?;
    assert!(matches!(
        v.private_read(&t, CARD_V15, &nonce_s2),
        Err(crate::error_codes::PRIVATE_GRANT_EXPIRED)
    ));
    assert_eq!(v.private_read(&t, LINK_TEST_V15, &nonce_m2)?.as_str(), text_m);
    Ok(())
}

#[test]
fn private_v15_expiry_disable_and_confirmation_boundaries() -> Result<()> {
    let dir = folder();
    let mut v = Vault::new(dir.0.clone())?;
    let session = v.unlock(None, PASS)?;
    let t = session.token.clone();
    let profile = session.profile.clone();
    let rec_s = v.private_init(&t, CARD_V15, PRIVATE_PASS, "Synthetic card")?;
    let rec_m = v.private_init(&t, LINK_TEST_V15, V15_OTHER_PASS, "Synthetic linktest")?;
    // Freeze before issuing either grant; credential checks must not consume the 299s boundary.
    v.private_test_advance(&t, 0)?;
    let issued_at = v.active.as_ref().unwrap().private_access.now();
    let nonce_s = v.private_authorize(&t, CARD_V15, Password(PRIVATE_PASS))?;
    let nonce_m = v.private_authorize(&t, LINK_TEST_V15, Password(V15_OTHER_PASS))?;
    assert_eq!(v.active.as_ref().unwrap().private_access.now(), issued_at);
    v.private_test_advance(&t, 299)?;
    assert_eq!(
        v.private_read(&t, CARD_V15, &nonce_s)?.as_str(),
        "Synthetic card"
    );
    v.private_test_advance(&t, 0)?;
    assert_eq!(
        v.private_read(&t, LINK_TEST_V15, &nonce_m)?.as_str(),
        "Synthetic linktest"
    );
    v.private_test_advance(&t, 1)?;
    assert!(matches!(
        v.private_read(&t, CARD_V15, &nonce_s),
        Err(crate::error_codes::PRIVATE_GRANT_EXPIRED)
    ));
    assert!(matches!(
        v.private_read(&t, LINK_TEST_V15, &nonce_m),
        Err(crate::error_codes::PRIVATE_GRANT_EXPIRED)
    ));
    let nonce_s = v.private_authorize(&t, CARD_V15, Password(PRIVATE_PASS))?;
    v.private_authorize(&t, LINK_TEST_V15, Password(V15_OTHER_PASS))?;

    // A write confirmation expires independently of the five minute read grant.
    let book = v15_view(&mut v, &t, CARD_V15, &nonce_s)?;
    let create = v15_change_json(&book, "create", "", "Synthetic card record", "", "", &[]);
    let ticket = v.private_prepare_write(&t, CARD_V15, &nonce_s, "op-expired-ticket")?;
    v.private_test_advance(&t, 120)?;
    assert!(matches!(
        v.private_confirm_write(&t, CARD_V15, &ticket, v15_change(&create)),
        Err(crate::error_codes::PRIVATE_OPERATION_INVALID)
    ));
    assert_eq!(
        v15_view(&mut v, &t, CARD_V15, &nonce_s)?["records"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let ticket = v.private_prepare_write(&t, CARD_V15, &nonce_s, "op-confirmed")?;
    let confirmed = serde_json::to_value(v.private_confirm_write(
        &t,
        CARD_V15,
        &ticket,
        v15_change(&create),
    )?)
    .storage()?;
    assert_eq!(confirmed["records"].as_array().unwrap().len(), 2);
    // Confirming a write neither grants export nor extends the read grant's fixed expiry.
    v.private_test_advance(&t, 180)?;
    assert!(matches!(
        v.private_read(&t, CARD_V15, &nonce_s),
        Err(crate::error_codes::PRIVATE_GRANT_EXPIRED)
    ));
    let nonce_s = v.private_authorize(&t, CARD_V15, Password(PRIVATE_PASS))?;

    // A lock injected just before commit cancels the write and locks the session.
    let create2 = v15_change_json(
        &confirmed,
        "create",
        "",
        "Synthetic card record two",
        "",
        "",
        &[],
    );
    v.private_hook(&t, "op-lock-write", "before-commit", "lock", 0)?;
    let ticket = v.private_prepare_write(&t, CARD_V15, &nonce_s, "op-lock-write")?;
    assert!(matches!(
        v.private_confirm_write(&t, CARD_V15, &ticket, v15_change(&create2)),
        Err(crate::error_codes::SESSION_LOCKED)
    ));
    assert!(v.active.is_none());
    let resumed = v.unlock(Some(profile.clone()), PASS)?;
    let t = resumed.token.clone();
    let nonce_s = v.private_authorize(&t, CARD_V15, Password(PRIVATE_PASS))?;
    assert_eq!(
        v15_view(&mut v, &t, CARD_V15, &nonce_s)?["records"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    // The interrupted operation did not consume its ID or alter the stamp.
    let book = v15_view(&mut v, &t, CARD_V15, &nonce_s)?;
    let retried = v15_apply(
        &mut v,
        &t,
        CARD_V15,
        &nonce_s,
        "op-lock-write",
        &v15_change_json(
            &book,
            "create",
            "",
            "Synthetic card record two",
            "",
            "",
            &[],
        ),
    )?;
    assert_eq!(retried["records"].as_array().unwrap().len(), 3);

    // Disable blocks only that module, clears its grants, and persists across reopen.
    v.private_disable(&t, CARD_V15)?;
    assert!(v.private_read(&t, CARD_V15, &nonce_s).is_err());
    assert!(matches!(
        v.private_authorize(&t, CARD_V15, Password(PRIVATE_PASS)),
        Err(crate::error_codes::PRIVATE_DISABLED)
    ));
    let nonce_m = v.private_authorize(&t, LINK_TEST_V15, Password(V15_OTHER_PASS))?;
    assert_eq!(
        v.private_read(&t, LINK_TEST_V15, &nonce_m)?.as_str(),
        "Synthetic linktest"
    );
    v.private_enable(&t, CARD_V15)?;
    assert!(matches!(
        v.private_read(&t, CARD_V15, &nonce_s),
        Err(crate::error_codes::PRIVATE_GRANT_EXPIRED)
    ));
    let nonce_s = v.private_authorize(&t, CARD_V15, Password(PRIVATE_PASS))?;
    assert_eq!(
        v15_view(&mut v, &t, CARD_V15, &nonce_s)?["records"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    v.private_disable(&t, LINK_TEST_V15)?;
    v.lock();
    let resumed = v.unlock(Some(profile), PASS)?;
    let t = resumed.token.clone();
    assert!(matches!(
        v.private_authorize(&t, LINK_TEST_V15, Recovery(&rec_m)),
        Err(crate::error_codes::PRIVATE_DISABLED)
    ));
    let nonce_s = v.private_authorize(&t, CARD_V15, Recovery(&rec_s))?;
    assert_eq!(
        v15_view(&mut v, &t, CARD_V15, &nonce_s)?["records"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    v.private_enable(&t, LINK_TEST_V15)?;
    let nonce_m = v.private_authorize(&t, LINK_TEST_V15, Recovery(&rec_m))?;
    assert_eq!(
        v.private_read(&t, LINK_TEST_V15, &nonce_m)?.as_str(),
        "Synthetic linktest"
    );
    Ok(())
}

#[test]
fn private_v15_one_time_export_and_interrupted_delivery() -> Result<()> {
    let dir = folder();
    let mut v = Vault::new(dir.0.clone())?;
    let session = v.unlock(None, PASS)?;
    let t = session.token.clone();
    let profile = session.profile.clone();
    let rec_s = v.private_init(&t, CARD_V15, PRIVATE_PASS, "Synthetic card")?;
    let nonce = v.private_authorize(&t, CARD_V15, Password(PRIVATE_PASS))?;
    let book0 = v15_view(&mut v, &t, CARD_V15, &nonce)?;
    let create = v15_change_json(&book0, "create", "", "Synthetic card record", "", "", &[]);
    let book1 = v15_apply(&mut v, &t, CARD_V15, &nonce, "create-export", &create)?;
    let owner = book1["records"][1]["id"].as_str().unwrap().to_owned();
    let p1 = synthetic_png(17);
    let p2 = synthetic_png(35);
    let attach1 = v15_change_json(&book1, "attach", &owner, "", "", "same.png", &p1);
    let book2 = v15_apply(&mut v, &t, CARD_V15, &nonce, "attach-export-1", &attach1)?;
    let attach2 = v15_change_json(&book2, "attach", &owner, "", "", "other.png", &p2);
    let book3 = v15_apply(&mut v, &t, CARD_V15, &nonce, "attach-export-2", &attach2)?;
    assert_eq!(book3["attached"].as_array().unwrap().len(), 2);

    // A wrong module cannot consume a valid one-time permit.
    let permit = v.private_prepare_export(&t, CARD_V15, &nonce, "export-wrong-module")?;
    assert!(matches!(
        v.private_confirm_export(&t, LINK_TEST_V15, &permit),
        Err(crate::error_codes::PRIVATE_GRANT_EXPIRED)
    ));
    let name = v.private_confirm_export(&t, CARD_V15, &permit)?;
    let path = dir.0.join("exports").join(&profile).join(&name);
    let exported: Value = serde_json::from_str(&fs::read_to_string(&path).storage()?).storage()?;
    assert_eq!(exported["format"], "healthdesk-private-export-v1");
    assert_eq!(exported["module"], "card");
    let entries = exported["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 2);
    let first = entries
        .iter()
        .find(|entry| entry["name"] == "same.png")
        .unwrap();
    assert_eq!(first["owner"], owner);
    let bytes = STANDARD.decode(first["data"].as_str().unwrap()).storage()?;
    assert_eq!(bytes, p1);
    assert_eq!(first["size"], p1.len());
    let mut files = v15_exports(&dir.0, &profile);
    files.sort();
    assert_eq!(files.len(), 1);
    assert!(!files.iter().any(|name| name.ends_with(".part")));
    // The permit and its operation are single-use.
    assert!(matches!(
        v.private_confirm_export(&t, CARD_V15, &permit),
        Err(crate::error_codes::EXPORT_ALREADY_USED)
    ));
    assert!(matches!(
        v.private_prepare_export(&t, CARD_V15, &nonce, "export-wrong-module"),
        Err(crate::error_codes::EXPORT_ALREADY_USED)
    ));
    // A fresh operation needs a fresh confirmation and succeeds.
    let permit2 = v.private_prepare_export(&t, CARD_V15, &nonce, "export-second")?;
    let name2 = v.private_confirm_export(&t, CARD_V15, &permit2)?;
    assert_ne!(name, name2);
    assert_eq!(v15_exports(&dir.0, &profile).len(), 2);

    // A record revision after preparation invalidates the old permit even though
    // the exported attachment list itself did not change.
    let permit_stale = v.private_prepare_export(&t, CARD_V15, &nonce, "export-stale")?;
    let current = v15_view(&mut v, &t, CARD_V15, &nonce)?;
    let edit = v15_change_json(&current, "edit", &owner, "Revised card record", "", "", &[]);
    v15_apply(&mut v, &t, CARD_V15, &nonce, "edit-after-export", &edit)?;
    assert!(matches!(
        v.private_confirm_export(&t, CARD_V15, &permit_stale),
        Err(crate::error_codes::RECORD_REVISION_CONFLICT)
    ));
    assert_eq!(v15_exports(&dir.0, &profile).len(), 2);
    assert!(!v15_exports(&dir.0, &profile)
        .iter()
        .any(|name| name.ends_with(".part")));

    // A barrier before the first entry aborts the partial file and leaves the
    // operation available for a clean retry after re-authorization.
    let current = v15_view(&mut v, &t, CARD_V15, &nonce)?;
    let permit_cut = v.private_prepare_export(&t, CARD_V15, &nonce, "export-cut")?;
    v.private_hook(&t, "export-cut", "first-entry", "revoke", 1)?;
    assert!(matches!(
        v.private_confirm_export(&t, CARD_V15, &permit_cut),
        Err(crate::error_codes::PRIVATE_REVOKED)
    ));
    assert_eq!(v15_exports(&dir.0, &profile).len(), 2);
    assert!(!v15_exports(&dir.0, &profile)
        .iter()
        .any(|name| name.ends_with(".part")));
    assert!(matches!(
        v.private_confirm_export(&t, CARD_V15, &permit_cut),
        Err(crate::error_codes::EXPORT_ALREADY_USED)
    ));
    let nonce = v.private_authorize(&t, CARD_V15, Password(PRIVATE_PASS))?;
    assert_eq!(v15_view(&mut v, &t, CARD_V15, &nonce)?, current);
    let permit_cut = v.private_prepare_export(&t, CARD_V15, &nonce, "export-cut")?;
    let cut_retry = v.private_confirm_export(&t, CARD_V15, &permit_cut)?;
    assert!(dir
        .0
        .join("exports")
        .join(&profile)
        .join(&cut_retry)
        .is_file());
    assert_eq!(v15_exports(&dir.0, &profile).len(), 3);

    // Expiry just before final publication also aborts and cleans the .part file.
    let permit_expire = v.private_prepare_export(&t, CARD_V15, &nonce, "export-expire")?;
    v.private_hook(&t, "export-expire", "before-finish", "expire", 0)?;
    assert!(matches!(
        v.private_confirm_export(&t, CARD_V15, &permit_expire),
        Err(crate::error_codes::PRIVATE_GRANT_EXPIRED)
    ));
    assert_eq!(v15_exports(&dir.0, &profile).len(), 3);
    assert!(!v15_exports(&dir.0, &profile)
        .iter()
        .any(|name| name.ends_with(".part")));

    // A lock requested before publication cancels the file and locks the session.
    let nonce = v.private_authorize(&t, CARD_V15, Recovery(&rec_s))?;
    let permit_lock = v.private_prepare_export(&t, CARD_V15, &nonce, "export-lock")?;
    v.private_hook(&t, "export-lock", "before-finish", "lock", 0)?;
    assert!(matches!(
        v.private_confirm_export(&t, CARD_V15, &permit_lock),
        Err(crate::error_codes::SESSION_LOCKED)
    ));
    assert!(v.active.is_none());
    assert_eq!(v15_exports(&dir.0, &profile).len(), 3);
    assert!(!v15_exports(&dir.0, &profile)
        .iter()
        .any(|name| name.ends_with(".part")));
    let resumed = v.unlock(Some(profile.clone()), PASS)?;
    let t = resumed.token.clone();
    let nonce = v.private_authorize(&t, CARD_V15, Password(PRIVATE_PASS))?;
    // Neither of the aborted operation IDs was consumed or recorded as exported.
    for operation in ["export-expire", "export-lock"] {
        let permit = v.private_prepare_export(&t, CARD_V15, &nonce, operation)?;
        let name = v.private_confirm_export(&t, CARD_V15, &permit)?;
        assert!(dir.0.join("exports").join(&profile).join(name).is_file());
    }
    assert_eq!(v15_exports(&dir.0, &profile).len(), 5);

    // A member switch before publication invalidates the old grant, aborts the
    // temporary file and does not consume the operation for the reauthorized member.
    let permit_switch = v.private_prepare_export(&t, CARD_V15, &nonce, "export-switch")?;
    v.private_hook(&t, "export-switch", "before-finish", "switch", 0)?;
    assert!(matches!(
        v.private_confirm_export(&t, CARD_V15, &permit_switch),
        Err(crate::error_codes::PRIVATE_REVOKED)
    ));
    assert_eq!(v15_exports(&dir.0, &profile).len(), 5);
    assert!(!v15_exports(&dir.0, &profile)
        .iter()
        .any(|name| name.ends_with(".part")));
    let nonce = v.private_authorize(&t, CARD_V15, Password(PRIVATE_PASS))?;
    let permit_switch = v.private_prepare_export(&t, CARD_V15, &nonce, "export-switch")?;
    let switched = v.private_confirm_export(&t, CARD_V15, &permit_switch)?;
    assert!(dir
        .0
        .join("exports")
        .join(&profile)
        .join(switched)
        .is_file());
    assert_eq!(v15_exports(&dir.0, &profile).len(), 6);

    // Disabling the module before publication aborts the file, blocks both old
    // and new authorizations, and only an explicit re-enable allows a fresh retry.
    let permit_disable = v.private_prepare_export(&t, CARD_V15, &nonce, "export-disable")?;
    v.private_hook(&t, "export-disable", "before-finish", "disable", 0)?;
    assert!(matches!(
        v.private_confirm_export(&t, CARD_V15, &permit_disable),
        Err(crate::error_codes::PRIVATE_DISABLED)
    ));
    assert_eq!(v15_exports(&dir.0, &profile).len(), 6);
    assert!(!v15_exports(&dir.0, &profile)
        .iter()
        .any(|name| name.ends_with(".part")));
    assert!(matches!(
        v.private_authorize(&t, CARD_V15, Password(PRIVATE_PASS)),
        Err(crate::error_codes::PRIVATE_DISABLED)
    ));
    v.private_enable(&t, CARD_V15)?;
    let nonce = v.private_authorize(&t, CARD_V15, Password(PRIVATE_PASS))?;
    let permit_disable = v.private_prepare_export(&t, CARD_V15, &nonce, "export-disable")?;
    let enabled = v.private_confirm_export(&t, CARD_V15, &permit_disable)?;
    assert!(dir.0.join("exports").join(&profile).join(enabled).is_file());
    assert_eq!(v15_exports(&dir.0, &profile).len(), 7);
    Ok(())
}

#[test]
fn private_v15_locked_backup_independent_restore_and_tamper_rejection() -> Result<()> {
    let dir = folder();
    let mut v = Vault::new(dir.0.clone())?;
    let session = v.unlock(None, PASS)?;
    let t = session.token.clone();
    let original_profile = session.profile.clone();
    let rec_s = v.private_init(&t, CARD_V15, PRIVATE_PASS, "Synthetic card")?;
    let rec_m = v.private_init(&t, LINK_TEST_V15, V15_OTHER_PASS, "Synthetic linktest")?;
    let nonce_s = v.private_authorize(&t, CARD_V15, Password(PRIVATE_PASS))?;
    let nonce_m = v.private_authorize(&t, LINK_TEST_V15, Password(V15_OTHER_PASS))?;
    let s0 = v15_view(&mut v, &t, CARD_V15, &nonce_s)?;
    let create_s = v15_change_json(&s0, "create", "", "Synthetic card record", "", "", &[]);
    let s1 = v15_apply(&mut v, &t, CARD_V15, &nonce_s, "backup-create-s", &create_s)?;
    let owner_s = s1["records"][1]["id"].as_str().unwrap().to_owned();
    let p1 = synthetic_png(41);
    let attach_s = v15_change_json(&s1, "attach", &owner_s, "", "", "same.png", &p1);
    let s2 = v15_apply(&mut v, &t, CARD_V15, &nonce_s, "backup-attach-s", &attach_s)?;
    let file_s = s2["attached"][0].as_str().unwrap().to_owned();
    let m0 = v15_view(&mut v, &t, LINK_TEST_V15, &nonce_m)?;
    let create_m = v15_change_json(&m0, "create", "", "Synthetic linktest record", "", "", &[]);
    let m1 = v15_apply(
        &mut v,
        &t,
        LINK_TEST_V15,
        &nonce_m,
        "backup-create-m",
        &create_m,
    )?;
    let owner_m = m1["records"][1]["id"].as_str().unwrap().to_owned();
    let p2 = synthetic_png(53);
    let attach_m = v15_change_json(&m1, "attach", &owner_m, "", "", "same.png", &p2);
    let m2 = v15_apply(
        &mut v,
        &t,
        LINK_TEST_V15,
        &nonce_m,
        "backup-attach-m",
        &attach_m,
    )?;
    let file_m = m2["attached"][0].as_str().unwrap().to_owned();
    // Persist one disabled module to ensure the state is copied and stays locked.
    v.private_disable(&t, LINK_TEST_V15)?;
    v.lock_private(&t)?;
    let archive = v.backup(&t, BK)?;
    let backup_path = v.path(&archive, true)?;
    let backup_bytes = fs::read(&backup_path).storage()?;
    // L: the backup can be opened and structurally verified while private content is locked.
    {
        let db = open(&backup_path, BK, false, false)?;
        assert!(matches!(
            private_space::snapshot_any(&db)?,
            Some(private_space::Store::Multi(_))
        ));
    }
    let original_path = v.path(&original_profile, false)?;
    let original_bytes = fs::read(&original_path).storage()?;
    v.lock();
    drop(v);

    let mut v = Vault::new(dir.0.clone())?;
    let before = v.catalog()?;
    let restored = v.restore(&archive, BK, PASS)?;
    assert_ne!(restored, original_profile);
    assert!(!before.profiles.contains(&restored));
    assert_eq!(v.catalog()?.profiles.len(), before.profiles.len() + 1);
    assert_eq!(fs::read(&backup_path).storage()?, backup_bytes);
    assert_eq!(fs::read(&original_path).storage()?, original_bytes);

    // U: unlock the restored member with independent private credentials.
    let copy = v.unlock(Some(restored.clone()), PASS)?;
    let t = copy.token.clone();
    assert!(v
        .unlock_private(&t, CARD_V15, Password(PRIVATE_PASS))
        .is_err());
    assert!(v.unlock_private(&t, CARD_V15, Recovery(&rec_s)).is_err());
    assert!(matches!(
        v.private_authorize(&t, CARD_V15, Password(BK)),
        Err(crate::error_codes::PRIVATE_CREDENTIAL_INVALID)
    ));
    assert!(matches!(
        v.private_read(&t, CARD_V15, &nonce_s),
        Err(crate::error_codes::PRIVATE_GRANT_EXPIRED)
    ));
    assert!(matches!(
        v.private_authorize(&t, LINK_TEST_V15, Recovery(&rec_m)),
        Err(crate::error_codes::PRIVATE_DISABLED)
    ));
    let grant = v.private_authorize(&t, CARD_V15, Password(PRIVATE_PASS))?;
    assert_eq!(v15_view(&mut v, &t, CARD_V15, &grant)?, s2);
    assert_eq!(
        *v.private_original_grant(&t, CARD_V15, &grant, &owner_s, &file_s)?,
        p1
    );
    // The recovery key is an independent route to the same restored module.
    let grant = v.private_authorize(&t, CARD_V15, Recovery(&rec_s))?;
    assert_eq!(
        *v.private_original_grant(&t, CARD_V15, &grant, &owner_s, &file_s)?,
        p1
    );
    v.private_enable(&t, LINK_TEST_V15)?;
    let grant_m = v.private_authorize(&t, LINK_TEST_V15, Recovery(&rec_m))?;
    assert_eq!(v15_view(&mut v, &t, LINK_TEST_V15, &grant_m)?, m2);
    assert_eq!(
        *v.private_original_grant(&t, LINK_TEST_V15, &grant_m, &owner_m, &file_m)?,
        p2
    );

    // A locked backup with a missing object/reference row is rejected without
    // publishing another member or damaging the already restored member.
    let archive2 = v.backup(&t, BK)?;
    let archive2_path = v.path(&archive2, true)?;
    {
        let db = open(&archive2_path, BK, false, false)?;
        let changed = db
            .execute(
                "DELETE FROM private_refs WHERE module='card' AND id=?",
                [&file_s],
            )
            .storage()?;
        assert_eq!(changed, 1);
    }
    let profiles_before = v.catalog()?.profiles;
    v.lock();
    assert!(v.restore(&archive2, BK, PASS).is_err());
    assert_eq!(v.catalog()?.profiles, profiles_before);
    // The failed restore did not touch the existing restored profile.
    let copy = v.unlock(Some(restored), PASS)?;
    let t = copy.token.clone();
    let grant = v.private_authorize(&t, CARD_V15, Password(PRIVATE_PASS))?;
    assert_eq!(
        *v.private_original_grant(&t, CARD_V15, &grant, &owner_s, &file_s)?,
        p1
    );
    Ok(())
}

#[test]
fn private_v15_member_isolation_and_reauthorization_invalidation() -> Result<()> {
    let dir = folder();
    let mut v = Vault::new(dir.0.clone())?;
    let a = v.unlock(None, PASS)?;
    let ta = a.token.clone();
    let pa = a.profile.clone();
    let rec_a = v.private_init(&ta, CARD_V15, PRIVATE_PASS, "Member A card")?;
    let nonce_a = v.private_authorize(&ta, CARD_V15, Password(PRIVATE_PASS))?;
    let book0 = v15_view(&mut v, &ta, CARD_V15, &nonce_a)?;
    let create = v15_change_json(&book0, "create", "", "Member A record", "", "", &[]);
    let book1 = v15_apply(&mut v, &ta, CARD_V15, &nonce_a, "member-a-create", &create)?;
    let owner_a = book1["records"][1]["id"].as_str().unwrap().to_owned();
    let p_a = synthetic_png(61);
    let attach = v15_change_json(&book1, "attach", &owner_a, "", "", "member-a.png", &p_a);
    let book2 = v15_apply(&mut v, &ta, CARD_V15, &nonce_a, "member-a-attach", &attach)?;
    let file_a = book2["attached"][0].as_str().unwrap().to_owned();
    // Re-authorizing the same module revokes the previous nonce and its pending
    // write/export confirmations; nothing is published by the stale permits.
    let ticket = v.private_prepare_write(&ta, CARD_V15, &nonce_a, "stale-ticket")?;
    let permit = v.private_prepare_export(&ta, CARD_V15, &nonce_a, "stale-permit")?;
    let stale_change = v15_change_json(&book2, "create", "", "Stale write", "", "", &[]);
    let nonce_a2 = v.private_authorize(&ta, CARD_V15, Password(PRIVATE_PASS))?;
    assert_ne!(nonce_a, nonce_a2);
    assert!(matches!(
        v.private_read(&ta, CARD_V15, &nonce_a),
        Err(crate::error_codes::PRIVATE_GRANT_EXPIRED)
    ));
    assert!(matches!(
        v.private_confirm_write(&ta, CARD_V15, &ticket, v15_change(&stale_change)),
        Err(crate::error_codes::PRIVATE_OPERATION_INVALID)
    ));
    assert!(matches!(
        v.private_confirm_export(&ta, CARD_V15, &permit),
        Err(crate::error_codes::EXPORT_ALREADY_USED)
    ));
    assert_eq!(v15_view(&mut v, &ta, CARD_V15, &nonce_a2)?, book2);
    assert!(v15_exports(&dir.0, &pa).is_empty());

    // A second member has an independent private namespace and credential.
    v.lock();
    let b = v.unlock(None, PASS)?;
    let tb = b.token.clone();
    let pb = b.profile.clone();
    assert_ne!(pa, pb);
    let other_pass = "Synthetic-other-member!";
    let rec_b = v.private_init(&tb, CARD_V15, other_pass, "Member B card")?;
    assert_ne!(rec_a, rec_b);
    assert!(matches!(
        v.private_authorize(&tb, CARD_V15, Password(PRIVATE_PASS)),
        Err(crate::error_codes::PRIVATE_CREDENTIAL_INVALID)
    ));
    assert!(matches!(
        v.private_authorize(&tb, CARD_V15, Recovery(&rec_a)),
        Err(crate::error_codes::PRIVATE_CREDENTIAL_INVALID)
    ));
    let nonce_b = v.private_authorize(&tb, CARD_V15, Password(other_pass))?;
    assert_eq!(
        v.private_read(&tb, CARD_V15, &nonce_b)?.as_str(),
        "Member B card"
    );
    // Member A's owner/file identifiers reveal nothing through member B's grant.
    assert!(matches!(
        v.private_original_grant(&tb, CARD_V15, &nonce_b, &owner_a, &file_a),
        Err(crate::error_codes::PRIVATE_GRANT_EXPIRED)
    ));
    assert!(matches!(
        v.private_authorize(&tb, CARD_V15, Recovery(&[7; 32])),
        Err(crate::error_codes::PRIVATE_CREDENTIAL_INVALID)
    ));
    assert!(v.private_read(&tb, CARD_V15, &nonce_a2).is_err());
    // Returning to member A still needs A's own credential and yields the same original.
    v.lock();
    let a = v.unlock(Some(pa.clone()), PASS)?;
    let ta = a.token.clone();
    assert!(matches!(
        v.private_authorize(&ta, CARD_V15, Password(other_pass)),
        Err(crate::error_codes::PRIVATE_CREDENTIAL_INVALID)
    ));
    assert!(matches!(
        v.private_read(&ta, CARD_V15, &nonce_a2),
        Err(crate::error_codes::PRIVATE_GRANT_EXPIRED)
    ));
    let nonce_a3 = v.private_authorize(&ta, CARD_V15, Recovery(&rec_a))?;
    assert_eq!(v15_view(&mut v, &ta, CARD_V15, &nonce_a3)?, book2);
    assert_eq!(
        *v.private_original_grant(&ta, CARD_V15, &nonce_a3, &owner_a, &file_a)?,
        p_a
    );
    Ok(())
}

#[test]
fn private_v15_locked_manifest_tamper_matrix() -> Result<()> {
    let dir = folder();
    let mut v = Vault::new(dir.0.clone())?;
    let session = v.unlock(None, PASS)?;
    let t = session.token.clone();
    let _rec = v.private_init(&t, CARD_V15, PRIVATE_PASS, "Synthetic card")?;
    let nonce = v.private_authorize(&t, CARD_V15, Password(PRIVATE_PASS))?;
    let book0 = v15_view(&mut v, &t, CARD_V15, &nonce)?;
    let create = v15_change_json(&book0, "create", "", "Synthetic card record", "", "", &[]);
    let book1 = v15_apply(&mut v, &t, CARD_V15, &nonce, "tamper-create", &create)?;
    let owner = book1["records"][1]["id"].as_str().unwrap().to_owned();
    let png = synthetic_png(71);
    let attach = v15_change_json(&book1, "attach", &owner, "", "", "tamper.png", &png);
    let book2 = v15_apply(&mut v, &t, CARD_V15, &nonce, "tamper-attach", &attach)?;
    let file = book2["attached"][0].as_str().unwrap().to_owned();
    let archive = v.backup(&t, BK)?;
    let archive_path = v.path(&archive, true)?;
    let backup_dir = archive_path.parent().unwrap().to_path_buf();
    v.lock();
    let profiles_before = v.catalog()?.profiles;
    let mutations = vec![
        (
            "delete-ref",
            format!("DELETE FROM private_refs WHERE module='card' AND id='{file}'"),
        ),
        (
            "delete-object",
            format!("DELETE FROM private_objects WHERE module='card' AND id='{file}'"),
        ),
        (
            "orphan-ref",
            "INSERT INTO private_refs VALUES('card','orphan',zeroblob(32))".to_owned(),
        ),
        (
            "digest-mismatch",
            format!(
                "UPDATE private_refs SET digest=zeroblob(32) WHERE module='card' AND id='{file}'"
            ),
        ),
        (
            "payload-corrupt",
            format!(
                "UPDATE private_objects SET payload=zeroblob(length(payload)) WHERE module='card' AND id='{file}'"
            ),
        ),
        (
            "move-object-module",
            format!(
                "UPDATE private_objects SET module='linktest' WHERE module='card' AND id='{file}'"
            ),
        ),
        (
            "bad-checksum",
            "UPDATE private_spaces SET checksum=zeroblob(32) WHERE module='card'".to_owned(),
        ),
        (
            "invalid-state",
            "INSERT INTO private_module_state VALUES('card',1)".to_owned(),
        ),
        (
            "unknown-state",
            "INSERT INTO private_module_state VALUES('ghost',0)".to_owned(),
        ),
        ("future-version", "PRAGMA user_version=16".to_owned()),
        (
            "missing-space",
            "DELETE FROM private_spaces WHERE module='card'".to_owned(),
        ),
    ];
    for (index, (name, sql)) in mutations.into_iter().enumerate() {
        let copy = backup_dir.join(format!("tampered-{index}.hdb"));
        fs::copy(&archive_path, &copy).storage()?;
        {
            let db = open(&copy, BK, false, false)?;
            db.execute_batch(&sql).storage()?;
        }
        let result = v.restore(&format!("tampered-{index}.hdb"), BK, PASS);
        assert!(result.is_err(), "tampered backup was accepted: {name}");
        assert_eq!(
            v.catalog()?.profiles,
            profiles_before,
            "failed restore changed members: {name}"
        );
    }
    Ok(())
}

#[test]
fn private_v15_capacity_and_input_boundaries() -> Result<()> {
    let dir = folder();
    let mut v = Vault::new(dir.0.clone())?;
    let session = v.unlock(None, PASS)?;
    let t = session.token.clone();
    let _rec_m = v.private_init(&t, LINK_TEST_V15, V15_OTHER_PASS, "Synthetic linktest")?;
    let nonce = v.private_authorize(&t, LINK_TEST_V15, Password(V15_OTHER_PASS))?;
    let book0 = v15_view(&mut v, &t, LINK_TEST_V15, &nonce)?;
    let create = v15_change_json(
        &book0,
        "create",
        "",
        "Synthetic linktest record",
        "",
        "",
        &[],
    );
    let book1 = v15_apply(&mut v, &t, LINK_TEST_V15, &nonce, "cap-create", &create)?;
    let owner = book1["records"][1]["id"].as_str().unwrap().to_owned();
    let before = private_space::snapshot_multi(v.db(&t)?)?.unwrap();
    // Empty, truncated and disguised non-PNG inputs, and path-like names.
    for (index, (name, data)) in [
        ("empty.png", Vec::new()),
        ("short.png", vec![1, 2]),
        ("fake.png", b"not a png".to_vec()),
        ("../escape.png", synthetic_png(1)),
        ("/tmp/escape.png", synthetic_png(2)),
        ("C:\\escape.png", synthetic_png(3)),
        ("bad\0.png", synthetic_png(4)),
    ]
    .into_iter()
    .enumerate()
    {
        let attach = v15_change_json(&book1, "attach", &owner, "", "", name, &data);
        let ticket =
            v.private_prepare_write(&t, LINK_TEST_V15, &nonce, &format!("cap-bad-{index}"))?;
        assert!(v
            .private_confirm_write(&t, LINK_TEST_V15, &ticket, v15_change(&attach))
            .is_err());
        assert!(private_space::snapshot_multi(v.db(&t)?)?.unwrap() == before);
    }
    // Exactly 2048 pixels wide is accepted; 2049 is rejected without state change.
    let attach_2048 = v15_change_json(
        &book1,
        "attach",
        &owner,
        "",
        "",
        "wide-2048.png",
        &v15_png(2048, 1, 7),
    );
    let book2 = v15_apply(&mut v, &t, LINK_TEST_V15, &nonce, "cap-2048", &attach_2048)?;
    assert_eq!(book2["attached"].as_array().unwrap().len(), 1);
    let before_2049 = private_space::snapshot_multi(v.db(&t)?)?.unwrap();
    let attach_2049 = v15_change_json(
        &book2,
        "attach",
        &owner,
        "",
        "",
        "wide-2049.png",
        &v15_png(2049, 1, 8),
    );
    let ticket = v.private_prepare_write(&t, LINK_TEST_V15, &nonce, "cap-2049")?;
    assert!(v
        .private_confirm_write(&t, LINK_TEST_V15, &ticket, v15_change(&attach_2049))
        .is_err());
    assert!(private_space::snapshot_multi(v.db(&t)?)?.unwrap() == before_2049);
    // Exactly 1 MiB of original bytes is accepted; one more byte is rejected.
    let mut big = synthetic_png(77);
    big.resize(1024 * 1024, 0);
    let attach_big = v15_change_json(&book2, "attach", &owner, "", "", "exact-1mib.png", &big);
    let book3 = v15_apply(&mut v, &t, LINK_TEST_V15, &nonce, "cap-1mib", &attach_big)?;
    assert_eq!(book3["attached"].as_array().unwrap().len(), 2);
    let big_file = book3["attached"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .find(|id| *id != book2["attached"][0].as_str().unwrap())
        .unwrap()
        .to_owned();
    assert_eq!(
        *v.private_original_grant(&t, LINK_TEST_V15, &nonce, &owner, &big_file)?,
        big
    );
    let before_big = private_space::snapshot_multi(v.db(&t)?)?.unwrap();
    let mut too_big = big.clone();
    too_big.push(0);
    let attach_too_big =
        v15_change_json(&book3, "attach", &owner, "", "", "over-1mib.png", &too_big);
    let ticket = v.private_prepare_write(&t, LINK_TEST_V15, &nonce, "cap-over-1mib")?;
    assert!(matches!(
        v.private_confirm_write(&t, LINK_TEST_V15, &ticket, v15_change(&attach_too_big)),
        Err(crate::error_codes::PRIVATE_FILE_INVALID)
    ));
    assert!(private_space::snapshot_multi(v.db(&t)?)?.unwrap() == before_big);
    // Unicode names are display metadata only; no such file is written to disk.
    let attach_unicode = v15_change_json(
        &book3,
        "attach",
        &owner,
        "",
        "",
        "体检图.png",
        &synthetic_png(9),
    );
    let book4 = v15_apply(
        &mut v,
        &t,
        LINK_TEST_V15,
        &nonce,
        "cap-unicode",
        &attach_unicode,
    )?;
    assert_eq!(book4["attached"].as_array().unwrap().len(), 3);
    assert!(!contains_marker(&dir.0, "体检图.png"));

    // Per-space object count: 128 tiny objects fit, the 129th is rejected.
    let _rec_s = v.private_init(&t, CARD_V15, PRIVATE_PASS, "Synthetic card")?;
    let nonce_s = v.private_authorize(&t, CARD_V15, Password(PRIVATE_PASS))?;
    let s0 = v15_view(&mut v, &t, CARD_V15, &nonce_s)?;
    let s_create = v15_change_json(&s0, "create", "", "Synthetic card record", "", "", &[]);
    let mut sbook = v15_apply(&mut v, &t, CARD_V15, &nonce_s, "count-create", &s_create)?;
    let s_owner = sbook["records"][1]["id"].as_str().unwrap().to_owned();
    for index in 0..128u16 {
        let attach = v15_change_json(
            &sbook,
            "attach",
            &s_owner,
            "",
            "",
            &format!("count-{index}.png"),
            &synthetic_png(index as u8),
        );
        sbook = v15_apply(
            &mut v,
            &t,
            CARD_V15,
            &nonce_s,
            &format!("count-attach-{index}"),
            &attach,
        )?;
    }
    assert_eq!(sbook["attached"].as_array().unwrap().len(), 128);
    let before_count_over = private_space::snapshot_multi(v.db(&t)?)?.unwrap();
    let over = v15_change_json(
        &sbook,
        "attach",
        &s_owner,
        "",
        "",
        "count-128.png",
        &synthetic_png(200),
    );
    let ticket = v.private_prepare_write(&t, CARD_V15, &nonce_s, "count-over")?;
    assert!(matches!(
        v.private_confirm_write(&t, CARD_V15, &ticket, v15_change(&over)),
        Err(crate::error_codes::PRIVATE_FULL)
    ));
    assert!(private_space::snapshot_multi(v.db(&t)?)?.unwrap() == before_count_over);
    // Detaching keeps historical objects in the count, so the quota is not freed.
    let first_file = sbook["attached"][0].as_str().unwrap().to_owned();
    let detach = v15_change_json(&sbook, "detach", &s_owner, "", &first_file, "", &[]);
    let sdetached = v15_apply(&mut v, &t, CARD_V15, &nonce_s, "count-detach", &detach)?;
    assert_eq!(sdetached["attached"].as_array().unwrap().len(), 127);
    let over = v15_change_json(
        &sdetached,
        "attach",
        &s_owner,
        "",
        "",
        "count-128.png",
        &synthetic_png(200),
    );
    let ticket = v.private_prepare_write(&t, CARD_V15, &nonce_s, "count-after-detach")?;
    assert!(matches!(
        v.private_confirm_write(&t, CARD_V15, &ticket, v15_change(&over)),
        Err(crate::error_codes::PRIVATE_FULL)
    ));

    // Per-space total ciphertext bytes: sixteen files with exactly 1 MiB of
    // ciphertext each fill the space; any further object is rejected.
    let dir2 = folder();
    let mut v2 = Vault::new(dir2.0.clone())?;
    let session2 = v2.unlock(None, PASS)?;
    let t2 = session2.token.clone();
    let _rec2 = v2.private_init(&t2, CARD_V15, PRIVATE_PASS, "Synthetic card")?;
    let nonce2 = v2.private_authorize(&t2, CARD_V15, Password(PRIVATE_PASS))?;
    let b0 = v15_view(&mut v2, &t2, CARD_V15, &nonce2)?;
    let create2 = v15_change_json(&b0, "create", "", "Synthetic card record", "", "", &[]);
    let mut book = v15_apply(&mut v2, &t2, CARD_V15, &nonce2, "total-create", &create2)?;
    let owner2 = book["records"][1]["id"].as_str().unwrap().to_owned();
    let base = synthetic_png(3);
    let plaintext_size = 1024 * 1024 - 28; // plus 28 bytes AEAD overhead = 1 MiB ciphertext
    let mut last_png = Vec::new();
    let mut last_file = String::new();
    for index in 0..16u8 {
        let mut png = base.clone();
        png.resize(plaintext_size, 0);
        let last = png.len() - 1;
        png[last] = index;
        let attach = v15_change_json(
            &book,
            "attach",
            &owner2,
            "",
            "",
            &format!("total-{index}.png"),
            &png,
        );
        let previous: Vec<String> = book["attached"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect();
        let next = v15_apply(
            &mut v2,
            &t2,
            CARD_V15,
            &nonce2,
            &format!("total-attach-{index}"),
            &attach,
        )?;
        last_file = next["attached"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .find(|id| !previous.iter().any(|old| old == id))
            .unwrap()
            .to_owned();
        book = next;
        last_png = png;
    }
    assert_eq!(book["attached"].as_array().unwrap().len(), 16);
    assert_eq!(
        *v2.private_original_grant(&t2, CARD_V15, &nonce2, &owner2, &last_file)?,
        last_png
    );
    let before_total_over = private_space::snapshot_multi(v2.db(&t2)?)?.unwrap();
    let over_total = v15_change_json(
        &book,
        "attach",
        &owner2,
        "",
        "",
        "total-over.png",
        &synthetic_png(250),
    );
    let ticket = v2.private_prepare_write(&t2, CARD_V15, &nonce2, "total-over")?;
    assert!(matches!(
        v2.private_confirm_write(&t2, CARD_V15, &ticket, v15_change(&over_total)),
        Err(crate::error_codes::PRIVATE_FULL)
    ));
    assert!(private_space::snapshot_multi(v2.db(&t2)?)?.unwrap() == before_total_over);
    Ok(())
}

#[test]
fn private_v15_replace_and_project_only_selected_items() -> Result<()> {
    let dir = folder();
    let mut v = Vault::new(dir.0.clone())?;
    let session = v.unlock(None, PASS)?;
    let t = &session.token;
    v.private_init(t, CARD_V15, PRIVATE_PASS, "previous text")?;
    let n = v.private_authorize(t, CARD_V15, Password(PRIVATE_PASS))?;
    let b = v15_view(&mut v, t, CARD_V15, &n)?;
    let owner = b["records"][0]["id"].as_str().unwrap();
    let old = synthetic_png(40);
    let first = v15_change_json(&b, "attach", owner, "", "", "old.png", &old);
    let b1 = v15_apply(&mut v, t, CARD_V15, &n, "first", &first)?;
    let mut swap = v15_change_json(&b1, "attach", owner, "", "", "new.png", &old);
    swap["replace"] = b1["attached"][0].clone();
    assert!(v15_apply(&mut v, t, CARD_V15, &n, "same", &swap).is_err());
    assert_eq!(v15_view(&mut v,t,CARD_V15,&n)?, b1);
    swap["data"] = json!(STANDARD.encode(synthetic_png(41)));
    let b2 = v15_apply(&mut v, t, CARD_V15, &n, "swap", &swap)?;
    assert_eq!(b2["attached"].as_array().unwrap().len(), 1);
    assert_ne!(b2["attached"], b1["attached"]);
    assert_eq!(v.private_original_grant(t,CARD_V15,&n,owner,b1["attached"][0].as_str().unwrap())?.as_slice(),old);
    let edit = v15_change_json(&b2, "edit", owner, "current text", "", "", &[]);
    let b3 = v15_apply(&mut v, t, CARD_V15, &n, "edit", &edit)?;
    let create = v15_change_json(&b3, "create", "", "out of scope", "", "", &[]);
    let b4 = v15_apply(&mut v, t, CARD_V15, &n, "other", &create)?;
    let mut scope = PrivateScope {
        stamp: b4["stamp"].as_str().unwrap().into(),
        bodies: vec![owner.into()], files: vec![b4["attached"][0].as_str().unwrap().into()],
        history: vec![], reviewed: false,
    };
    assert!(v.private_prepare_selected(t,CARD_V15,&n,"unchecked",scope.clone()).is_err());
    scope.reviewed = true;
    scope.files[0] = b1["attached"][0].as_str().unwrap().into();
    assert!(v.private_prepare_selected(t,CARD_V15,&n,"detached",scope.clone()).is_err());
    scope.files.clear();
    let permit = v.private_prepare_selected(t,CARD_V15,&n,"cut",scope.clone())?;
    assert!(v.private_confirm_guarded(t,CARD_V15,&permit,|| true).is_err());
    assert!(v15_exports(&dir.0,&session.profile).is_empty());
    let permit = v.private_prepare_selected(t,CARD_V15,&n,"body",scope.clone())?;
    let path = dir.0.join("exports").join(&session.profile);
    let name = v.private_confirm_export(t,CARD_V15,&permit)?;
    let data = fs::read_to_string(path.join(name)).storage()?;
    let result: Value = serde_json::from_str(&data).storage()?;
    assert_eq!(result["notes"], json!([{"owner":owner,"body":"current text"}]));
    assert_eq!(result["entries"], json!([]));
    assert!(!data.contains("out of scope"));
    scope.bodies.clear();
    scope.history.push(owner.into());
    let permit = v.private_prepare_selected(t,CARD_V15,&n,"history",scope)?;
    let name = v.private_confirm_export(t,CARD_V15,&permit)?;
    let data = fs::read_to_string(path.join(name)).storage()?;
    assert!(data.contains("previous text") && data.contains("current text"));
    assert!(!data.contains(".png") && !data.contains("out of scope"));
    Ok(())
}

#[test]
fn private_v15_pinned_edges_require_both_grants_and_hide_after_revoke() -> Result<()> {
    let dir = folder();
    let mut v = Vault::new(dir.0.clone())?;
    let t = &v.unlock(None, PASS)?.token;
    let row = sample();
    v.add(t,row.clone())?;
    v.private_init(t,CARD_V15,PRIVATE_PASS,"left")?;
    v.private_init(t,LINK_TEST_V15,V15_OTHER_PASS,"right")?;
    let n = v.private_authorize(t,CARD_V15,Password(PRIVATE_PASS))?;
    let m = v.private_authorize(t,LINK_TEST_V15,Password(V15_OTHER_PASS))?;
    let left = v15_view(&mut v,t,CARD_V15,&n)?;
    let right = v15_view(&mut v,t,LINK_TEST_V15,&m)?;
    let owner = left["records"][0]["id"].as_str().unwrap();
    let target = format!("peer:{}@1",right["records"][0]["id"].as_str().unwrap());
    let mut link = v15_change_json(&left,"link",owner,"",&target,"",&[]);
    link["peer_stamp"] = right["stamp"].clone();
    assert!(v15_apply(&mut v,t,CARD_V15,&n,"invalid",&link).is_err());
    link["peer_nonce"] = json!(m);
    let linked = v15_apply(&mut v,t,CARD_V15,&n,"peer",&link)?;
    assert!(!linked.to_string().contains(&target));
    let view = serde_json::to_value(v.private_view_with_peer(t,CARD_V15,&n,Some(&m))?).storage()?;
    assert_eq!(view["records"][0]["peers"][0]["target"],target);
    assert!(v15_apply(&mut v,t,CARD_V15,&n,"invalid-again",&link).is_err());
    v.private_revoke(t,LINK_TEST_V15,&m)?;
    assert!(v.private_view_with_peer(t,CARD_V15,&n,Some(&m)).is_err());
    assert!(!v15_view(&mut v,t,CARD_V15,&n)?.to_string().contains(&target));
    let daily = format!("daily:{}@1",row.id);
    let input = v15_change_json(&linked,"link",owner,"",&daily,"",&[]);
    let linked = v15_apply(&mut v,t,CARD_V15,&n,"daily",&input)?;
    assert_eq!(linked["links"],json!([[owner,daily]]));
    for (i,action) in ["voidResult","reinstate"].iter().enumerate() {
        v.edit_daily(t,Edit { expected:i+1, action:action.to_string(), operation:id()?,
            reason:"Synthetic".into(), row:row.clone() })?;
        let view = v15_view(&mut v,t,CARD_V15,&n)?;
        assert_eq!(view["links"].as_array().unwrap().len(),i);
    }
    let m = v.private_authorize(t,LINK_TEST_V15,Password(V15_OTHER_PASS))?;
    link["stamp"] = linked["stamp"].clone();
    link["action"] = json!("unlink");
    link["peer_nonce"] = json!(m);
    let unlinked = v15_apply(&mut v,t,CARD_V15,&n,"unlink",&link)?;
    let reverse = format!("from-daily:{}@1",row.id);
    let change = v15_change_json(&unlinked,"link",owner,"",&reverse,"",&[]);
    let reverse_book = v15_apply(&mut v,t,CARD_V15,&n,"reverse",&change)?;
    assert!(reverse_book["links"].as_array().unwrap().contains(&json!([owner,reverse])));
    let invalid = v15_change_json(&reverse_book,"link",owner,"",&format!("from-daily:{}@999",row.id),"",&[]);
    assert!(v15_apply(&mut v,t,CARD_V15,&n,"invalid-pin",&invalid).is_err());
    let view = serde_json::to_value(v.private_view_with_peer(t,CARD_V15,&n,Some(&m))?).storage()?;
    assert_eq!(view["records"][0]["peers"][1]["linked"],false);
    Ok(())
}

#[test]
fn private_v15_safety_card_requires_confirmation_and_restores_privately() -> Result<()> {
    let dir = folder();
    let mut v = Vault::new(dir.0.clone())?;
    let session = v.unlock(None, PASS)?;
    let t = &session.token;
    let public = v.export_snapshot(t)?.stamp;
    let recovery = v.private_init(t, CARD_V15, PRIVATE_PASS, "")?;
    let n = v.private_authorize(t, CARD_V15, Password(PRIVATE_PASS))?;
    let empty = v15_view(&mut v,t,CARD_V15,&n)?;
    assert_eq!(empty["records"], json!([]));
    let marker = format!("contact-{}",id()?);
    let mut change = v15_change_json(&empty,"create","","","","",&[]);
    change["card"] = json!({
        "contacts":[{"name":marker,"phone":"+1 555 0100","relationship":"friend"}],
        "allergies":[{"substance":"Synthetic A","source":"Source 1","confirmed":false}],
        "notes":"Synthetic notes"
    });
    assert!(v15_apply(&mut v,t,CARD_V15,&n,"unconfirmed",&change).is_err());
    change["card"]["allergies"][0]["confirmed"] = json!(true);
    let mut invalid = change.clone();
    invalid["card"]["allergies"][0]["source"] = json!(" ");
    assert!(v15_apply(&mut v,t,CARD_V15,&n,"no-source",&invalid).is_err());
    invalid = change.clone();
    invalid["card"]["allergies"][0]["evidence"] = json!(id()?);
    assert!(v15_apply(&mut v,t,CARD_V15,&n,"alien",&invalid).is_err());
    v.private_init(t,LINK_TEST_V15,V15_OTHER_PASS,"other")?;
    let m = v.private_authorize(t,LINK_TEST_V15,Password(V15_OTHER_PASS))?;
    let mut wrong = change.clone();
    wrong["stamp"] = v15_view(&mut v,t,LINK_TEST_V15,&m)?["stamp"].clone();
    assert!(v15_apply(&mut v,t,LINK_TEST_V15,&m,"wrong",&wrong).is_err());
    let created = v15_apply(&mut v,t,CARD_V15,&n,"create-card",&change)?;
    assert_eq!(created,v15_apply(&mut v,t,CARD_V15,&n,"create-card",&change)?);
    change["stamp"] = created["stamp"].clone();
    assert!(v15_apply(&mut v,t,CARD_V15,&n,"duplicate-card",&change).is_err());
    let owner = created["records"][0]["id"].as_str().unwrap();
    let upload = v15_change_json(&created,"attach",owner,"","","evidence.png",&synthetic_png(25));
    let attached = v15_apply(&mut v,t,CARD_V15,&n,"attach",&upload)?;
    let file = attached["attached"][0].as_str().unwrap();
    let mut edit = v15_change_json(&attached,"edit",owner,"","","",&[]);
    edit["card"] = change["card"].clone();
    edit["card"]["allergies"][0]["evidence"] = json!(file);
    let linked = v15_apply(&mut v,t,CARD_V15,&n,"cite",&edit)?;
    let scope = PrivateScope {
        stamp: linked["stamp"].as_str().unwrap().into(), bodies: vec![owner.into()],
        files: vec![], history: vec![], reviewed:false,
    };
    let permit = v.private_prepare_selected(t,CARD_V15,&n,"card-only",scope)?;
    let name = v.private_confirm_export(t,CARD_V15,&permit)?;
    let exported = fs::read_to_string(dir.0.join("exports").join(&session.profile).join(name)).storage()?;
    assert!(exported.contains(&marker) && !exported.contains(file) && !exported.contains("evidence.png"));
    assert_eq!(v.export_snapshot(t)?.stamp,public);
    assert!(!serde_json::to_string(&v.refresh(t)?).storage()?.contains(&marker));
    let raw: Vec<u8> = v.db(t)?.query_row(
        "SELECT result FROM private_operations WHERE operation='create-card'", [], |row| row.get(0)
    ).storage()?;
    assert!(!String::from_utf8_lossy(&raw).contains(&marker));
    let void = v15_change_json(&linked,"void",owner,"","","",&[]);
    let voided = v15_apply(&mut v,t,CARD_V15,&n,"void",&void)?;
    assert!(v.private_original_grant(t,CARD_V15,&n,owner,file).is_err());
    let restore = v15_change_json(&voided,"restore",owner,"","","",&[]);
    let restored = v15_apply(&mut v,t,CARD_V15,&n,"restore",&restore)?;
    v.lock_private(t)?;
    let backup = v.backup(t,BK)?;
    v.lock();
    let profile = v.restore(&backup,BK,PASS)?;
    let copy = v.unlock(Some(profile),PASS)?;
    assert!(v.private_view(&copy.token,CARD_V15,&n).is_err());
    let nonce = v.private_authorize(&copy.token,CARD_V15,Recovery(&recovery))?;
    assert_eq!(v15_view(&mut v,&copy.token,CARD_V15,&nonce)?,restored);
    assert_eq!(v.private_original_grant(&copy.token,CARD_V15,&nonce,owner,file)?.as_slice(),synthetic_png(25));
    Ok(())
}
