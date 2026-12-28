//! No database, network, IPC, credentials or receipt publication.
//! This is a trusted synthetic local review planner, not a wire format or validator.
use std::{cell::Cell,collections::HashSet};

#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
enum Kind {Pressure,OxygenPoint,OxygenSeries,BodyFat,Temperature,HeartPoint,HeartSeries,SportHeartSeries,GlucosePoint,CgmSeries}
#[derive(Clone,Debug,PartialEq,Eq,Hash)]
struct Source {
    account:&'static str,member:&'static str,binding:&'static str,namespace:&'static str,instance:&'static str,issuer:&'static str,
}
#[derive(Clone,Debug,PartialEq,Eq)]
struct Fact {
    id:&'static str,client:&'static str,kind:Kind,revision:u64,
    start_ms:i64,end_exclusive:Option<i64>,sample_times:Vec<i64>,
    // Opaque immutable synthetic read projection evidence; no converter, generator or encoder.
    raw_evidence:&'static str,
}
#[derive(Clone,Debug,PartialEq,Eq)]
struct Batch {
    synthetic_protocol:&'static str,source:Source,epoch:u32,generation:u32,id:&'static str,
    facts:Vec<Fact>,
}
#[derive(Clone)]
struct Grant {
    source:Source,epoch:u32,generation:u32,from:i64,until:i64,
    read:bool,foreground:bool,self_system:bool,live:bool,metrics:Vec<Kind>,
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
enum Label {Insert,Unchanged,Revision}
#[derive(Debug,PartialEq,Eq)]
enum Decision {Denied,Review,Seen,Preview(Vec<Label>)}
trait ReadOnly {
    // Trusted native history only; not event-chosen paths. Receipt generation is explicit.
    fn receipt(&self,source:&Source,generation:u32,id:&str)->std::result::Result<Option<Batch>,()>;
    // Generation is omitted here so authorized renewal does not create duplicate facts.
    fn latest(&self,source:&Source,id:&str)->std::result::Result<Option<Fact>,()>;
}
fn token(s:&str)->bool {
    (1..=96).contains(&s.len())&&s.as_bytes()[0].is_ascii_alphanumeric()&&s.bytes().all(|b|b.is_ascii_alphanumeric()||b":._-".contains(&b))
}
const MAX_REVISION:u64=9_007_199_254_740_991;
const MAX_BATCH_RECORDS:usize=100;
const MAX_SERIES_POINTS:usize=4096;
const MAX_EVIDENCE_BYTES:usize=2*1024*1024;
fn eligible(f:&Fact,g:&Grant)->bool{
    let series=matches!(f.kind,Kind::OxygenSeries|Kind::HeartSeries|Kind::SportHeartSeries|Kind::CgmSeries);
    if !g.metrics.contains(&f.kind)||!token(f.id)||!token(f.client)||!(1..=MAX_REVISION).contains(&f.revision)||
        f.raw_evidence.is_empty()||f.raw_evidence.len()>MAX_EVIDENCE_BYTES||f.start_ms<g.from||f.start_ms>=g.until{return false}
    if !series{return f.end_exclusive.is_none()&&f.sample_times.is_empty()}
    let Some(end)=f.end_exclusive else{return false};
    f.start_ms<end&&end<=g.until&&(1..=MAX_SERIES_POINTS).contains(&f.sample_times.len())&&
        f.sample_times.iter().all(|t|*t>=f.start_ms&&*t<end)&&f.sample_times.windows(2).all(|p|p[0]<p[1])
}
fn plan(b:&Batch,g:&Grant,history:&dyn ReadOnly)->Decision {
    // Typed payload validation and authority are prerequisites outside this test adapter.
    // Do not query receipt/facts until the entire batch proves its native scope.
    if b.synthetic_protocol!="local-preview-only"||!g.read||!g.self_system||!g.foreground||!g.live||
        b.source!=g.source||b.epoch!=g.epoch||b.epoch==0||b.generation!=g.generation||b.generation==0||
        g.from>=g.until||!token(b.id)||![b.source.account,b.source.member,b.source.binding,b.source.namespace,b.source.instance,b.source.issuer].iter().all(|s|token(s))||
        !(1..=MAX_BATCH_RECORDS).contains(&b.facts.len()){return Decision::Denied}
    let mut identities=HashSet::new();let mut bytes=0;
    for f in &b.facts {
        if !eligible(f,g)||!identities.insert(f.id){return Decision::Denied}
        bytes+=f.raw_evidence.len();if bytes>MAX_EVIDENCE_BYTES{return Decision::Denied}
    }
    // A read failure, mismatch, or corrupt/unverifiable predecessor is neutral review,
    // never an assertion of non-delivery. No ACK, writes, or partial labels are returned.
    match history.receipt(&b.source,b.generation,b.id) {
        Err(())=>return Decision::Review,
        Ok(Some(p))=>return if p==*b{Decision::Seen}else{Decision::Review},
        Ok(None)=>{}
    }
    let mut out=Vec::with_capacity(b.facts.len());
    for f in &b.facts{
        match history.latest(&b.source,f.id){
            Err(())=>return Decision::Review,
            Ok(None)=>out.push(Label::Insert),
            Ok(Some(old))=>{
                if old.id!=f.id||old.kind!=f.kind||old.client!=f.client||!eligible(&old,g){return Decision::Review}
                if old==*f{out.push(Label::Unchanged)}
                else if f.revision>old.revision{out.push(Label::Revision)}
                else{return Decision::Review}
            }
        }
    }
    Decision::Preview(out)
}
#[derive(Default)]
struct History {
    receipts:Vec<Batch>, facts:Vec<(Source,Fact)>,reads:Cell<usize>,fail:bool,
}
impl ReadOnly for History {
    fn receipt(&self,s:&Source,g:u32,id:&str)->std::result::Result<Option<Batch>,()> {
        self.reads.set(self.reads.get()+1);
        if self.fail{return Err(())}Ok(self.receipts.iter().find(|x|&x.source==s&&x.generation==g&&x.id==id).cloned())
    }
    fn latest(&self,s:&Source,id:&str)->std::result::Result<Option<Fact>,()>{
        self.reads.set(self.reads.get()+1);
        if self.fail{return Err(())}Ok(self.facts.iter().find(|(scope,f)|scope==s&&f.id==id).map(|(_,f)|f.clone()))
    }
}
fn baseline()->(Batch,Grant) {
    let source=Source{account:"acct-a",member:"member-a",binding:"bind-a",namespace:"candidate.p2",instance:"phone-a",issuer:"fixture.writer"};
    let mut b=Batch{synthetic_protocol:"local-preview-only",source:source.clone(),epoch:1,generation:1,id:"batch-a",facts:vec![Fact{
        id:"source-fact-1",client:"client-1",kind:Kind::Temperature,revision:1,start_ms:1,end_exclusive:None,sample_times:vec![],raw_evidence:"98.060 °F",
    }]};
    b.facts.push(Fact{id:"source-fact-2",client:"client-2",kind:Kind::CgmSeries,revision:1,start_ms:1,end_exclusive:Some(4),sample_times:vec![1,3],raw_evidence:"99.00 mg/dL;101.0 mg/dL"});
    let g=Grant{source,epoch:1,generation:1,from:0,until:5,read:true,foreground:true,self_system:true,live:true,metrics:vec![Kind::Temperature,Kind::CgmSeries]};
    (b,g)
}
#[test]
fn all_or_nothing_scope_gate_precedes_any_history() {
    let (b,g)=baseline();
    for i in 0..19{
        let(mut b,mut g)=(b.clone(),g.clone());
        match i{
            0=>g.live=false,1=>g.foreground=false,2=>g.read=false,3=>g.self_system=false,
            4=>b.source.account="other",5=>b.source.member="other",6=>b.source.binding="other",
            7=>b.source.namespace="other",8=>b.source.instance="other",9=>b.source.issuer="other",
            10=>b.epoch=2,11=>b.generation=2,12=>b.synthetic_protocol="unknown",
            13=>g.metrics=vec![Kind::Temperature],14=>b.facts[1].sample_times.push(4),
            15=>b.facts[1].end_exclusive=Some(6),16=>b.facts[0].start_ms=5,
            17=>b.facts[1].id=b.facts[0].id,18=>b.facts[1].sample_times=vec![2,1],
            _=>unreachable!(),
        }
        let h=History::default();assert_eq!(plan(&b,&g,&h),Decision::Denied,"case {i}");assert_eq!(h.reads.get(),0,"case {i}");
    }
}
#[test]
fn new_preview_and_exact_replay_do_not_publish_ack(){
    let (b,g)=baseline();let h=History::default();
    assert_eq!(plan(&b,&g,&h),Decision::Preview(vec![Label::Insert,Label::Insert]));
    assert_eq!(h.reads.get(),3);
    let h=History{receipts:vec![b.clone()],..History::default()};
    assert_eq!(plan(&b,&g,&h),Decision::Seen);assert_eq!(h.reads.get(),1);
    let mut changed=b.clone();changed.facts[0].raw_evidence="37.1 °C";
    assert_eq!(plan(&changed,&g,&h),Decision::Review);
}
#[test]
fn conflicting_versions_never_return_partial_projection(){
    let (b,g)=baseline();let prior=b.facts[1].clone();
    for i in 0..4{
        let mut b=b.clone();let mut old=prior.clone();
        match i{
            0=>b.facts[1].raw_evidence="changed-without-revision",
            1=>old.revision=2,2=>b.facts[1].client="replacement-client",
            3=>old.kind=Kind::HeartSeries,
            _=>unreachable!(),
        }
        let h=History{facts:vec![(b.source.clone(),old)],..History::default()};
        assert_eq!(plan(&b,&g,&h),Decision::Review,"case {i}");
    }
}
#[test]
fn generation_renewal_distinct_receipt_same_source_and_literal_raw(){
    let (mut b,mut g)=baseline();
    let prior=b.clone();
    let mut h=History{receipts:vec![prior.clone()],facts:prior.facts.iter().map(|f|(b.source.clone(),f.clone())).collect(),..History::default()};
    // Old grant cannot authorize new generation, even though facts are already recorded.
    b.generation=2;
    assert_eq!(plan(&b,&g,&h),Decision::Denied);assert_eq!(h.reads.get(),0);
    g.generation=2;
    assert_eq!(plan(&b,&g,&h),Decision::Preview(vec![Label::Unchanged,Label::Unchanged]));
    // Only the same client and strictly newer revision may advance. Raw retained independently.
    b.facts[1].revision=2;
    b.facts[1].raw_evidence="4.100 mmol/L";
    assert_eq!(plan(&b,&g,&h),Decision::Preview(vec![Label::Unchanged,Label::Revision]));
    assert_eq!(h.facts[1].1.raw_evidence,"99.00 mg/dL;101.0 mg/dL");
    h.facts[1].1.client="other-client";
    assert_eq!(plan(&b,&g,&h),Decision::Review);
}
#[test]
fn every_supported_kind_remains_local_review_candidate() {
    let (mut b,mut g)=baseline();
    for kind in [Kind::Pressure,Kind::OxygenPoint,Kind::OxygenSeries,Kind::BodyFat,Kind::Temperature,Kind::HeartPoint,
        Kind::HeartSeries,Kind::SportHeartSeries,Kind::GlucosePoint,Kind::CgmSeries]{
        b.facts.truncate(1);b.facts[0].kind=kind;g.metrics=vec![kind];
        let series=matches!(kind,Kind::OxygenSeries|Kind::HeartSeries|Kind::SportHeartSeries|Kind::CgmSeries);
        b.facts[0].end_exclusive=series.then_some(4);b.facts[0].sample_times=if series{vec![1,3]}else{vec![]};
        assert_eq!(plan(&b,&g,&History::default()),Decision::Preview(vec![Label::Insert]));
    }
}
#[test]
fn unavailable_or_out_of_scope_history_is_neutral_review() {
    let (b,g)=baseline();
    let h=History{fail:true,..History::default()};
    assert_eq!(plan(&b,&g,&h),Decision::Review);assert_eq!(h.reads.get(),1);
    let mut old=b.facts[0].clone();old.start_ms=-1;
    let h=History{facts:vec![(b.source.clone(),old)],..History::default()};
    assert_eq!(plan(&b,&g,&h),Decision::Review);
    // A coherent grant for an unrelated source cannot reuse an old source's receipts.
    let mut b=b.clone();let mut g=g.clone();let h=History{receipts:vec![b.clone()],facts:b.facts.iter().map(|f|(b.source.clone(),f.clone())).collect(),..History::default()};
    b.source.binding="new-binding";g.source=b.source.clone();
    assert_eq!(plan(&b,&g,&h),Decision::Preview(vec![Label::Insert,Label::Insert]));
}
#[test]
fn unknown_ids_versions_and_oversized_series_never_access_history(){
    let (base,g)=baseline();
    for i in 0..6{
        let mut b=base.clone();
        match i{
            0=>b.id="?",
            1=>b.facts[0].client="",
            2=>b.facts[0].revision=0,
            3=>b.facts[0].revision=MAX_REVISION+1,
            4=>b.facts[1].sample_times=vec![1;MAX_SERIES_POINTS+1],
            5=>b.facts[1].raw_evidence="",
            _=>unreachable!(),
        }
        let h=History::default();assert_eq!(plan(&b,&g,&h),Decision::Denied,"case {i}");assert_eq!(h.reads.get(),0);
    }
}

