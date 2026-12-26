use super::*;
use crate::{Accounts,Entry,Follow,LabRow,Decision,Storage,Result};
use crate::error_codes as ec;
use serde_json::{json,Value};

struct Temp(std::path::PathBuf);
impl Drop for Temp {fn drop(&mut self){let _=std::fs::remove_dir_all(&self.0);}}
struct Fixture { _temp:Temp, a:Accounts, token:String, stamp:String, selected:Vec<Value>, gold:Value, report:String, plan:String }
impl Fixture {
 fn new()->Result<Self>{
  let root=Temp(std::env::temp_dir().join(format!("hd-ov1-{}",crate::id()?)));
  let mut a=Accounts::new(root.0.clone())?;
  let gold:Value=serde_json::from_str(include_str!("../../../../docs/p4/evidence/ordinary-export-ov1-golden.json")).storage()?;
  let m=a.authenticate("OV1 Synthetic","Synthetic project account!",true)?;
  let m=a.add_member(&m.token,gold["memberName"].as_str().unwrap(),"child","","")?;
  let s=a.enter(&m.token,&m.members[1].id)?;
  let token=s.token;
  let v=a.current()?;
  let mut selected=vec![];
  for raw in gold["originals"].as_array().unwrap() {
   let row:Entry=serde_json::from_value(raw.clone()).storage()?;
   selected.push(json!({"ref":{"kind":"daily","id":row.id,"revision":1},"optionalFields":if row.kind=="weight" {vec!["note"]} else {vec![]}}));
   if row.source.is_some(){v.import_daily(&token,vec![row])?}else{v.add(&token,row)?}
  }
  let lab:LabRow=serde_json::from_value(gold["lab"].clone()).storage()?;
  let r=v.import_pdf(&token,"source-secret.pdf".into(),1,include_bytes!("../../../../p0/fixtures/sample.pdf").to_vec(),vec![lab.clone()],Default::default())?;
  let report=r.id;
  v.review(&token,&report,Decision{index:0,row:lab,skip:false})?;
  selected.push(json!({"ref":{"kind":"lab","reportId":report,"index":0,"revision":1},"optionalFields":[]}));
  let plan=crate::id()?;
  v.follow_up(&token,Follow{plan:plan.clone(),operation:crate::id()?,expected:0,action:"create".into(),due:gold["to"].as_str().unwrap().into(),reason:"Synthetic follow reason".into(),link:format!("{}@1",gold["originals"][0]["id"].as_str().unwrap())})?;
  v.follow_up(&token,Follow{plan:plan.clone(),operation:crate::id()?,expected:1,action:"finish".into(),due:String::new(),reason:String::new(),link:format!("{report}:0@1")})?;
  selected.push(json!({"ref":{"kind":"follow","id":plan,"revision":2},"optionalFields":["reason"]}));
  let stamp=v.export_snapshot(&token)?.stamp;
  Ok(Self{_temp:root,a,token,stamp,selected,gold,report,plan})
 }
 fn req(&self,locale:&str,format:&str,named:bool)->Value {
  json!({"stamp":self.stamp,"selection":{"schemaVersion":1,"locale":locale,"format":format,"from":self.gold["from"],"to":self.gold["to"],"categories":self.gold["categories"],"selected":self.selected,"includeMemberName":named}})
 }
 fn run(&mut self,req:Value)->Result<Projection>{
  let request:PrepareRequest=serde_json::from_value(req).map_err(|_|ec::INPUT_INVALID)?;
  project_for_account(&mut self.a,&self.token,&request)
 }
 fn current_stamp(&mut self)->Result<()> {self.stamp=self.a.current()?.export_snapshot(&self.token)?.stamp;Ok(())}
}
#[test]
fn ov1_seven_categories_golden_name_choice_and_precision() -> Result<()> {
 let mut f=Fixture::new()?;
 for locale in ["zh","en"]{for named in [false,true]{
  let req=f.req(locale,"json",named);
  let p=f.run(req)?;
  let expected=&f.gold["outputs"][format!("{}{}",locale,if named{"Named"}else{"Anonymous"})];
  assert_eq!(json!(p.headers),expected["headers"]);
  assert_eq!(json!(p.rows),expected["rows"]);
  assert_eq!((p.selected_count,p.omitted_count),(8,0));
  let output:Value=serde_json::from_slice(&p.bytes).storage()?;
  assert_eq!(output["schema"],"HealthDesk/1");
  assert_eq!(output["records"].as_array().unwrap().len(),8);
  let expected_records:Vec<_>=p.rows.iter().map(|row|p.headers.iter().zip(row).collect::<std::collections::BTreeMap<_,_>>()).collect();
  assert_eq!(output["records"],json!(expected_records));
  assert_eq!(p.digest.len(),64);
  let body=String::from_utf8_lossy(&p.bytes);
  for omit in ["source-secret","not-selected","not-selected-bp-note"]{assert!(!body.contains(omit));}
  assert_eq!(body.contains(f.gold["memberName"].as_str().unwrap()),named);
 }}
 Ok(())
}
#[test]
fn ov1_actual_csv_formula_and_canonical_order() -> Result<()> {
 let mut f=Fixture::new()?;
 let first=f.run(f.req("en","csv",false))?;
 let body=String::from_utf8_lossy(&first.bytes);
 assert!(body.starts_with('\u{feff}'));
 assert!(body.contains("\"' =1+1\""));
 assert!(body.contains("\"61.20\""));
 assert!(!body.contains("source-secret"));
 let mut r=f.req("en","csv",false);
 r["selection"]["selected"].as_array_mut().unwrap().reverse();
 let second=f.run(r)?;
 assert_eq!(first.bytes.as_slice(),second.bytes.as_slice());
 assert_eq!(first.digest,second.digest);
 Ok(())
}
#[test]
fn ov1_strict_contract_no_renderer_cells_or_unknown_fields() -> Result<()> {
 let mut f=Fixture::new()?;
 assert!(f.run(f.req("en","json",false)).is_ok());
 let base=f.req("en","json",false);
 for (ptr,value) in [
  ("/selection/rows",json!([["synthetic weather"]])),
  ("/selection/headers",json!(["Note"])),
  ("/selection/scope",json!("synthetic")),
  ("/selection/format",json!("xml")),
  ("/selection/locale",json!("fr")),
  ("/selection/from",json!("2026-11-31")),
  ("/selection/schemaVersion",json!(2)),
  ("/selection/includeMemberName",json!("true")),
  ("/selection/memberName",json!("forged")),
  ("/selection/printQuestion",json!("not ordinary file")),
  ("/selection/selected/0/ref/id",json!("not-an-id")),
  ("/selection/selected/0/ref/revision",json!(0)),
  ("/selection/selected/0/ref/weather",json!("forged")),
  ("/selection/selected/0/optionalFields",json!(["doctor"])),
 ]{
  let mut r=base.clone();
  let (parent,key)=ptr.rsplit_once('/').unwrap();
  r.pointer_mut(parent).unwrap().as_object_mut().unwrap().insert(key.into(),value);
  assert!(f.run(r).is_err(),"{ptr} accepted");
 }
 let mut duplicate=base.clone();
 duplicate["selection"]["categories"].as_array_mut().unwrap().push(json!("bp"));
 assert!(f.run(duplicate).is_err());
 let mut rowdup=base.clone();
 let same=rowdup["selection"]["selected"][0].clone();
 rowdup["selection"]["selected"].as_array_mut().unwrap().push(same);
 assert!(f.run(rowdup).is_err());
 let mut unsupported=base.clone();
 unsupported["selection"]["categories"].as_array_mut().unwrap().push(json!("episode"));
 assert!(f.run(unsupported).is_err());
 let mut unsupported2=base.clone();
 unsupported2["selection"]["selected"][0]["ref"]=json!({"kind":"episode","id":crate::id()?,"revision":1});
 assert!(f.run(unsupported2).is_err());
 assert!(f.run(json!({"stamp":f.stamp,"data":{"headers":["Note"],"rows":[["old-style"]]}})).is_err());
 Ok(())
}
#[test]
fn ov1_revision_range_and_cross_member_negative_control() -> Result<()> {
 let mut f=Fixture::new()?;
 assert!(f.run(f.req("en","json",false)).is_ok());
 let mut r=f.req("en","json",false);
 r["selection"]["to"]=json!("2026-11-01");
 assert!(f.run(r).is_err());
 let mut r=f.req("en","json",false);
 r["selection"]["selected"][0]["ref"]["id"]=json!(crate::id()?);
 assert!(f.run(r).is_err());
 let mut r=f.req("en","json",false);
 r["selection"]["selected"][0]["ref"]["revision"]=json!(2);
 assert!(f.run(r).is_err());
 let stale=f.req("en","json",false);
 let row:Entry=serde_json::from_value(f.gold["originals"][0].clone()).storage()?;
 let mut correction=row.clone();correction.values[0]="123".into();
 f.a.current()?.edit_daily(&f.token,crate::Edit{operation:crate::id()?,expected:1,action:"correct".into(),reason:"Synthetic revision".into(),row:correction})?;
 assert_eq!(f.run(stale).err(),Some(ec::EXPORT_CONFIRMATION_EXPIRED));
 f.current_stamp()?;
 assert_eq!(f.run(f.req("en","json",false)).err(),Some(ec::RECORD_REVISION_CONFLICT));
 f.selected[0]["ref"]["revision"]=json!(2);
 let rerun=f.run(f.req("en","json",false))?;
 assert!(String::from_utf8_lossy(&rerun.bytes).contains("123 / 78.00"));
 let old=f.req("en","json",false);
 let menu=f.a.leave(&f.token)?;
 let other=f.a.enter(&menu.token,&menu.self_member_id)?;
 assert!(f.run(old.clone()).is_err());
 f.token=other.token;f.current_stamp()?;
 let mut forged=old;forged["stamp"]=json!(f.stamp);
 assert!(f.run(forged).is_err());
 Ok(())
}
#[test]
fn ov1_follow_relative_refs_and_note_choice() -> Result<()> {
 let mut f=Fixture::new()?;
 let mut r=f.req("en","json",false);
 // only follow selected: the ordinary linked records are never emitted as name/count/ref
 r["selection"]["selected"]=json!([{"ref":{"kind":"follow","id":f.plan,"revision":2},"optionalFields":[]}]);
 let out=f.run(r)?;
 assert_eq!(out.rows.len(),1);
 assert_eq!((out.selected_count,out.omitted_count),(1,7));
 assert_eq!(out.rows[0][9],"");
 assert_eq!(out.rows[0][10],"");
 let mut r=f.req("en","json",false);
 r["selection"]["selected"]=json!([{"ref":{"kind":"lab","reportId":f.report,"index":0,"revision":1},"optionalFields":["note"]}]);
 assert!(f.run(r).is_err());
 Ok(())
}
#[test]
fn ov1_print_is_preview_only_and_question_bound() -> Result<()> {
 let mut f=Fixture::new()?;
 let mut request=f.req("zh","print",false);
 request["selection"]["printQuestion"]=json!("合成就诊问题");
 let preview=f.run(request.clone())?;
 assert!(preview.bytes.is_empty(),"print preview must not create file bytes");
 request["selection"]["printQuestion"]=json!("另一问题");
 let updated=f.run(request.clone())?;
 assert_ne!(preview.digest,updated.digest);
 request["selection"]["printQuestion"]=json!("x".repeat(241));
 assert!(f.run(request).is_err());
 Ok(())
}

