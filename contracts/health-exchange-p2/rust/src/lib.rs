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
#[derive(Debug,PartialEq,Eq)]
pub enum Body<'a>{
    Pressure{systolic:Quantity<'a>,diastolic:Quantity<'a>,mean:Quantity<'a>,auxiliary_pulse:Quantity<'a>},
    PercentPoint(Quantity<'a>),
    UninspectableSeries,
    OximetrySeries{samples:Option<Vec<Sample<'a>>>,unexpected_summary:Quantity<'a>}
}
#[derive(Debug,PartialEq,Eq)]
pub struct Event<'a>{
    kind:&'a str,mode:&'a str,source:&'a str,instance:&'a str,issuer:&'a str,id:&'a str,
    client:Option<&'a str>,revision:Option<&'a str>,member:&'a str,epoch:&'a str,generation:&'a str,
    start:Stamp<'a>,end:Option<Stamp<'a>>,group:Option<&'a str>,group_proof:bool,method:&'a str,method_proof:bool,
    site:Option<&'a str>,raw_status:Option<&'a str>,quality:&'a str,source_proof:bool,body:Body<'a>,extra_fields:bool,
}
pub struct Grant{
    source:&'static str,instance:&'static str,member:&'static str,epoch:&'static str,generation:&'static str,issuer:&'static str,
    kinds:Vec<&'static str>,from:DateTime<Utc>,until:DateTime<Utc>,read:bool,self_system:bool,foreground:bool,
}
struct Decision{code:&'static str,unit:&'static str,hint:&'static str,presence:&'static str,retain:bool}
impl Decision {
    fn result(&self)->String{format!("{}|{}|{}|{}|{}|false|false",self.code,self.unit,self.hint,self.presence,self.retain)}
}
fn opt<'a>(r:&'a Row,k:&str)->Option<&'a str>{(r[k]!="-").then_some(r[k].as_str())}
fn q<'a>(r:&'a Row,v:&str,u:&str)->Quantity<'a>{Quantity{raw:opt(r,v),unit:opt(r,u)}}
impl Quantity<'_>{fn empty(self)->bool{self.raw.is_none()&&self.unit.is_none()}}
fn from_field(s:&str)->Option<&str>{(s!="-").then_some(s)}
const MAX_SAMPLES:usize=4096;
const SAMPLE_BYTES:usize=512;
const SERIES_BYTES:usize=2*1024*1024;
fn read_series<'a>(raw:Option<&'a str>,summary:Quantity<'a>)->Body<'a>{
    let Some(raw)=raw else{return Body::OximetrySeries{samples:None,unexpected_summary:summary}};
    if raw.len()>SERIES_BYTES{return Body::UninspectableSeries}
    let mut samples=Vec::new();
    for part in raw.split(';'){
        if samples.len()==MAX_SAMPLES||part.len()>SAMPLE_BYTES{return Body::UninspectableSeries}
        let f:Vec<_>=part.splitn(8,',').collect();
        if f.len()!=7{return Body::UninspectableSeries}
        samples.push(Sample{id:f[0],time:Stamp{utc:from_field(f[1]),offset:from_field(f[2]),zone:from_field(f[3])},
            quantity:Quantity{raw:from_field(f[4]),unit:from_field(f[5])},quality:f[6]});
    }
    Body::OximetrySeries{samples:Some(samples),unexpected_summary:summary}
}
fn parse_fixture(r:&Row)->Event<'_>{
    let (a,b,mean,aux)=(q(r,"first","first_unit"),q(r,"second","second_unit"),q(r,"mean","mean_unit"),q(r,"aux","aux_unit"));
    let raw=opt(r,"samples");
    let series=r["kind"]=="spo2"&&r["mode"]=="continuous";
    let body=if r["kind"]=="bp"{Body::Pressure{systolic:a,diastolic:b,mean,auxiliary_pulse:aux}}
    else if series{read_series(raw,a)}else{Body::PercentPoint(a)};
    let extra_fields=if r["kind"]=="bp"{raw.is_some()}else if series{!b.empty()||!mean.empty()||!aux.empty()}
        else{raw.is_some()||!b.empty()||!mean.empty()||!aux.empty()};
    let end=Stamp{utc:opt(r,"end"),offset:opt(r,"end_offset"),zone:opt(r,"end_zone")};
    Event{kind:&r["kind"],mode:&r["mode"],source:&r["source"],instance:&r["instance"],issuer:&r["issuer"],id:&r["id"],
        client:opt(r,"client"),revision:opt(r,"rev"),member:&r["member"],epoch:&r["epoch"],generation:&r["generation"],
        start:Stamp{utc:opt(r,"start"),offset:opt(r,"offset"),zone:opt(r,"zone")},
        end:if end.utc.is_none()&&end.offset.is_none()&&end.zone.is_none(){None}else{Some(end)},
        group:opt(r,"group"),group_proof:r["group_proof"]=="true",method:&r["method"],method_proof:r["method_proof"]=="true",
        site:opt(r,"site"),raw_status:opt(r,"status"),quality:&r["quality"],source_proof:r["source_proof"]=="true",
        body,extra_fields}
}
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
fn inspectable_utc(s:&str)->bool{
    let b=s.as_bytes(); let n=b.len();
    if !(24..=30).contains(&n)||&b[..4]==b"0000"||b[n-1]!=b'Z'{return false}
    if !b[..n-1].iter().enumerate().all(|(i,&v)|match i{
        4|7=>v==b'-',10=>v==b'T',13|16=>v==b':',19=>v==b'.',_=>v.is_ascii_digit()
    }){return false}
    &b[11..13]<=b"23" && &b[14..16]<=b"59" && &b[17..19]<=b"59"
}
fn positive_digits(s:&str,n:usize)->bool{
    (1..=n).contains(&s.len())&&s.as_bytes()[0]!=b'0'&&s.bytes().all(|v|v.is_ascii_digit())
}
fn offset_digits(s:&str)->bool{s=="0"||positive_digits(s.strip_prefix('-').unwrap_or(s),5)}
impl Stamp<'_>{
    fn time(self)->Option<DateTime<Utc>>{instant(self.utc.filter(|s|inspectable_utc(s))?)}
    fn proven(self)->bool{
        let Some(t)=self.time()else{return false};if self.utc.unwrap_or("").len()!=24{return false}let Some(off)=self.offset.filter(|s|offset_digits(s)).and_then(|x|x.parse::<i32>().ok())else{return false};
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
impl Quantity<'_>{
    fn presence(self)->&'static str{
        match self.raw{None=>"MISSING",Some(raw)=>match decimal(raw){None=>"INVALID",Some(v)=>if zero(v){"ZERO"}else{"VALUE"}}}
    }
    fn pct(self)->bool{self.raw.and_then(decimal).is_some_and(|(w,f)|w<100||(w==100&&f.bytes().all(|b|b==b'0')))}
    fn pct_presence(self)->&'static str{if self.raw.is_some()&&!self.pct(){"INVALID"}else{self.presence()}}
    fn positive(self)->bool{self.raw.and_then(decimal).is_some_and(|v|!zero(v))}
}
fn pressure_unit(u:Option<&str>)->Option<&'static str>{match u{Some("mmHg"|"mm[Hg]")=>Some("mm[Hg]"),Some("kPa")=>Some("kPa"),_=>None}}
fn combined(xs:&[&'static str])->&'static str{
    if xs.contains(&"INVALID"){"INVALID"}else if xs.iter().copied().collect::<HashSet<_>>().len()>1{"MIXED"}else{xs.first().copied().unwrap_or("MISSING")}
}
fn evaluate(e:&Event,g:&Grant)->Decision{
    let denied=||Decision{code:"DENIED",unit:"-",hint:"-",presence:"REDACTED",retain:false};
    if !g.read||!g.self_system||!g.foreground||e.source!=g.source||e.instance!=g.instance||e.member!=g.member||e.epoch!=g.epoch||e.generation!=g.generation||
        e.issuer!=g.issuer||!g.kinds.contains(&e.kind){return denied()}
    let Some(a)=e.start.time()else{return denied()};let b=e.end.and_then(Stamp::time);
    if a<g.from||a>=g.until||((e.mode=="continuous"||e.end.is_some())&&b.is_none())||b.is_some_and(|b|b<=a||b>g.until){return denied()}
    if matches!(&e.body,Body::UninspectableSeries){return denied()}
    if let Body::OximetrySeries{samples:Some(samples),..}=&e.body{
        if samples.len()>MAX_SAMPLES{return denied()}
        if samples.iter().any(|s|s.time.time().is_none_or(|t|t<a||b.is_none_or(|b|t>=b))){return denied()}
    }
    let identity=[e.source,e.instance,e.issuer,e.id].iter().all(|s|token(s))&&e.client.is_some_and(token)&&
        e.revision.filter(|s|positive_digits(s,16)).and_then(|s|s.parse::<i64>().ok()).is_some_and(|v|(1..=9_007_199_254_740_991).contains(&v));
    let group_ok=e.group.is_some_and(|s|token(s)&&e.group_proof);
    let opt_group=if e.group.is_some(){group_ok}else{!e.group_proof};
    let mut good=identity&&e.start.proven()&&e.end.is_none_or(Stamp::proven)&&e.source_proof&&e.method_proof&&e.quality=="valid"&&!e.extra_fields;
    let (unit,hint,presence)=match &e.body{
        Body::UninspectableSeries=>return denied(),
        Body::Pressure{systolic,diastolic,mean,auxiliary_pulse}=>{
            let slots=[systolic.presence(),diastolic.presence()];
            let presence=if (e.quality=="missing"&&(systolic.raw.is_some()||diastolic.raw.is_some()))||slots.contains(&"INVALID"){"INVALID"}else if slots.contains(&"MISSING"){"MISSING"}else if slots.contains(&"ZERO"){"ZERO"}else{"VALUE"};
            let u=pressure_unit(systolic.unit);
            let units=u.is_some()&&pressure_unit(diastolic.unit)==u&&(mean.empty()||pressure_unit(mean.unit)==u);
            let mean_valid=mean.empty()||mean.positive();
            let aux_valid=auxiliary_pulse.empty()||(auxiliary_pulse.unit==Some("bpm")&&auxiliary_pulse.raw.is_some_and(integer)&&auxiliary_pulse.positive());
            let status_ok=e.raw_status.is_none_or(|s|s.len()==6&&s.starts_with("0x")&&s[2..].bytes().all(|b|b.is_ascii_hexdigit()));
            good &=e.kind=="bp"&&e.mode=="point"&&e.end.is_none()&&group_ok&&e.method=="cuff"&&
                [Some("left"),Some("right"),Some("unknown")].contains(&e.site)&&status_ok&&units&&presence=="VALUE"&&mean_valid&&aux_valid;
            (if units{u.unwrap()}else{"-"},if mean.raw.is_some(){"8480-6+8462-4+8478-0"}else{"8480-6+8462-4"},presence)
        },
        Body::PercentPoint(q)=>{
            let unit=if q.unit==Some("%"){"%"}else{"-"};
            let mut presence=q.pct_presence();
            if e.extra_fields||(e.quality=="missing"&&q.raw.is_some())||(e.quality=="valid"&&q.raw.is_none()){presence="INVALID"}
            let method_ok=match e.kind{"spo2"=>e.method=="pulse_oximetry","bodyfat"=>["bia","dxa","caliper","other_measured"].contains(&e.method),_=>false};
            let site_ok=if e.kind=="spo2"{[Some("finger"),Some("ear"),Some("wrist"),Some("unknown")].contains(&e.site)}else{e.site.is_none()};
            good &=e.mode=="point"&&e.end.is_none()&&opt_group&&method_ok&&site_ok&&e.raw_status.is_none()&&unit=="%"&&q.pct()&&presence!="INVALID";
            (unit,if e.kind=="spo2"{"59408-5"}else{"41982-0"},presence)
        },
        Body::OximetrySeries{samples,unexpected_summary}=>{
            let s=samples.as_deref().unwrap_or(&[]);
            let shape=!s.is_empty()&&s.iter().all(|q|token(q.id))&&s.iter().map(|q|q.id).collect::<HashSet<_>>().len()==s.len()&&
                s.windows(2).all(|w|match (w[0].time.time(),w[1].time.time()){(Some(a),Some(b))=>a<b,_=>false})&&
                s.iter().all(|q|q.quantity.unit==Some("%")&&(q.quantity.raw.is_none()||q.quantity.pct())&&(q.quality!="missing"||q.quantity.raw.is_none())&&
                    (q.quality!="valid"||q.quantity.raw.is_some()));
            let presence=if samples.is_none()&&e.quality=="missing"&&unexpected_summary.empty()&&!e.extra_fields{"MISSING"}else if !shape||!unexpected_summary.empty()||e.extra_fields{"INVALID"}else{combined(&s.iter().map(|q|q.quantity.pct_presence()).collect::<Vec<_>>())};
            good &= e.kind=="spo2"&&e.mode=="continuous"&&b.is_some()&&group_ok&&e.method=="pulse_oximetry"&&e.raw_status.is_none()&&
                [Some("finger"),Some("ear"),Some("wrist"),Some("unknown")].contains(&e.site)&&shape&&presence!="INVALID"&&
                s.iter().all(|q|q.quality=="valid"&&q.quantity.pct()&&q.time.proven());
            ("%","sample:59408-5",presence)
        },
    };
    Decision{code:if good{"ACCEPT"}else{"REVIEW"},unit,hint:if good{hint}else{"-"},presence,retain:true}
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn vectors(){
        let mut rows=Vec::new();
        for s in [include_str!("../../fixtures/golden.tsv"),include_str!("../../fixtures/negative.tsv")]{
            let mut l=s.lines();let h:Vec<_>=l.next().unwrap().split('\t').collect();
            for line in l{let v:Vec<_>=line.split('\t').collect();assert_eq!(h.len(),v.len());rows.push(h.iter().zip(v).map(|(k,v)|(k.to_string(),v.to_string())).collect::<Row>())}
        }
        let template=rows.iter().find(|r|r["case"]=="spo2-series-valid").unwrap().clone();
        for line in include_str!("../../fixtures/series-bounds.tsv").lines().skip(1){
            let p:Vec<_>=line.split('\t').collect();let n:usize=p[1].parse().unwrap();
            let sample=|i:usize|{
                let last=i+1==n;
                let t=if last&&p[2]=="end"{template["end"].clone()}else{
                    (instant(&template["start"]).unwrap()+TimeDelta::milliseconds(i as i64)).to_rfc3339_opts(chrono::SecondsFormat::Millis,true)};
                let id=match (last,p[2]){(true,"oversize")=>"x".repeat(513),(true,"unicode")=>"界".repeat(175),_=>format!("s{i}")};
                if last&&p[2]=="malformed"{format!("{id},{t}")}else{format!("{id},{t},28800,-,98,%,valid")}
            };
            let mut r=template.clone();r.insert("case".into(),p[0].into());r.insert("expected".into(),p[3].into());
            r.insert("samples".into(),if p[2]=="missing"{"-".into()}else{(0..n).map(sample).collect::<Vec<_>>().join(";")});
            if p[2]=="missing"{r.insert("quality".into(),"missing".into());}
            rows.push(r);
        }
        let mut failures=0;
        for r in &rows{let input=parse_fixture(r);let actual=evaluate(&input,&fixture_grant(&r["grant"])).result();assert_eq!(input,parse_fixture(r));if actual!=r["expected"]{println!("FAIL {} expected={} actual={}",r["case"],r["expected"],actual);failures+=1}}
        println!("Rust P2 {}/{}",rows.len()-failures,rows.len());assert_eq!(failures,0);
        let find=|name:&str|rows.iter().find(|r|r["case"]==name).unwrap();
        let bp=parse_fixture(find("bp-kpa-no-conversion"));let fat=parse_fixture(find("fat-valid"));let series=parse_fixture(find("spo2-series-valid"));
        let Body::Pressure{systolic,diastolic,..}=bp.body else{panic!("typed pair")};
        let Body::PercentPoint(f)=fat.body else{panic!("typed fat")};
        let Body::OximetrySeries{samples:Some(s),..}=series.body else{panic!("typed series")};
        assert_eq!(systolic,Quantity{raw:Some("16.00"),unit:Some("kPa")});
        assert_eq!(diastolic,Quantity{raw:Some("10.67"),unit:Some("kPa")});
        assert_eq!(f,Quantity{raw:Some("18.250"),unit:Some("%")});
        assert_eq!(s[1].quantity,Quantity{raw:Some("98.00"),unit:Some("%")});
        println!("Rust P2 exact raw retention PASS");

    }
}
