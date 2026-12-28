// Pure in-memory oracle; no production wire, storage, auth or receipts.
#[derive(Clone,Copy,PartialEq,Eq)] enum Phase{Staged,Rejected,Committed}
#[derive(Clone,PartialEq,Eq,Hash)] struct Stream{protocol:&'static str,direction:&'static str,scope:Scope,binding:&'static str,generation:i32,instance:&'static str}
impl BatchIdentity{fn stream(&self)->Stream{Stream{protocol:self.protocol,direction:self.direction,scope:self.scope.clone(),binding:self.binding,generation:self.generation,instance:self.source_instance}}}
type ScopedOp=(Scope,OperationKey);
type ScopedOrigin=(Scope,OriginKey);
type RevisionKey=(ScopedOrigin,&'static str);
type PermitKey=(Scope,String);
#[derive(PartialEq,Eq)] struct SyntheticProof{identity:BatchIdentity,wire:BatchProof,operation:OperationKey,group:GroupProof,members:HashSet<Revision>}
struct Record{batch:Batch,permit:PermitKey,phase:Phase,receipt:Option<SyntheticProof>,history_confirmed:bool}
impl Record{
    fn synthetic_receipt(&self)->SyntheticProof{
        SyntheticProof{identity:self.batch.identity.clone(),wire:self.batch.proof.clone(),operation:self.batch.group.key.clone(),group:self.batch.group.proof.clone(),members:self.batch.group.members.iter().cloned().collect()}
    }
}
#[derive(Default)] struct Ledger{
    records:HashMap<BatchIdentity,Record>,ops:HashMap<ScopedOp,BatchIdentity>,reserved:HashMap<PermitKey,BatchIdentity>,consumed:HashSet<PermitKey>,
    heads:HashMap<ScopedOrigin,Revision>,revisions:HashMap<RevisionKey,Revision>
}
fn permit_ok(b:&Batch,p:&Permit)->bool{p.current&&p.identity==b.identity&&p.expected==*b}
fn read_ok(b:&Batch,p:&ReadProof)->bool{p.current&&p.scope==b.identity.scope&&p.original_binding==b.identity.binding&&p.original_generation==b.identity.generation}
fn supported(b:&Batch)->bool{
    b.identity.protocol=="OD1"&&b.identity.direction=="upload"&&b.domain_version==1&&b.canonical_version==1&&b.mapping_version==1&&b.proof.version==1&&
    b.group.proof.version==1&&b.group.members.iter().all(|r|r.raw.version==1&&r.fact.version==1)
}
fn valid_group(b:&Batch)->bool{
    b.sequence>0&&(1..=100).contains(&b.group.members.len())&&b.group.key.subject==b.identity.scope.subject&&
    b.group.members.iter().all(|r|r.origin.subject==b.group.key.subject&&r.origin.domain==b.group.key.domain&&r.source_version>0)&&
    b.group.members.iter().map(|r|(&r.origin,r.revision)).collect::<HashSet<_>>().len()==b.group.members.len()
}
fn same_group(a:&Group,b:&Group)->bool{a.key==b.key&&a.proof==b.proof&&a.members.len()==b.members.len()&&a.members.iter().collect::<HashSet<_>>()==b.members.iter().collect::<HashSet<_>>()}
fn op(b:&Batch)->ScopedOp{(b.identity.scope.clone(),b.group.key.clone())}
fn pk(b:&Batch,p:&Permit)->PermitKey{(b.identity.scope.clone(),p.partition.clone())}
impl Ledger{
    fn new()->Self{Self::default()}
    fn exact(&self,b:&Batch)->Option<&Record>{self.records.get(&b.identity).filter(|r|&r.batch==b)}
    fn stage(&mut self,b:&Batch,p:&Permit)->&'static str{
        if !permit_ok(b,p){return "DENIED"} // Must precede history lookup.
        if let Some(r)=self.records.get(&b.identity){
            if &r.batch!=b{return "BATCH_CONFLICT"}
            return if r.phase==Phase::Staged{"ALREADY_STAGED"}else{"ALREADY_TERMINAL"}
        }
        if !supported(b){return "UNSUPPORTED"}
        if !valid_group(b){return "INVALID_GROUP"}
        if let Some(id)=self.ops.get(&op(b)){
            let r=&self.records[id];
            if !same_group(&r.batch.group,&b.group)||r.batch.domain_version!=b.domain_version||r.batch.canonical_version!=b.canonical_version||r.batch.mapping_version!=b.mapping_version{return "OP_CONFLICT"}
            return if r.phase==Phase::Rejected{"TERMINAL_OPERATION"}else if r.phase==Phase::Committed&&r.history_confirmed{"OP_REPLAY"}else{"RECONCILE_ORIGINAL"}
        }
        // A fresh authorization/operation cannot supersede an unresolved original revision.
        let wanted:HashSet<_>=b.group.members.iter().map(|r|(&r.origin,r.revision)).collect();
        if self.records.values().any(|prior|prior.batch.identity.scope==b.identity.scope&&
            (prior.phase==Phase::Staged||prior.phase==Phase::Committed&&!prior.history_confirmed)&&
            prior.batch.group.members.iter().any(|r|wanted.contains(&(&r.origin,r.revision)))){return "RECONCILE_ORIGINAL"}
        let permit=pk(b,p);
        if self.consumed.contains(&permit){return "PERMIT_CONSUMED"}
        if self.reserved.contains_key(&permit){return "PERMIT_RESERVED"}
        if self.records.values().any(|r|r.batch.identity.stream()==b.identity.stream()&&r.batch.sequence==b.sequence){return "SEQUENCE_CONFLICT"}
        self.ops.insert(op(b),b.identity.clone());
        self.reserved.insert(permit.clone(),b.identity.clone());
        self.records.insert(b.identity.clone(),Record{batch:b.clone(),permit,phase:Phase::Staged,receipt:None,history_confirmed:false});
        "STAGED"
    }
    fn settle(&mut self,b:&Batch,p:&Permit,commit:bool,fail_second:bool)->&'static str{
        if !permit_ok(b,p){return "DENIED"}
        let Some(r)=self.records.get_mut(&b.identity).filter(|r|&r.batch==b)else{return "NOT_PROVEN"};
        if r.permit!=pk(b,p){return "DENIED"}
        if r.phase!=Phase::Staged{return "ALREADY_TERMINAL"}
        if !commit{r.phase=Phase::Rejected;return "SIM_REJECTED"}
        if self.consumed.contains(&r.permit){return "PERMIT_CONSUMED"}
        let mut heads=self.heads.clone();let mut revisions=self.revisions.clone();
        for (i,rev) in r.batch.group.members.iter().enumerate(){
            let origin=(r.batch.identity.scope.clone(),rev.origin.clone());let key=(origin.clone(),rev.revision);
            if let Some(old)=revisions.get(&key){return if old==rev{"FACT_REPLAY"}else{"FACT_CONFLICT"}}
            match heads.get(&origin){
                None if rev.action!=Action::Add||rev.parent.is_some()=>return "MISSING_PARENT",
                Some(h) if rev.action!=Action::Edit||rev.parent!=Some(h.revision)||rev.source_version<=h.source_version=>return "FACT_CONFLICT",
                _=>{}
            }
            revisions.insert(key,rev.clone());heads.insert(origin,rev.clone());
            if fail_second&&i==1{return "ROLLED_BACK"}
        }
        // Single pure-model state transition, never a claim about native atomicity or durability.
        self.heads=heads;self.revisions=revisions;self.consumed.insert(r.permit.clone());
        r.receipt=Some(r.synthetic_receipt());r.phase=Phase::Committed;
        "SIM_COMMITTED"
    }
    fn lookup(&mut self,b:&Batch,p:&ReadProof,reconcile:bool)->&'static str{
        if !read_ok(b,p){return "DENIED"}
        let Some(r)=self.records.get_mut(&b.identity).filter(|r|&r.batch==b)else{return "NOT_PROVEN"};
        if r.phase!=Phase::Committed||r.receipt.as_ref()!=Some(&r.synthetic_receipt()){return "NOT_PROVEN"}
        if reconcile{r.history_confirmed=true}
        "HISTORICAL_PROOF"
    }
    fn history(&self,b:&Batch,p:&ReadProof)->&'static str{
        if !read_ok(b,p){return "DENIED"}
        if self.exact(b).is_some_and(|r|r.history_confirmed){"CONFIRMED_HISTORY"}else{"UNRESOLVED"}
    }
    fn water(&self,b:&Batch,p:&ReadProof)->String{
        if !read_ok(b,p){return "DENIED".into()}
        let states:HashMap<_,_>=self.records.values().filter(|r|r.batch.identity.stream()==b.identity.stream()).map(|r|(r.batch.sequence,r.phase)).collect();
        let(mut staged,mut processed)=(0,0);
        while states.contains_key(&(staged+1)){staged+=1}
        while states.get(&(processed+1)).is_some_and(|p|*p!=Phase::Staged){processed+=1}
        let mut applied:Vec<_>=states.iter().filter(|(_,p)|**p==Phase::Committed).map(|(s,_)|*s).collect();applied.sort_unstable();
        let committed=if applied.is_empty(){"-".to_string()}else{applied.iter().map(i32::to_string).collect::<Vec<_>>().join("+")};
        format!("{staged},{processed},{committed}")
    }
    // Global counts are local test introspection; never user-facing.
    fn stats(&self)->String{format!("{},{},{},{}",self.heads.len(),self.revisions.len(),self.records.values().filter(|r|r.receipt.is_some()).count(),self.consumed.len())}
}
