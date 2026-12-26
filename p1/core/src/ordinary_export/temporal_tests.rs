//! Native Vault temporal fixture: read the actual source-event rows for the
//! existing frontend golden oracle. No fixture event is accepted as export input.
use super::*;
use crate::{Accounts,Result,Storage,SleepChange,SleepRequest,ActivityChange,TcxRequest};
use crate::routine::RoutineChange;
use serde_json::{Value,json};
use crate::error_codes as ec;
struct Temp(std::path::PathBuf);
impl Drop for Temp{fn drop(&mut self){let _=std::fs::remove_dir_all(&self.0);}}
fn id(n:u32)->String {format!("{n:032x}")}
fn moment(date:&str,time:&str,zone:&str,offset:i32)->Value{json!({"date":date,"time":time,"zone":zone,"offset":offset})}
fn edit(target:u32,operation:u32,expected:u32,action:&str,row:Value)->Value{json!({"id":id(target),"operation":id(operation),"expected":expected,"action":action,"row":row,"reason":if expected==0{""}else{"Synthetic revision"}})}
fn sleep(kind:&str,start:Value,end:Value,note:&str)->Value{json!({"kind":kind,"start":start,"end":end,"note":note})}
fn tcx(hash:&str,start:&str,steps:&str,metres:&str)->Value{json!({"hash":hash.repeat(64),"file":"hidden-src.tcx","index":1,"device":"Synthetic device","id":start,"sport":"Running","laps":[{"start":start,"seconds":"900.100","metres":metres,"steps":steps}]})}
fn source(name:&str,algorithm:&str,start:&str,end:&str,zone:&str)->Value{json!({"file":"hidden-src.csv","index":2,"device":"Synthetic device","algorithm":algorithm,"id":name,"kind":"night","start":start,"end":end,"start_zone":zone,"end_zone":zone})}
fn selected(kind:&str,target:u32,rev:u32,notes:bool)->Value{json!({"ref":{"kind":kind,"id":id(target),"revision":rev},"optionalFields":if notes{vec!["note"]}else{vec![]}})}
fn routine(sleep_revision:u32)->Value{json!({"ref":{"kind":"routine","day":"2026-11-01","planOperation":id(201),"planRevision":2,"sleepId":id(101),"sleepRevision":sleep_revision,"selectionOperation":id(202),"selectionRevision":3},"optionalFields":[]})}
pub(super) struct TemporalFixture {
 _temp:Temp, pub(super) a:Accounts,pub(super) token:String,pub(super) stamp:String,pub(super) refs:Vec<Value>,sleep_batch:String,
}
impl TemporalFixture{
 pub(super) fn new()->Result<Self>{
  let root=Temp(std::env::temp_dir().join(format!("hd-ov2-temporal-{}",crate::id()?)));
  let mut a=Accounts::new(root.0.clone())?;
  let m=a.authenticate("OV2 Temporal","Synthetic account temporal!",true)?;
  let m=a.add_member(&m.token,"OV2 Temporal Member","child","","")?;
  let token=a.enter(&m.token,&m.members[1].id)?.token;
  let v=a.current()?;
  let n=|date,time,offset| moment(date,time,"America/New_York",offset);
  let manual=sleep("night",n("2026-10-31","23:00",-240),n("2026-11-01","07:00",-300),"Manual source should be optional");
  v.save_sleep(&token,serde_json::from_value::<SleepChange>(edit(101,1001,0,"create",manual)).storage()?)?;
  v.save_sleep(&token,serde_json::from_value(edit(102,1002,0,"create",sleep("night",n("2026-11-01","13:00",-300),n("2026-11-01","14:00",-300),"hidden nap alternative"))).storage()?)?;
  v.save_sleep(&token,serde_json::from_value(edit(103,1003,0,"create",sleep("nap",n("2026-11-01","16:00",-300),n("2026-11-01","16:20",-300),"Synthetic nap note"))).storage()?)?;
  let attached=v.change_sleep_sources(&token,3,serde_json::from_value::<SleepRequest>(json!({"action":"Import","choices":[{"target":id(101),"attach":true,"source":source("night","v1","2026-10-31T23:00:00-04:00","2026-11-01T06:40:00-05:00","America/New_York")}]})).storage()?)?;
  let attach=serde_json::to_value(attached.last().unwrap()).storage()?;
  let batch=attach["edit"]["reason"].as_str().unwrap().to_owned();
  let operation=attach["edit"]["operation"].as_str().unwrap();
  v.change_sleep_sources(&token,attached.len(),serde_json::from_value(json!({"action":"Select","target":id(101),"operation":operation})).storage()?)?;
  let extra=v.change_sleep_sources(&token,5,serde_json::from_value(json!({"action":"Import","choices":[{"target":id(104),"attach":false,"source":source("removed night","v2","2026-11-01T23:10:00-05:00","2026-11-02T07:00:00-05:00","America/New_York")}]})).storage()?)?;
  let undo=serde_json::to_value(extra.last().unwrap()).storage()?;
  v.change_sleep_sources(&token,extra.len(),serde_json::from_value(json!({"action":"Undo","batch":undo["edit"]["reason"]})).storage()?)?;
  let p=|window|json!({"kind":"plan","weekday":{"bed":"23:00","wake":"07:00","window":window},"weekend":{"bed":"23:00","wake":"07:00","window":window}});
  for (op,expected,rule,date) in [(200,0,p(5),"2026-10-30"),(201,1,p(30),"2026-10-30"),(202,2,json!({"kind":"select","record":id(101)}),"2026-11-01")]{
   let r:RoutineChange=serde_json::from_value(json!({"operation":id(op),"expected":expected,"date":date,"rule":rule})).storage()?;
   v.save_routine(&token,r)?;
  }
  let z=|date,time|moment(date,time,"Asia/Tokyo",540);
  let manual=json!({"kind":"walk","intensity":"light","distance":"0","steps":"0","midnights":[540],"start":z("2026-10-31","23:55"),"end":z("2026-11-01","00:15"),"note":"Synthetic exercise note"});
  v.save_activity(&token,serde_json::from_value::<ActivityChange>(edit(301,3001,0,"create",manual)).storage()?)?;
  let attach=v.change_tcx(&token,1,serde_json::from_value::<TcxRequest>(json!({"action":"Import","choices":[{"target":id(301),"attach":true,"source":tcx("a","2026-11-01T00:00:00+09:00","2","1400")}]})).storage()?)?;
  let info=serde_json::to_value(attach.last().unwrap()).storage()?;
  let picked=v.change_tcx(&token,attach.len(),serde_json::from_value(json!({"action":"Select","target":id(301),"operation":info["edit"]["operation"]})).storage()?)?;
  v.change_tcx(&token,picked.len(),serde_json::from_value(json!({"action":"Undo","batch":info["edit"]["reason"]})).storage()?)?;
  v.change_tcx(&token,4,serde_json::from_value(json!({"action":"Import","choices":[{"target":id(302),"attach":false,"source":tcx("b","2026-11-01T23:50:00+08:00","","0")}]})).storage()?)?;
  let stamp=v.export_snapshot(&token)?.stamp;
  let refs=vec![selected("sleep",101,3,false),selected("sleep",102,1,false),selected("sleep",103,1,true),routine(3),selected("activity",301,4,true),selected("activity",302,1,false)];
  Ok(Self{_temp:root,a,token,stamp,refs,sleep_batch:batch})
 }
 fn req(&self,locale:&str,format:&str,named:bool)->Value{
  json!({"stamp":self.stamp,"selection":{"schemaVersion":1,"from":"2026-10-31","to":"2026-11-02","locale":locale,"format":format,"categories":["sleep","activity","routine"],"selected":self.refs,"includeMemberName":named}})
 }
 fn run(&mut self,req:Value)->Result<Projection>{
  let r:PrepareRequest=serde_json::from_value(req).map_err(|_|ec::INPUT_INVALID)?;
  project_for_account(&mut self.a,&self.token,&r)
 }
 pub(super) fn refresh(&mut self)->Result<()>{self.stamp=self.a.current()?.export_snapshot(&self.token)?.stamp;Ok(())}
}
#[test]
fn ov2_temporal_dump_native_session_for_golden() -> Result<()>{
 let mut f=TemporalFixture::new()?;
 let s=f.a.current()?.refresh(&f.token)?;
 let value=json!({"entry":"OV2 temporal synthetic only","from":"2026-10-31","to":"2026-11-02","memberName":"OV2 Temporal Member","categories":["sleep","activity","routine"],
 "session":{"entries":s.entries,"changes":s.changes,"reports":s.reports,"follows":s.follows,"sleeps":s.sleeps,"activities":s.activities,"routines":s.routines,"episodes":s.episodes,"encounters":s.encounters,"medications":s.medications},
 "notes":[id(103),format!("{}@4",id(301))]});
 assert!(s.entries.is_empty());
 println!("OV2_TEMPORAL_GOLDEN_SOURCE={}",value);
 Ok(())
}
#[test]
fn ov2_temporal_candidate_matches_actual_frontend_golden() -> Result<()> {
 let mut f=TemporalFixture::new()?;
 let gold:Value=serde_json::from_str(include_str!("../../../../docs/p4/evidence/ordinary-export-ov2-temporal-golden.json")).storage()?;
 for locale in ["zh","en"]{for named in [false,true]{
  let p=f.run(f.req(locale,"json",named))?;
  let expected=&gold["outputs"][format!("{}{}",locale,if named{"Named"}else{"Anonymous"})];
  assert_eq!(json!(p.headers),expected["headers"]);assert_eq!(json!(p.rows),expected["rows"]);
  assert_eq!((p.selected_count,p.omitted_count),(6,0));
  let b=String::from_utf8_lossy(&p.bytes);assert!(!b.contains("hidden-src"));
  assert!(!b.contains("Manual source should be optional"));
 }}
 Ok(())
}
#[test]
fn ov2_temporal_undo_source_and_exact_routine_dependency_versions() -> Result<()> {
 let mut f=TemporalFixture::new()?;
 let req=f.req("en","json",false);
 let out=f.run(req.clone())?;
 assert!(out.rows.iter().any(|r|r[4]=="Main sleep"&&r[5]=="520"&&r[8]=="CSV"));
 assert!(out.rows.iter().any(|r|r[4]=="Walking"&&r[1]=="2026-10-31"&&r[5]=="20"&&r[7].contains("0 km")&&r[7].contains("0 Exercise steps")&&r[8]=="Manual entry"));
 assert!(out.rows.iter().any(|r|r[4]=="Running"&&r[5]=="15"&&r[8]=="TCX"&&!r[7].contains("Exercise steps")));
 let mut changed=req.clone();changed["selection"]["selected"][3]["ref"]["planOperation"]=json!(id(200));
 assert_eq!(f.run(changed).err(),Some(ec::RECORD_REVISION_CONFLICT));
 let mut changed=req.clone();changed["selection"]["selected"][3]["ref"]["selectionRevision"]=json!(2);
 assert_eq!(f.run(changed).err(),Some(ec::RECORD_REVISION_CONFLICT));
 let events=f.a.current()?.refresh(&f.token)?.sleeps;
 f.a.current()?.change_sleep_sources(&f.token,events.len(),serde_json::from_value(json!({"action":"Undo","batch":f.sleep_batch})).storage()?)?;
 assert_eq!(f.run(req).err(),Some(ec::EXPORT_CONFIRMATION_EXPIRED));
 f.refresh()?;
 assert_eq!(f.run(f.req("en","json",false)).err(),Some(ec::RECORD_REVISION_CONFLICT));
 f.refs[0]=selected("sleep",101,4,false);f.refs[3]=routine(4);
 let p=f.run(f.req("en","json",false))?;
 assert!(p.rows.iter().any(|r|r[4]=="Main sleep"&&r[5]=="540"&&r[8]=="Manual entry"));
 assert!(p.rows.iter().any(|r|r[4]=="Routine"&&r[5]=="Within window"));
 assert!(!String::from_utf8_lossy(&p.bytes).contains("Manual source should be optional"));
 // A stale/unselected routine export cannot use a removed source.
 f.a.current()?.save_sleep(&f.token,serde_json::from_value(edit(101,1006,4,"voidResult",Value::Null)).storage()?)?;
 f.refresh()?;
 let mut r=f.req("en","json",false);
 r["selection"]["selected"]=json!([routine(4)]);
 assert_eq!(f.run(r).err(),Some(ec::RECORD_STATE_CONFLICT));
 Ok(())
}
