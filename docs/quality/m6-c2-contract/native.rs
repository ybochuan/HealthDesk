#![allow(dead_code)]
use serde::{Serialize,Deserialize};
mod error_codes;
include!("base_slice.rs");
mod native {
 use super::*;
 include!("oral_slice.rs");
 use std::{fs,path::Path};
 fn txt(s:&str)->String {
  match s {
    "-"=>String::new(),"@nbsp"=>"\u{a0}".into(),"@nel"=>"\u{85}".into(),"@tab"=>"\t".into(),"@nul"=>"\0".into(),
    "@id"=>"1".repeat(32),"@upperid"=>"A".repeat(32),
    _ if s.starts_with("@emoji") => "😀".repeat(s[6..].parse().unwrap()),
    _=>s.into()
  }
 }
 fn kind(s:&str)->Option<Kind>{Some(match s {
  "brush"=>Kind::Brush,"floss"=>Kind::Floss,"rinse"=>Kind::Rinse,"otherCare"=>Kind::OtherCare,
  "open"=>Kind::Open,"replace"=>Kind::Replace,"symptom"=>Kind::Symptom,"cleaning"=>Kind::Cleaning,
  "checkup"=>Kind::Checkup,"treatment"=>Kind::Treatment,"review"=>Kind::Review,"profile"=>Kind::Profile,_=>return None
 })}
 fn opt(s:&str)->Option<String>{(s!="~").then(||txt(s))}
 fn row(c:&[&str])->Option<Row>{
  let teeth=if c[4]=="-" {vec![]} else {c[4].split(',').map(str::parse::<u8>).collect::<std::result::Result<Vec<_>,_>>().ok()?};
  Some(Row{kind:kind(c[1])?,date:c[2].into(),time:c[3].into(),teeth,
   seconds:if c[5]=="~" {None} else {Some(c[5].parse::<u32>().ok()?)},
   product:txt(c[6]),detail:txt(c[7]),note:txt(c[8]),lot:opt(c[9]),visit:opt(c[10]),plan:opt(c[11])})
 }
 fn id(n:u32)->String{format!("{n:032x}")}
 fn action(s:&str)->Action{match s {"create"=>Action::Create,"edit"=>Action::Edit,"void"=>Action::Void,"restore"=>Action::Restore,_=>panic!("invalid fixture action")}}
 fn ev(i:u32,o:u32,a:&str,expected:usize,row:Option<Row>)->OralEvent{
  OralEvent{oral:OralChange{id:id(i),operation:id(o),expected,action:action(a),row,reason:if a=="create"{String::new()}else{"fixture".into()}},
   account:id(991),member:id(992),at:"2026-12-29T00:00:00Z".into()}
 }
 pub fn run(dir:&Path) {
  let input=fs::read_to_string(dir.join("fields.tsv")).unwrap();
  let limit=chrono::NaiveDateTime::parse_from_str("2026-12-28 21:00","%Y-%m-%d %H:%M").unwrap();
  let mut rows=BTreeMap::new();let mut failed=0;let mut n=0;
  for line in input.lines().skip(1){
   let c=line.split('\t').collect::<Vec<_>>();
   assert_eq!(c.len(),14); let value=row(&c);let actual=value.as_ref().is_some_and(|r|r.valid(Some(limit)));
   n+=1; if actual!=(c[12]=="1"){failed+=1;eprintln!("native field {} expected={} got={actual}",c[0],c[12]);}
   println!("field:{}:{}",c[0],u8::from(actual));
   if let Some(value)=value { rows.insert(c[0].to_owned(),value); }
  }
  let timeline=fs::read_to_string(dir.join("timeline.tsv")).unwrap();let mut prefix=Vec::new();
  let mut k=0;
  for line in timeline.lines().skip(1){
   let c=line.split('\t').collect::<Vec<_>>();
   let i=c[1].parse::<u32>().unwrap();
   let change=ev(i,100+c[0].parse::<u32>().unwrap(),c[2],c[3].parse().unwrap(),rows.get(c[4]).cloned());
   prefix.push(change);
   let mut ledger=Ledger::default();for e in &prefix {ledger.push(e.clone(),Some(limit)).unwrap();}
   // Compare the native calendar only. Stats are actual TS vs Kotlin separately.
   let expected=c[5].split(';').filter_map(|h|{
    let bits=h.split(':').collect::<Vec<_>>(); if bits[3]!="a"{return None;}
    Some((id(bits[0].parse().unwrap()),&rows[bits[1]]))
   }).collect::<Vec<_>>();
   let actual=ledger.days().unwrap();
   let ok=actual.len()==expected.len()&&actual.iter().zip(expected.iter()).all(|(a,(id,r))|a.id==*id&&a.date==r.date&&a.time==r.time&&a.kind==r.kind);
   if !ok{failed+=1;eprintln!("native calendar {}",c[0]);}
   k+=1;println!("calendar:{}:{}",c[0],actual.len());
  }
  let brush=rows["brushUnknown"].clone();let edited=rows["brush90"].clone();
  let base=ev(1,1,"create",0,Some(brush.clone()));
  let other=ev(2,2,"create",0,Some(brush.clone()));
  let void=ev(1,3,"void",1,None);
  let mut cases:Vec<(&str,Vec<OralEvent>,OralEvent,&str)>=vec![
   ("stale-cas",vec![base.clone(),other.clone()],ev(1,9,"edit",2,Some(edited.clone())),error_codes::RECORD_REVISION_CONFLICT),
   ("same-row",vec![base.clone()],ev(1,9,"edit",1,Some(brush.clone())),CONFLICT),
   ("create-existing",vec![base.clone()],ev(1,9,"create",1,Some(edited.clone())),CONFLICT),
   ("edit-missing",vec![],ev(1,9,"edit",0,Some(brush.clone())),CONFLICT),
   ("void-twice",vec![base.clone(),void.clone()],ev(1,9,"void",2,None),CONFLICT),
   ("restore-active",vec![base.clone()],ev(1,9,"restore",1,None),CONFLICT),
   ("edit-voided",vec![base.clone(),void.clone()],ev(1,9,"edit",2,Some(edited)),CONFLICT),
   ("duplicate-operation",vec![base.clone()],ev(2,1,"create",0,Some(brush.clone())),error_codes::OPERATION_CONFLICT),
   ("void-with-row",vec![base.clone()],ev(1,9,"void",1,Some(brush.clone())),INVALID),
   ("edit-without-row",vec![base.clone()],ev(1,9,"edit",1,None),INVALID)
  ];
  let mut missing_reason=ev(1,9,"void",1,None);missing_reason.oral.reason=String::new();cases.push(("void-no-reason",vec![base.clone()],missing_reason,INVALID));
  let mut invalid_at=base.clone();invalid_at.at="not-a-date".into();cases.push(("invalid-at",vec![],invalid_at,INVALID));
  let mut invalid_member=base.clone();invalid_member.member="not-an-id".into();cases.push(("bad-member-syntax",vec![],invalid_member,INVALID));
  let q=cases.len();
  for (name,before,event,expected) in cases {
   let mut l=Ledger::default();for e in before{l.push(e,Some(limit)).unwrap();}
   let got=l.push(event,Some(limit)).err().unwrap_or("accepted");
   if got!=expected{failed+=1;eprintln!("native history {name} got {got} expected {expected}");}
   println!("history:{name}:{got}");
  }
  println!("native Rust: fields={n}, calendar={k}, history negatives={q}, failed={failed}");
  assert_eq!(failed,0);
 }
}
fn main(){native::run(std::path::Path::new(&std::env::args().nth(1).expect("fixtures dir")))}
