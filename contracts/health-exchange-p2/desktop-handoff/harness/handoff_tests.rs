//! Read-only tests of the exact original desktop decoder and projection implementation.
use crate::{ingest_contract as original, frozen_projection};
use serde_json::{json,Value};
use base64::{engine::general_purpose::STANDARD, Engine};
use sha2::{Digest,Sha256};
fn m3()->Value {serde_json::from_str(include_str!("ingest_contract/m3.json")).unwrap()}
fn fixture()->Value {
    let mut v=m3();
    v["source"]["namespace"]=json!("fixture.scale"); v["source"]["channel"]=json!("file");v
}
fn wrap(v:&Value)->Vec<u8>{
    let raw=original::canonical_bytes(v);
    let checksum=Sha256::digest(&raw).iter().map(|b|format!("{b:02x}")).collect::<String>();
    serde_json::to_vec(&json!({"envelope_version":1,"package_id":"0123456789abcdef0123456789abcdef","groups":[{"local_slot_id":"0123456789abcdef0123456789abcdef","alias_hint":"synthetic","claimed_mode":"self","batches":[{"r0_base64":STANDARD.encode(raw),"sha256":checksum}]}]})).unwrap()
}
fn rejects(v:&Value) {
    // Actual production parser functions; no network/IPC or ledger side effects.
    let raw=original::canonical_bytes(v);
    assert!(original::validate_device(&raw).is_err());
    assert!(original::validate_batch(&raw).is_err());
    assert!(original::parse_manifest(&wrap(v)).is_err());
}
#[test]
fn frozen_manual_weight_does_not_become_r2_file() {
    let v=m3();let raw=original::canonical_bytes(&v);
    let (original_batch,views,hash)=original::validate_device(&raw).unwrap();
    assert_eq!(original_batch,v);
    assert_eq!(hash,"d1fbb55d8fb81ede871e1d90448272f4b9a3e21a9157f9a3ca06424e0d0bcbec");
    assert!(original::validate_batch(&raw).is_err());
    assert!(original::parse_manifest(&wrap(&v)).is_err());
    assert_eq!(original_batch["events"][0]["payload"]["value"],"62.4007");
    assert_eq!(original_batch["events"][1]["payload"]["value"],"62700.1");
    for (event,p) in original_batch["events"].as_array().unwrap().iter().zip(&views) {
        assert!(frozen_projection::verify(event,p).is_ok());
        for (path,replacement) in [("/projection_version",json!(2)),("/view/kilograms",json!("0")),("/view/date",json!("2026-12-25")),("/elapsed_ms",json!(0))] {
            let mut bad=p.clone();*bad.pointer_mut(path).unwrap()=replacement;
            assert!(frozen_projection::verify(event,&bad).is_err());
        }
    }
    let file=fixture();
    assert!(original::parse_manifest(&wrap(&file)).is_ok());
}
#[test]
fn no_typed_kind_or_sport_session_can_hide_inside_old_payload_or_projection() {
    for kind in ["bp","spo2","bodyfat","temp","pulse","glucose","sport_session","exercise_session","cgm_series"] {
        for mut b in [m3(),fixture()] {
            // Valid preceding record must not yield partial projection or receipt.
            b["events"][1]["payload"]["kind"]=json!(kind);
            rejects(&b);
            let p=original::validate_device(&original::canonical_bytes(&m3())).unwrap().1;
            assert!(frozen_projection::verify(&b["events"][1],&p[1]).is_err(),"{kind}");
        }
    }
}
#[test]
fn unknown_version_and_extra_scope_metadata_do_not_authorize_legacy_reader(){
    for seed in [m3(),fixture()]{
        for version in [json!(0),json!(2),json!("1"),json!(null)] {
            let mut b=seed.clone();b["schema_version"]=version;rejects(&b);
        }
        for key in ["member_id","account_id","provider","issuer","generation","permission_epoch","session","series","samples","source_revision","quality","typed_kind"]{
            let mut b=seed.clone();b["events"][1]["payload"][key]=json!("synthetic");rejects(&b);
        }
        let mut b=seed.clone();b["source"]["namespace"]=json!("candidate.p2");rejects(&b);
        let mut b=seed.clone();b["events"][1]["op"]=json!("delete");rejects(&b);
    }
}
#[test]
fn comparable_revisions_and_identity_shape_not_invented_by_reader(){
    let mut b=m3();
    b["events"][1]["identity"]=b["events"][0]["identity"].clone();rejects(&b);
    for revision in [json!(null),json!(0),json!(-1),json!(9007199254740992_i64),json!("2")]{
        let mut b=m3();b["events"][1]["revision"]=revision;rejects(&b);
    }
    let mut b=m3();b["events"][1]["revision"]=json!(2); // shape-valid only; not a receipt
    assert!(original::validate_device(&original::canonical_bytes(&b)).is_ok());
    assert!(original::validate_batch(&original::canonical_bytes(&b)).is_err());
}
