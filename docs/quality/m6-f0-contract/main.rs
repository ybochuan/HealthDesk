#![allow(dead_code)]
include!("native_slices.rs");
mod compatibility;
use std::{fs,collections::HashMap,path::Path};
fn lines(p:&Path)->Vec<Vec<String>> {fs::read_to_string(p).unwrap().lines().filter(|s|!s.is_empty()).map(|s|s.split('\t').map(str::to_owned).collect()).collect()}
fn bools(s:&str)->bool {s=="1"}
fn bit(b:bool)->i32 {i32::from(b)}
fn opt(s:&str)->Option<&str>{(s!="_").then_some(s)}
fn val(s: &str)->i32{s.parse().unwrap()}
fn main(){
 let a:Vec<String>=std::env::args().collect();let dir=Path::new(&a[2]);
 let abs=lines(&dir.join("time.tsv"));let walls=lines(&dir.join("wall.tsv"));
 if a[1]=="native" {
  let(mut n,mut errors)=(0,0);
  for x in &abs {
   let zone=opt(&x[3]).unwrap_or("");let off=val(&x[4]);
   let med=medication::admitted(&x[1],&x[2],zone,off,&x[5]);let symptom=episode::admitted(&x[1],&x[2],zone,off,&x[5]);
   println!("ABS\t{}\t{}\t{}",x[0],bit(med),bit(symptom));
   n+=2;if med!=bools(&x[7]){errors+=1;eprintln!("RUST medication mismatch {}",x[0])};if symptom!=bools(&x[7]){errors+=1;eprintln!("RUST symptom mismatch {}",x[0])}
  }
  for x in &walls {
    let ok=lifestyle::admitted(&x[1],&x[2],&x[3],opt(&x[4]),&x[5]);
    println!("WALL\t{}\t{}",x[0],bit(ok));n+=1;if ok!=bools(&x[7]){errors+=1;eprintln!("RUST wall mismatch {}",x[0])}
  }
  let c1=medication::cas(1);let c2=medication::cas(2);
  println!("CAS\tper-record\t{}\nCAS\tjournal-wide\t{}",bit(c1.is_ok()),bit(c2.is_ok()));
  n+=2;if !c1.is_ok(){errors+=1};if c2!=Err(error_codes::RECORD_REVISION_CONFLICT){errors+=1};
  for (total,active,wanted) in [(100,100,true),(100,1,true),(101,100,false),(101,1,false)] {
    let actual=alerts::admitted(total,active);
    println!("QUOTA\t{total}:{active}\t{}",bit(actual));n+=1;if wanted!=actual{errors+=1}
  }
  eprintln!("RUST ACTUAL selected source assertions={} failed={errors}",n);
  assert_eq!(errors,0);return;
 }
 let native=|p:&Path|->HashMap<(String,String),bool>{
   lines(p).into_iter().filter(|x|x[0]=="ABS"||x[0]=="WALL").map(|x|((x[0].clone(),x[1].clone()),bools(&x[2]))).collect()
 };
 let d=native(Path::new(&a[3]));let k=native(Path::new(&a[4]));
 let(mut n,mut failed)=(0,0);
 let mut check=|name:&str,actual:&str,expected:&str|{
   n+=1;if actual!=expected{failed+=1;eprintln!("FAIL {name}: expected {expected}, got {actual}")}else{println!("{name}\t{actual}");}
 };
 for x in &abs {
   let raw=x[1..6].join("|");let evidence=bools(&x[6]);let known=x[3]!="_";
   let rust=d[&("ABS".into(),x[0].clone())];let kt=k[&("ABS".into(),x[0].clone())];
   let md=compatibility::admission(kt,rust,evidence,known,false,&raw);
   let dm=compatibility::admission(rust,kt,evidence,known,false,&raw);
   let expected=|s:&str| if s=="DENIED" {"DENIED".to_owned()}else{format!("{s}|{raw}")};
   check(&format!("M2D:{}",x[0]),&md,&expected(&x[9]));
   check(&format!("D2M:{}",x[0]),&dm,&expected(&x[10]));
 }
 for x in &walls{
   check(&format!("WALL_RULE:{}",x[0]),&bit(k[&("WALL".into(),x[0].clone())]).to_string(),&x[7]);
   let raw=x[2..5].join("|"); // wall-local source raw day/minute/value; deliberately no zone/UTC.
   let out=compatibility::admission(d[&("WALL".into(),x[0].clone())],k[&("WALL".into(),x[0].clone())],bools(&x[6]),false,true,&raw);
   let wanted=if x[8]=="DENIED"{"DENIED".into()}else{format!("{}|{raw}",x[8])};
   check(&format!("WALL:{}",x[0]),&out,&wanted)
 }
 for x in lines(&dir.join("map.tsv")){
   let actual=compatibility::target_cas(&x[1],x[2].parse().unwrap(),x[3].parse().unwrap(),val(&x[4]),val(&x[5]),val(&x[6]),val(&x[7]),&x[8],&x[9]);
   check(&format!("CAS:{}",x[0]),&actual,&x[10]);
 }
 for x in lines(&dir.join("quota.tsv")) {
  check(&format!("QUOTA:{}",x[0]),&compatibility::plan_capacity(val(&x[1]),val(&x[2])),&x[3])
 }
 eprintln!("RUST F0 candidate assertions={n} failed={failed}");assert_eq!(failed,0);
}
