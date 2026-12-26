//! OV3 actual Accounts/Vault publication contract (synthetic archives only).
use super::*;
use super::clinical_tests::ClinicalFixture;
use crate::{Accounts,Storage,Result};
use crate::error_codes as ec;
use serde_json::{json,Value};
fn request(p:Value)->Result<PrepareRequest>{serde_json::from_value(p).map_err(|_|ec::INPUT_INVALID)}
fn commit(p:&OrdinaryExportPreview)->CommitRequest{
 serde_json::from_value(json!({"permit":p.permit,"digest":p.digest})).unwrap()
}
fn cancel(p:&OrdinaryExportPreview)->CancelRequest{
 serde_json::from_value(json!({"permit":p.permit})).unwrap()
}
fn catalog(locale:&str,from:&str,to:&str)->CatalogRequest{
 serde_json::from_value(json!({"schemaVersion":1,"locale":locale,"from":from,"to":to})).unwrap()
}
#[test]
fn ov3_actual_fourteen_category_preview_and_file_bytes_match_native_golden()->Result<()>{
 let mut f=ClinicalFixture::new()?;
 for locale in ["zh","en"]{for named in [false,true]{
  let t=f.t.token.clone();
  let dir=f.t.a.current()?.export_folder(&t)?;
  let c=f.t.a.ordinary_export_catalog(&t,&catalog(locale,"2026-10-31","2026-11-03"))?;
  assert_eq!(c.rows.len(),22);
  assert_eq!(c.stamp,f.t.stamp);
  for format in ["json","csv"]{
   let r=request(f.req(locale,format,named))?;
   let expected=project_for_account(&mut f.t.a,&t,&r)?;
   let p=f.t.a.prepare_ordinary_export(&t,&r)?;
   assert_eq!(p.headers,expected.headers);assert_eq!(p.rows,expected.rows);
   assert_eq!(p.row_meta.len(),p.rows.len());assert_eq!(p.selected_count,22);assert_eq!(p.omitted_count,0);
   assert_eq!(p.digest,expected.digest);assert_eq!(p.member_name.is_some(),named);
   let receipt=f.t.a.commit_ordinary_export(&t,&commit(&p))?;
   assert!(receipt.ends_with(&format!(".{format}")));
   let bytes=std::fs::read(dir.join(&receipt)).storage()?;
   assert_eq!(bytes.as_slice(),expected.bytes.as_slice());
   assert_eq!(f.t.a.commit_ordinary_export(&t,&commit(&p)),Err(ec::EXPORT_CONFIRMATION_EXPIRED));
  }
 }}
 Ok(())
}
#[test]
fn ov3_old_raw_shape_and_w12_markers_cannot_enter_official_writer()->Result<()>{
 let root=std::env::temp_dir().join(format!("hd-ov3-w12-{}",crate::id()?));
 let result=(||{
  let mut a=Accounts::new(root.clone())?;
  let m=a.authenticate("OV3 W12 boundary","Synthetic ordinary only!",true)?;
  let t=a.enter(&m.token,&m.self_member_id)?.token;
  let sentinel=crate::h41_egress_tests::W12Sentinel::seed(&mut a,&t)?;
  let snap=a.current()?.export_snapshot(&t)?;
  let e=&snap.session.entries[0];
  let c=a.ordinary_export_catalog(&t,&catalog("en",&e.date,&e.date))?;
  sentinel.absent_from(&serde_json::to_vec(&c).storage()?);
  assert_eq!(c.rows.len(),1);
  let injected=sentinel.unsupported_batch(&json!({}));
  let raw=json!({"stamp":snap.stamp,"data":{"format":"json","headers":["Ref","Source","Note"],"rows":[["#1",injected["weather_context"]["provider"],injected["weather_context"]["snapshot"]]],"scope":"ordinary"}});
  assert!(serde_json::from_value::<PrepareRequest>(raw.clone()).is_err());
  let valid=json!({"stamp":snap.stamp,"selection":{"schemaVersion":1,"locale":"en","format":"json","from":e.date,"to":e.date,"categories":["weight"],
   "selected":[{"ref":c.rows[0].row_ref,"optionalFields":[]}],"includeMemberName":false}});
  for injection in [
   ("rows",raw["data"]["rows"].clone()),("headers",raw["data"]["headers"].clone()),
   ("scope",raw["data"]["scope"].clone()),("weather_context",injected["weather_context"].clone())
  ]{
   let mut bad=valid.clone();
   bad["selection"][injection.0]=injection.1;
   assert!(request(bad).is_err());
  }
  let mut bad=valid.clone();
  bad["selection"]["selected"][0]["ref"]=json!({"kind":"weather","id":injected["weather_context"]["snapshot"],"revision":1});
  assert!(request(bad).is_err());
  for format in ["json","csv"]{
   let mut req=valid.clone();req["selection"]["format"]=json!(format);
   let p=a.prepare_ordinary_export(&t,&request(req)?)?;
   sentinel.absent_from(&serde_json::to_vec(&p).storage()?);
   assert!(serde_json::from_value::<CommitRequest>(json!({"permit":p.permit,"digest":p.digest,"data":raw["data"]})).is_err());
   let name=a.commit_ordinary_export(&t,&commit(&p))?;
   let bytes=std::fs::read(a.current()?.export_folder(&t)?.join(name)).storage()?;
   sentinel.absent_from(&bytes);assert!(String::from_utf8_lossy(&bytes).contains("61.20"));
  }
  Ok(())
 })();
 let _=std::fs::remove_dir_all(root);
 result
}
#[test]
fn ov3_permits_one_use_exact_nonce_digest_expiry_and_relock()->Result<()>{
 let mut f=ClinicalFixture::new()?;
 let t=f.t.token.clone();
 let r=request(f.req("en","csv",false))?;
 let first=f.t.a.prepare_ordinary_export(&t,&r)?;
 let second=f.t.a.prepare_ordinary_export(&t,&r)?;
 assert_ne!(first.permit,second.permit);
 assert!(!f.t.a.cancel_ordinary_export(&t,&cancel(&first))?);
 assert_eq!(f.t.a.commit_ordinary_export(&t,&commit(&first)),Err(ec::EXPORT_CONFIRMATION_EXPIRED));
 assert!(f.t.a.cancel_ordinary_export(&t,&cancel(&second))?);
 assert_eq!(f.t.a.commit_ordinary_export(&t,&commit(&second)),Err(ec::EXPORT_CONFIRMATION_EXPIRED));
 let p=f.t.a.prepare_ordinary_export(&t,&r)?;
 let mut bad=commit(&p);bad.digest="a".repeat(64);
 assert_eq!(f.t.a.commit_ordinary_export(&t,&bad),Err(ec::EXPORT_CONFIRMATION_EXPIRED));
 assert_eq!(f.t.a.commit_ordinary_export(&t,&commit(&p)),Err(ec::EXPORT_CONFIRMATION_EXPIRED));
 let p=f.t.a.prepare_ordinary_export(&t,&r)?;
 f.t.a.current()?.active.as_mut().unwrap().permit.as_mut().unwrap().created-=std::time::Duration::from_secs(120);
 assert_eq!(f.t.a.commit_ordinary_export(&t,&commit(&p)),Err(ec::EXPORT_CONFIRMATION_EXPIRED));
 let p=f.t.a.prepare_ordinary_export(&t,&r)?;
 let family=f.t.a.leave(&t)?;
 let b=f.t.a.enter(&family.token,&family.self_member_id)?;
 assert_eq!(f.t.a.commit_ordinary_export(&t,&commit(&p)),Err(ec::SESSION_LOCKED));
 assert_eq!(f.t.a.commit_ordinary_export(&b.token,&commit(&p)),Err(ec::EXPORT_CONFIRMATION_EXPIRED));
 assert!(std::fs::read_dir(f.t.a.current()?.export_folder(&b.token)?).storage()?.next().is_none());
 Ok(())
}
#[test]
fn ov3_source_change_interrupt_and_print_never_publish_unconfirmed_files()->Result<()>{
 let mut f=ClinicalFixture::new()?;
 let t=f.t.token.clone();
 let r=request(f.req("en","json",true))?;
 let p=f.t.a.prepare_ordinary_export(&t,&r)?;
 let mut row=f.t.a.current()?.refresh(&t)?.entries[0].clone();
 row.values[0]="124".into();
 f.t.a.current()?.edit_daily(&t,crate::Edit{operation:crate::id()?,expected:1,action:"correct".into(),reason:"Synthetic source changed".into(),row})?;
 assert_eq!(f.t.a.commit_ordinary_export(&t,&commit(&p)),Err(ec::EXPORT_CONFIRMATION_EXPIRED));
 let folder=f.t.a.current()?.export_folder(&t)?;
 assert!(std::fs::read_dir(&folder).storage()?.next().is_none());
 let c=f.t.a.ordinary_export_catalog(&t,&catalog("en","2026-10-31","2026-11-03"))?;
 let mut pick=json!({"stamp":c.stamp,"selection":{"schemaVersion":1,"locale":"en","format":"print","from":"2026-10-31","to":"2026-11-03","categories":["bp"],"selected":[{"ref":c.rows.iter().find(|f|f.category==Category::Bp).unwrap().row_ref,"optionalFields":[]}],"includeMemberName":false,"printQuestion":"Synthetic question"}});
 let print=f.t.a.prepare_ordinary_export(&t,&request(pick.clone())?)?;
 assert_eq!(print.print_question.as_deref(),Some("Synthetic question"));
 assert_eq!(f.t.a.commit_ordinary_export(&t,&commit(&print))?,"");
 assert!(std::fs::read_dir(&folder).storage()?.next().is_none());
 pick["selection"]["format"]=json!("csv");pick["selection"].as_object_mut().unwrap().remove("printQuestion");
 let p=f.t.a.prepare_ordinary_export(&t,&request(pick)?)?;
 let checks=std::cell::Cell::new(0);
 let interrupted=||{checks.set(checks.get()+1);checks.get()>=3};
 assert_eq!(f.t.a.commit_ordinary_export_guarded(&t,&commit(&p),interrupted),Err(ec::SESSION_LOCKED));
 assert!(std::fs::read_dir(&folder).storage()?.next().is_none());
 assert_eq!(f.t.a.commit_ordinary_export(&t,&commit(&p)),Err(ec::EXPORT_CONFIRMATION_EXPIRED));
 Ok(())
}
