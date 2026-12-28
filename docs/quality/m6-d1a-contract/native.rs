#![allow(dead_code)]
use serde::{Serialize,Deserialize};
mod error_codes;
include!("base_slice.rs");
mod sleep{use super::*;use crate::error_codes as ec;use chrono::NaiveDateTime;include!("sleep_slice.rs");}
mod episode{
 use super::*;include!("episode_slice.rs");
 use std::{fs,path::Path};
 fn id(n:u32)->String{format!("{n:032x}")}
 fn ref_id(s:&str)->String{s.parse::<u32>().map(id).unwrap_or_else(|_|s.into())}
 fn txt(s:&str)->String{match s{"-"=>String::new(),"@nbsp"=>"\u{a0}".into(),"@newline"=>"fixture\nline".into(),"@nul"=>"\0".into(),_ if s.starts_with("@emoji")=>"😀".repeat(s[6..].parse().unwrap()),_=>s.into()}}
 fn opt(s:&str)->Option<String>{(s!="~").then(||txt(s))}
 fn row(c:&[&str])->Option<Episode>{
  Some(match c[1]{
   "course"=>Episode::Course{name:txt(c[2]),source:txt(c[3]),start:txt(c[4]),end:opt(c[5]),note:txt(c[13])},
   "symptom"=>Episode::Symptom{parent:ref_id(c[6]),name:txt(c[2]),date:txt(c[7]),time:txt(c[8]),zone:opt(c[9])?,offset:c[10].parse().ok()?,utc:txt(c[11]),level:txt(c[12]),note:txt(c[13])},
   _=>return None
  })
 }
 fn ev(i:u32,o:u32,v:usize,a:&str,r:Option<Episode>)->EpisodeEvent{
  EpisodeEvent{edit:EpisodeChange{id:id(i),operation:id(o),expected:v,action:a.into(),row:r,reason:if a=="create"{String::new()}else{"fixture".into()}},at:"2026-12-29T00:00:00.000Z".into()}
 }
 pub fn run(dir:&Path){
  let mut rows=HashMap::new();let mut fail=0;let mut n=0;
  for l in fs::read_to_string(dir.join("fields.tsv")).unwrap().lines().skip(1){
   let c=l.split('\t').collect::<Vec<_>>();assert_eq!(c.len(),16);
   let r=row(&c);let got=r.as_ref().is_some_and(|v|v.check().is_ok());if got!=(c[14]=="1"){fail+=1;eprintln!("field {} expected={} got={got}",c[0],c[14]);}
   println!("field:{}:{}",c[0],u8::from(got));n+=1;if let Some(r)=r{rows.insert(c[0].to_owned(),r);}
  }
  let mut events=Vec::new();let mut k=0;
  for line in fs::read_to_string(dir.join("timeline.tsv")).unwrap().lines().skip(1){
   let c=line.split('\t').collect::<Vec<_>>();
   events.push(ev(c[1].parse().unwrap(),100+c[0].parse::<u32>().unwrap(),c[3].parse().unwrap(),c[2],rows.get(c[4]).cloned()));
   let got=ordinary_export_records(&events).unwrap();
   let heads=c[5].split(';').map(|x|x.split(':').collect::<Vec<_>>()).collect::<Vec<_>>();
   let visible=c[6].split(';').map(|x|x.split_once(':').unwrap()).collect::<Vec<_>>();
   let find=|key:&str|heads.iter().find(|h|h[0]==key).unwrap();
   let matched=got.len()==visible.len()&&visible.iter().all(|(key,ids)|{
    let Some(a)=got.iter().find(|a|a.course.id==ref_id(key))else{return false;};
    let h=find(key);let good=a.course.revision==h[2].parse::<usize>().unwrap()&&a.course.row==&rows[h[1]]&&h[3]=="a";
    let points=if *ids=="_"{vec![]}else{ids.split(',').collect::<Vec<_>>()};
    good&&a.points.len()==points.len()&&a.points.iter().zip(points).all(|(p,key)|{
      let h=find(key);p.id==ref_id(key)&&p.revision==h[2].parse::<usize>().unwrap()&&p.row==&rows[h[1]]&&h[3]=="a"
    })
   });
   if !matched{fail+=1;eprintln!("ordinary view {}",c[0]);}k+=1;println!("ordinary:{}:{}",c[0],got.iter().map(|a|1+a.points.len()).sum::<usize>());
  }
  let a=ev(1,1,0,"create",Some(rows["courseOpen"].clone()));
  let b=ev(2,2,0,"create",Some(rows["foldEarly"].clone()));
  let late=ev(5,5,0,"create",Some(rows["latePoint"].clone()));
  let close=ev(1,6,1,"correct",Some(rows["courseClosed"].clone()));
  let void_a=ev(1,7,2,"voidResult",None);
  let void_late=ev(5,8,1,"voidResult",None);
  let narrow=ev(1,9,2,"correct",Some(rows["courseNarrow"].clone()));
  let mut bad_parent=rows["foldLate"].clone();if let Episode::Symptom{parent,..}=&mut bad_parent{*parent=id(2);}
  let cases=vec![
   ("missing-parent",vec![],b.clone(),ec::RECORD_STATE_CONFLICT),
   ("parent-is-child",vec![a.clone(),b.clone()],ev(3,10,0,"create",Some(bad_parent)),ec::RECORD_STATE_CONFLICT),
   ("inactive-parent-create",vec![a.clone(),close.clone(),void_a.clone()],b.clone(),ec::RECORD_STATE_CONFLICT),
   ("outside-parent",vec![a.clone()],ev(2,10,0,"create",Some(rows["outsideParent"].clone())),ec::EPISODE_RANGE_INVALID),
   ("shrink-active-child",vec![a.clone(),late.clone(),close.clone()],narrow.clone(),ec::EPISODE_RANGE_INVALID),
   ("child-void-parent-inactive",vec![a.clone(),late.clone(),close.clone(),void_a.clone()],void_late.clone(),ec::RECORD_STATE_CONFLICT),
   ("restore-outside-narrowed",vec![a.clone(),late.clone(),close.clone(),void_late.clone(),narrow.clone()],ev(5,10,2,"reinstate",None),ec::EPISODE_RANGE_INVALID),
   ("reparent",vec![a.clone(),b.clone(),ev(4,4,0,"create",Some(rows["courseVisit"].clone()))],ev(2,10,1,"correct",Some(rows["parentOther"].clone())),ec::INPUT_INVALID),
   ("kind-change",vec![a.clone()],ev(1,10,1,"correct",Some(rows["foldEarly"].clone())),ec::INPUT_INVALID),
   ("per-record-stale",vec![a.clone(),b.clone(),late.clone()],ev(2,10,3,"correct",Some(rows["foldEarlyGone"].clone())),ec::RECORD_REVISION_CONFLICT),
   ("duplicate-operation",vec![a.clone()],ev(4,1,0,"create",Some(rows["courseVisit"].clone())),ec::INPUT_INVALID),
   ("unchanged-correct",vec![a.clone(),b.clone()],ev(2,10,1,"correct",Some(rows["foldEarly"].clone())),ec::INPUT_INVALID),
   ("reinstate-active",vec![a.clone(),b.clone()],ev(2,10,1,"reinstate",None),ec::RECORD_STATE_CONFLICT),
   ("void-with-row",vec![a.clone(),b.clone()],ev(2,10,1,"voidResult",Some(rows["foldEarlyGone"].clone())),ec::RECORD_STATE_CONFLICT),
   ("unknown-action",vec![a.clone(),b.clone()],ev(2,10,1,"delete",None),ec::RECORD_STATE_CONFLICT),
  ];
  let q=cases.len();
  for(name,mut xs,e,want)in cases{xs.push(e);let got=validate(&xs).err().unwrap_or("accepted");if got!=want{fail+=1;eprintln!("history {name} want={want} got={got}");}println!("history:{name}:{got}");}
  // Distinct textual UTC precision for the same instant. Desktop native orders by raw UTC text.
  let tie=vec![a,b,ev(3,3,0,"create",Some(rows["foldEarlyZeros"].clone()))];
  let order=ordinary_export_records(&tie).unwrap();let got=order[0].points.iter().map(|p|p.id).collect::<Vec<_>>();
  let x3=id(3);let x2=id(2);let tie_observed=got==vec![x3.as_str(),x2.as_str()];if !tie_observed{fail+=1;}
  println!("equal-instant-raw-utc-order:{}",if tie_observed{"3,2"}else{"unexpected"});
  println!("native episode fields={n}, ordinary views={k}, history negatives={q}, sort observation=1, failed={fail}");assert_eq!(fail,0);
 }
}
fn main(){episode::run(std::path::Path::new(&std::env::args().nth(1).unwrap()));}
