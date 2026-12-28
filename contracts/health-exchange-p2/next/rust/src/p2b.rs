use super::*;
use chrono::NaiveDateTime;

#[derive(Debug, PartialEq, Eq)]
enum Payload<'a> {
    Temperature { site: Option<&'a str>, device_local: Option<&'a str> },
    Heart { contact: Option<&'a str>, energy: Option<&'a str>, rr: Option<Vec<&'a str>> },
    Glucose { specimen: Option<&'a str>, context: Option<&'a str> },
    Unsupported,
}

#[derive(Debug, PartialEq, Eq)]
struct Facts<'a> {
    row: &'a Row, start: Stamp<'a>, end: Option<Stamp<'a>>, quantity: Quantity<'a>,
    body: Payload<'a>, samples: Option<Vec<Sample<'a>>>, extra: bool,
}
const MAX_SAMPLES:usize=4096;
const SAMPLE_BYTES:usize=512;
const SERIES_BYTES:usize=2*1024*1024;
// None=no supplied series. Some(empty)=supplied but uninspectable, and
// authorized() must deny it, not treat it as a retainable missing series.
fn read_samples(raw:Option<&str>)->Option<Vec<Sample<'_>>>{
    let raw=raw?;
    if raw.len()>SERIES_BYTES{return Some(Vec::new())}
    let mut xs=Vec::new();
    for part in raw.split(';'){
        if xs.len()==MAX_SAMPLES||part.len()>SAMPLE_BYTES{return Some(Vec::new())}
        let f:Vec<_>=part.splitn(8,',').collect();
        if f.len()!=7{return Some(Vec::new())}
        xs.push(Sample{id:f[0],time:Stamp{utc:from_field(f[1]),offset:from_field(f[2]),zone:from_field(f[3])},
            quantity:Quantity{raw:from_field(f[4]),unit:from_field(f[5])},quality:f[6]});
    }
    Some(xs)
}
fn facts(r:&Row)->Facts<'_>{
    let stamp=|a,b,c|Stamp{utc:opt(r,a),offset:opt(r,b),zone:opt(r,c)};
    let start=stamp("start","offset","zone");let end=stamp("end","end_offset","end_zone");
    let end=(end.utc.is_some()||end.offset.is_some()||end.zone.is_some()).then_some(end);
    let extras=|keys:&[&str]|keys.iter().any(|key|opt(r,key).is_some());
    let (body,extra)=match r["kind"].as_str(){
        "temp"=>(Payload::Temperature{site:opt(r,"site"),device_local:opt(r,"device_local")},extras(&["rr","energy","contact","specimen","context"])),
        "pulse"=>(Payload::Heart{contact:opt(r,"contact"),energy:opt(r,"energy"),rr:opt(r,"rr").map(|s|s.split(',').take(256).collect())},extras(&["site","device_local","specimen","context"])),
        "glucose"=>(Payload::Glucose{specimen:opt(r,"specimen"),context:opt(r,"context")},extras(&["rr","energy","contact","site","device_local"])),
        _=>(Payload::Unsupported,true),
    };
    let samples=read_samples(opt(r,"samples"));
    Facts{row:r,start,end,body,quantity:q(r,"raw","unit"),samples,extra}
}
fn grant(name:&str)->Grant{
    let recognized=["allow","temp_only","revoked","wrong_member","delegate","background"].contains(&name);
    let mut g=fixture_grant(if !recognized{"revoked"}else if name=="temp_only"{"allow"}else{name});
    g.kinds=if name=="temp_only"{vec!["temp"]}else{vec!["temp","pulse","glucose"]};g
}
fn moment(s:Stamp)->Option<DateTime<Utc>>{
    let u=s.utc?; let bytes=u.as_bytes();let n=bytes.len();
    if n!=24||bytes[n-1]!=b'Z'||!u.is_ascii(){return None}
    for(i,&b)in bytes[..n-1].iter().enumerate(){
        let ok=match i{4|7=>b==b'-',10=>b==b'T',13|16=>b==b':',19=>b==b'.',_=>b.is_ascii_digit()};if !ok{return None}
    }
    if &u[11..13]>"23"||&u[14..16]>"59"||&u[17..19]>"59"{return None}
    s.time()
}
fn authorized(f:&Facts,g:&Grant)->bool{
    let r=f.row;
    if !g.read||!g.self_system||!g.foreground||r["source"]!=g.source||r["instance"]!=g.instance||
        r["issuer"]!=g.issuer||r["member"]!=g.member||r["epoch"]!=g.epoch||r["generation"]!=g.generation||
        !g.kinds.contains(&r["kind"].as_str()){return false}
    let Some(a)=moment(f.start)else{return false};let b=f.end.and_then(moment);
    if a<g.from||a>=g.until||((f.end.is_some()||["continuous","sport"].contains(&r["mode"].as_str()))&&b.is_none())||
        b.is_some_and(|end|end<=a||end>g.until){return false}
    f.samples.as_ref().is_none_or(|xs|!xs.is_empty()&&xs.iter().all(|s|moment(s.time).is_some_and(|t|t>=a&&b.is_some_and(|end|t<end))))
}
fn uint(s:Option<&str>,max:u32,min:u32)->bool{
    s.is_some_and(|v|integer(v)&&v.parse::<u32>().is_ok_and(|x|(min..=max).contains(&x)))
}
fn value(s:Option<&str>,signed:bool)->bool{
    s.and_then(|s|decimal(if signed{s.strip_prefix('-').unwrap_or(s)}else{s})).is_some_and(|v|!zero(v))
}
fn shape(f:&Facts)->Option<&'static str>{
    let r=f.row;let point=r["mode"]=="point";let basis=r["basis"].as_str();let method=r["method"].as_str();let q=f.quantity;
    let v=opt(r,"rev")?;
    if !token(&r["id"])||!opt(r,"client").is_some_and(token)||v.len()>16||v.starts_with('0')||!v.bytes().all(|b|b.is_ascii_digit())||
        !v.parse::<u64>().is_ok_and(|n|(1..=9_007_199_254_740_991).contains(&n))||!f.start.proven()||f.end.is_some_and(|e|!e.proven())||
        f.extra||r["method_proof"]!="true"||r["source_proof"]!="true"||r["quality"]!="valid"||!["source_clock","receipt_clock"].contains(&basis){return None}
    if point{
        if f.end.is_some()||f.samples.is_some()||opt(r,"group").is_some()||r["group_proof"]!="false"{return None}
    }else{
        let xs=f.samples.as_ref()?;
        if !["continuous","sport"].contains(&r["mode"].as_str())||basis!="source_clock"||!opt(r,"group").is_some_and(token)||
            r["group_proof"]!="true"||!q.empty()||xs.is_empty()||xs.iter().any(|s|!token(s.id)||s.quality!="valid"||!s.time.proven())||
            xs.iter().map(|s|s.id).collect::<HashSet<_>>().len()!=xs.len()||xs.iter().map(|s|s.quantity.unit).collect::<HashSet<_>>().len()!=1||
            !xs.windows(2).all(|p|moment(p[0].time).unwrap()<moment(p[1].time).unwrap()){return None}
    }
    let readings=|valid:&dyn Fn(Quantity)->bool|if point{valid(q)}else{f.samples.as_ref().unwrap().iter().all(|s|valid(s.quantity))};
    match &f.body{
        Payload::Temperature{site,device_local}=>{
            if !point||!matches!(q.unit,Some("°C"|"°F"))||!value(q.raw,true){return None}
            match method{
                "hts"=>{
                    if site.is_some()&&!uint(*site,9,1){return None}
                    let local=if let Some(text)=device_local{
                        let t=NaiveDateTime::parse_from_str(text,"%Y-%m-%dT%H:%M:%S").ok()?;
                        if text.len()!=19||!text.is_ascii()||&text[17..19]>"59"||!(1582..=9999).contains(&t.year())||t.format("%Y-%m-%dT%H:%M:%S").to_string()!=*text{return None}
                        Some(t)
                    }else{None};
                    if basis=="source_clock"{
                        let loc=moment(f.start)?.naive_utc().checked_add_signed(TimeDelta::seconds(f.start.offset?.parse().ok()?))?;
                        if Some(loc)!=local{return None}
                    }
                }
                "manual_temp"=>if site.is_some()||device_local.is_some()||basis!="source_clock"{return None},
                _=>return None,
            }
            Some("TEMP_POINT")
        }
        Payload::Heart{contact,energy,rr}=>{
            let extras=contact.is_some()||energy.is_some()||rr.is_some();
            let kind=match (r["mode"].as_str(),method){
                ("point","hrs")if basis=="receipt_clock"&&matches!(contact,None|Some("true"))&&
                    (energy.is_none()||uint(*energy,65535,0))&&rr.as_ref().is_none_or(|p|(1..=255).contains(&p.len())&&p.iter().all(|s|uint(Some(s),65535,1)))=>"PULSE_POINT",
                ("point","manual_pulse")if !extras&&basis=="source_clock"=>"PULSE_POINT",
                ("sport","sport_sensor")if !extras=>"SPORT_PULSE_SERIES",
                ("continuous","pulse_monitor")if !extras=>"PULSE_SERIES",
                _=>return None,
            };
            readings(&|q|q.unit==Some("bpm")&&uint(q.raw,65535,1)).then_some(kind)
        }
        Payload::Glucose{specimen,context}=>{
            let kind=match (r["mode"].as_str(),method){
                ("point","fingerstick")if *specimen==Some("capillary_blood")=>"BLOOD_POINT",
                ("point","manual_glucose")if matches!(specimen,Some("capillary_blood"|"unknown"))=>"BLOOD_POINT",
                ("continuous","cgm")if *specimen==Some("interstitial_fluid")&&context.is_none()=>"CGM_SERIES",
                _=>return None,
            };
            if basis!="source_clock"||(point&&!matches!(context,Some("fasting"|"after"|"unknown"))){return None}
            readings(&|q|matches!(q.unit,Some("mg/dL"|"mmol/L"))&&value(q.raw,false)).then_some(kind)
        }
        Payload::Unsupported=>None,
    }
}
fn decide(f:&Facts,g:&Grant)->String{
    if !authorized(f,g){return "DENIED|REDACTED|false|false|false".into()}
    shape(f).map_or_else(||"REVIEW|-|true|false|false".into(),|s|format!("ACCEPT|{s}|true|false|false"))
}
fn check_row(r:&Row)->String{decide(&facts(r),&grant(&r["grant"]))}
fn retention_tests(rows:&[Row]){
    let get=|name:&str|facts(rows.iter().find(|r|r["case"]==name).unwrap());
    let t=get("temp-f");assert_eq!(t.quantity,Quantity{raw:Some("98.060"),unit:Some("°F")});
    assert!(matches!(t.body,Payload::Temperature{site:Some("2"),..}));
    let h=get("hrs-point");assert_eq!(h.row["basis"],"receipt_clock");
    assert!(matches!(h.body,Payload::Heart{contact:Some("true"),energy:Some("0"),rr:Some(v)}if v==["800","830"]));
    let s=get("cgm-series"); assert!(decide(&s,&grant("allow")).starts_with("ACCEPT|CGM_SERIES|"));
    let xs=s.samples.unwrap();assert_eq!(xs[0].quantity,Quantity{raw:Some("99.00"),unit:Some("mg/dL")});assert_eq!(xs[1].time.zone,None);
    assert_eq!(get("blood-zero-not-missing").quantity.raw,Some("0.00"));assert_eq!(get("blood-no-sample").quantity.raw,None);
    println!("Rust P2b raw unit, null/zero, HRS clock and immutable typed sample evidence PASS");
}
#[test]
fn p2b_vectors(){
    let mut rows=Vec::new();
    let dir=std::env::var("P2B_FIXTURES").expect("run next/check.sh: fixture directory");
    for filename in ["golden.tsv","negative.tsv"]{
        let text=std::fs::read_to_string(std::path::Path::new(&dir).join(filename)).unwrap();
        let mut lines=text.lines();
        let h:Vec<_>=lines.next().unwrap().split('\t').collect();assert_eq!(h.len(),h.iter().collect::<HashSet<_>>().len());
        for line in lines{let v:Vec<_>=line.split('\t').collect();assert_eq!(v.len(),h.len());rows.push(h.iter().zip(v).map(|(k,v)|(k.to_string(),v.to_string())).collect::<Row>())}
    }
    assert!(!rows.is_empty()); assert_eq!(rows.len(),rows.iter().map(|r|&r["case"]).collect::<HashSet<_>>().len());
    let mut passed=0;for r in &rows{let actual=check_row(r);if actual==r["expected"]{passed+=1}else{println!("FAIL {} expected={} actual={}",r["case"],r["expected"],actual)}}
    println!("Rust P2b {}/{} shared vectors",passed,rows.len());assert_eq!(passed,rows.len());retention_tests(&rows)
}
