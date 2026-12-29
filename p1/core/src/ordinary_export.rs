//! Native ordinary export discovery, selection, confirmation and publication.
//! All 14 categories are reconstructed from the current verified Vault; the
//! renderer cannot provide any output cell, source label or destination path.
use crate::{Accounts,MemberAuthority,Session,Result,Storage,error_codes as ec};
use std::time::{Duration,Instant};
use sha2::{Digest,Sha256};
use serde::Serialize;
use std::{collections::{HashMap,HashSet,BTreeMap},num::NonZeroUsize,io::Write};
use zeroize::Zeroizing;

mod contract;
pub use contract::{CatalogRequest,PrepareRequest,CommitRequest,CancelRequest};
use contract::*;
mod labels;
mod temporal;
mod clinical;

#[derive(Clone,Serialize)]
pub(super) struct MemberName{
 pub(super) display:String,
 pub(super) revision:u32,
}
pub(super) struct Projection{
 pub(super) headers:Vec<String>,
 pub(super) rows:Vec<Vec<String>>,
 pub(super) row_meta:Vec<RowMeta>,
 pub(super) bytes:Zeroizing<Vec<u8>>,
 pub(super) digest:String,
 pub(super) selected_count:usize,
 pub(super) omitted_count:usize,
}
#[derive(Clone,Serialize)]
#[serde(rename_all="camelCase")]
struct Fact{
 row_ref:RowRef,category:Category,date:String,time:String,zone:String,offset:Option<i32>,
 metric:String,value:String,unit:String,context:String,source:String,
 optional:Vec<(OptionalField,String)>,links:Vec<String>,link_id:String,
}
fn revision(n:usize)->Result<NonZeroUsize>{NonZeroUsize::new(n).ok_or(ec::RECORD_REVISION_CONFLICT)}
fn field(kind:OptionalField,raw:&str)->Vec<(OptionalField,String)>{if raw.is_empty(){vec![]}else{vec![(kind,raw.into())]}}
fn category(s:&str)->Result<Category>{
 match s{"bp"=>Ok(Category::Bp),"pulse"=>Ok(Category::Pulse),"weight"=>Ok(Category::Weight),"glucose"=>Ok(Category::Glucose),"temp"=>Ok(Category::Temp),_=>Err(ec::INPUT_INVALID)}
}
fn measurement_link(raw:&str)->String{
 if raw.contains(':'){format!("lab:{raw}")}else{format!("daily:{raw}")}
}
fn catalog(session:&Session,s:&CatalogRequest)->Result<Vec<Fact>>{
 let locale=s.locale;
 let mut rows=Vec::new();
 let edits:HashMap<_,_>=session.changes.iter().map(|e|(e.edit.row.id.as_str(),&e.edit)).collect();
 for original in &session.entries{
  let edit=edits.get(original.id.as_str()).copied();
  if edit.is_some_and(|e|e.action=="voidResult"){continue}
  let e=edit.map(|e|&e.row).unwrap_or(original);
  let version=edit.map_or(1,|e|e.expected+1);
  let cat=category(&e.kind)?;
  let (label,unit)=locale.metric(cat);
  rows.push(Fact{row_ref:RowRef::Daily{id:Id::of(&e.id),revision:revision(version)?},category:cat,
   date:e.date.clone(),time:e.time.clone(),zone:e.zone.clone(),offset:Some(e.offset),
   metric:label.into(),value:e.values.join(" / "),unit:unit.into(),context:locale.context(&e.context).into(),
   source:e.source.as_deref().and_then(|s|s.split_once(" · ").map(|(source,_)|source)).unwrap_or(locale.text("手动记录","Manual entry")).into(),
   optional:field(OptionalField::Note,&e.note),links:vec![],link_id:format!("daily:{}@{}",e.id,version)});
 }
 for (i,report) in session.reports.iter().enumerate(){
  for d in &report.decisions{
   let Some((version,false,row))=report.result(d.index) else{continue};
   rows.push(Fact{row_ref:RowRef::Lab{report_id:Id::of(&report.id),index:d.index,revision:revision(version)?},category:Category::Labs,
    date:row.date.clone(),time:String::new(),zone:String::new(),offset:None,metric:row.metric.clone(),value:row.value.clone(),
    unit:row.unit.clone(),context:row.context.clone(),source:format!("PDF {} · {}{} #{}",i+1,locale.text("第","p."),row.page,d.index+1),
    optional:vec![],links:vec![],link_id:format!("lab:{}:{}@{}",report.id,d.index,version)});
  }
 }
 rows.extend(temporal::activity_facts(session,locale)?);
 rows.extend(clinical::episode_facts(session,s)?);
 rows.extend(temporal::sleep_and_routine_facts(session,locale)?);
 // Follow-up state uses current ordinary daily/confirmed report revisions, not
 // whether those readings happen to be selected in the current output.
 let active:HashSet<_>=rows.iter().map(|r|r.link_id.as_str()).collect();
 struct Plan<'a>{id:&'a str,due:&'a str,reason:&'a str,source:&'a str,result:&'a str,state:&'static str,version:usize}
 let mut plans:Vec<Plan<'_>>=Vec::new();
 let mut positions=HashMap::new();
 for e in &session.follows{
  let c=&e.edit;
  if c.action=="create"{
   positions.insert(c.plan.as_str(),plans.len());
   plans.push(Plan{id:&c.plan,due:&c.due,reason:&c.reason,source:&c.link,result:"",state:"open",version:1});
   continue
  }
  let p=plans.get_mut(*positions.get(c.plan.as_str()).ok_or(ec::RECORD_STATE_CONFLICT)?).ok_or(ec::RECORD_STATE_CONFLICT)?;
  p.version=c.expected+1;
  match c.action.as_str(){
   "postpone"=>p.due=&c.due,
   "finish"=>{p.result=&c.link;p.state=if active.contains(measurement_link(&c.link).as_str()){"finish"}else{"review"}},
   "dismiss"=>p.state="dismiss",
   "restore"=>{p.state="open";p.result=""},
   _=>return Err(ec::INPUT_INVALID)
  }
 }
 fn rank(s:&str)->u8{match s{"review"=>0,"open"=>1,"finish"=>2,_=>3}}
 plans.sort_by(|a,b|rank(a.state).cmp(&rank(b.state)).then_with(||a.due.cmp(b.due)));
 let follows=plans.into_iter().map(|p|Ok(Fact{row_ref:RowRef::Follow{id:Id::of(p.id),revision:revision(p.version)?},category:Category::Plans,
  date:p.due.into(),time:String::new(),zone:String::new(),offset:None,metric:locale.text("复查计划","Follow-ups").into(),value:locale.follow_state(p.state).into(),
  unit:String::new(),context:locale.text("截止日期","Due date").into(),source:locale.text("复查计划","Follow-up").into(),
  optional:field(OptionalField::Reason,p.reason),links:[p.source,p.result].into_iter().filter(|s|!s.is_empty()).map(measurement_link).collect(),link_id:format!("plan:{}",p.id)
 })).collect::<Result<Vec<_>>>()?;
 rows.extend(follows);
 clinical::encounter_and_medication_facts(session,&mut rows,s)?;
 // Match newestReading: recorded local day first, real time within the day,
 // known instants before unlocated/time-only rows; stable order for ties.
 fn minute(f:&Fact)->Option<i32>{
  let offset=f.offset?;
  let t=chrono::NaiveTime::parse_from_str(&f.time,"%H:%M").ok()?;
  use chrono::Timelike;
  Some(t.hour() as i32*60+t.minute() as i32-offset)
 }
 rows.sort_by(|a,b|b.date.cmp(&a.date).then_with(||match (minute(a),minute(b)){
  (Some(x),Some(y))=>y.cmp(&x),(Some(_),None)=>std::cmp::Ordering::Less,(None,Some(_))=>std::cmp::Ordering::Greater,(None,None)=>b.time.cmp(&a.time)
 }));
 Ok(rows)
}
#[cfg(all(test, feature = "sport-workbench-candidate"))]
fn bind_sport_sources(snapshot:&crate::ExportSnapshot,mut facts:Vec<Fact>)->Vec<Fact>{
 for f in &mut facts{
  if let RowRef::Activity{id,..}=&f.row_ref{
   if let Some((format,_,_))=snapshot.sport_heads.get(id.as_str()){
    f.source=format.clone();
   }
  }
 }
 facts
}
fn scoped(f:&Fact,s:&OrdinaryExportSelectionV1)->bool{
 s.categories.contains(&f.category)&&f.date.as_str()>=s.from.as_str()&&f.date.as_str()<=s.to.as_str()
}
fn project(snapshot:crate::ExportSnapshot, req:&PrepareRequest,name:Option<MemberName>)->Result<Projection>{
 let s=&req.selection;
 s.validate()?;
 if req.stamp!=snapshot.stamp{return Err(ec::EXPORT_CONFIRMATION_EXPIRED)}
 if s.include_member_name!=name.is_some(){return Err(ec::SESSION_LOCKED)}
 let facts=catalog(&snapshot.session,&CatalogRequest::for_selection(s))?;
 #[cfg(all(test, feature = "sport-workbench-candidate"))]
 let facts=bind_sport_sources(&snapshot,facts);
 let catalog:HashMap<_,_>=facts.iter().map(|f|(f.row_ref.key(),f)).collect();
 let mut selected:HashMap<_,_>=HashMap::new();
 for x in &s.selected{
  let key=x.row_ref.key();
  let f=catalog.get(&key).ok_or(ec::RECORD_STATE_CONFLICT)?;
  if f.row_ref!=x.row_ref{return Err(ec::RECORD_REVISION_CONFLICT)}
  if !scoped(f,s)||x.optional_fields.iter().any(|k|!f.optional.iter().any(|(field,_)|field==k)){return Err(ec::INPUT_INVALID)}
  selected.insert(key,x);
 }
 let eligible=facts.iter().filter(|f|scoped(f,s)).count();
 let chosen:Vec<_>=facts.iter().filter(|f|selected.contains_key(&f.row_ref.key())).collect();
 if chosen.len()!=selected.len(){return Err(ec::RECORD_STATE_CONFLICT)}
 let refs:HashMap<_,_>=chosen.iter().enumerate().map(|(i,f)|(f.link_id.as_str(),format!("#{}",i+1))).collect();
 let headers=s.locale.headers(name.is_some());
 let mut size=headers.iter().map(String::len).sum::<usize>();
 let mut rows=Vec::with_capacity(chosen.len());
 let row_meta=chosen.iter().map(|f|RowMeta{category:f.category,offset:f.offset}).collect::<Vec<_>>();
 let mut canonical=s.clone();
 canonical.categories.sort();
 canonical.selected.clear();
 for (i,f) in chosen.iter().enumerate(){
  let mut x=(**selected.get(&f.row_ref.key()).ok_or(ec::INPUT_INVALID)?).clone();
  x.optional_fields.sort();
  let notes=f.optional.iter().filter(|(field,_)|x.optional_fields.contains(field)).map(|(_,text)|text.as_str()).collect::<Vec<_>>().join("\n");
  let related=f.links.iter().filter_map(|l|refs.get(l.as_str()).map(String::as_str)).collect::<Vec<_>>().join(if matches!(f.category,Category::Encounter|Category::Medication|Category::Reaction){" · "}else{" → "});
  let mut row=vec![format!("#{}",i+1),f.date.clone(),f.time.clone(),f.zone.clone(),f.metric.clone(),f.value.clone(),f.unit.clone(),f.context.clone(),f.source.clone(),related,notes];
  if let Some(n)=&name{row.push(n.display.clone())}
  size=size.checked_add(row.iter().map(String::len).sum::<usize>()).ok_or(ec::EXPORT_TOO_LARGE)?;
  if size>MAX_CONTENT{return Err(ec::EXPORT_TOO_LARGE)}
  rows.push(row);
  canonical.selected.push(x);
 }
 let bytes=encode(s.format,&headers,&rows)?;
 // Hash the actual output plus native canonical selection, source stamp and
 // (only when chosen) account-provided member name/revision; no caller cells.
 let payload_digest=hex(Sha256::digest(&*bytes));
 let mut d=DigestWriter(Sha256::new());
 serde_json::to_writer(&mut d,&(1u8,&snapshot.stamp,&canonical,&name,&headers,&rows,&row_meta,chosen.len(),eligible-chosen.len(),payload_digest)).storage()?;
 let digest=hex(d.0.finalize());
 Ok(Projection{headers,rows,row_meta,bytes,digest,selected_count:chosen.len(),omitted_count:eligible-chosen.len()})
}
fn hex(b:impl AsRef<[u8]>)->String{b.as_ref().iter().map(|v|format!("{v:02x}")).collect()}
struct DigestWriter(Sha256);
impl Write for DigestWriter{
 fn write(&mut self,b:&[u8])->std::io::Result<usize>{self.0.update(b);Ok(b.len())}
 fn flush(&mut self)->std::io::Result<()>{Ok(())}
}
struct BoundedBytes{bytes:Zeroizing<Vec<u8>>,exceeded:bool}
impl Write for BoundedBytes{
 fn write(&mut self,b:&[u8])->std::io::Result<usize>{
  if b.len()>MAX_CONTENT-self.bytes.len(){self.exceeded=true;return Err(std::io::Error::other("ordinary export capacity"))}
  self.bytes.extend_from_slice(b);Ok(b.len())
 }
 fn flush(&mut self)->std::io::Result<()>{Ok(())}
}
fn encode(format:Format,headers:&[String],rows:&[Vec<String>])->Result<Zeroizing<Vec<u8>>>{
 let mut out=BoundedBytes{bytes:Zeroizing::new(Vec::new()),exceeded:false};
 if format==Format::Print{return Ok(out.bytes)}
 if format==Format::Json{
  let records:Vec<_>=rows.iter().map(|r|headers.iter().zip(r).collect::<BTreeMap<_,_>>()).collect();
  #[derive(Serialize)]
  struct Output<'a>{records:Vec<BTreeMap<&'a String,&'a String>>,schema:&'static str}
  let result=serde_json::to_writer_pretty(&mut out,&Output{records,schema:"HealthDesk/1"});
  if out.exceeded{return Err(ec::EXPORT_TOO_LARGE)}
  result.storage()?;
 }else{
  let written=(||->std::io::Result<()>{
   out.write_all("\u{feff}".as_bytes())?;
   for row in std::iter::once(headers).chain(rows.iter().map(Vec::as_slice)){
    for (i,value) in row.iter().enumerate(){
     if i>0{out.write_all(b",")?}
     out.write_all(crate::export::csv_cell(value).as_bytes())?;
    }
    out.write_all(b"\r\n")?;
   }
   Ok(())
  })();
  if out.exceeded{return Err(ec::EXPORT_TOO_LARGE)}
  written.storage()?;
 }
 Ok(out.bytes)
}
/// Row attributes used only to render the frozen, native print comparisons.
#[derive(Clone,Serialize)]
#[serde(rename_all="camelCase")]
pub(super) struct RowMeta{
 category:Category,
 offset:Option<i32>,
}
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct OrdinaryExportCatalog{
 schema_version:u8,
 pub(super) stamp:String,
 rows:Vec<Fact>,
}
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct OrdinaryExportPreview{
 schema_version:u8,
 pub(crate) permit:String,
 pub(crate) digest:String,
 pub(crate) headers:Vec<String>,
 pub(crate) rows:Vec<Vec<String>>,
 row_meta:Vec<RowMeta>,
 format:Format,
 member_name:Option<String>,
 print_question:Option<String>,
 selected_count:usize,
 omitted_count:usize,
}
/// Owned by the currently open Vault only; never serialized. MemberAuthority
/// includes the account, actor, member, epoch, token and original native guard.
pub(super) struct Permit{
 nonce:String,
 request:PrepareRequest,
 digest:String,
 created:Instant,
 authority:MemberAuthority,
}
fn project_for_authority(a:&mut Accounts,token:&str,request:&PrepareRequest,authority:&MemberAuthority)->Result<Projection>{
 request.selection.validate()?;
 a.revalidate_member(authority)?;
 let name=if request.selection.include_member_name{Some(a.ordinary_export_member_name(token)?)}else{None};
 let snapshot=a.current()?.export_snapshot(token)?;
 let p=project(snapshot,request,name)?;
 a.revalidate_member(authority)?;
 Ok(p)
}
#[cfg(test)]
fn project_for_account(a:&mut Accounts,token:&str,request:&PrepareRequest)->Result<Projection>{
 let authority=a.capture_member(token)?;
 project_for_authority(a,token,request,&authority)
}
/// Count the true serialized catalog size without retaining a second plaintext
/// copy. Narrow the range explicitly on capacity errors; never truncate rows.
struct CatalogLimit(usize);
impl Write for CatalogLimit{
 fn write(&mut self,b:&[u8])->std::io::Result<usize>{
  self.0=self.0.checked_add(b.len()).ok_or_else(||std::io::Error::other("ordinary catalog capacity"))?;
  if self.0>32*1024*1024{return Err(std::io::Error::other("ordinary catalog capacity"))}
  Ok(b.len())
 }
 fn flush(&mut self)->std::io::Result<()>{Ok(())}
}
impl Accounts{
 pub fn ordinary_export_catalog(&mut self,token:&str,request:&CatalogRequest)->Result<OrdinaryExportCatalog>{
  request.validate()?;
  let authority=self.capture_member(token)?;
  let snapshot=self.current()?.export_snapshot(token)?;
  let rows=catalog(&snapshot.session,request)?.into_iter().filter(|f|f.date.as_str()>=request.from.as_str()&&f.date.as_str()<=request.to.as_str()).collect::<Vec<_>>();
  #[cfg(all(test, feature = "sport-workbench-candidate"))]
  let rows=bind_sport_sources(&snapshot,rows);
  if rows.len()>MAX_ROWS{return Err(ec::EXPORT_TOO_LARGE)}
  let result=OrdinaryExportCatalog{schema_version:1,stamp:snapshot.stamp,rows};
  serde_json::to_writer(CatalogLimit(0),&result).map_err(|_|ec::EXPORT_TOO_LARGE)?;
  self.revalidate_member(&authority)?;
  Ok(result)
 }
 pub fn prepare_ordinary_export(&mut self,token:&str,request:&PrepareRequest)->Result<OrdinaryExportPreview>{
  let authority=self.capture_member(token)?;
  // A new authenticated attempt supersedes any preceding preview in this
  // open member. Invalid tokens never access the actual current permit.
  self.current()?.checked(token)?.permit=None;
  let p=project_for_authority(self,token,request,&authority)?;
  let nonce=crate::id()?;
  let choice=&request.selection;
  let member_name=if choice.include_member_name{p.rows.first().and_then(|r|r.last()).cloned()}else{None};
  let preview=OrdinaryExportPreview{schema_version:1,permit:nonce.clone(),digest:p.digest.clone(),headers:p.headers,rows:p.rows,
   row_meta:p.row_meta,format:choice.format,member_name,print_question:choice.print_question.clone(),
   selected_count:p.selected_count,omitted_count:p.omitted_count};
  self.revalidate_member(&authority)?;
  self.current()?.checked(token)?.permit=Some(Permit{nonce,request:request.clone(),digest:p.digest,created:Instant::now(),authority});
  Ok(preview)
 }
 pub fn cancel_ordinary_export(&mut self,token:&str,request:&CancelRequest)->Result<bool>{
  self.validate_member(token)?;
  let active=self.current()?.checked(token)?;
  if !active.permit.as_ref().is_some_and(|p|p.nonce==request.permit.as_str()){return Ok(false)}
  active.permit=None;
  Ok(true)
 }
 pub fn commit_ordinary_export(&mut self,token:&str,request:&CommitRequest)->Result<String>{
  self.commit_ordinary_export_guarded(token,request,||false)
 }
 pub(crate) fn commit_ordinary_export_guarded(&mut self,token:&str,request:&CommitRequest,interrupted:impl Fn()->bool)->Result<String>{
  let current=self.capture_member(token)?;
  let active=self.current()?.checked(token)?;
  // A stale nonce (including a late cancel/commit) cannot consume a newer ticket.
  if !active.permit.as_ref().is_some_and(|p|p.nonce==request.permit.as_str()){return Err(ec::EXPORT_CONFIRMATION_EXPIRED)}
  let permit=active.permit.take().ok_or(ec::EXPORT_CONFIRMATION_EXPIRED)?;
  if permit.created.elapsed()>=Duration::from_secs(120)||permit.digest!=request.digest{return Err(ec::EXPORT_CONFIRMATION_EXPIRED)}
  self.revalidate_member(&permit.authority)?;
  let p=project_for_authority(self,token,&permit.request,&permit.authority)?;
  if p.digest!=permit.digest{return Err(ec::EXPORT_CONFIRMATION_EXPIRED)}
  self.revalidate_member(&current)?;
  self.revalidate_member(&permit.authority)?;
  if permit.created.elapsed()>=Duration::from_secs(120){return Err(ec::EXPORT_CONFIRMATION_EXPIRED)}
  if permit.request.selection.format==Format::Print{
   if interrupted(){return Err(ec::SESSION_LOCKED)}
   return Ok(String::new())
  }
  let extension=match permit.request.selection.format{Format::Csv=>"csv",Format::Json=>"json",Format::Print=>return Err(ec::INPUT_INVALID)};
  let guard=self.current()?.operation_guard(token)?;
  self.current()?.write_guarded_export(token,&guard,extension,&p.bytes,||{
   current.check().is_err()||permit.authority.check().is_err()||interrupted()||permit.created.elapsed()>=Duration::from_secs(120)
  }).map_err(|code|if code==ec::SESSION_LOCKED && current.check().is_ok() && permit.created.elapsed()>=Duration::from_secs(120){ec::EXPORT_CONFIRMATION_EXPIRED}else{code})
 }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod temporal_tests;

#[cfg(test)]
mod clinical_tests;

#[cfg(test)]
mod publication_tests;
