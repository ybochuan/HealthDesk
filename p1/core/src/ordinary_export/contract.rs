//! Strict native-only ordinary export selection contract. No Tauri commands.
use crate::{is_id, Result, Storage, error_codes as ec};
use chrono::NaiveDate;
use serde::{Deserialize,Serialize,Deserializer,de::{self,Visitor,SeqAccess,DeserializeSeed}};
use std::{fmt,marker::PhantomData,num::NonZeroUsize,collections::HashSet};

pub(super) const MAX_ROWS:usize=50_000;
pub(super) const MAX_SCOPE:usize=4*1024*1024;
pub(super) const MAX_CONTENT:usize=16*1024*1024;

#[derive(Clone,Debug,Eq,PartialEq,Hash,Ord,PartialOrd,Serialize)]
#[serde(transparent)]
pub(super) struct Id(String);
impl Id {
 pub(super) fn of(s:&str)->Self{Self(s.into())}
 pub(super) fn as_str(&self)->&str{&self.0}
}
impl<'de> Deserialize<'de> for Id {
 fn deserialize<D:Deserializer<'de>>(d:D)->std::result::Result<Self,D::Error>{
  struct V;
  impl Visitor<'_> for V{
   type Value=Id;
   fn expecting(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{f.write_str("opaque 32-character native ID")}
   fn visit_str<E:de::Error>(self,s:&str)->std::result::Result<Id,E>{
    if !is_id(s){return Err(E::custom("invalid record ID"))} Ok(Id::of(s))
   }
  }
  d.deserialize_str(V)
 }
}
#[derive(Clone,Debug,Eq,PartialEq,Hash,Ord,PartialOrd,Serialize)]
#[serde(transparent)]
pub(super) struct Day(String);
impl Day{
 pub(super) fn as_str(&self)->&str{&self.0}
 pub(super) fn from_native(s:&str)->Result<Self>{
  if s.len()!=10||!NaiveDate::parse_from_str(s,"%Y-%m-%d").is_ok_and(|v|v.to_string()==s){return Err(ec::INPUT_INVALID)}
  Ok(Self(s.into()))
 }
}
impl<'de> Deserialize<'de> for Day {
 fn deserialize<D:Deserializer<'de>>(d:D)->std::result::Result<Self,D::Error>{
  struct V;
  impl Visitor<'_> for V{
   type Value=Day;
   fn expecting(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{f.write_str("YYYY-MM-DD")}
   fn visit_str<E:de::Error>(self,s:&str)->std::result::Result<Day,E>{
    if s.len()!=10||!NaiveDate::parse_from_str(s,"%Y-%m-%d").is_ok_and(|v|v.to_string()==s){return Err(E::custom("invalid local calendar date"))}
    Ok(Day(s.into()))
   }
  }
  d.deserialize_str(V)
 }
}
#[derive(Clone,Copy,Debug,Eq,PartialEq,Ord,PartialOrd,Hash,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub(super) enum Format{Csv,Json,Print}
#[derive(Clone,Copy,Debug,Eq,PartialEq,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub(super) enum Locale{Zh,En}
#[derive(Clone,Copy,Debug,Eq,PartialEq,Hash,Ord,PartialOrd,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub(super) enum Category{Bp,Pulse,Weight,Glucose,Temp,Labs,Plans,Sleep,Activity,Routine,Episode,Encounter,Medication,Reaction}

