#![cfg(test)]
use chrono::{DateTime, Datelike, TimeDelta, Utc};
use std::collections::{BTreeMap,HashSet};
use tz::TimeZone;
pub type Row=BTreeMap<String,String>;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Quantity<'a>{raw:Option<&'a str>,unit:Option<&'a str>}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Stamp<'a>{utc:Option<&'a str>,offset:Option<&'a str>,zone:Option<&'a str>}
#[derive(Debug,PartialEq,Eq)]
pub struct Sample<'a>{id:&'a str,time:Stamp<'a>,quantity:Quantity<'a>,quality:&'a str}
pub struct Grant{
    source:&'static str,instance:&'static str,member:&'static str,epoch:&'static str,generation:&'static str,issuer:&'static str,
    kinds:Vec<&'static str>,from:DateTime<Utc>,until:DateTime<Utc>,read:bool,self_system:bool,foreground:bool,
}
fn opt<'a>(r:&'a Row,k:&str)->Option<&'a str>{(r[k]!="-").then_some(r[k].as_str())}
fn q<'a>(r:&'a Row,v:&str,u:&str)->Quantity<'a>{Quantity{raw:opt(r,v),unit:opt(r,u)}}
impl Quantity<'_>{fn empty(self)->bool{self.raw.is_none()&&self.unit.is_none()}}
fn from_field(s:&str)->Option<&str>{(s!="-").then_some(s)}
fn instant(s:&str)->Option<DateTime<Utc>>{DateTime::parse_from_rfc3339(s).ok().map(|t|t.with_timezone(&Utc))}
fn fixture_grant(name:&str)->Grant{
    assert!(["allow","revoked","wrong_member","bp_only","delegate","background"].contains(&name));
    Grant{source:"candidate.p2",instance:"phone-A",member:if name=="wrong_member"{"member-B"}else{"member-A"},
        epoch:"1",generation:"1",issuer:"synthetic.writer",kinds:if name=="bp_only"{vec!["bp"]}else{vec!["bp","spo2","bodyfat"]},
        from:instant("2026-01-01T00:00:00Z").unwrap(),until:instant("2027-01-01T00:00:00Z").unwrap(),read:name!="revoked",self_system:name!="delegate",foreground:name!="background"}
}
fn token(s:&str)->bool{
    (1..=96).contains(&s.len())&&s.as_bytes()[0].is_ascii_alphanumeric()&&s.bytes().all(|b|b.is_ascii_alphanumeric()||b":._-".contains(&b))
}
fn zone_offset(zone:&str,t:DateTime<Utc>)->Option<i32>{
    if jiff_tzdb::VERSION!="2026f"||zone=="localtime"||zone.starts_with("right/")||zone.starts_with("posix/"){return None}
    let (orig,data)=jiff_tzdb::get(zone)?;if orig!=zone{return None}
    Some(TimeZone::from_tz_data(data).ok()?.find_local_time_type(t.timestamp()).ok()?.ut_offset())
}
impl Stamp<'_>{
    fn time(self)->Option<DateTime<Utc>>{instant(self.utc?)}
    fn proven(self)->bool{
        let Some(t)=self.time()else{return false};let Some(raw)=self.offset else{return false}; let Some(off)=raw.parse::<i32>().ok()else{return false};
        if raw!=off.to_string(){return false}
        t>=instant("0001-01-01T00:00:00Z").unwrap()&&t<=instant("9999-12-31T23:59:59.999Z").unwrap()&&
        t.timestamp_subsec_nanos()%1_000_000==0&&(-50400..=50400).contains(&off)&&off%60==0&&
        self.zone.is_none_or(|z|zone_offset(z,t)==Some(off))&&
        t.naive_utc().checked_add_signed(TimeDelta::seconds(i64::from(off))).is_some_and(|local|(1..=9999).contains(&local.year()))
    }
}
// Exact lexeme validation, no binary floating point or conversion.
fn decimal(raw:&str)->Option<(u64,&str)>{
    let (w,f)=raw.split_once('.').map_or((raw,None),|(a,b)|(a,Some(b)));
    if !(1..=9).contains(&w.len())||!w.bytes().all(|b|b.is_ascii_digit())||(w!="0"&&w.starts_with('0'))||
        f.is_some_and(|f|!(1..=9).contains(&f.len())||!f.bytes().all(|b|b.is_ascii_digit())){return None}
    Some((w.parse().ok()?,f.unwrap_or("")))
}
fn zero((w,f):(u64,&str))->bool{w==0&&f.bytes().all(|b|b==b'0')}
fn integer(s:&str)->bool{(1..=9).contains(&s.len())&&s.bytes().all(|b|b.is_ascii_digit())&&(s=="0"||!s.starts_with('0'))}

#[cfg(test)]
mod p2b;
