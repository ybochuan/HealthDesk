// D3 test fixtures. Included beside unchanged D2 model to reuse its framing, SHA, origin and RED adapter.
#[derive(Clone,PartialEq,Eq)] struct D3Session{owner:&'static str,space:&'static str,epoch:i64}
impl Default for D3Session{fn default()->Self{Self{owner:"owner-a",space:"space-a",epoch:7}}}
#[derive(Clone)] struct D3Native{namespace:&'static str,kind:&'static str,issuer:&'static str,record:String,client:Option<&'static str>,native_version:Option<i64>,
    observed_utc:&'static str,offset_seconds:Option<i32>,offset_minutes:Option<i32>,original_zone:Option<&'static str>,raw_value:&'static str,raw_unit:&'static str,precision:i32,raw_bits:i64,
    source_saved_utc:Option<&'static str>,recording_method:i32,device:Option<&'static str>}
impl Default for D3Native{fn default()->Self{Self{namespace:"android.hc.v1",kind:"weight",issuer:"o",record:"id".into(),client:Some("client"),native_version:Some(2),
    observed_utc:"2026-11-01T06:00:00Z",offset_seconds:Some(28800),offset_minutes:Some(480),original_zone:None,raw_value:"61000.0",raw_unit:"g",precision:1,raw_bits:61000.0_f64.to_bits() as i64,
    source_saved_utc:Some("2026-11-02T06:00:00.001Z"),recording_method:1,device:None}}}
#[derive(Clone)] struct D3Proof{current:bool,can_exchange:bool,session:D3Session,namespace:&'static str,kind:&'static str,issuer:&'static str,record:String,client:Option<&'static str>,
    subject:Option<&'static str>,instance:Option<&'static str>,instance_proven:bool,region_policy:&'static str,claimed_region:Option<&'static str>,raw_digest:String,from_utc:&'static str,until_utc:&'static str}