#[derive(Clone,Copy,Debug,Eq,PartialEq,Hash,Ord,PartialOrd,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub(super) enum OptionalField{Note,Reason,Doctor,Diagnosis,Advice,Revisit,Frequency,Adherence,Start,End,Stop}
#[derive(Clone,Debug,Eq,PartialEq,Hash,Serialize,Deserialize)]
#[serde(tag="kind",rename_all="camelCase",rename_all_fields="camelCase",deny_unknown_fields)]
pub(super) enum RowRef {
 Daily{id:Id,revision:NonZeroUsize},
 Lab{report_id:Id,index:usize,revision:NonZeroUsize},
 Follow{id:Id,revision:NonZeroUsize},
 Sleep{id:Id,revision:NonZeroUsize},
 Activity{id:Id,revision:NonZeroUsize},
 Routine{day:Day,plan_operation:Id,plan_revision:NonZeroUsize,sleep_id:Id,sleep_revision:NonZeroUsize,
  selection_operation:Option<Id>,selection_revision:Option<NonZeroUsize>},
 Episode{id:Id,revision:NonZeroUsize},
 Symptom{id:Id,revision:NonZeroUsize},
 Encounter{id:Id,revision:NonZeroUsize},
 Medication{id:Id,revision:NonZeroUsize},
 Reaction{id:Id,revision:NonZeroUsize},
}
#[derive(Clone,Debug,Eq,PartialEq,Hash)]
pub(super) enum RowKey {
 Daily(Id),Lab(Id,usize),Follow(Id),Sleep(Id),Activity(Id),Routine(Day),Episode(Id),Symptom(Id),Encounter(Id),Medication(Id),Reaction(Id),
}
impl RowRef {
 pub(super) fn key(&self)->RowKey{
  match self{
   Self::Daily{id,..}=>RowKey::Daily(id.clone()),Self::Lab{report_id,index,..}=>RowKey::Lab(report_id.clone(),*index),
   Self::Follow{id,..}=>RowKey::Follow(id.clone()),Self::Sleep{id,..}=>RowKey::Sleep(id.clone()),Self::Activity{id,..}=>RowKey::Activity(id.clone()),
   Self::Routine{day,..}=>RowKey::Routine(day.clone()),Self::Episode{id,..}=>RowKey::Episode(id.clone()),Self::Symptom{id,..}=>RowKey::Symptom(id.clone()),
   Self::Encounter{id,..}=>RowKey::Encounter(id.clone()),Self::Medication{id,..}=>RowKey::Medication(id.clone()),Self::Reaction{id,..}=>RowKey::Reaction(id.clone()),
  }
 }
 fn validate(&self)->Result<()>{
  match self{
   Self::Lab{index,..} if *index>=500=>Err(ec::INPUT_INVALID),
   Self::Routine{selection_operation,selection_revision,..} if selection_operation.is_some()!=selection_revision.is_some()=>Err(ec::INPUT_INVALID),
   _=>Ok(())
  }
 }
}
fn bounded<'de,D:Deserializer<'de>,T:Deserialize<'de>,const MAX:usize>(d:D)->std::result::Result<Vec<T>,D::Error>{
 struct Extra;
 impl<'de> DeserializeSeed<'de> for Extra{
  type Value=();
  fn deserialize<D:Deserializer<'de>>(self,_:D)->std::result::Result<(),D::Error>{Err(de::Error::custom("too many items"))}
 }
 struct V<T,const MAX:usize>(PhantomData<T>);
 impl<'de,T:Deserialize<'de>,const MAX:usize> Visitor<'de> for V<T,MAX>{
  type Value=Vec<T>;
  fn expecting(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{write!(f,"at most {MAX} items")}
  fn visit_seq<A:SeqAccess<'de>>(self,mut a:A)->std::result::Result<Vec<T>,A::Error>{
   if a.size_hint().is_some_and(|n|n>MAX){return Err(de::Error::custom("too many items"))}
   let mut rows=Vec::new();
   while rows.len()<MAX{match a.next_element()?{Some(row)=>rows.push(row),None=>return Ok(rows)}}
   a.next_element_seed(Extra)?; Ok(rows)
  }
 }
 d.deserialize_seq(V::<T,MAX>(PhantomData))
}
fn categories<'de,D:Deserializer<'de>>(d:D)->std::result::Result<Vec<Category>,D::Error>{bounded::<D,Category,14>(d)}
fn fields<'de,D:Deserializer<'de>>(d:D)->std::result::Result<Vec<OptionalField>,D::Error>{bounded::<D,OptionalField,11>(d)}
fn selected<'de,D:Deserializer<'de>>(d:D)->std::result::Result<Vec<Selected>,D::Error>{bounded::<D,Selected,MAX_ROWS>(d)}
fn question<'de,D:Deserializer<'de>>(d:D)->std::result::Result<Option<String>,D::Error>{
 struct V;
 impl Visitor<'_> for V{
  type Value=Option<String>;
  fn expecting(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{f.write_str("at most 240 characters of print-only question")}
  fn visit_str<E:de::Error>(self,s:&str)->std::result::Result<Self::Value,E>{
   if s.chars().count()>240||s.chars().any(|c|c.is_control()&&!matches!(c,'\r'|'\n'|'\t')){return Err(E::custom("invalid print question"))}
   Ok(Some(s.into()))
  }
 }
 d.deserialize_str(V)
}
fn stamp<'de,D:Deserializer<'de>>(d:D)->std::result::Result<String,D::Error>{
 struct V;
 impl Visitor<'_> for V{
  type Value=String;
  fn expecting(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{f.write_str("64-character snapshot digest")}
  fn visit_str<E:de::Error>(self,s:&str)->std::result::Result<String,E>{
   if s.len()!=64||!s.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b)){return Err(E::custom("invalid snapshot digest"))} Ok(s.into())
  }
 }
 d.deserialize_str(V)
}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub(super) struct Selected{
 #[serde(rename="ref")]
 pub(super) row_ref:RowRef,
 #[serde(deserialize_with="fields")]
 pub(super) optional_fields:Vec<OptionalField>,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub(super) struct OrdinaryExportSelectionV1{
 pub(super) schema_version:u8,
 pub(super) locale:Locale,
 pub(super) format:Format,
 pub(super) from:Day,
 pub(super) to:Day,
 #[serde(deserialize_with="categories")]
 pub(super) categories:Vec<Category>,
 #[serde(deserialize_with="selected")]
 pub(super) selected:Vec<Selected>,
 pub(super) include_member_name:bool,
 #[serde(default,skip_serializing_if="Option::is_none",deserialize_with="question")]
 pub(super) print_question:Option<String>,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct PrepareRequest{
 #[serde(deserialize_with="stamp")]
 pub(super) stamp:String,
 pub(super) selection:OrdinaryExportSelectionV1,
}
impl OrdinaryExportSelectionV1{
 pub(super) fn validate(&self)->Result<()>{
  if self.schema_version!=1||self.from>self.to||self.categories.is_empty()||self.selected.is_empty()||
   self.categories.iter().copied().collect::<HashSet<_>>().len()!=self.categories.len()||
   self.selected.len()>MAX_ROWS||(self.format==Format::Print&&self.selected.len()>10)||
   (self.format!=Format::Print&&self.print_question.is_some()){return Err(ec::INPUT_INVALID)}
  let mut seen=HashSet::new();
  for s in &self.selected{
   s.row_ref.validate()?;
   if !seen.insert(s.row_ref.key())||s.optional_fields.iter().copied().collect::<HashSet<_>>().len()!=s.optional_fields.len(){return Err(ec::INPUT_INVALID)}
  }
  if serde_json::to_vec(self).storage()?.len()>MAX_SCOPE{return Err(ec::EXPORT_TOO_LARGE)}
  Ok(())
 }
}

/// The catalog is a read-only discovery request; no caller-supplied row values.
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct CatalogRequest{
 pub(super) schema_version:u8,
 pub(super) locale:Locale,
 pub(super) from:Day,
 pub(super) to:Day,
}
impl CatalogRequest{
 pub(super) fn validate(&self)->Result<()>{
  if self.schema_version!=1||self.from>self.to{return Err(ec::INPUT_INVALID)}
  Ok(())
 }
 pub(super) fn for_selection(s:&OrdinaryExportSelectionV1)->Self{
  Self{schema_version:s.schema_version,locale:s.locale,from:s.from.clone(),to:s.to.clone()}
 }
}
#[derive(Debug,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct CommitRequest{
 pub(super) permit:Id,
 #[serde(deserialize_with="stamp")]
 pub(super) digest:String,
}
#[derive(Debug,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct CancelRequest{
 pub(super) permit:Id,
}
