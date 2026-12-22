// Synthetic file-backed SQLCipher only; invokes the same exclusive SafetyCard methods as IPC.
use super::*;
use serde_json::{json, Value};
const ACCOUNT: &str = "synthetic ordinary password";
const CARDPASS: &str = "synthetic independent card pass";
const PEERPASS: &str = "synthetic separate peer pass";
const CARD: PrivateModule = PrivateModule::SafetyCard;
struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Result<Self> {
        let p = std::env::temp_dir().join(format!("hd-safety-candidate-{}", id()?));
        fs::create_dir(&p).storage()?;
        Ok(Self(p))
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn change(stamp: &str, text: &str) -> PrivateChange {
    serde_json::from_value(json!({"stamp":stamp,"action":"create","id":"","text":"","reason":"","card":{"contacts":[],"allergies":[],"notes":text}}))
        .unwrap()
}
fn book(v: &mut Vault, t: &str, n: &str) -> Result<Value> {
    serde_json::to_value(v.safety_view(t, n)?).storage()
}
fn create_card(v: &mut Vault, t: &str, n: &str, notes: &str) -> Result<Value> {
    let b = book(v, t, n)?;
    let c = change(b["stamp"].as_str().unwrap(), notes);
    let w = v.safety_prepare_write(
        t,
        n,
        "create-card",
        &c,
        PrivateCredential::Password(CARDPASS),
    )?;
    serde_json::to_value(v.safety_confirm_write_guarded(t, &w, c, || false)?).storage()
}
#[test]
fn safety_write_bound_to_credential_exact_payload_owner_expiry_and_single_use() -> Result<()> {
    let tmp = Fixture::new()?;
    let mut v = Vault::new(tmp.0.clone())?;
    let s = v.unlock(None, ACCOUNT)?;
    let t = s.token;
    let recovered = v.private_init(&t, CARD, CARDPASS, "")?;
    v.private_init(&t, PrivateModule::LinkTest, PEERPASS, "synthetic peer only")?;
    // Freeze the test-only clock before issuing the grant. KDF wall time must not
    // change the intended 290s / 301s expiry assertions on slow concurrent CI.
    v.private_test_advance(&t, 0)?;
    let n = v.private_authorize(&t, CARD, PrivateCredential::Password(CARDPASS))?;
    let first = book(&mut v, &t, &n)?;
    let stamp = first["stamp"].as_str().unwrap();
    for wrong in [ACCOUNT, PEERPASS] {
        assert!(v
            .safety_prepare_write(
                &t,
                &n,
                "op",
                &change(stamp, "a"),
                PrivateCredential::Password(wrong)
            )
            .is_err());
    }
    let ticket = v.safety_prepare_write(
        &t,
        &n,
        "op",
        &change(stamp, "a"),
        PrivateCredential::Recovery(&recovered),
    )?;
    assert!(v
        .safety_confirm_write_guarded(&t, &ticket, change(stamp, "b"), || false)
        .is_err());
    assert!(v
        .safety_confirm_write_guarded(&t, &ticket, change(stamp, "a"), || false)
        .is_err());
    assert_eq!(book(&mut v, &t, &n)?, first);
    // peer_nonce is not serialized: compare the exclusion explicitly on confirmation,
    // and consume the ticket even though the rest of the reviewed bytes are identical.
    let clean = change(stamp, "a");
    let ticket = v.safety_prepare_write(
        &t,
        &n,
        "peer-denial",
        &clean,
        PrivateCredential::Password(CARDPASS),
    )?;
    let mut altered = change(stamp, "a");
    altered.peer_nonce = String::from("synthetic nonempty");
    assert!(v
        .safety_confirm_write_guarded(&t, &ticket, altered, || false)
        .is_err());
    assert!(v
        .safety_confirm_write_guarded(&t, &ticket, clean, || false)
        .is_err());
    let legacy = v.private_prepare_write(&t, CARD, &n, "legacy-preview")?;
    assert!(v
        .safety_confirm_write_guarded(&t, &legacy, change(stamp, "a"), || false)
        .is_err());
    let ticket = v.safety_prepare_write(
        &t,
        &n,
        "op",
        &change(stamp, "a"),
        PrivateCredential::Password(CARDPASS),
    )?;
    assert!(v
        .safety_confirm_write_guarded(&t, &ticket, change(stamp, "a"), || true)
        .is_err());
    assert_eq!(book(&mut v, &t, &n)?, first);
    v.private_test_advance(&t, 290)?;
    let ticket = v.safety_prepare_write(
        &t,
        &n,
        "op",
        &change(stamp, "a"),
        PrivateCredential::Password(CARDPASS),
    )?;
    v.private_test_advance(&t, 11)?;
    assert!(v
        .safety_confirm_write_guarded(&t, &ticket, change(stamp, "a"), || false)
        .is_err());
    let n = v.private_authorize(&t, CARD, PrivateCredential::Recovery(&recovered))?;
    let ticket = v.safety_prepare_write(
        &t,
        &n,
        "op",
        &change(stamp, "a"),
        PrivateCredential::Password(CARDPASS),
    )?;
    let last = serde_json::to_value(v.safety_confirm_write_guarded(
        &t,
        &ticket,
        change(stamp, "a"),
        || false,
    )?)
    .storage()?;
    assert_eq!(last["records"].as_array().unwrap().len(), 1);
    assert!(!last.to_string().contains("synthetic peer only"));
    assert!(v
        .safety_confirm_write_guarded(&t, &ticket, change(stamp, "a"), || false)
        .is_err());
    v.lock();
    let other = v.unlock(None, ACCOUNT)?;
    assert!(!v.safety_status(&other.token)?.exists);
    assert!(v.private_view(&other.token, CARD, &n).is_err());
    Ok(())
}
#[test]
fn safety_disable_enable_and_export_are_independently_authorized() -> Result<()> {
    let tmp = Fixture::new()?;
    let mut v = Vault::new(tmp.0.clone())?;
    let s = v.unlock(None, ACCOUNT)?;
    let t = s.token;
    let recovery = v.private_init(&t, CARD, CARDPASS, "")?;
    let n = v.private_authorize(&t, CARD, PrivateCredential::Password(CARDPASS))?;
    let b = create_card(&mut v, &t, &n, "synthetic original")?;
    let scope = || PrivateScope {
        stamp: b["stamp"].as_str().unwrap().into(),
        bodies: vec![b["records"][0]["id"].as_str().unwrap().into()],
        history: vec![],
        files: vec![],
        reviewed: true,
    };
    assert!(v
        .safety_prepare_export(
            &t,
            &n,
            "export",
            scope(),
            PrivateCredential::Password(ACCOUNT)
        )
        .is_err());
    let permit = v.safety_prepare_export(
        &t,
        &n,
        "export",
        scope(),
        PrivateCredential::Password(CARDPASS),
    )?;
    assert!(v
        .safety_set_enabled(&t, false, PrivateCredential::Password(ACCOUNT))
        .is_err());
    v.private_revoke(&t, CARD, &n)?;
    assert!(v
        .safety_confirm_export_guarded(&t, &permit, || false)
        .is_err());
    v.safety_set_enabled(&t, false, PrivateCredential::Recovery(&recovery))?;
    assert!(!v.safety_status(&t)?.enabled);
    assert!(v
        .safety_set_enabled(&t, true, PrivateCredential::Password(ACCOUNT))
        .is_err());
    assert!(v
        .private_authorize(&t, CARD, PrivateCredential::Password(CARDPASS))
        .is_err());
    v.safety_set_enabled(&t, true, PrivateCredential::Password(CARDPASS))?;
    assert!(v.private_view(&t, CARD, &n).is_err());
    let n = v.private_authorize(&t, CARD, PrivateCredential::Password(CARDPASS))?;
    let p = v.safety_prepare_export(
        &t,
        &n,
        "export",
        scope(),
        PrivateCredential::Recovery(&recovery),
    )?;
    let out = v.safety_confirm_export_guarded(&t, &p, || false)?;
    assert!(
        fs::read_to_string(tmp.0.join("exports").join(s.profile).join(out))
            .storage()?
            .contains("synthetic original")
    );
    assert!(v.safety_confirm_export_guarded(&t, &p, || false).is_err());
    Ok(())
}

#[test]
fn safety_candidate_member_backup_locked_then_independently_recovers_exact_contents() -> Result<()>
{
    // L is authenticated container recovery, not evidence that a private grant was restored.
    let tmp = Fixture::new()?;
    let mut v = Vault::new(tmp.0.clone())?;
    let src = v.unlock(None, ACCOUNT)?;
    let token = src.token;
    let recovered = v.private_init(&token, CARD, CARDPASS, "")?;
    let n = v.private_authorize(&token, CARD, PrivateCredential::Password(CARDPASS))?;
    let initial = create_card(&mut v, &token, &n, "synthetic emergency note")?;
    let owner = initial["records"][0]["id"].as_str().unwrap().to_owned();
    let mut png = Vec::new();
    use image::ImageEncoder as _;
    image::codecs::png::PngEncoder::new(&mut png)
        .write_image(&[21, 32, 43], 1, 1, image::ExtendedColorType::Rgb8)
        .unwrap();
    let attach = || {
        serde_json::from_value(json!({"stamp":initial["stamp"],"action":"attach","id":owner,"text":"","reason":"synthetic attachment","name":"sample.png","data":STANDARD.encode(&png)})).unwrap()
    };
    let w = v.safety_prepare_write(
        &token,
        &n,
        "attach-image",
        &attach(),
        PrivateCredential::Recovery(&recovered),
    )?;
    let signed =
        serde_json::to_value(v.safety_confirm_write_guarded(&token, &w, attach(), || false)?)
            .storage()?;
    let file = signed["attached"][0].as_str().unwrap();
    let export = PrivateScope {
        stamp: signed["stamp"].as_str().unwrap().into(),
        bodies: vec![owner.clone()],
        history: vec![],
        files: vec![file.into()],
        reviewed: true,
    };
    let exp = v.safety_prepare_export(
        &token,
        &n,
        "old-export",
        export,
        PrivateCredential::Password(CARDPASS),
    )?;
    v.private_revoke(&token, CARD, &n)?;
    const BACKUP: &str = "synthetic outer backup password";
    const NEW: &str = "synthetic restored profile password";
    let archive = v.backup(&token, BACKUP)?;
    v.lock();
    let restored = v.restore(&archive, BACKUP, NEW)?;
    assert_ne!(restored, src.profile);
    let t2 = v.unlock(Some(restored), NEW)?.token;
    assert!(v.private_view(&t2, CARD, &n).is_err());
    assert!(v
        .safety_confirm_export_guarded(&t2, &exp, || false)
        .is_err());
    for ordinary in [NEW, BACKUP, ACCOUNT] {
        assert!(v
            .private_authorize(&t2, CARD, PrivateCredential::Password(ordinary))
            .is_err());
    }
    let public = serde_json::to_string(&v.refresh(&t2)?).storage()?;
    assert!(!public.contains("synthetic emergency note"));
    assert!(!public.contains(file));
    // U: compare both encrypted body/history projections and the original bytes only
    // once the restored safety module receives an independent credential.
    for c in [
        PrivateCredential::Recovery(&recovered),
        PrivateCredential::Password(CARDPASS),
    ] {
        let g = v.private_authorize(&t2, CARD, c)?;
        assert_eq!(signed, book(&mut v, &t2, &g)?);
        assert_eq!(
            png.as_slice(),
            v.safety_original(&t2, &g, &owner, file)?.as_slice()
        );
    }
    Ok(())
}
#[test]
fn safety_candidate_refuses_generic_rows_owned_by_old_preview() -> Result<()> {
    let temp = Fixture::new()?;
    let mut vault = Vault::new(temp.0.clone())?;
    let t = vault.unlock(None, ACCOUNT)?.token;
    vault.private_init(&t, CARD, CARDPASS, "synthetic private generic row")?;
    let n = vault.private_authorize(&t, CARD, PrivateCredential::Password(CARDPASS))?;
    let old = serde_json::to_value(vault.private_view(&t, CARD, &n)?).unwrap();
    let owner = old["records"][0]["id"].as_str().unwrap();
    let stamp = old["stamp"].as_str().unwrap();
    for intent in [
        json!({"stamp":stamp,"action":"create","id":"","text":"generic","reason":""}),
        json!({"stamp":stamp,"action":"void","id":owner,"text":"","reason":"test"}),
        json!({"stamp":stamp,"action":"link","id":owner,"target":"daily:sample","text":"","reason":"test"}),
    ] {
        let intent = serde_json::from_value(intent).unwrap();
        assert!(
            vault
                .safety_prepare_write(&t, &n, "op", &intent, PrivateCredential::Password(CARDPASS))
                .is_err(),
            "candidate must reject generic note actions even with correct independent credential"
        );
    }
    let candidate = book(&mut vault, &t, &n)?;
    assert_eq!(candidate, json!({"stamp":stamp,"records":[],"attached":[]}));
    let structured = create_card(&mut vault, &t, &n, "only structured notes")?;
    assert_eq!(structured["records"].as_array().unwrap().len(), 1);
    assert!(!structured
        .to_string()
        .contains("synthetic private generic row"));
    let old_after = serde_json::to_value(vault.private_view(&t, CARD, &n)?).unwrap();
    assert_eq!(old_after["records"].as_array().unwrap().len(), 2); // no migration/deletion
    let scope = PrivateScope {
        stamp: structured["stamp"].as_str().unwrap().into(),
        bodies: vec![owner.into()],
        history: vec![],
        files: vec![],
        reviewed: true,
    };
    assert!(vault
        .safety_prepare_export(
            &t,
            &n,
            "export",
            scope,
            PrivateCredential::Password(CARDPASS)
        )
        .is_err());
    Ok(())
}

#[test]
fn candidate_original_and_export_require_the_structured_attachment_owner() -> Result<()> {
    let tmp = Fixture::new()?;
    let mut v = Vault::new(tmp.0.clone())?;
    let t = v.unlock(None, ACCOUNT)?.token;
    v.private_init(&t, CARD, CARDPASS, "synthetic legacy note")?;
    let n = v.private_authorize(&t, CARD, PrivateCredential::Password(CARDPASS))?;
    let initial = serde_json::to_value(v.private_view(&t, CARD, &n)?).unwrap();
    let legacy = initial["records"][0]["id"].as_str().unwrap();
    let mut png = Vec::new();
    use image::ImageEncoder as _;
    image::codecs::png::PngEncoder::new(&mut png)
        .write_image(&[1, 2, 3], 1, 1, image::ExtendedColorType::Rgb8)
        .unwrap();
    let att = serde_json::from_value(
        json!({"stamp":initial["stamp"],"action":"attach","id":legacy,
        "text":"","reason":"legacy file","name":"legacy.png","data":STANDARD.encode(&png)}),
    )
    .unwrap();
    let permit = v.private_prepare_write(&t, CARD, &n, "debug-attachment")?;
    let old = serde_json::to_value(v.private_confirm_write(&t, CARD, &permit, att)?).unwrap();
    let legacy_file = old["attached"][0].as_str().unwrap();
    let created = create_card(&mut v, &t, &n, "structured")?;
    let owner = created["records"][0]["id"].as_str().unwrap();
    assert_eq!(created["attached"], json!([]));
    assert!(v.safety_original(&t, &n, legacy, legacy_file).is_err());
    assert!(v.safety_original(&t, &n, owner, legacy_file).is_err());
    let scope = PrivateScope {
        stamp: created["stamp"].as_str().unwrap().into(),
        files: vec![legacy_file.into()],
        history: vec![],
        bodies: vec![],
        reviewed: true,
    };
    assert!(v
        .safety_prepare_export(
            &t,
            &n,
            "scope",
            scope,
            PrivateCredential::Password(CARDPASS)
        )
        .is_err());
    let other=serde_json::from_value(json!({"stamp":created["stamp"],"action":"detach","id":owner,"text":"","reason":"wrong original","target":legacy_file})).unwrap();
    assert!(v
        .safety_prepare_write(
            &t,
            &n,
            "wrong-original",
            &other,
            PrivateCredential::Password(CARDPASS)
        )
        .is_err());
    let card_edit=serde_json::from_value(json!({"stamp":created["stamp"],"action":"edit","id":owner,"text":"","reason":"bad evidence",
         "card":{"contacts":[],"allergies":[{"substance":"synthetic","source":"synthetic","confirmed":true,"evidence":legacy_file}],"notes":""}})).unwrap();
    assert!(v
        .safety_prepare_write(
            &t,
            &n,
            "wrong-evidence",
            &card_edit,
            PrivateCredential::Password(CARDPASS)
        )
        .is_err());
    assert_eq!(
        &v.private_original_grant(&t, CARD, &n, legacy, legacy_file)?[..],
        &png[..]
    );
    Ok(())
}

#[test]
fn candidate_structured_card_edit_attach_detach_void_restore_without_generic_payload() -> Result<()>
{
    let tmp = Fixture::new()?;
    let mut v = Vault::new(tmp.0.clone())?;
    let t = v.unlock(None, ACCOUNT)?.token;
    v.private_init(&t, CARD, CARDPASS, "")?;
    let n = v.private_authorize(&t, CARD, PrivateCredential::Password(CARDPASS))?;
    let mut b = create_card(&mut v, &t, &n, "first")?;
    let owner = b["records"][0]["id"].as_str().unwrap().to_owned();
    let mut png = Vec::new();
    use image::ImageEncoder as _;
    image::codecs::png::PngEncoder::new(&mut png)
        .write_image(&[64, 96, 128], 1, 1, image::ExtendedColorType::Rgb8)
        .unwrap();
    let mut asset = String::new();
    for action in ["edit", "attach", "detach", "void", "restore"] {
        let mut x = json!({"stamp":b["stamp"],"action":action,"id":owner,"text":"","reason":"synthetic update"});
        match action {
            "edit" => x["card"] = json!({"contacts":[],"allergies":[],"notes":"updated"}),
            "attach" => {
                x["name"] = json!("image.png");
                x["data"] = json!(STANDARD.encode(&png));
            }
            "detach" => x["target"] = json!(asset),
            _ => (),
        }
        let intent = serde_json::from_value(x).unwrap();
        let w = v.safety_prepare_write(
            &t,
            &n,
            action,
            &intent,
            PrivateCredential::Password(CARDPASS),
        )?;
        b = serde_json::to_value(v.safety_confirm_write_guarded(&t, &w, intent, || false)?)
            .unwrap();
        let revisions = b["records"][0]["revisions"].as_array().unwrap();
        assert_eq!(revisions.last().unwrap()["action"], action);
        assert_eq!(revisions.last().unwrap()["card"]["notes"], "updated");
        if action == "attach" {
            asset = b["attached"][0].as_str().unwrap().into();
        }
        if action == "detach" {
            assert_eq!(b["attached"], json!([]));
        }
        if action == "void" {
            assert!(v.safety_original(&t, &n, &owner, &asset).is_err());
        }
    }
    assert_eq!(
        v.safety_original(&t, &n, &owner, &asset)?.as_slice(),
        png.as_slice()
    );
    Ok(())
}

#[cfg(feature = "sexual-health-candidate")]
#[test]
fn b2_independent_revision_and_locked_restore() -> Result<()> {
    let tmp = Fixture::new()?;
    let mut v = Vault::new(tmp.0.clone())?;
    let t = v.unlock(None, ACCOUNT)?.token;
    let m = PrivateModule::SexualHealth;
    v.private_init(&t, CARD, CARDPASS, "")?;
    let recovery = v.private_init(&t, m, PEERPASS, "")?;
    let proof = || PrivateCredential::Password(PEERPASS);
    assert!(v.private_authorize(&t, m, PrivateCredential::Password(CARDPASS)).is_err());
    let n = v.private_authorize(&t, m, proof())?;
    assert!(v.safety_view(&t, &n).is_err());
    let mut b = v.b2_view(&t, &n)?;
    let mut record = String::new();
    for (action,state) in [("create","pending"),("edit","negative")] {
        let text=json!({"date":"2024-02-29","count":1,"consent":"unknown","discomfort":"no","protection":"notRecorded","testState":state}).to_string();
        let make=||serde_json::from_value::<PrivateChange>(json!({
            "action":action,"stamp":b.stamp(),"text":text,"id":record,
            "reason":if record.is_empty(){""}else{"Synthetic revision"}
        })).unwrap();
        assert!(v.b2_prepare_write(&t,&n,action,&make(),PrivateCredential::Password(ACCOUNT)).is_err());
        let bad=v.b2_prepare_write(&t,&n,action,&make(),proof())?;
        let mut altered=make();
        altered.text.push(' ');
        assert!(v.private_confirm_write(&t,m,&bad,altered).is_err());
        assert!(v.private_confirm_write(&t,m,&bad,make()).is_err());
        let w=v.b2_prepare_write(&t,&n,action,&make(),proof())?;
        b=v.private_confirm_write(&t,m,&w,make())?;
        record=serde_json::to_value(&b).unwrap()["records"][0]["id"].as_str().unwrap().to_owned();
    }
    let expected=serde_json::to_value(&b).unwrap()["records"].clone();
    assert_eq!(expected[0]["revisions"].as_array().unwrap().len(),2);
    let archive=v.backup(&t,"Synthetic backup 123!")?;
    v.lock();
    let restored=v.restore(&archive,"Synthetic backup 123!",ACCOUNT)?;
    let t=v.unlock(Some(restored),ACCOUNT)?.token;
    assert!(v.b2_view(&t,&n).is_err());
    assert!(v.private_authorize(&t,m,PrivateCredential::Password(ACCOUNT)).is_err());
    let n=v.private_authorize(&t,m,PrivateCredential::Recovery(&recovery))?;
    assert_eq!(serde_json::to_value(v.b2_view(&t,&n)?).unwrap()["records"],expected);
    let void:PrivateChange=serde_json::from_value(json!({
        "action":"void","stamp":v.b2_view(&t,&n)?.stamp(),"id":record,"text":"","reason":"Synthetic revoke"
    })).unwrap();
    let ticket=v.b2_prepare_write(&t,&n,"void",&void,proof())?;
    v.private_revoke(&t,m,&n)?;
    assert!(v.private_confirm_write(&t,m,&ticket,void).is_err());
    let n=v.private_authorize(&t,m,proof())?;
    assert_eq!(serde_json::to_value(v.b2_view(&t,&n)?).unwrap()["records"],expected);
    v.private_disable(&t,m)?;
    assert!(v.b2_view(&t,&n).is_err());
    assert!(v.private_authorize(&t,m,proof()).is_err());
    Ok(())
}
