use std::collections::{BTreeMap,BTreeSet,HashMap};
const MAX_SAFE:i64=9_007_199_254_740_991;
fn hex(b:&[u8])->String{b.iter().map(|x|format!("{x:02x}")).collect()}
fn sha(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
fn val(v:impl ToString)->Option<String>{Some(v.to_string())}
fn frame(layer:&str,fields:Vec<(&str,Option<String>)>)->Vec<u8>{
    let mut out=format!("HDOD1-F0/1:{layer};").into_bytes();
    for (name,value) in fields{
        out.extend_from_slice(name.as_bytes());out.push(b'=');
        match value{
            None=>out.extend_from_slice(b"N;"),
            Some(s)=>{out.extend_from_slice(format!("T{}:",s.len()).as_bytes());out.extend_from_slice(s.as_bytes());out.push(b';')}
        }
    }out
}
fn string(b:&[u8])->String{std::str::from_utf8(b).unwrap().to_string()}
struct Canon{status:&'static str,bytes:Option<Vec<u8>>}
impl Canon{
    fn status(s:&'static str)->Self{Self{status:s,bytes:None}}
    fn full(s:&'static str,b:Vec<u8>)->Self{Self{status:s,bytes:Some(b)}}
    fn line(self)->String{match self.bytes{Some(b)=>format!("{}|{}|{}|{}",self.status,b.len(),sha(&b),hex(&b)),None=>self.status.to_string()}}
}
#[derive(Clone)] struct Native{space:&'static str,kind:&'static str,issuer:&'static str,record:String,client:Option<&'static str>,version:Option<i64>,raw_value:&'static str,unit:&'static str,utc:&'static str,offset:Option<i32>,zone:Option<&'static str>}
impl Default for Native{fn default()->Self{Self{space:"space",kind:"weight",issuer:"o",record:"id".into(),client:Some("client"),version:Some(2),raw_value:"61000.0",unit:"g",utc:"2026-11-01T06:00:00Z",offset:Some(28800),zone:None}}}
#[derive(Clone)] struct Proof{current:bool,subject:Option<&'static str>,original_instance:Option<&'static str>,verified:bool,expected_kind:&'static str,expected_issuer:&'static str,expected_record:String}
impl Default for Proof{fn default()->Self{Self{current:true,subject:Some("subject-opaque"),original_instance:Some("verified-hc-origin-instance"),verified:true,expected_kind:"weight",expected_issuer:"o",expected_record:"id".into()}}}
#[derive(Clone)] struct Context{native:Native,proof:Proof,transport_hint:&'static str,region_hint:Option<&'static str>}
impl Default for Context{fn default()->Self{Self{native:Native::default(),proof:Proof::default(),transport_hint:"bridge-a",region_hint:None}}}
fn evidence(n:&Native,current:bool)->Canon{
    if !current{return Canon::status("DENIED")}
    let status=if n.issuer.trim().is_empty()||n.record.trim().is_empty(){"REVIEW_UNKNOWN_SOURCE"}
        else if n.client.is_none_or(|x|x.trim().is_empty()){"REVIEW_UNKNOWN_CLIENT"}
        else if n.version.is_none_or(|v|v<=0){"REVIEW_UNKNOWN_VERSION"}
        else if n.version.unwrap()>MAX_SAFE||n.record.len()>96{"REVIEW_NONPORTABLE"}
        else{"LOCAL_EVIDENCE_ONLY"};
    Canon::full(status,frame("native-evidence",vec![("space",val(n.space)),("namespace",val("android.hc.v1")),("kind",val(n.kind)),
        ("issuer",val(n.issuer)),("record",val(&n.record)),("client",n.client.map(str::to_string)),("nativeVersion",n.version.map(|v|v.to_string())),
        ("rawValue",val(n.raw_value)),("unit",val(n.unit)),("utc",val(n.utc)),("offsetSeconds",n.offset.map(|v|v.to_string())),("zone",n.zone.map(str::to_string))]))
}
fn origin(c:&Context)->Canon{
    let p=&c.proof;let n=&c.native;
    if !p.current{return Canon::status("DENIED")}
    if !p.verified||p.subject.is_none_or(|s|s.trim().is_empty())||p.original_instance.is_none_or(|s|s.trim().is_empty())||n.issuer.trim().is_empty()||n.record.trim().is_empty()||p.expected_kind!=n.kind||p.expected_issuer!=n.issuer||p.expected_record!=n.record{return Canon::status("REVIEW_NO_ORIGIN")}
    // Transport and region hints are explicitly ignored; cannot supply trusted instance/issuer/subject.
    Canon::full("ORIGIN",frame("origin",vec![("subject",p.subject.map(str::to_string)),("domain",val("measurement")),("sourceType",val("HC")),
        ("namespace",val("android.hc.v1")),("kind",val(n.kind)),("issuer",val(n.issuer)),("originalInstance",p.original_instance.map(str::to_string)),("record",val(&n.record))]))
}
fn raw(s:Option<&[u8]>)->Canon{
    let Some(b)=s else{return Canon::status("REVIEW_NO_RAW")};
    let Ok(s)=std::str::from_utf8(b) else{return Canon::status("REVIEW_INVALID_UTF8")};
    Canon::full("RAW",frame("raw",vec![("rawEvidenceType",val("fixture-exact-original-utf8")),("bytes",val(s))]))
}
#[derive(Clone)] struct Revision{context:Context,revision:&'static str,parent:Option<&'static str>,original_raw:Option<&'static str>}
fn f()->Revision{
    let mut context=Context::default();context.native.version=Some(1);
    Revision{context,revision:"r1",parent:None,original_raw:Some("体重|61000.0;g\r\n")}
}
fn f2()->Revision{let mut r=f();r.revision="r2";r.parent=Some("r1");r.context.native.version=Some(2);r}
fn key(r:&Revision)->Option<(String,&'static str)>{origin(&r.context).bytes.map(|b|(hex(&b),r.revision))}
fn fact(r:&Revision)->Canon{
    let o=origin(&r.context);let Some(ob)=o.bytes else{return o};
    let n=&r.context.native;
    if n.record.len()>96{return Canon::status("REVIEW_NONPORTABLE")}
    if n.client.is_none_or(|c|c.trim().is_empty())||n.version.is_none_or(|v|!(1..=MAX_SAFE).contains(&v)){return Canon::status("REVIEW_NATIVE_VERSION")}
    let q=raw(r.original_raw.map(str::as_bytes));let Some(rb)=q.bytes else{return q};
    Canon::full("FACT",frame("fact",vec![("origin",val(string(&ob))),("revision",val(r.revision)),("parent",r.parent.map(str::to_string)),
        ("action",val(if r.parent.is_none(){"ADD"}else{"EDIT"})),("sourceNativeVersion",val(n.version.unwrap())),("clientAnchor",n.client.map(str::to_string)),
        ("rawDigest",val(sha(&rb)))]))
}
fn group(members:Vec<Revision>)->Canon{
    if members.iter().any(|r|!r.context.proof.current){return Canon::status("DENIED")}
    if !(1..=100).contains(&members.len()){return Canon::status("REVIEW_GROUP")}
    if members.iter().any(|r|r.context.proof.subject!=Some("subject-opaque")){return Canon::status("REVIEW_SCOPE")}
    if members.iter().any(|r|r.context.native.kind!="weight"){return Canon::status("REVIEW_DOMAIN")}
    let mut by_key=BTreeMap::new();let mut proofs=BTreeMap::new();
    for r in members{
        let q=fact(&r);let Some(b)=q.bytes else{return q};let k=key(&r).unwrap();
        if by_key.insert(k.clone(),r).is_some(){return Canon::status("REVIEW_DUPLICATE")}
        proofs.insert(k,b);
    }
    let mut children=HashMap::new();
    for (k,r) in &by_key{
        if let Some(p)=r.parent{
            let Some(parent)=by_key.get(&(k.0.clone(),p))else{return Canon::status("REVIEW_PARENT")};
            if parent.context.native.client!=r.context.native.client{return Canon::status("REVIEW_ANCHOR")}
        }
        let count=children.entry((k.0.clone(),r.parent)).or_insert(0);
        *count+=1;if *count>1{return Canon::status("REVIEW_FORK")}
    }
    let mut remaining:BTreeSet<_>=by_key.keys().cloned().collect();let mut done=BTreeSet::new();let mut ordered=Vec::new();
    while !remaining.is_empty(){
        let Some(ready)=remaining.iter().find(|k|by_key[*k].parent.is_none_or(|p|done.contains(&(k.0.clone(),p)))).cloned()else{return Canon::status("REVIEW_CYCLE")};
        let r=&by_key[&ready];
        if let Some(p)=r.parent{
            if r.context.native.version.unwrap()<=by_key[&(ready.0.clone(),p)].context.native.version.unwrap(){return Canon::status("REVIEW_NATIVE_VERSION")}
        }
        ordered.push(string(&proofs[&ready]));remaining.remove(&ready);done.insert(ready);
    }
    let names:Vec<_>=(1..=ordered.len()).map(|i|format!("fact{i}")).collect();
    let mut fields=vec![("subject",val("subject-opaque")),("domain",val("measurement")),("author",val("author-replica")),("operation",val("op-a")),("count",val(ordered.len()))];
    fields.extend(names.iter().zip(ordered).map(|(n,b)|(n.as_str(),Some(b))));
    Canon::full("GROUP",frame("group",fields))
}
#[derive(Clone)] struct BatchIdentity{binding:&'static str,generation:i32}
impl Default for BatchIdentity{fn default()->Self{Self{binding:"binding-a",generation:1}}}
fn identity(id:&BatchIdentity)->Vec<u8>{
    frame("batch-identity",vec![("protocol",val("OD1")),("direction",val("upload")),("target",val("target-opaque")),("subject",val("subject-opaque")),
        ("binding",val(id.binding)),("generation",val(id.generation)),("sourceInstance",val("verified-hc-origin-instance")),("batchId",val("batch-a"))])
}
fn batch(g:Canon,id:BatchIdentity)->Canon{
    let Some(b)=g.bytes else{return g};
    Canon::full("CANDIDATE_BATCH",frame("candidate-batch",vec![("identity",val(string(&identity(&id)))),("domainVersion",val(1)),("mappingVersion",val(1)),
        ("sequence",val(1)),("groupDigest",val(sha(&b))),("group",val(string(&b)))]))
}
struct ApprovedProjection{current:bool,value:Option<&'static str>}
fn projection(p:ApprovedProjection)->Canon{
    if !p.current{return Canon::status("DENIED")}
    Canon::full("PROJECTION",frame("projection",vec![("projectionVersion",val(1)),("schema",val("weight-summary")),("approvedLineage",val("opaque-approved-lineage")),
        ("value",p.value.map(str::to_string)),("unit",val("g"))]))
}
fn compare_stage(first:Canon,second:Canon,label:&str)->String{
    let Some(a)=first.bytes else{return first.status.into()};let Some(b)=second.bytes else{return second.status.into()};
    format!("STAGED|{}",if a==b{"REPLAY_GROUP"}else{label})
}
fn native_case(id:&str)->Canon{
    let mut n=Native::default();
    match id{
        "native-valid"|"native-no-grant"|"native-zone-hint"=>{},
        "native-empty-source"=>n.record="".into(),
        "native-client-empty"=>n.client=Some(""),
        "native-beyond-int"=>n.version=Some(2147483648),
        "native-negative"=>n.version=Some(-1),
        "native-offset-null"=>n.offset=None,
        "native-offset-zero"=>n.offset=Some(0),
        "native-explicit-zone"=>n.zone=Some("Asia/Shanghai"),
        "native-max-safe"=>n.version=Some(MAX_SAFE),
        "native-over-safe"=>n.version=Some(MAX_SAFE+1),
        "native-max-long"=>n.version=Some(i64::MAX),
        "native-null-version"=>n.version=None,
        "native-no-client"=>{n.client=None;n.version=None},
        "native-long-id"=>n.record="x".repeat(97),
        "native-space-different"=>n.space="restored-space",
        "native-null-not-zero"=>n.version=Some(0),
        _=>panic!("unknown native fixture")
    };evidence(&n,id!="native-no-grant")
}
fn origin_case(id:&str)->Canon{
    let mut c=Context::default();
    match id{
        "origin-verified"=>{},
        "origin-transport-change"=>c.transport_hint="bridge-b",
        "origin-space-change"=>c.native.space="restored-space",
        "origin-region-hint-change"=>c.region_hint=Some("cn"),
        "origin-client-change"=>c.native.client=Some("other-client"),
        "origin-other-issuer"=>{c.native.issuer="other";c.proof.expected_issuer="other"},
        "origin-other-instance"=>c.proof.original_instance=Some("other-verified-instance"),
        "origin-other-subject"=>c.proof.subject=Some("subject-b"),
        "origin-other-kind"=>{c.native.kind="sleep";c.proof.expected_kind="sleep"},
        "origin-no-proof"=>c.proof.verified=false,
        "origin-provider-hint"=>{c.proof.original_instance=None;c.region_hint=Some("cn")},
        "origin-no-subject"=>c.proof.subject=None,
        "origin-unbound-issuer"=>c.native.issuer="other",
        "origin-unbound-record"=>c.native.record="wrong".into(),
        "origin-unbound-kind"=>c.native.kind="sleep",
        "origin-denied"=>c.proof.current=false,
        _=>panic!("unknown origin fixture")
    };origin(&c)
}
fn facts(id:&str)->Vec<Revision>{
    let mut a=f();let mut b=f2();let mut c=f();c.context.native.record="id-b".into();c.context.proof.expected_record="id-b".into();c.revision="p1";
    match id{
        "group-ordered"=>vec![a,b,c],
        "group-reversed"=>vec![c,b,a],
        "group-permuted"=>vec![b,c,a],
        "group-raw-change"=>{b.original_raw=Some("体重|62000.0;g\r\n");vec![a,b,c]},
        "group-dup"=>vec![a.clone(),a],
        "group-missing-parent"=>vec![b,c],
        "group-cross-origin-parent"=>{c.parent=Some("r1");vec![a,c]},
        "group-kind-mismatch"=>{c.context.native.kind="sleep";vec![a,c]},
        "group-cycle"=>{a.parent=Some("r2");vec![a,b]},
        "group-fork"=>{let mut d=b.clone();d.revision="r3";vec![a,b,d]},
        "group-client-changed"=>{b.context.native.client=Some("other-client");vec![a,b,c]},
        "group-other-subject"=>{c.context.proof.subject=Some("subject-b");vec![a,c]},
        "group-empty"=>vec![],
        "group-limit101"=>(1..=101).map(|i|{let mut x=f();x.context.native.record=format!("id-{i}");x.context.proof.expected_record=x.context.native.record.clone();x}).collect(),
        "group-stale"=>{b.context.native.version=Some(1);vec![a,b,c]},
        _=>panic!("unknown group fixture")
    }
}
fn evaluate(id:&str)->String{
    let g=|name|group(facts(name));
    if id.starts_with("native-"){return native_case(id).line()}
    if id.starts_with("origin-"){return origin_case(id).line()}
    if id.starts_with("group-"){return g(id).line()}
    if id=="stage-forward-reverse"{return compare_stage(g("group-ordered"),g("group-reversed"),"GROUP_CONFLICT")}
    if id=="stage-reverse-forward"{return compare_stage(g("group-reversed"),g("group-ordered"),"GROUP_CONFLICT")}
    if id=="stage-change"{return compare_stage(g("group-ordered"),g("group-raw-change"),"GROUP_CONFLICT")}
    if id=="batch-same-id-content-conflict"{return compare_stage(batch(g("group-ordered"),BatchIdentity::default()),batch(g("group-raw-change"),BatchIdentity::default()),"BATCH_CONFLICT")}
    let mut f1=f();
    let result=match id{
        "sha-abc"=>Canon::full("SHA",b"abc".to_vec()),
        "raw-utf8"=>raw(Some("体重|61000.0;g\r\n".as_bytes())),
        "raw-delimiter"=>raw(Some(b"a=;:N;\x00")),
        "raw-unicode-composed"=>raw(Some("\u{00e9}".as_bytes())),
        "raw-unicode-decomposed"=>raw(Some("e\u{0301}".as_bytes())),
        "raw-no-bytes"=>raw(None),
        "raw-invalid-unicode"=>raw(Some(&[0xed,0xa0,0x80])),
        "fact-valid"=>fact(&f1),
        "fact-advance"=>fact(&f2()),
        "fact-raw-change"=>{f1.original_raw=Some("体重|62000.0;g\r\n");fact(&f1)},
        "fact-anchor-change"=>{f1.context.native.client=Some("other-client");fact(&f1)},
        "fact-raw-lexical-change"=>{f1.original_raw=Some("体重|61000;g\r\n");fact(&f1)},
        "fact-beyond-int"=>{f1.context.native.version=Some(2147483648);fact(&f1)},
        "fact-max-safe"=>{f1.context.native.version=Some(MAX_SAFE);fact(&f1)},
        "fact-over-safe"=>{f1.context.native.version=Some(MAX_SAFE+1);fact(&f1)},
        "fact-null-version"=>{f1.context.native.version=None;fact(&f1)},
        "fact-long-id"=>{f1.context.native.record="x".repeat(97);f1.context.proof.expected_record=f1.context.native.record.clone();fact(&f1)},
        "fact-empty-client"=>{f1.context.native.client=Some("");fact(&f1)},
        "fact-no-client"=>{f1.context.native.client=None;fact(&f1)},
        "fact-native-only"=>{f1.original_raw=None;fact(&f1)},
        "batch-identity"|"batch-identity-payload-change"=>Canon::full("IDENTITY",identity(&BatchIdentity::default())),
        "batch-identity-generation-change"=>Canon::full("IDENTITY",identity(&BatchIdentity{binding:"binding-new",generation:2})),
        "batch-ordered"=>batch(g("group-ordered"),BatchIdentity::default()),
        "batch-reordered"=>batch(g("group-reversed"),BatchIdentity::default()),
        "batch-content-change"=>batch(g("group-raw-change"),BatchIdentity::default()),
        "batch-generation-change"=>batch(g("group-ordered"),BatchIdentity{binding:"binding-new",generation:2}),
        "projection-hidden-a"|"projection-hidden-b"|"projection-hidden-none"=>{
            let hidden=match id{"projection-hidden-a"=>Some("synthetic-secret-a"),"projection-hidden-b"=>Some("synthetic-secret-b"),_=>None};
            let full=format!("61000.0{}",hidden.unwrap_or(""));
            let z=projection(ApprovedProjection{current:true,value:Some("61000.0")});
            let rendered=string(z.bytes.as_ref().unwrap());
            assert!(hidden.is_none_or(|h|!rendered.contains(h)));
            assert!(!rendered.contains(&sha(raw(Some(full.as_bytes())).bytes.as_ref().unwrap())));
            z
        }
        "projection-visible-change"=>projection(ApprovedProjection{current:true,value:Some("62000.0")}),
        "projection-authorized-null"=>projection(ApprovedProjection{current:true,value:None}),
        "projection-unauthorized-null"=>projection(ApprovedProjection{current:false,value:None}),
        "projection-unauthorized"=>projection(ApprovedProjection{current:false,value:Some("61000.0")}),
        _=>panic!("unknown fixture")
    };result.line()
}