#[test]
fn ov1_w12_persisted_marker_cannot_enter_candidate_selection() -> Result<()> {
 let mut f=Fixture::new()?;
 let sentinel=crate::h41_egress_tests::W12Sentinel::seed(&mut f.a,&f.token)?;
 f.current_stamp()?;
 let legitimate=f.run(f.req("en","json",false))?;
 sentinel.absent_from(&legitimate.bytes);
 let injected=sentinel.unsupported_batch(&json!({}));
 let raw_id=injected["weather_context"]["snapshot"].clone();
 let raw_provider=injected["weather_context"]["provider"].clone();
 let mut request=f.req("en","json",false);
 request["selection"]["rows"]=json!([[raw_id,raw_provider]]);
 assert_eq!(f.run(request).err(),Some(ec::INPUT_INVALID));
 let mut request=f.req("en","json",false);
 request["selection"]["selected"][0]["ref"]=json!({"kind":"weather","id":raw_id,"revision":1});
 assert_eq!(f.run(request).err(),Some(ec::INPUT_INVALID));
 assert!(!f.a.current()?.export_folder(&f.token)?.read_dir().storage()?.any(|e|e.is_ok()));
 Ok(())
}
#[test]
fn ov1_report_void_and_restore_keep_follow_revision_stale() -> Result<()> {
 let mut f=Fixture::new()?;
 f.a.current()?.revise(&f.token,&f.report,crate::Change{operation:crate::id()?,index:0,expected:1,action:"voidResult".into(),row:None,reason:"Synthetic result void".into()})?;
 f.current_stamp()?;
 assert_eq!(f.run(f.req("en","json",false)).err(),Some(ec::RECORD_STATE_CONFLICT));
 let mut req=f.req("en","json",false);
 req["selection"]["selected"]=json!([{"ref":{"kind":"follow","id":f.plan,"revision":2},"optionalFields":[]}]);
 let row=f.run(req.clone())?;
 assert_eq!(row.rows[0][5],"Review needed");
 assert_eq!(row.rows[0][9],"");
 f.a.current()?.revise(&f.token,&f.report,crate::Change{operation:crate::id()?,index:0,expected:2,action:"reinstate".into(),row:None,reason:"Synthetic result restore".into()})?;
 f.current_stamp()?;
 req["stamp"]=json!(f.stamp);
 let row=f.run(req)?;
 assert_eq!(row.rows[0][5],"Review needed","restored newer result must not revive pinned old revision");
 Ok(())
}
#[test]
fn ov2a_future_refs_still_closed_and_missing_temporal_rows_rejected() -> Result<()> {
 let mut f=Fixture::new()?;
 let id=crate::id()?;
 for k in ["sleep","activity","episode","symptom","encounter","medication","reaction"]{
  let r=json!({"kind":k,"id":id,"revision":1});
  let _:RowRef=serde_json::from_value(r.clone()).storage()?;
  let mut req=f.req("en","json",false);
  req["selection"]["selected"][0]["ref"]=r;
  assert_eq!(f.run(req).err(),Some(if matches!(k,"sleep"|"activity"){ec::RECORD_STATE_CONFLICT}else{ec::INPUT_INVALID}));
 }
 let routine=json!({"kind":"routine","day":"2026-12-01","planOperation":id,"planRevision":1,"sleepId":id,"sleepRevision":1});
 let _:RowRef=serde_json::from_value(routine.clone()).storage()?;
 let mut req=f.req("en","json",false);
 req["selection"]["selected"][0]["ref"]=routine;
 assert_eq!(f.run(req).err(),Some(ec::RECORD_STATE_CONFLICT));
 let mut repeated=f.req("en","print",false);
 repeated["selection"]["selected"]=json!(vec![f.selected[0].clone();11]);
 assert!(f.run(repeated).is_err());
 let mut oversized=f.req("en","json",false);
 oversized["selection"]["selected"]=json!(vec![f.selected[0].clone();50_001]);
 assert!(serde_json::from_value::<PrepareRequest>(oversized).is_err());
 Ok(())
}
