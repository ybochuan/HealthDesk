#![allow(dead_code)]
use serde::{Serialize,Deserialize};
mod error_codes;
include!("base_slice.rs");
mod oral {use super::*;include!("oral_slice.rs");}
pub use oral::OralDay;
fn id(n:u32)->String{format!("{n:032x}")}
fn ref_id(s:&str)->String{s.parse::<u32>().map(id).unwrap_or_else(|_|s.into())}
fn txt(s:&str)->String {match s{
 "-"=>String::new(),"@nbsp"=>"\u{a0}".into(),"@nel"=>"\u{85}".into(),
 _ if s.starts_with("@emoji")=>"😀".repeat(s[6..].parse().unwrap()),_=>s.into()}}
fn opt(s:&str)->Option<String>{(s!="~").then(||txt(s))}
fn cutoff()->chrono::NaiveDateTime{chrono::NaiveDateTime::parse_from_str("2026-12-28T21:00","%Y-%m-%dT%H:%M").unwrap()}
mod meal {
 use super::*;include!("meal_slice.rs");
 use std::{fs,path::Path};
 fn kind(s:&str)->Option<Kind>{Some(match s{"breakfast"=>Kind::Breakfast,"lunch"=>Kind::Lunch,"dinner"=>Kind::Dinner,"snack"=>Kind::Snack,"drink"=>Kind::Drink,"other"=>Kind::Other,_=>return None})}
 fn food(s:&str)->Option<Food>{let t=s.split('|').collect::<Vec<_>>();if t.len()!=4{return None}
 Some(Food{name:txt(t[0]),drink:match t[1]{"0"=>false,"1"=>true,_=>return None},amount:opt(t[2]),unit:txt(t[3])})}
 fn tags(s:&str)->Vec<String>{if s=="-"{vec![]}else if let Some(n)=s.strip_prefix("@tags"){(0..n.parse::<u32>().unwrap()).map(|i|format!("tag{i}")).collect()}else{s.split(';').map(txt).collect()}}
 fn links(s:&str)->Vec<String>{if s=="-"{vec![]}else if let Some(n)=s.strip_prefix("@links"){(1..=n.parse::<u32>().unwrap()).map(|i|format!("symptom:{}",id(i))).collect()}else{s.split(';').map(|k|{let (p,r)=k.split_once(':').unwrap();format!("{p}:{}",ref_id(r))}).collect()}}
 fn row(c:&[&str])->Option<Row>{
 let foods=if c[9]=="-"{vec![]}else if let Some(n)=c[9].strip_prefix("@repeat"){vec![food("Food|0|~|-")?;n.parse().ok()?]}else{c[9].split(';').map(food).collect::<Option<Vec<_>>>()?};
 let meal=if c[3]=="~"{None}else{Some(Timing{start:c[3].into(),end:opt(c[4]),day:c[5].into(),origin:if c[6]=="~"{None}else{Some(Origin{id:ref_id(c[6]),revision:c[7].parse().ok()?})},links:links(c[8])})};
 Some(Row{kind:kind(c[1])?,name:opt(c[2]),meal,foods,tags:tags(c[10]),source:txt(c[11]),note:txt(c[12])})
 }
 fn action(s:&str)->Action{match s{"create"=>Action::Create,"edit"=>Action::Edit,"void"=>Action::Void,"restore"=>Action::Restore,_=>panic!("fixture action")}}
 fn event(i:u32,o:u32,a:&str,v:usize,r:Option<Row>)->Event{Event{food:MealChange{id:id(i),operation:id(o),action:action(a),expected:v,row:r,reason:if a=="create"{String::new()}else{"fixture".into()}},at:"2026-12-29T00:00:00Z".into()}}
 fn calendar(book:&MealBook)->Vec<MealDay>{include!("meal_calendar.rs")}
 pub fn run(dir:&Path){
 let input=fs::read_to_string(dir.join("fields.tsv")).unwrap();let mut rows=BTreeMap::new();let mut failed=0;let mut n=0;
 for line in input.lines().skip(1){let p=line.split('\t').collect::<Vec<_>>();assert_eq!(p.len(),15);let r=row(&p);
  let actual=r.as_ref().is_some_and(|r|r.validate(Some(cutoff())).is_ok());if actual!=(p[13]=="1"){failed+=1;eprintln!("field {} expected={} actual={actual}",p[0],p[13]);}
  println!("field:{}:{}",p[0],u8::from(actual));n+=1;if let Some(r)=r{rows.insert(p[0].to_owned(),r);}
 }
 let timeline=fs::read_to_string(dir.join("timeline.tsv")).unwrap();let mut book=MealBook::default();let mut h=0;
 for line in timeline.lines().skip(1){
  let c=line.split('\t').collect::<Vec<_>>();
  book.push(event(c[1].parse().unwrap(),100+c[0].parse::<u32>().unwrap(),c[2],c[3].parse().unwrap(),rows.get(c[4]).cloned()),Some(cutoff())).unwrap();
  let heads=c[5].split(';').map(|s|s.split(':').collect::<Vec<_>>()).collect::<Vec<_>>();
  let heads_ok=book.states.len()==heads.len()&&heads.iter().all(|v|{let state=&book.states[&ref_id(v[0])];state.version==v[2].parse::<usize>().unwrap()&&state.voided==(v[3]=="v")&&book.events[state.index].food.row.as_ref()==rows.get(v[1])});
  let days=calendar(&book);let expected=heads.iter().filter_map(|v|if v[3]=="a"{rows[v[1]].meal.as_ref().map(|m|(ref_id(v[0]),m,rows[v[1]].kind))}else{None}).collect::<Vec<_>>();
  let cal_ok=days.len()==expected.len()&&days.iter().zip(expected.iter()).all(|(a,(id,m,k))|a.id==*id&&a.date==m.day&&a.time==m.start[11..]&&a.kind==*k);
  if !heads_ok||!cal_ok{failed+=1;eprintln!("stage {} head={heads_ok} calendar={cal_ok}",c[0]);}
  println!("stage:{}:{}",c[0],days.len());h+=1;
 }
 let t=event(1,1,"create",0,Some(rows["template1"].clone()));
 let t2=event(1,2,"edit",1,Some(rows["template2"].clone()));
 let m=event(2,3,"create",0,Some(rows["from1"].clone()));
 let direct=event(3,4,"create",0,Some(rows["mealBase"].clone()));
 let void_t=event(1,5,"void",1,None);
 let void_m=event(2,6,"void",1,None);
 let cases=vec![
  ("stale-origin",vec![t.clone(),t2.clone()],m.clone(),CONFLICT),
  ("missing-origin",vec![],m.clone(),CONFLICT),
  ("void-template",vec![t.clone(),void_t.clone()],m.clone(),CONFLICT),
  ("origin-is-meal",vec![event(1,1,"create",0,Some(rows["mealBase"].clone()))],m.clone(),CONFLICT),
  ("bad-origin-id",vec![],event(3,8,"create",0,Some(rows["badOriginId"].clone())),CONFLICT),
  ("origin-revision-zero",vec![t.clone()],event(3,8,"create",0,Some(rows["zeroOriginRevision"].clone())),CONFLICT),
  ("edit-origin-changed",vec![t.clone(),m.clone(),t2.clone()],event(2,9,"edit",1,Some(rows["from2"].clone())),CONFLICT),
  ("edit-remove-origin",vec![t.clone(),m.clone()],event(2,9,"edit",1,Some(rows["directUnknown"].clone())),CONFLICT),
  ("template-to-meal",vec![t.clone()],event(1,9,"edit",1,Some(rows["mealBase"].clone())),CONFLICT),
  ("same-content-edit",vec![t.clone()],event(1,9,"edit",1,Some(rows["template1"].clone())),CONFLICT),
  ("wrong-record-cas",vec![t.clone(),m.clone(),direct.clone()],event(2,9,"edit",3,Some(rows["from1Moved"].clone())),error_codes::RECORD_REVISION_CONFLICT),
  ("restore-active",vec![t.clone(),m.clone()],event(2,9,"restore",1,None),CONFLICT),
  ("edit-voided",vec![t.clone(),m.clone(),void_m],event(2,9,"edit",2,Some(rows["from1Moved"].clone())),CONFLICT),
  ("duplicate-operation",vec![t.clone()],event(3,1,"create",0,Some(rows["mealBase"].clone())),error_codes::OPERATION_CONFLICT),
  ("void-with-row",vec![t.clone()],event(1,9,"void",1,Some(rows["template2"].clone())),INVALID)
 ];
 let q=cases.len();for(name,before,delta,want) in cases{let mut b=MealBook::default();for e in before{b.push(e,Some(cutoff())).unwrap();}
  let got=b.push(delta,Some(cutoff())).err().unwrap_or("accepted");if got!=want{failed+=1;eprintln!("{name}: want={want}, got={got}");}println!("history:{name}:{got}");
 }
 // Template draft may be customized before create; pins exact current template but native does not force field equality.
 let mut customized=rows["from1"].clone();customized.foods[0].amount=Some("2.00".into());
 let mut b=MealBook::default();b.push(t,Some(cutoff())).unwrap();
 let customized_ok=b.push(event(2,8,"create",0,Some(customized.clone())),Some(cutoff())).is_ok()&&b.events.last().unwrap().food.row.as_ref()==Some(&customized);
 if !customized_ok{failed+=1;}println!("customized-copy:{customized_ok}");
 println!("native meals fields={n}, calendar/head={h}, history negatives={q}, customized=1, failed={failed}");assert_eq!(failed,0);
 }
}
mod water{
 use super::*;include!("life_slice.rs");
 use std::{fs,path::Path};
 fn template(name:&str,unit:&str,enabled:bool)->Template{Template{name:name.into(),kind:Kind::Quantity,unit:unit.into(),enabled}}
 fn event(op:u32,expected:usize,action:Action,target:String,template:Option<Template>,rows:Vec<Reading>,reason:&str)->LifeEvent{LifeEvent{life:LifeChange{operation:id(op),expected,action,target,template,rows,reason:reason.into()},at:"2026-12-29T00:00:00Z".into()}}
 pub fn run(dir:&Path){
  let mut book=LifeBook::default();
  book.push(event(100,0,Action::Define,String::new(),Some(template("Water","mL",true)),vec![],""),Some(cutoff())).unwrap();
  book.push(event(101,1,Action::Define,String::new(),Some(template("Coffee","mL",true)),vec![],""),Some(cutoff())).unwrap();
  let raw=fs::read_to_string(dir.join("water.tsv")).unwrap();let mut n=0;
  for line in raw.lines().skip(1){let c=line.split('\t').collect::<Vec<_>>();let op=c[0].parse::<u32>().unwrap();let metric=ref_id(c[1]);let row=Reading{date:c[2].into(),time:c[3].into(),value:opt(c[4]),note:String::new()};
   book.push(event(op,n+2,Action::Add,metric.clone(),None,vec![row.clone()],""),Some(cutoff())).unwrap();
   let entry=&book.entries[&format!("{}-0",id(op))];assert!(entry.metric==metric&&entry.reading==row&&!entry.voided&&entry.revisions==vec![n+2]);n+=1;
  }
  assert_eq!(n,4);assert_eq!(book.entries.len(),4);
  let water_key=id(100);let other=id(101);
  assert_eq!(book.entries.values().filter(|e|e.metric==water_key).count(),3);
  assert_eq!(book.entries.values().filter(|e|e.metric==other).count(),1);
  // Rename keeps ID and unit, never matches by label; changing unit rejected.
  book.push(event(300,6,Action::Configure,water_key.clone(),Some(template("Renamed water","mL",true)),vec![],"rename"),Some(cutoff())).unwrap();
  assert!(book.templates[&water_key].name=="Renamed water"&&book.templates[&water_key].unit=="mL");
  assert_eq!(book.push(event(301,7,Action::Configure,water_key.clone(),Some(template("Renamed water","L",true)),vec![],"unit"),Some(cutoff())).err(),Some(INVALID));
  let target=format!("{}-0",id(202));
  book.push(event(302,7,Action::Void,target.clone(),None,vec![],"void"),Some(cutoff())).unwrap();assert!(book.entries[&target].voided&&book.entries[&target].reading.value.as_deref()==Some("125.125000"));
  book.push(event(303,8,Action::Restore,target.clone(),None,vec![],"restore"),Some(cutoff())).unwrap();assert!(!book.entries[&target].voided&&book.entries[&target].revisions==vec![4,7,8]);
  book.push(event(304,9,Action::Configure,water_key.clone(),Some(template("Renamed water","mL",false)),vec![],"disable"),Some(cutoff())).unwrap();assert!(!book.templates[&water_key].enabled&&book.entries.len()==4);
  assert_eq!(book.push(event(305,10,Action::Add,water_key.clone(),None,vec![Reading{date:"2026-12-28".into(),time:"10:00".into(),value:Some("1".into()),note:String::new()}],""),Some(cutoff())).err(),Some(CONFLICT));
  book.push(event(306,10,Action::Configure,water_key.clone(),Some(template("Renamed water","mL",true)),vec![],"enable"),Some(cutoff())).unwrap();
  assert!(book.templates[&water_key].enabled&&book.entries.len()==4);
  println!("native water: 4 exact readings + 2 identity/cardinality + rename, unit reject, void, restore, disable, disabled add reject, reenable = 13 checks");
 }
}
fn main(){let d=std::env::args().nth(1).unwrap();meal::run(std::path::Path::new(&d));water::run(std::path::Path::new(&d));}
