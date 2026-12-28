// F0 D3 synthetic gate. Explicit source evidence and no claims about Android permission/transport/durability.
fn d3_token(s:&str)->bool{
    let b=s.as_bytes();
    (1..=96).contains(&b.len())&&b[0].is_ascii_alphanumeric()&&b.iter().all(|x|x.is_ascii_alphanumeric()||b":._-".contains(x))
}
fn d3_value(s:&str)->bool{
    let mut p=s.split('.');let Some(w)=p.next()else{return false};let frac=p.next();
    if p.next().is_some()||w.is_empty()||w.len()>9||!w.bytes().all(|b|b.is_ascii_digit())||(w!="0"&&w.starts_with('0')){return false}
    if frac.is_some_and(|f|f.is_empty()||f.len()>9||!f.bytes().all(|b|b.is_ascii_digit())){return false}
    let whole:u64=w.parse().unwrap();let zero_frac=frac.is_none_or(|f|f.bytes().all(|b|b==b'0'));
    (whole>0||!zero_frac)&&(whole<1_000_000||whole==1_000_000&&zero_frac)
}
// Strict limited UTC parser for original fixture spelling; preserves spelling outside this comparison key.
fn d3_time(s:&str)->Option<i64>{
    let b=s.as_bytes();
    if b.len()!=20&&b.len()!=24{return None}
    if b[4]!=b'-'||b[7]!=b'-'||b[10]!=b'T'||b[13]!=b':'||b[16]!=b':'||b[b.len()-1]!=b'Z'||(b.len()==24&&b[19]!=b'.'){return None}
    let parse=|a:usize,z:usize| ->Option<i64>{let x=&b[a..z];if !x.iter().all(|b|b.is_ascii_digit()){return None};std::str::from_utf8(x).ok()?.parse().ok()};
    let(y,m,d,h,min,sec,ms)=(parse(0,4)?,parse(5,7)?,parse(8,10)?,parse(11,13)?,parse(14,16)?,parse(17,19)?,if b.len()==24{parse(20,23)?}else{0});
    if !(1..=9999).contains(&y)||!(1..=12).contains(&m)||h>23||min>59||sec>59{return None}
    let days=match m{4|6|9|11=>30,2=>if y%4==0&&(y%100!=0||y%400==0){29}else{28},_=>31};
    if !(1..=days).contains(&d){return None}
    Some((((((y*100+m)*100+d)*100+h)*100+min)*100+sec)*1000+ms)
}
fn d3_status(s:&'static str)->D3Fact{D3Fact{result:Canon::status(s),origin_key:None}}
fn d3_complete(q:D3Request)->D3Fact{
    let p=&q.proof;let n=&q.native;
    if !p.current||!p.can_exchange||p.session!=q.session||q.session.epoch<=0||q.session.owner.trim().is_empty()||q.session.space.trim().is_empty()||!p.instance_proven||
        !p.subject.is_some_and(d3_token)||!p.instance.is_some_and(d3_token)||
        p.region_policy!="HC_NO_REGION_FROM_NATIVE"||p.claimed_region.is_some()||
        n.namespace!="android.hc.v1"||n.kind!="weight"||p.namespace!=n.namespace||p.kind!=n.kind||p.issuer!=n.issuer||p.record!=n.record||p.client!=n.client
        {return d3_status("DENIED")}
    let Some(from)=d3_time(p.from_utc)else{return d3_status("DENIED")};
    let Some(until)=d3_time(p.until_utc)else{return d3_status("DENIED")};
    if from>=until{return d3_status("DENIED")}
    let Some(b)=q.raw.as_ref().filter(|b|!b.is_empty())else{return d3_status("REVIEW_NO_RAW")};
    if sha(b)!=p.raw_digest{return d3_status("DENIED")}
    if std::str::from_utf8(b).is_err(){return d3_status("REVIEW_INVALID_UTF8")}
    let typed=d3_original(n);
    if b!=&typed{return d3_status("REVIEW_RAW_MISMATCH")}
    if !d3_token(n.issuer)||!d3_token(&n.record)||!n.client.is_some_and(d3_token){return d3_status("REVIEW_ID")}
    if !n.native_version.is_some_and(|v|(1..=MAX_SAFE).contains(&v)){return d3_status("REVIEW_VERSION")}
    if n.raw_unit!="g"||!d3_value(n.raw_value)||n.precision!=n.raw_value.split_once('.').map_or(0,|(_,s)|s.len()) as i32||
        n.raw_value.parse::<f64>().ok().map(|x|x.to_bits() as i64)!=Some(n.raw_bits){return d3_status("REVIEW_VALUE")}
    let Some(time)=d3_time(n.observed_utc)else{return d3_status("REVIEW_TIME")};
    if n.source_saved_utc.and_then(d3_time).is_none()||n.offset_seconds.is_none()||n.offset_minutes.is_none()||n.original_zone.is_some()||
        !n.offset_seconds.is_some_and(|s|(-50400..=50400).contains(&s)&&s%60==0&&Some(s/60)==n.offset_minutes)
        {return d3_status("REVIEW_TIME")}
    if time<from||time>=until{return d3_status("DENIED")}
    if !(0..=3).contains(&n.recording_method)||n.device.is_some_and(|s|!d3_token(s)){return d3_status("REVIEW_METADATA")}
    let c=Context{native:Native{space:q.session.space,kind:n.kind,issuer:n.issuer,record:n.record.clone(),client:n.client,version:n.native_version,
        raw_value:n.raw_value,unit:n.raw_unit,utc:n.observed_utc,offset:n.offset_seconds,zone:n.original_zone},
        proof:Proof{current:true,subject:p.subject,original_instance:p.instance,verified:true,expected_kind:p.kind,expected_issuer:p.issuer,expected_record:p.record.clone()},
        transport_hint:q.transport_hint,region_hint:q.region_hint};
    let Some(key)=origin(&c).bytes else{return d3_status("DENIED")};
    let bytes=frame("hc-weight-fact-fixture",vec![("origin",val(string(&key))),("schemaVersion",val(1)),("revisionRef",val(format!("native-rev:{}",n.native_version.unwrap()))),
        ("rawDigest",val(sha(b))),("typed",val(string(&typed)))]);
    D3Fact{result:Canon::full("FACT",bytes),origin_key:Some(key)}
}
fn d3_complete_projection(p:D3Projection,proof:D3ProjectionPermit)->Canon{
    if !proof.current||proof.session!=p.session||p.session.epoch<=0||p.session.owner.trim().is_empty()||p.session.space.trim().is_empty()||proof.value!=p.value||proof.unit!=p.unit{return Canon::status("DENIED")}
    if p.unit!="g"||p.value.is_some_and(|v|!d3_value(v)){return Canon::status("REVIEW_VALUE")}
    projection(ApprovedProjection{current:true,value:p.value})
}
fn evaluate_d3(c:&str)->String{d3_evaluate(c,d3_complete,d3_complete_projection)}