#[derive(Clone)] struct D3Request{native:D3Native,raw:Option<Vec<u8>>,session:D3Session,proof:D3Proof,transport_hint:&'static str,region_hint:Option<&'static str>}
fn d3_original(n:&D3Native)->Vec<u8>{
    frame("hc-weight-raw-fixture",vec![("namespace",val(n.namespace)),("kind",val(n.kind)),("issuer",val(n.issuer)),("record",val(&n.record)),("client",n.client.map(str::to_string)),
        ("nativeVersion",n.native_version.map(|v|v.to_string())),("observedUtc",val(n.observed_utc)),("offsetSeconds",n.offset_seconds.map(|v|v.to_string())),("offsetMinutes",n.offset_minutes.map(|v|v.to_string())),
        ("originalZone",n.original_zone.map(str::to_string)),("rawValue",val(n.raw_value)),("rawUnit",val(n.raw_unit)),("precision",val(n.precision)),("rawBits",val(n.raw_bits)),
        ("sourceSavedUtc",n.source_saved_utc.map(str::to_string)),("recordingMethod",val(n.recording_method)),("device",n.device.map(str::to_string))])
}
fn d3_issue(n:D3Native,session:D3Session,subject:&'static str,instance:&'static str)->D3Request{
    let b=d3_original(&n);
    let proof=D3Proof{current:true,can_exchange:true,session:session.clone(),namespace:n.namespace,kind:n.kind,issuer:n.issuer,record:n.record.clone(),client:n.client,
        subject:Some(subject),instance:Some(instance),instance_proven:true,region_policy:"HC_NO_REGION_FROM_NATIVE",claimed_region:None,raw_digest:sha(&b),from_utc:"2026-01-01T00:00:00Z",until_utc:"2027-01-01T00:00:00Z"};
    D3Request{native:n,raw:Some(b),session,proof,transport_hint:"bridge-a",region_hint:None}
}
fn d3_full(n:D3Native)->D3Request{d3_issue(n,D3Session::default(),"subject-opaque","verified-hc-origin-instance")}
fn d3_fixture(c:&str)->D3Request{
    let mut q=d3_full(D3Native::default());let mut n=q.native.clone();
    match c{
        "valid"=>{},
        "valid-transport-hint"=>q.transport_hint="bridge-b",
        "valid-region-hint"=>q.region_hint=Some("cn"),
        "valid-new-explicit-local-proof"=>return d3_issue(n,D3Session{owner:"owner-new",space:"space-new",epoch:8},"subject-opaque","verified-hc-origin-instance"),
        "valid-beyond-int"=>{n.native_version=Some(2147483648);return d3_full(n)},
        "valid-max-safe"=>{n.native_version=Some(MAX_SAFE);return d3_full(n)},
        "valid-other-id"=>{n.record="id-other".into();return d3_full(n)},
        "valid-other-issuer"=>{n.issuer="issuer-other";return d3_full(n)},
        "valid-other-subject"=>return d3_issue(n,D3Session::default(),"subject-other","verified-hc-origin-instance"),
        "valid-other-instance"=>return d3_issue(n,D3Session::default(),"subject-opaque","verified-other-instance"),
        "valid-value-changed"=>{n.raw_value="62000.5";n.raw_bits=62000.5_f64.to_bits() as i64;return d3_full(n)},
        "valid-saved-changed"=>{n.source_saved_utc=Some("2026-11-03T06:00:00.001Z");return d3_full(n)},
        "valid-observed-changed"=>{n.observed_utc="2026-11-01T07:00:00.123Z";return d3_full(n)},
        "valid-offset-zero"=>{n.offset_seconds=Some(0);n.offset_minutes=Some(0);return d3_full(n)},
        "valid-device-changed"=>{n.device=Some("synthetic-device");return d3_full(n)},
        "window-inclusive-start"=>{n.observed_utc="2026-01-01T00:00:00Z";return d3_full(n)},
        "valid-version-advance"=>{n.native_version=Some(3);return d3_full(n)},
        "mutate-time"=>q.native.observed_utc="2026-11-01T07:00:00Z",
        "mutate-value"=>q.native.raw_value="62000.0",
        "mutate-unit"=>q.native.raw_unit="kg",
        "mutate-offset"=>{q.native.offset_seconds=Some(0);q.native.offset_minutes=Some(0)},
        "mutate-zone"=>q.native.original_zone=Some("Asia/Shanghai"),
        "mutate-saved"=>q.native.source_saved_utc=Some("2026-11-03T06:00:00.001Z"),
        "mutate-version"=>q.native.native_version=Some(3),
        "mutate-precision"=>q.native.precision=2,
        "mutate-bits"=>q.native.raw_bits+=1,
        "mutate-device"=>q.native.device=Some("synthetic-device"),
        "owner-empty"=>return d3_issue(n,D3Session{owner:"",..D3Session::default()},"subject-opaque","verified-hc-origin-instance"),
        "space-empty"=>return d3_issue(n,D3Session{space:"",..D3Session::default()},"subject-opaque","verified-hc-origin-instance"),
        "window-narrowed"=>q.proof.from_utc="2026-11-02T00:00:00Z",
        "window-reversed"=>{q.proof.from_utc="2026-11-03T00:00:00Z";q.proof.until_utc="2026-11-02T00:00:00Z"},
        "window-invalid"=>q.proof.from_utc="invalid",
        "wrong-owner"=>q.session.owner="owner-b",
        "wrong-space"=>q.session.space="space-b",
        "wrong-epoch"=>q.session.epoch=8,
        "wrong-partition"=>q.native.namespace="other.ns",
        "wrong-issuer"=>q.native.issuer="issuer-other",
        "wrong-record"=>q.native.record="id-other".into(),
        "wrong-client"=>q.native.client=Some("other-client"),
        "wrong-kind"=>q.native.kind="sleep",
        "revoked"=>q.proof.current=false,
        "no-exchange"=>q.proof.can_exchange=false,
        "raw-unapproved"=>{n.raw_value="62000.5";n.raw_bits=62000.5_f64.to_bits() as i64;q.raw=Some(d3_original(&n))},
        "unproved-instance"=>q.proof.instance_proven=false,
        "guessed-region"=>{q.proof.region_policy="system-locale";q.proof.claimed_region=Some("cn")},
        "missing-subject"=>q.proof.subject=None,
        "window-end"=>{n.observed_utc="2027-01-01T00:00:00Z";return d3_full(n)},
        "missing-raw"=>q.raw=None,
        "raw-invalid-utf8"=>{let b=vec![0xed,0xa0,0x80];q.proof.raw_digest=sha(&b);q.raw=Some(b)},
        "empty-raw"=>{q.raw=Some(vec![]);q.proof.raw_digest=sha(&[])},
        "invalid-id"=>{n.record="bad id".into();return d3_full(n)},
        "invalid-client"=>{n.client=Some("bad client");return d3_full(n)},
        "overlong-id"=>{n.record="x".repeat(97);return d3_full(n)},
        "version-null"=>{n.native_version=None;return d3_full(n)},
        "version-zero"=>{n.native_version=Some(0);return d3_full(n)},
        "version-over-safe"=>{n.native_version=Some(MAX_SAFE+1);return d3_full(n)},
        "wrong-unit-full"=>{n.raw_unit="kg";return d3_full(n)},
        "value-invalid"=>{n.raw_value="061000.0";return d3_full(n)},
        "value-zero"=>{n.raw_value="0.0";n.raw_bits=0;return d3_full(n)},
        "value-too-large"=>{n.raw_value="1000001.0";n.raw_bits=1000001.0_f64.to_bits() as i64;return d3_full(n)},
        "wrong-precision-full"=>{n.precision=2;return d3_full(n)},
        "wrong-bits-full"=>{n.raw_bits+=1;return d3_full(n)},
        "offset-null-full"=>{n.offset_seconds=None;n.offset_minutes=None;return d3_full(n)},
        "offset-nonminute-full"=>{n.offset_seconds=Some(28801);return d3_full(n)},
        "offset-mismatch-full"=>{n.offset_minutes=Some(0);return d3_full(n)},
        "offset-over-full"=>{n.offset_seconds=Some(54000);n.offset_minutes=Some(900);return d3_full(n)},
        "zone-full"=>{n.original_zone=Some("Asia/Shanghai");return d3_full(n)},
        "obs-subms-full"=>{n.observed_utc="2026-11-01T06:00:00.0001Z";return d3_full(n)},
        "obs-invalid-date"=>{n.observed_utc="2026-02-30T06:00:00Z";return d3_full(n)},
        "saved-subms-full"=>{n.source_saved_utc=Some("2026-11-02T06:00:00.0001Z");return d3_full(n)},
        "saved-missing"=>{n.source_saved_utc=None;return d3_full(n)},
        "invalid-metadata"=>{n.recording_method=99;return d3_full(n)},
        _=>panic!("unknown D3 fixture {c}")
    }q
}
struct D3Fact{result:Canon,origin_key:Option<Vec<u8>>}
struct D3Projection{session:D3Session,value:Option<&'static str>,unit:&'static str}
struct D3ProjectionPermit{current:bool,session:D3Session,value:Option<&'static str>,unit:&'static str}
fn d3_projection_fixture(c:&str)->(D3Projection,D3ProjectionPermit){
    let session=match c{"projection-owner-empty"=>D3Session{owner:"",..D3Session::default()},"projection-space-empty"=>D3Session{space:"",..D3Session::default()},_=>D3Session::default()};let p=D3Projection{session:session.clone(),value:if c=="projection-null"{None}else{Some("61000.0")},unit:"g"};
    let proof=D3ProjectionPermit{current:c!="projection-unapproved",session:if c=="projection-wrong-epoch"{D3Session{epoch:8,..session}}else{session},
        value:if c=="projection-wrong-value"{Some("62000.0")}else{p.value},unit:"g"};
    (p,proof)
}
fn d3_prior_case(c:&str)->Option<&'static str>{Some(match c{
    "same-revision-changed-value"=>"valid-value-changed","same-revision-changed-save"=>"valid-saved-changed","same-revision-changed-device"=>"valid-device-changed",
    "same-value-other-id"=>"valid-other-id","same-value-other-issuer"=>"valid-other-issuer","same-value-other-subject"=>"valid-other-subject","same-value-other-instance"=>"valid-other-instance",
    "exact-replay"=>"valid",_=>return None
})}
fn d3_relation(a:D3Fact,b:D3Fact)->String{
    let Some(x)=a.origin_key else{return a.result.status.into()};let Some(y)=b.origin_key else{return b.result.status.into()};
    if x!=y{return "DISTINCT_ORIGIN".into()}
    let Some(ab)=a.result.bytes else{return a.result.status.into()};let Some(bb)=b.result.bytes else{return b.result.status.into()};
    format!("SAME_ORIGIN|{}",if ab==bb{"REPLAY"}else{"REVISION_CONFLICT"})
}
fn d3_evaluate(c:&str,eval:fn(D3Request)->D3Fact,proj:fn(D3Projection,D3ProjectionPermit)->Canon)->String{
    if c.starts_with("projection-"){
        let(p,proof)=d3_projection_fixture(c);
        let hidden=match c{"projection-hidden-a"=>Some("hidden-a"),"projection-hidden-b"=>Some("hidden-b"),_=>None};
        let full=d3_original(&D3Native{device:hidden,..D3Native::default()});
        let z=proj(p,proof);
        if let Some(bytes)=&z.bytes{let s=string(bytes);assert!(hidden.is_none_or(|h|!s.contains(h)));assert!(!s.contains(&sha(&full)))}
        return z.line()
    }
    if c.starts_with("group-"){
        let next=match c{"group-time-mismatch"=>"mutate-time","group-exact-replay"=>"valid","group-change-value"=>"valid-value-changed","group-change-save"=>"valid-saved-changed","group-change-device"=>"valid-device-changed",_=>panic!("group fixture")};
        fn grouped(f:D3Fact)->Canon{let Some(b)=f.result.bytes else{return f.result};Canon::full("GROUP",frame("group",vec![("subject",val("subject-opaque")),("domain",val("measurement")),("author",val("author-replica")),("operation",val("op-weight")),("count",val(1)),("fact1",val(string(&b)))]))}
        return compare_stage(grouped(eval(d3_fixture("valid"))),grouped(eval(d3_fixture(next))),"GROUP_CONFLICT")
    }
    if let Some(v)=d3_prior_case(c){return d3_relation(eval(d3_fixture("valid")),eval(d3_fixture(v)))}
    eval(d3_fixture(c)).result.line()
}
