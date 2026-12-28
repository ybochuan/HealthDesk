use chrono::{DateTime, Datelike, NaiveDate, NaiveDateTime, NaiveTime, TimeDelta, Utc};
use std::collections::BTreeMap;
use tz::TimeZone;
pub type Row = BTreeMap<String,String>;
const MAX: i64 = 9_007_199_254_740_991;
const KEY: [&str;6] = ["source","instance","issuer","id","member","kind"];
const FACT: [&str;18] = ["client","rev","kind","op","raw","unit","start","offset","zone","end","end_offset","end_zone","day","stages","quality","source","issuer","id"];
fn opt<'a>(r: &'a Row,k:&str)->Option<&'a str> { (r[k]!="-").then_some(r[k].as_str()) }
fn token(s:&str)->bool {
    (1..=96).contains(&s.len()) && s.as_bytes()[0].is_ascii_alphanumeric() &&
        s.bytes().all(|b| b.is_ascii_alphanumeric() || b":._-".contains(&b))
}
fn rev(r:&Row)->Option<i64> { opt(r,"rev")?.parse().ok().filter(|x| (1..=MAX).contains(x)) }
fn relation(r:&Row,p:Option<&Row>)->&'static str {
    let Some(p)=p else {return "NEW"};
    if KEY.iter().any(|k|r[*k]!=p[*k]) {return "DISTINCT"}
    if FACT.iter().all(|k|r[*k]==p[*k]) {return "REPLAY"}
    if r["client"]!=p["client"] || opt(r,"client").is_none() {return "CONFLICT"}
    let (Some(old),Some(new))=(rev(p),rev(r)) else {return "CONFLICT"};
    if new<old {return "STALE"}
    if new==old || p["op"]=="delete" {return "CONFLICT"}
    "ADVANCE"
}
fn instant(s:&str)->Option<DateTime<Utc>> { DateTime::parse_from_rfc3339(s).ok().map(|t|t.with_timezone(&Utc)) }
pub struct Grant {
    source:&'static str,instance:&'static str,member:&'static str,epoch:&'static str,
    from:DateTime<Utc>,until:DateTime<Utc>,read:bool,exchange:bool,
    issuers:[&'static str;2],generation:&'static str,metrics:Vec<&'static str>,
}
// This helper is restricted to synthetic fixture context, not production authority.
pub fn fixture_grant(name:&str)->Grant {
    assert!(["allow","allow_B","read_only","revoked","wrong_member","wrong_source","wrong_epoch","weight_only"].contains(&name));
    Grant {source:if name=="wrong_source" {"candidate.unrelated"} else {"candidate.hc"},
        instance:if name=="allow_B" {"phone-B"} else {"phone-A"},member:if name=="wrong_member" {"member-B"} else {"member-A"},
        epoch:if name=="wrong_epoch" {"2"}else{"1"},
        from:instant("2026-01-01T00:00:00Z").unwrap(),until:instant("2027-01-01T00:00:00Z").unwrap(),
        read:name!="revoked",exchange:name!="revoked"&&name!="read_only",issuers:["synthetic.writer","synthetic.other"],generation:"1",
        metrics:if name=="weight_only"{vec!["weight"]}else{vec!["weight","sleep_session","daily_steps","pulse"]}}
}
struct TimeEvidence<'a>{instant:Option<DateTime<Utc>>,offset:Option<i32>,zone:Option<&'a str>,wire:bool}
impl TimeEvidence<'_>{
    fn local(&self)->Option<NaiveDateTime>{
        if !self.wire{return None}
        self.instant?.naive_utc().checked_add_signed(TimeDelta::seconds(i64::from(self.offset?)))
    }
}
fn zone_offset(zone:&str, t:DateTime<Utc>)->Option<i32>{
    if jiff_tzdb::VERSION!="2026f" || zone=="localtime" || zone.starts_with("right/") || zone.starts_with("posix/") {return None}
    let (original,tzif)=jiff_tzdb::get(zone)?;
    if original!=zone{return None}
    let tz=TimeZone::from_tz_data(tzif).ok()?;
    Some(tz.find_local_time_type(t.timestamp()).ok()?.ut_offset())
}
fn time<'a>(r:&'a Row,a:&str,o:&str,z:&str)->TimeEvidence<'a>{
    let t=instant(&r[a]); let raw_offset=opt(r,o); let offset=raw_offset.and_then(|x|x.parse::<i32>().ok()); let zone=opt(r,z);
    let wire=t.is_some_and(|t| (1..=9999).contains(&t.year()) && t.timestamp_subsec_nanos()%1_000_000==0
        && (raw_offset.is_none()||offset.is_some_and(|off|(-50400..=50400).contains(&off)&&off%60==0))
        && zone.is_none_or(|name|offset.is_some()&&zone_offset(name,t)==offset)
        && offset.is_none_or(|off|t.naive_utc().checked_add_signed(TimeDelta::seconds(i64::from(off)))
            .is_some_and(|local|(1..=9999).contains(&local.year()))));
    TimeEvidence{instant:t,offset,zone,wire}
}
fn decimal(raw:&str)->bool{
    let (whole,fraction)=raw.split_once('.').map_or((raw,None),|(a,b)|(a,Some(b)));
    (1..=9).contains(&whole.len())&&whole.bytes().all(|b|b.is_ascii_digit())&&(whole=="0"||!whole.starts_with('0'))
        && fraction.is_none_or(|f|(1..=9).contains(&f.len())&&f.bytes().all(|b|b.is_ascii_digit()))
}
fn weight(raw:&str,unit:&str)->Option<String>{
    if !decimal(raw)||!["g","kg"].contains(&unit){return None}
    if unit=="kg"{return Some(raw.into())}
    let (whole,frac)=raw.split_once('.').unwrap_or((raw,""));
    let digits=format!("{whole}{frac}");
    let scale=frac.len()+3;
    let mut padded=digits;
    while padded.len()<=scale{padded.insert(0,'0')}
    let (a,b)=padded.split_at(padded.len()-scale);
    let prefix=a.trim_start_matches('0');
    Some(format!("{}.{}",if prefix.is_empty(){"0"}else{prefix},b))
}
fn positive_weight(s:&str)->bool{
    let (w,f)=s.split_once('.').unwrap_or((s,""));
    let n=w.parse::<u64>().ok();
    n.is_some_and(|x| (x>0||f.bytes().any(|b|b!=b'0'))&&(x<1000||(x==1000&&f.bytes().all(|b|b==b'0'))))
}
fn count(raw:&str)->Option<i64>{
    if raw.is_empty()||raw.len()>16||!raw.bytes().all(|b|b.is_ascii_digit())||(raw!="0"&&raw.starts_with('0')){return None}
    raw.parse::<i64>().ok().filter(|n|(0..=MAX).contains(n))
}
fn stages(raw:&str,a:DateTime<Utc>,b:DateTime<Utc>)->bool{
    if raw=="-"{return true}
    let parts:Vec<_>=raw.split(';').collect();
    if parts.len()>256{return false}
    let mut cursor=a;
    for part in parts{
        let v:Vec<_>=part.split(',').collect();
        if v.len()!=3||!["awake","light","deep","rem","unknown"].contains(&v[0]){return false}
        let (Some(s),Some(e))=(instant(v[1]),instant(v[2]))else{return false};
        if s<cursor||s>=e||e>b||s.timestamp_subsec_nanos()%1_000_000!=0||e.timestamp_subsec_nanos()%1_000_000!=0{return false}
        cursor=e;
    }
    true
}
fn result(local:&str,wire:bool,candidate:bool,normalized:&str,rel:&str)->String{
    format!("{local}|{wire}|{candidate}|false|{normalized}|{rel}")
}
// Pure, read-only eligibility; no account/role authority, wire serializer, or data write.
pub fn evaluate(r:&Row,p:Option<&Row>,g:&Grant)->String{
    // Reject before accessing any previous record or exposing its relationship.
    let deny=||result("DENIED",false,false,"-","REDACTED");
    if !g.read||r["source"]!="candidate.hc"||r["source"]!=g.source||r["instance"]!=g.instance||r["member"]!=g.member||r["epoch"]!=g.epoch||!g.issuers.contains(&r["issuer"].as_str())||r["generation"]!=g.generation||!g.metrics.contains(&r["kind"].as_str()){return deny()}
    let start=time(r,"start","offset","zone");let end=time(r,"end","end_offset","end_zone");
    let Some(a)=start.instant else{return deny()};
    let b=end.instant;
    let needs_end=["sleep_session","daily_steps"].contains(&r["kind"].as_str())||opt(r,"end").is_some();
    if a<g.from||a>=g.until||(needs_end&&b.is_none())||b.is_some_and(|b|b<=a||b>g.until)||
        !["upsert","delete"].contains(&r["op"].as_str()){return deny()}
    let rel=relation(r,p);
    let identity=["source","instance","issuer","id"].iter().all(|k|token(&r[*k]));
    let reliable=rev(r).is_some()&&opt(r,"client").is_some_and(token);
    let rev_shape=opt(r,"rev").is_none()||rev(r).is_some();
    if r["op"]=="delete"{
        let ok=rel=="ADVANCE"&&reliable&&identity&&r["quality"]=="verified";
        return result(if ok{"TOMBSTONE"}else if ["REPLAY","STALE"].contains(&rel){"SKIP"}else{"REVIEW"},false,false,"-",rel);
    }
    if r["kind"]=="daily_steps"&&r["quality"]=="no_record"{return result(if opt(r,"raw").is_none(){"SKIP"}else{"REVIEW"},false,false,"-",rel)}
    if r["kind"]=="daily_steps"&&r["quality"]=="gap"{return result("REVIEW",false,false,"-",rel)}
    let mut wire=identity&&rev_shape&&start.wire;
    let mut local=identity&&reliable&&start.local().is_some()&&r["quality"]=="verified";
    let mut normalized="-".to_owned();
    match r["kind"].as_str(){
        "weight"=>{
            let value=opt(r,"raw");
            let valid_unit=["kg","g"].contains(&r["unit"].as_str());
            let amount=value.and_then(|v|weight(v,&r["unit"]));
            if let Some(v)=&amount{normalized=v.clone()}
            wire &= valid_unit&&(value.is_none()||amount.is_some());
            local &= amount.as_deref().is_some_and(positive_weight);
        },
        "sleep_session"=>{
            if let Some(b)=b.filter(|b|*b>a&&a.timestamp_subsec_nanos()%1_000_000==0&&b.timestamp_subsec_nanos()%1_000_000==0){normalized=(b-a).num_milliseconds().to_string()}
            let valid=b.is_some_and(|b|b>a&&end.wire&&stages(&r["stages"],a,b));
            wire &=valid;
            local &=valid&&end.local().is_some();
        },
        "daily_steps"=>{
            let raw=opt(r,"raw");let value=raw.and_then(count);
            if let Some(v)=value{normalized=v.to_string()}
            let day=NaiveDate::parse_from_str(&r["day"],"%Y-%m-%d").ok();
            let closed=match (day,start.local(),end.local(),b){
                (Some(day),Some(x),Some(y),Some(b))=>b>a&&start.zone.is_some()&&start.zone==end.zone&&
                    x.date()==day&&day.succ_opt()==Some(y.date())&&x.time()==NaiveTime::MIN&&y.time()==NaiveTime::MIN,
                _=>false
            };
            wire &=closed&&end.wire&&r["unit"]=="count"&&(raw.is_none()||value.is_some())&&r["quality"]!="gap";
            local &=closed&&value.is_some()&&r["unit"]=="count";
        },
        _=>{wire=false;local=false;}
    }
    let state=if ["REPLAY","STALE"].contains(&rel){"SKIP"}else if rel=="CONFLICT"||!local||!wire{"REVIEW"}else{"ACCEPT"};
    result(state,wire,state=="ACCEPT"&&g.exchange,&normalized,rel)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn shared_vectors() {
        let mut rows = Vec::new();
        for source in [include_str!("../../fixtures/golden.tsv"),include_str!("../../fixtures/negative.tsv")] {
            let mut lines = source.lines();
            let header:Vec<_> = lines.next().unwrap().split('\t').collect();
            for line in lines {
                let v:Vec<_> = line.split('\t').collect();
                assert_eq!(header.len(),v.len());
                rows.push(header.iter().zip(v).map(|(k,v)|(k.to_string(),v.to_string())).collect::<Row>());
            }
        }
        let indexed:BTreeMap<_,_> = rows.iter().map(|x|(x["case"].as_str(),x)).collect();
        assert_eq!(indexed.len(),rows.len());
        let mut failures=0;
        for row in &rows {
            let unavailable=Row::new();
            let previous=match row["previous"].as_str() { "-" => None, "unavailable_history"=>Some(&unavailable), refname=>Some(*indexed.get(refname).unwrap()) };
            let actual=std::panic::catch_unwind(|| evaluate(row,previous,&fixture_grant(&row["grant"])))
                .unwrap_or_else(|_|"ERROR: prior history inspected or evaluator exception".to_owned());
            if actual!=row["expected"] { println!("FAIL {} expected={} actual={}",row["case"],row["expected"],actual); failures+=1; }
        }
        println!("Rust {}/{}",rows.len()-failures,rows.len());
        assert_eq!(failures,0);
    }
}
