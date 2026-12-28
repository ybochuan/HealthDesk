#![allow(dead_code)]
use serde::{Serialize,Deserialize};
use chrono::NaiveDate;
mod error_codes;
include!("base_slice.rs");
mod reports{
 use super::*;include!("reports_slice.rs");
 use std::{collections::BTreeMap,fs,path::Path};
 fn id(n:u32)->String{format!("{n:032x}")}
 fn txt(s:&str)->String{match s{"-"=>String::new(),"@line"=>"raw\nmark".into(),_ if s.starts_with("@emoji")=>"😀".repeat(s[6..].parse().unwrap()),_=>s.into()}}
 fn row(c:&[&str])->Option<LabRow>{
  let rect: [u16;4]=c[2].split(',').map(str::parse::<u16>).collect::<std::result::Result<Vec<_>,_>>().ok()?.try_into().ok()?;
  Some(LabRow{page:c[1].parse().ok()?,rect,metric:txt(c[3]),date:txt(c[4]),value:txt(c[5]),unit:txt(c[6]),context:txt(c[7]),range:txt(c[8]),flag:txt(c[9]),confidence:if c[10]=="~"{None}else{Some(c[10].parse().ok()?)} })
 }
 fn audit(step:usize)->String{format!("2026-12-29T00:{step:02}:00.000Z")}
 fn decision(index:usize,row:LabRow,skip:bool)->Decision{Decision{index,row,skip}}
 fn revision(index:usize,o:u32,expected:usize,a:&str,row:Option<LabRow>)->Revision{Revision{change:Change{index,operation:id(o),expected,action:a.into(),row,reason:"fixture".into()},at:audit(30)}}
 fn add_decision(r:&mut Report,d:Decision){r.decisions.push(d);r.audit.push(audit(r.decisions.len()))}
 fn make(rows:&BTreeMap<String,LabRow>)->Report{
  Report{id:id(77),name:"Synthetic metadata only.pdf".into(),pages:3,candidates:vec![rows["base"].clone(),rows["skipMissing"].clone(),rows["pendingDate"].clone(),rows["otherMetric"].clone()],ocr_issues:BTreeMap::from([(3,"failed".into())]),decisions:vec![],revisions:vec![],audit:vec![audit(0)]}
 }
 pub fn run(dir:&Path){
  let mut rows=BTreeMap::new();let mut fail=0;let mut n=0;
  for l in fs::read_to_string(dir.join("rows.tsv")).unwrap().lines().skip(1){
   let c=l.split('\t').collect::<Vec<_>>();assert_eq!(c.len(),15);let r=row(&c);
   let pending=r.as_ref().is_some_and(|r|r.validate(3,true));let confirmed=r.as_ref().is_some_and(|r|r.valid(3));
   if pending!=(c[11]=="1")||confirmed!=(c[13]=="1"){fail+=1;eprintln!("row {} pending={pending} confirmed={confirmed} expected {},{}",c[0],c[11],c[13]);}
   println!("field:{}:{},{}",c[0],u8::from(pending),u8::from(confirmed));n+=2;
   if let Some(r)=r{rows.insert(c[0].into(),r);}
  }
  let base=make(&rows);let mut r=base.clone();let mut t=0;
  for l in fs::read_to_string(dir.join("timeline.tsv")).unwrap().lines().skip(1){
   let c=l.split('\t').collect::<Vec<_>>();
   if c[1]=="confirm"||c[1]=="skip"{add_decision(&mut r,decision(c[2].parse().unwrap(),rows[c[4]].clone(),c[1]=="skip"))}
   else if c[1]!="init"{r.revisions.push(revision(c[2].parse().unwrap(),c[5].parse().unwrap(),c[3].parse().unwrap(),c[1],rows.get(c[4]).cloned()))}
   let expected=if c[6]=="-"{vec![]}else{c[6].split(';').map(|x|x.split(':').collect::<Vec<_>>()).collect::<Vec<_>>()};
   let valid=r.valid()&&r.candidates==base.candidates&&r.ocr_issues==base.ocr_issues&&r.decisions.len()==expected.len();
   let heads=expected.iter().all(|h|{
    let i=h[0].parse::<usize>().unwrap();
    if h[3]=="s"{return r.result(i).is_none()&&r.decisions.iter().any(|d|d.index==i&&d.skip&&d.row==rows[h[1]])}
    r.result(i).is_some_and(|(v,voided,row)|v==h[2].parse::<usize>().unwrap()&&voided==(h[3]=="v")&&row==&rows[h[1]])
   });
   let pending=r.candidates.len()-r.decisions.iter().filter(|d|d.index<r.candidates.len()).count();
   if !valid||!heads||pending!=c[7].parse::<usize>().unwrap(){fail+=1;eprintln!("stage {} valid={valid},heads={heads},pending={pending}",c[0]);}
   println!("stage:{}:{}",c[0],pending);t+=1;
  }
  let mut one=base.clone();add_decision(&mut one,decision(0,rows["base"].clone(),false));
  let mut skipped=base.clone();add_decision(&mut skipped,decision(1,rows["skipMissing"].clone(),true));
  let mut voided=one.clone();voided.revisions.push(revision(0,1,1,"voidResult",None));
  let mut variants:Vec<(&str,Report,bool)>=vec![];
  macro_rules! trial{($key:expr,$start:expr,$want:expr,|$x:ident|$body:block)=>{{let mut $x=$start.clone();$body;variants.push(($key,$x,$want));}}}
  trial!("page-zero",base,false,|x|{x.pages=0;});
  trial!("page-41",base,false,|x|{x.pages=41;});
  trial!("bad-name",base,false,|x|{x.name="bad/name.pdf".into();});
  trial!("blank-name",base,false,|x|{x.name="   ".into();});
  trial!("candidate-501",base,false,|x|{x.candidates=vec![rows["base"].clone();501];});
  trial!("sparse-initial-index",base,false,|x|{add_decision(&mut x,decision(5,rows["manual"].clone(),false));});
  trial!("manual-skip",base,false,|x|{add_decision(&mut x,decision(4,rows["manual"].clone(),true));});
  trial!("duplicate-initial-index",one,false,|x|{add_decision(&mut x,decision(0,rows["base"].clone(),false));});
  trial!("audit-count",one,false,|x|{x.audit.pop();});
  trial!("skip-mutated-original",base,false,|x|{add_decision(&mut x,decision(1,rows["changedSkip"].clone(),true));});
  trial!("confirm-undated",base,false,|x|{add_decision(&mut x,decision(2,rows["pendingDate"].clone(),false));});
  trial!("issue-kind",base,false,|x|{x.ocr_issues.insert(3,"clean".into());});
  trial!("issue-zero-page",base,false,|x|{x.ocr_issues.insert(0,"failed".into());});
  trial!("issue-with-candidate",base,false,|x|{x.ocr_issues.insert(1,"noCandidates".into());});
  trial!("manual-beyond-500",base,false,|x|{x.candidates=vec![rows["base"].clone();500];add_decision(&mut x,decision(500,rows["manual"].clone(),false));});
  trial!("revision-pending",base,false,|x|{x.revisions.push(revision(0,7,1,"correct",Some(rows["baseUnitCorrection"].clone())));});
  trial!("revision-skipped",skipped,false,|x|{x.revisions.push(revision(1,7,1,"voidResult",None));});
  trial!("stale-revision",one,false,|x|{x.revisions.push(revision(0,7,2,"voidResult",None));});
  trial!("duplicate-operation",voided,false,|x|{x.revisions.push(revision(0,1,2,"reinstate",None));});
  trial!("correct-move-page",one,false,|x|{x.revisions.push(revision(0,7,1,"correct",Some(rows["movedAnchor"].clone())));});
  trial!("correct-move-rect",one,false,|x|{x.revisions.push(revision(0,7,1,"correct",Some(rows["movedRect"].clone())));});
  trial!("correct-unchanged",one,false,|x|{x.revisions.push(revision(0,7,1,"correct",Some(rows["base"].clone())));});
  trial!("correct-voided",voided,false,|x|{x.revisions.push(revision(0,7,2,"correct",Some(rows["baseUnitCorrection"].clone())));});
  trial!("void-with-row",one,false,|x|{x.revisions.push(revision(0,7,1,"voidResult",Some(rows["base"].clone())));});
  trial!("reinstate-active",one,false,|x|{x.revisions.push(revision(0,7,1,"reinstate",None));});
  trial!("revision-empty-reason",one,false,|x|{let mut q=revision(0,7,1,"voidResult",None);q.change.reason=String::new();x.revisions.push(q);});
  trial!("revision-bad-at",one,false,|x|{let mut q=revision(0,7,1,"voidResult",None);q.at="bad".into();x.revisions.push(q);});
  // Native accepts initial confirmation anchor movement unlike later correction.
  trial!("initial-anchor-move-observed",base,true,|x|{add_decision(&mut x,decision(0,rows["movedAnchor"].clone(),false));});
  // Metadata length is checked but initial import/decision audit timestamp content is not.
  trial!("audit-content-observed",one,true,|x|{x.audit[1]="not-a-timestamp".into();});
  let q=variants.len();for(name,x,want)in variants{let got=x.valid();if got!=want{fail+=1;eprintln!("metadata {name} expected={want} got={got}");}println!("metadata:{name}:{}",u8::from(got));}
  // In-memory synthetic marker strings only, not valid parsed documents or files.
  let marker=b"%PDF-1.0\n% synthetic markers only\n%%EOF\n";
  let changed=b"%PDF-1.0\n% synthetic markers ONLY\n%%EOF\n";
  let known="f27b9e529af766681a4a9b69df9502dcf42f85108dca4d3266512f08cf061ddd";
  let known_changed="4513e8b4e1de8f247e5291da191372cdec2b62a4c0919761067f6b716e8e66b7";
  let mut tail=marker.to_vec();tail.extend(vec![b' ';1024]);
  let mut boundary=vec![b' ';LIMIT];boundary[..5].copy_from_slice(b"%PDF-");boundary[LIMIT-5..].copy_from_slice(b"%%EOF");
  let mut too_large=boundary.clone();too_large.push(b' ');
  let tests=[
   ("marker-only-envelope-not-parser",digest(marker).is_ok_and(|d|d==known)),
   ("mutated-digest",digest(changed).is_ok_and(|d|d==known_changed)),
   ("synthetic-photo-type-reject",digest(b"synthetic-image-metadata").is_err()),
   ("missing-eof",digest(b"%PDF-1.0 synthetic no footer").is_err()),
   ("footer-outside-tail",digest(&tail).is_err()),
   ("limit-8mib",digest(&boundary).is_ok()),
   ("limit-plus-one",digest(&too_large).is_err())
  ];
  let d=tests.len();for(name,ok)in tests{if !ok{fail+=1;}println!("digest:{name}:{ok}")}
  println!("native report row checks={n}, metadata timeline={t}, metadata cases={q}, in-memory digest={d}, failed={fail}");assert_eq!(fail,0);
 }
}
fn main(){reports::run(std::path::Path::new(&std::env::args().nth(1).unwrap()));}
