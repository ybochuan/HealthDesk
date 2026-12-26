//! End-to-end ordinary projector fixture across all fourteen categories.
use super::*;
use super::temporal_tests::TemporalFixture;
use crate::{Entry,Follow,LabRow,Decision,Storage,Result};
use crate::error_codes as ec;
use serde_json::{json,Value};
fn id(n:u32)->String{format!("{n:032x}")}
fn edit(target:u32,operation:u32,expected:u32,action:&str,row:Value)->Value{json!({"id":id(target),"operation":id(operation),"expected":expected,"action":action,"row":row,"reason":if expected==0{""}else{"Synthetic revision"}})}
fn selected(kind:&str,target:u32,revision:u32,fields:&[&str])->Value{json!({"ref":{"kind":kind,"id":id(target),"revision":revision},"optionalFields":fields})}
fn course(name:&str,start:&str,end:Value,note:&str)->Value{json!({"kind":"course","name":name,"source":"visit","start":start,"end":end,"note":note})}
fn symptom(parent:u32,name:&str,date:&str,time:&str,offset:i32,utc:&str,level:&str,note:&str)->Value{json!({"kind":"symptom","parent":id(parent),"name":name,"date":date,"time":time,"offset":offset,"zone":"America/New_York","utc":utc,"level":level,"note":note})}
fn encounter(advice:&str,links:Vec<String>)->Value{json!({"date":"2026-11-02","hospital":"Synthetic Clinic","department":"Synthetic Dept","doctor":"Selected doctor","reason":"Original reason","diagnosis":"Hidden diagnosis","advice":advice,"revisit":"Selected revisit","note":"Hidden encounter note","links":links})}
fn dose(name:&str,frequency:&str,start:&str,end:&str,adherence:&str,stop:&str,note:&str,links:Vec<String>)->Value{
 json!({"kind":"medication","name":name,"date":"2026-11-02","time":"08:00","zone":"Asia/Shanghai","offset":480,"utc":"2026-11-02T00:00:00Z","dose":"0","frequency":frequency,"start":start,"end":end,"adherence":adherence,"stop":stop,"note":note,"links":links})
}
fn reaction(name:&str,note:&str,links:Vec<String>)->Value{
 json!({"kind":"reaction","name":name,"date":"2026-11-02","time":"09:00","zone":"Asia/Shanghai","offset":480,"utc":"2026-11-02T01:00:00Z","dose":"","frequency":"","start":"","end":"","adherence":"","stop":"","note":note,"links":links})
}
pub(super) struct ClinicalFixture{pub(super) t:TemporalFixture,refs:Vec<Value>,plan:String,encounter_links:Vec<String>,notes:Vec<String>}
impl ClinicalFixture{
 pub(super) fn new()->Result<Self>{
  let mut t=TemporalFixture::new()?;
  let mut refs=t.refs.clone();
  let base:Value=serde_json::from_str(include_str!("../../../../docs/p4/evidence/ordinary-export-ov1-golden.json")).storage()?;
  let token=t.token.clone();
  let v=t.a.current()?;
  for raw in base["originals"].as_array().unwrap() {
   let row:Entry=serde_json::from_value(raw.clone()).storage()?;
   refs.push(json!({"ref":{"kind":"daily","id":row.id,"revision":1},"optionalFields":if row.kind=="weight"{vec!["note"]}else{vec![]}}));
   if row.source.is_some(){v.import_daily(&token,vec![row])?}else{v.add(&token,row)?}
  }
  let lab:LabRow=serde_json::from_value(base["lab"].clone()).storage()?;
  let report=v.import_pdf(&token,"source-secret.pdf".into(),1,include_bytes!("../../../../p0/fixtures/sample.pdf").to_vec(),vec![lab.clone()],Default::default())?.id;
  v.review(&token,&report,Decision{index:0,row:lab,skip:false})?;
  refs.push(json!({"ref":{"kind":"lab","reportId":report,"index":0,"revision":1},"optionalFields":[]}));
  let plan=crate::id()?;
  v.follow_up(&token,Follow{plan:plan.clone(),operation:crate::id()?,expected:0,action:"create".into(),due:"2026-11-03".into(),reason:"Synthetic follow reason".into(),link:format!("{}@1",id(1))})?;
  v.follow_up(&token,Follow{plan:plan.clone(),operation:crate::id()?,expected:1,action:"finish".into(),due:String::new(),reason:String::new(),link:format!("{report}:0@1")})?;
  refs.push(json!({"ref":{"kind":"follow","id":plan,"revision":2},"optionalFields":["reason"]}));
  v.save_episode(&token,serde_json::from_value(edit(401,4001,0,"create",course("Synthetic course","2026-10-29",json!("2026-11-02"),"Selected course note"))).storage()?)?;
  v.save_episode(&token,serde_json::from_value(edit(402,4002,0,"create",symptom(401,"First symptom","2026-11-01","01:30",-240,"2026-11-01T05:30:00Z","mild","Selected symptom note"))).storage()?)?;
  v.save_episode(&token,serde_json::from_value(edit(403,4003,0,"create",symptom(401,"Second symptom","2026-11-01","01:30",-300,"2026-11-01T06:30:00Z","gone","Hidden symptom note"))).storage()?)?;
  v.save_episode(&token,serde_json::from_value(edit(404,4004,0,"create",course("Hidden course","2026-11-01",Value::Null,"Hidden course note"))).storage()?)?;
  v.save_episode(&token,serde_json::from_value(edit(405,4005,0,"create",symptom(404,"Hidden child","2026-11-01","09:00",-300,"2026-11-01T14:00:00Z","moderate","Hidden child note"))).storage()?)?;
  v.save_episode(&token,serde_json::from_value(edit(404,4006,1,"voidResult",Value::Null)).storage()?)?;
  refs.extend([selected("episode",401,1,&["note"]),selected("symptom",402,1,&["note"]),selected("symptom",403,1,&[])]);
  let links=vec![format!("episode:{}",id(401)),format!("symptom:{}",id(402)),format!("report:{report}"),format!("plan:{plan}")];
  v.save_encounter(&token,serde_json::from_value(edit(501,5001,0,"create",encounter("Old advice",links.clone()))).storage()?)?;
  let old_instruction=format!("encounter:{}@{}",id(501),id(5001));
  let new_instruction=format!("encounter:{}@{}",id(501),id(5002));
  v.save_medication(&token,serde_json::from_value(edit(601,6001,0,"create",dose("Actual dose one","0","2026-10-30","2026-11-02","unknown","Selected stop","Selected dose note",vec![old_instruction,format!("symptom:{}",id(402)),format!("episode:{}",id(401))]))).storage()?)?;
  // Correction retains stale historical dose link without replacing its instruction.
  v.save_encounter(&token,serde_json::from_value(edit(501,5002,1,"correct",encounter("New hidden advice",links.clone()))).storage()?)?;
  v.save_encounter(&token,serde_json::from_value(edit(502,5003,0,"create",encounter("Hidden voided encounter",vec![]))).storage()?)?;
  v.save_encounter(&token,serde_json::from_value(edit(502,5004,1,"voidResult",Value::Null)).storage()?)?;
  v.save_medication(&token,serde_json::from_value(edit(602,6002,0,"create",dose("Actual dose two","","2026-11-02","","yes","","Hidden second dose note",vec![new_instruction.clone(),format!("symptom:{}",id(403))]))).storage()?)?;
  v.save_medication(&token,serde_json::from_value(edit(603,6003,0,"create",reaction("Reported observation","Selected reaction note",vec![format!("medication:{}",id(601)),new_instruction,format!("symptom:{}",id(403))]))).storage()?)?;
  v.save_medication(&token,serde_json::from_value(edit(604,6004,0,"create",dose("Hidden voided dose","","","","unknown","","",vec![]))).storage()?)?;
  v.save_medication(&token,serde_json::from_value(edit(605,6005,0,"create",reaction("Detached observation","Hidden detached note",vec![format!("medication:{}",id(604))]))).storage()?)?;
  v.save_medication(&token,serde_json::from_value(edit(604,6006,1,"voidResult",Value::Null)).storage()?)?;
  refs.extend([selected("encounter",501,2,&["doctor","revisit"]),selected("medication",601,1,&["frequency","end","stop","note"]),selected("medication",602,1,&["adherence","start"]),selected("reaction",603,1,&["note"]),selected("reaction",605,1,&[])]);
  t.refresh()?;
  let notes=vec![id(103),format!("{}@4",id(301)),format!("{}@1",id(4)),plan.clone(),format!("{}@1",id(401)),format!("{}@1",id(402)),format!("{}@2:doctor",id(501)),format!("{}@2:revisit",id(501)),format!("{}@1:frequency",id(601)),format!("{}@1:end",id(601)),format!("{}@1:stop",id(601)),format!("{}@1:note",id(601)),format!("{}@1:adherence",id(602)),format!("{}@1:start",id(602)),format!("{}@1:note",id(603))];
  Ok(Self{t,refs,plan,encounter_links:links,notes})
 }
 fn categories()->Vec<&'static str>{vec!["bp","pulse","weight","glucose","temp","labs","plans","sleep","activity","routine","episode","encounter","medication","reaction"]}
 pub(super) fn req(&self,locale:&str,format:&str,named:bool)->Value{
  json!({"stamp":self.t.stamp,"selection":{"schemaVersion":1,"from":"2026-10-31","to":"2026-11-03","locale":locale,"format":format,"categories":Self::categories(),"selected":self.refs,"includeMemberName":named}})
 }
 fn run(&mut self,req:Value)->Result<Projection>{
  let r:PrepareRequest=serde_json::from_value(req).map_err(|_|ec::INPUT_INVALID)?;
  project_for_account(&mut self.t.a,&self.t.token,&r)
 }
}
#[test]
fn ov2_clinical_dump_native_session_for_golden()->Result<()>{
 let mut f=ClinicalFixture::new()?;
 let s=f.t.a.current()?.refresh(&f.t.token)?;
 let value=json!({"entry":"OV2 all ordinary categories synthetic only","from":"2026-10-31","to":"2026-11-03","memberName":"OV2 Temporal Member","categories":ClinicalFixture::categories(),"notes":f.notes,
 "session":{"entries":s.entries,"changes":s.changes,"reports":s.reports,"follows":s.follows,"sleeps":s.sleeps,"activities":s.activities,"routines":s.routines,"episodes":s.episodes,"encounters":s.encounters,"medications":s.medications}});
 println!("OV2_CLINICAL_GOLDEN_SOURCE={}",value);
 Ok(())
}
#[test]
fn ov2_clinical_all_fourteen_backend_matches_actual_frontend_goldens()->Result<()>{
 let mut f=ClinicalFixture::new()?;
 let gold:Value=serde_json::from_str(include_str!("../../../../docs/p4/evidence/ordinary-export-ov2-clinical-golden.json")).storage()?;
 for locale in ["zh","en"]{for named in [false,true]{
  let p=f.run(f.req(locale,"json",named))?;
  let expected=&gold["outputs"][format!("{}{}",locale,if named{"Named"}else{"Anonymous"})];
  assert_eq!(json!(p.headers),expected["headers"]);
  assert_eq!(json!(p.rows),expected["rows"]);
  let bytes:Value=serde_json::from_slice(&p.bytes).storage()?;
  let records=p.rows.iter().map(|r|p.headers.iter().zip(r).collect::<std::collections::BTreeMap<_,_>>()).collect::<Vec<_>>();
  assert_eq!(bytes["records"],json!(records));
  assert_eq!(p.selected_count,22);assert_eq!(p.omitted_count,0);
  let raw=String::from_utf8_lossy(&p.bytes);
  for hidden in ["Hidden","hidden-src","source-secret","Old advice","New hidden advice","not-selected"]{assert!(!raw.contains(hidden),"{hidden}");}
  // Independent golden cell serialization: the fixture contains exactly two
  // risky leading cells (space-prefixed formula and explicit positive offset).
  // Both require a literal apostrophe; all embedded quotes/newlines stay intact.
  let csv=f.run(f.req(locale,"csv",named))?;
  assert_eq!(csv.rows,p.rows);assert_eq!(csv.headers,p.headers);
  let mut expected_csv=String::from("\u{feff}");
  for row in std::iter::once(&p.headers).chain(p.rows.iter()){
   let cells=row.iter().map(|raw|{
    let guard=if matches!(raw.as_str()," =1+1"|"+08:00"){"'"}else{""};
    format!("\"{guard}{}\"",raw.replace('\"',"\"\""))
   }).collect::<Vec<_>>();
   expected_csv.push_str(&cells.join(","));expected_csv.push_str("\r\n");
  }
  assert_eq!(&*csv.bytes,expected_csv.as_bytes());
 }}
 Ok(())
}
#[test]
fn ov2_clinical_optional_and_current_advice_authority()->Result<()>{
 let mut f=ClinicalFixture::new()?;
 let full=f.req("en","json",false);
 let p=f.run(full.clone())?;
 let find=|name:&str|p.rows.iter().find(|r|r[5]==name).unwrap();
 let enc=p.rows.iter().find(|r|r[4]=="Synthetic Clinic").unwrap();
 let course=p.rows.iter().find(|r|r[4]=="Synthetic course").unwrap();
 assert_eq!(course[1],"2026-10-31");assert_eq!(course[7],"Started before range");
 let one=find("Actual dose one");let two=find("Actual dose two");let detached=find("Detached observation");
 assert!(!one[9].split(" · ").any(|k|k==enc[0])); // old instruction never resolves current one
 assert!(two[9].split(" · ").any(|k|k==enc[0]));
 assert_eq!(detached[9],"");
 assert!(one[10].contains("0"));assert!(!one[10].contains("2026-10-30"));assert!(!one[10].contains("Unspecified"));
 assert!(!enc[10].contains("Hidden diagnosis"));assert!(enc[10].contains("Selected doctor"));
 for forbidden in ["start","adherence","doctor"] {
  let mut req=full.clone();
  let mut row=selected("medication",601,1,&[forbidden]);
  req["selection"]["selected"]=json!([row.take()]);
  assert_eq!(f.run(req).err(),Some(ec::INPUT_INVALID));
 }
 let mut invalid=full.clone();invalid["selection"]["selected"]=json!([selected("reaction",603,1,&["frequency"])]);
 assert_eq!(f.run(invalid).err(),Some(ec::INPUT_INVALID));
 f.t.a.current()?.save_encounter(&f.t.token,serde_json::from_value(edit(501,5005,2,"correct",encounter("Third advice",f.encounter_links.clone()))).storage()?)?;
 assert_eq!(f.run(full).err(),Some(ec::EXPORT_CONFIRMATION_EXPIRED));
 f.t.refresh()?;
 let mut after=f.req("en","json",false);
 after["selection"]["selected"]=json!([selected("encounter",501,3,&[]),selected("medication",602,1,&[])]);
 let p=f.run(after)?;
 assert_eq!(p.rows.iter().find(|r|r[5]=="Actual dose two").unwrap()[9],"","old advice operation must not bind to edited encounter");
 Ok(())
}
#[test]
fn ov2_clinical_parent_void_hides_child_and_stale_row_reference()->Result<()> {
 let mut f=ClinicalFixture::new()?;
 let req=f.req("zh","json",false);
 assert_eq!(f.run(req.clone())?.selected_count,22);
 f.t.a.current()?.save_episode(&f.t.token,serde_json::from_value(edit(401,4010,1,"voidResult",Value::Null)).storage()?)?;
 assert_eq!(f.run(req).err(),Some(ec::EXPORT_CONFIRMATION_EXPIRED));
 f.t.refresh()?;
 let mut r=f.req("en","json",false);
 r["selection"]["selected"]=json!([selected("symptom",402,1,&[])]);
 assert_eq!(f.run(r).err(),Some(ec::RECORD_STATE_CONFLICT));
 let mut r=f.req("en","json",false);
 r["selection"]["selected"]=json!([selected("encounter",501,2,&[]),selected("medication",601,1,&[])]);
 let p=f.run(r)?;
 assert!(p.rows.iter().all(|row|row[9].is_empty()),"hidden parent and stale instruction do not disclose ref");
 f.t.a.current()?.save_episode(&f.t.token,serde_json::from_value(edit(401,4011,2,"reinstate",Value::Null)).storage()?)?;
 f.t.refresh()?;
 let mut r=f.req("en","json",false);
 r["selection"]["selected"]=json!([selected("episode",401,3,&[]),selected("symptom",402,1,&[])]);
 let p=f.run(r)?;
 assert_eq!(p.selected_count,2);
 assert!(p.rows.iter().find(|r|r[4]=="First symptom").unwrap()[9].starts_with('#'));
 Ok(())
}
#[test]
fn ov2_clinical_equal_ids_across_domains_cannot_alias_relations()->Result<()>{
 let mut f=ClinicalFixture::new()?;
 let token=f.t.token.clone();
 let v=f.t.a.current()?;
 // The schema validates opaque IDs per native domain. Two domains may bear
 // the same ID without representing one record; official refs must not alias.
 v.save_episode(&token,serde_json::from_value(edit(1,4099,0,"create",course("Same-ID course","2026-11-01",Value::Null,""))).storage()?)?;
 v.save_encounter(&token,serde_json::from_value(edit(503,5099,0,"create",encounter("Distinct same-ID relation",vec![format!("episode:{}",id(1))]))).storage()?)?;
 v.follow_up(&token,Follow{plan:id(101),operation:crate::id()?,expected:0,action:"create".into(),due:"2026-11-02".into(),reason:"Same-ID plan".into(),link:format!("{}@1",id(1))})?;
 f.t.refresh()?;
 let mut req=f.req("en","json",false);
 req["selection"]["selected"]=json!([
   selected("daily",1,1,&[]),selected("episode",1,1,&[]),selected("encounter",503,1,&[]),
   selected("follow",101,1,&[]),selected("sleep",101,3,&[]),f.t.refs[3].clone()
 ]);
 let p=f.run(req)?;
 assert_eq!(p.rows.len(),6);
 let course=p.rows.iter().find(|r|r[4]=="Same-ID course").unwrap();
 let daily=p.rows.iter().find(|r|r[4]=="Blood pressure").unwrap();
 let follow=p.rows.iter().find(|r|r[4]=="Follow-ups").unwrap();
 let sleep=p.rows.iter().find(|r|r[4]=="Main sleep").unwrap();
 let routine=p.rows.iter().find(|r|r[4]=="Routine").unwrap();
 let enc=p.rows.iter().find(|r|r[4]=="Synthetic Clinic").unwrap();
 assert_eq!(enc[9],course[0]);assert_eq!(follow[9],daily[0]);assert_eq!(routine[9],sleep[0]);
 assert_ne!(follow[9],course[0]);assert_ne!(routine[9],follow[0]);
 Ok(())
}
