//! D5: one dated household fixture through native member/stock/authorization/restore commands.
use super::*;
use serde_json::{json, Value};
use std::collections::BTreeMap;

const OWNER: &str = "Synthetic D5 family login!";
const BACKUP: &str = "Synthetic D5 backup password!";
const TARGET: &str = "Synthetic D5 restored login!";
const CARD: &str = "Synthetic D5 independent card!";
const PRIVATE: &str = "D5 private safety note only";

struct Fixture(PathBuf);
impl Drop for Fixture {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

fn dose(day: usize, dose: &str, label: &str, revised: bool) -> Result<MedicationChange> {
    let date = format!("2026-12-{day:02}");
    serde_json::from_value(json!({
        "id":dose,"operation":id()?,"expected":usize::from(revised),
        "action":if revised {"correct"} else {"create"},"reason":if revised {"D5 correction"} else {""},
        "row":{"kind":"medication","name":label,"date":date,"time":"12:00","zone":"UTC","offset":0,
        "utc":format!("{date}T12:00:00Z"),"dose":"1","frequency":"","start":"","end":"","adherence":"unknown","stop":"","note":"","links":[]}
    })).storage()
}

fn link(dose: &str, lot: &str) -> Result<CabinetLinkChange> {
    serde_json::from_value(json!({"operation":id()?,"doseId":dose,"lotId":lot,"expected":0,
        "linked":true,"reason":"D5 explicit member-only association"})).storage()
}

fn stock(a: &mut Accounts, t: &str) -> Result<Value> {
    serde_json::to_value(a.read_household_cabinet(t)?).storage()
}
fn refs(a: &mut Accounts, t: &str) -> Result<Value> {
    serde_json::to_value(a.cabinet_links(t)?).storage()
}
fn doses(projection: &Value) -> BTreeMap<String,String> {
    projection["doses"].as_array().expect("typed dose choices").iter().map(|d|
        (d["id"].as_str().unwrap().to_owned(),d["label"].as_str().unwrap().to_owned())).collect()
}
fn create_card(stamp: &str, text: &str) -> Result<PrivateChange> {
    serde_json::from_value(json!({"stamp":stamp,"action":"create","id":"","text":"","reason":"",
        "card":{"contacts":[],"allergies":[],"notes":text}})).storage()
}

#[test]
fn d5_privacy_seven_days_shared_stock_scoped_doses_revocation_and_family_snapshot() -> Result<()> {
    let path = std::env::temp_dir().join(format!("healthdesk-d5-privacy-{}",id()?));
    fs::create_dir(&path).storage()?; // Drop only cleans a directory we exclusively created.
    let temp = Fixture(path);
    let mut a = Accounts::new(temp.0.clone())?;
    let m = a.authenticate("D5 source family",OWNER,true)?;
    let m = a.add_member(&m.token,"D5 second member","child","","")?;
    let first = m.self_member_id.clone();
    let second = m.members.iter().find(|r|r.name=="D5 second member").unwrap().id.clone();
    let lot = id()?;
    let create = serde_json::from_value(json!({"operation":id()?,"id":lot,"expected":0,
        "action":"create","reason":"","lot":{"name":"D5 shared supply","owner":"family","batch":"SYN-D5",
        "location":"shelf","unit":"unit","balance":"9","category":"medicine","purchased":"2026-12-14",
        "opened":"","expires":"2028-12-01"}})).storage()?;
    a.save_household_cabinet(&m.token,create,None)?;
    let initial = stock(&mut a,&m.token)?;
    let s = a.enter(&m.token,&first)?;
    let mut ids = vec![];
    for d in 14..=20 {
        let record=id()?;
        a.current()?.save_medication(&s.token,dose(d,&record,&format!("D5 A {d}"),false)?)?;
        ids.push(record);
    }
    a.save_cabinet_link(&s.token,link(&ids[0],&lot)?)?;
    a.current()?.save_medication(&s.token,dose(20,&ids[6],"D5 A corrected",true)?)?;
    let a_refs=refs(&mut a,&s.token)?;
    let da=doses(&a_refs);
    assert_eq!(da.len(),7);
    for (i,id) in ids.iter().enumerate() {
        assert!(da[id].contains(&format!("2026-12-{}",14+i)));
    }
    assert!(da[&ids[6]].contains("D5 A corrected"));
    assert_eq!(a_refs["links"],json!([{"doseId":ids[0],"lotId":lot,"linked":true,"revision":1}]));
    assert_eq!(stock(&mut a,&s.token)?,initial,"medication and association must not issue stock");

    // Write a real structured safety card; prepare a second write, then switch members.
    let v=a.current()?;
    let module=PrivateModule::SafetyCard;
    v.private_init(&s.token,module,CARD,"")?;
    let nonce=v.private_authorize(&s.token,module,PrivateCredential::Password(CARD))?;
    let view=serde_json::to_value(v.safety_view(&s.token,&nonce)?).storage()?;
    let change=create_card(view["stamp"].as_str().unwrap(),PRIVATE)?;
    let ticket=v.safety_prepare_write(&s.token,&nonce,"d5-card",&change,PrivateCredential::Password(CARD))?;
    let written=serde_json::to_value(v.safety_confirm_write_guarded(&s.token,&ticket,change,||false)?).storage()?;
    let later:PrivateChange=serde_json::from_value(json!({"stamp":written["stamp"],"action":"edit","id":written["records"][0]["id"],"text":"","reason":"D5 later correction","card":{"contacts":[],"allergies":[],"notes":"D5 stale draft only"}})).storage()?;
    let pending=v.safety_prepare_write(&s.token,&nonce,"d5-pending",&later,PrivateCredential::Password(CARD))?;
    let delayed=a.capture_member(&s.token)?;
    let m=a.leave(&s.token)?;
    let b=a.enter(&m.token,&second)?;
    assert!(a.revalidate_member(&delayed).is_err());
    assert!(a.current()?.safety_confirm_write_guarded(&b.token,&pending,later,||false).is_err());
    assert!(a.current()?.safety_view(&b.token,&nonce).is_err());
    assert_eq!(stock(&mut a,&b.token)?,initial);
    assert_eq!(refs(&mut a,&b.token)?["doses"],json!([]));
    // Even the exact same synthetic record ID in two members must not inherit the other edge.
    a.current()?.save_medication(&b.token,dose(14,&ids[0],"D5 B own row",false)?)?;
    let br=refs(&mut a,&b.token)?;
    assert_eq!(doses(&br).len(),1);
    assert!(doses(&br)[&ids[0]].contains("D5 B own row"));
    assert_eq!(br["links"],json!([]));
    let issue=serde_json::from_value(json!({"operation":id()?,"id":lot,"expected":1,
        "action":"stock","reason":"D5 explicit issue","movement":{"direction":"issue","amount":"2","date":"2026-12-20"}})).storage()?;
    a.save_household_cabinet(&b.token,issue,None)?;
    let issued=stock(&mut a,&b.token)?;
    assert_eq!(issued["items"][0]["lot"]["balance"],"7");
    assert_eq!(issued["items"][0]["history"].as_array().unwrap().len(),2);
    assert_eq!(issued["items"][0]["history"][1]["actor"]["memberContextId"],second);
    assert!(!issued.to_string().contains(PRIVATE) && !issued.to_string().contains(&ids[0]));

    let m=a.leave(&b.token)?;
    let src=a.enter(&m.token,&first)?;
    assert_eq!(stock(&mut a,&src.token)?,issued);
    assert_eq!(refs(&mut a,&src.token)?,a_refs);
    assert!(a.current()?.safety_view(&src.token,&nonce).is_err());
    let m=a.leave(&src.token)?;
    let pack=a.backup_family(&m.token,vec![first.clone(),second.clone()],BACKUP)?;
    let preview=a.preview_family_backup(&m.token,&pack,BACKUP)?;
    assert!(preview.includes_household_cabinet && preview.members.len()==2);
    assert!(!serde_json::to_string(&preview).storage()?.contains(PRIVATE));
    // Advance the source after the backup: restore must reproduce seven days, not live data.
    let s=a.enter(&m.token,&first)?;
    a.current()?.save_medication(&s.token,dose(21,&id()?,"D5 post-backup",false)?)?;
    assert_eq!(doses(&refs(&mut a,&s.token)?).len(),8);
    let m=a.leave(&s.token)?;
    let receipt=a.restore_family(&m.token,&pack,BACKUP,"D5 restored family",TARGET,&preview.digest)?;
    let target=|old:&str| receipt.members.iter().find(|x|x.source_member_id==old).unwrap().target_member_id.clone();
    let m=a.authenticate("D5 restored family",TARGET,false)?;
    assert_eq!(receipt.account_id,m.account_id);
    assert_ne!(target(&first),first);
    assert_ne!(target(&second),second);
    let restored_stock=stock(&mut a,&m.token)?;
    let lots=restored_stock["items"].as_array().unwrap();
    assert_eq!(lots.len(),1);
    assert_ne!(lots[0]["id"],lot);
    assert_eq!(lots[0]["lot"],issued["items"][0]["lot"]);
    // The lot's identity is intentionally replaced, including its reference inside each edit.
    // All other ledger fields (operation, before/after, actor and time included) stay exact.
    let source_history = issued["items"][0]["history"].as_array().unwrap();
    let restored_history = lots[0]["history"].as_array().unwrap();
    assert_eq!(restored_history.len(), source_history.len());
    for (original, copied) in source_history.iter().zip(restored_history) {
        assert_eq!(original["edit"]["id"], lot);
        assert_eq!(copied["edit"]["id"], lots[0]["id"]);
        let mut normalized = copied.clone();
        normalized["edit"]["id"] = original["edit"]["id"].clone();
        assert_eq!(&normalized, original, "restored audit fields other than the remapped lot id must be identical");
    }

    let s=a.enter(&m.token,&target(&first))?;
    let restored=refs(&mut a,&s.token)?;
    assert_eq!(doses(&restored),da,"restored native facts must retain all seven dated values, including the correction");
    assert_eq!(restored["links"],json!([]),"a new household identity must not silently adopt old associations");
    assert_eq!(restored["choices"][0]["id"],lots[0]["id"]);
    let v=a.current()?;
    assert!(v.safety_view(&s.token,&nonce).is_err());
    assert!(v.private_authorize(&s.token,module,PrivateCredential::Password(TARGET)).is_err());
    let fresh=v.private_authorize(&s.token,module,PrivateCredential::Password(CARD))?;
    let recovered=serde_json::to_string(&v.safety_view(&s.token,&fresh)?).storage()?;
    assert!(recovered.contains(PRIVATE) && !recovered.contains("D5 stale draft only"));
    let m=a.leave(&s.token)?;
    let b=a.enter(&m.token,&target(&second))?;
    let restored_b=refs(&mut a,&b.token)?;
    assert_eq!(doses(&restored_b),doses(&br));
    assert_eq!(restored_b["links"],json!([]));
    assert_eq!(stock(&mut a,&b.token)?,restored_stock);
    assert!(a.current()?.safety_view(&b.token,&fresh).is_err());
    Ok(())
}