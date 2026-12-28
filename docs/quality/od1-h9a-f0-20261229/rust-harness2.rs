fn origin(s:&str)->OriginKey {
    let mut o=OriginKey{subject:"subject-a",domain:Domain::Observation,source:Source::Manual{replica:"replica-a",original_id:"native-1"}};
    match s {
        "manual"|"manualCopy"=>{},
        "provider"|"providerBridge"|"providerOther"=>o.source=Source::Provider{provider:"provider",region:"cn",issuer:if s=="providerOther"{"other"}else{"issuer"},instance:"instance",original_id:"native-1"},
        "file"|"fileOther"|"fileNewHash"=>o.source=Source::File{raw_byte_id:if s=="fileNewHash"{"synthetic-byte-proof-b"}else{"synthetic-byte-proof-a"},locator:if s=="fileOther"{"locator-b"}else{"locator-a"}},
        "foreign"=>o.subject="subject-b",
        "otherDomain"=>o.domain=Domain::Session,
        _=>panic!("unknown origin fixture")
    };o
}
fn revision(o:OriginKey,r:&'static str,p:Option<&'static str>,v:i32,raw:&'static str,fact:&'static str)->Revision{
    Revision{origin:o,revision:r,parent:p,action:if p.is_none(){Action::Add}else{Action::Edit},source_version:v,raw:RawProof{version:1,token:raw},fact:FactProof{version:1,token:fact}}
}
fn fixture(name:&str)->Batch{
    let first=revision(origin("manual"),"r1",None,1,"raw-r1","fact-r1");
    let second=revision(origin("manual"),"r2",Some("r1"),2,"raw-r2","fact-r2");
    let other=revision(origin("provider"),"p1",None,1,"raw-p1","fact-p1");
    let a=Batch{identity:BatchIdentity{protocol:"OD1",direction:"upload",scope:Scope{target:"target-a",subject:"subject-a"},binding:"bind",generation:1,source_instance:"source",batch_id:"a"},sequence:1,domain_version:1,canonical_version:1,mapping_version:1,proof:BatchProof{version:1,token:"batch-a"},group:Group{key:OperationKey{subject:"subject-a",domain:Domain::Observation,author_replica:"replica-a",operation_id:"op-a"},proof:GroupProof{version:1,token:"group-a"},members:vec![first.clone(),second.clone(),other.clone()]}};
    let mut b=a.clone(); b.identity.batch_id="b"; b.sequence=2; b.proof.token="batch-b"; b.group.key.operation_id="op-b"; b.group.proof.token="group-b"; b.group.members=vec![revision(origin("file"),"file-1",None,1,"raw-file-1","fact-file-1")];
    let mut r=a.clone();
    match name {
        "A"=>{},"B"=>return b,
        "AChanged"=>r.proof.token="changed-digest",
        "AGroup"=>r.group.proof.token="changed-group",
        "ASeq"=>r.sequence=3,
        "AOtherBatch"|"AOtherBatchGroup"|"AOtherBatchTrim"|"RawChangedOther"=>{
            r.identity.batch_id="new-batch";r.sequence=3;r.proof.token="new-batch";
            match name{"AOtherBatchGroup"=>r.group.proof.token="changed-group","AOtherBatchTrim"=>{r.group.members.pop();}, "RawChangedOther"=>r.group.members[0].raw.token="different",_=>{}}
        },
        "ARenew"=>{r.identity.binding="bind-new";r.identity.generation=2;r.identity.batch_id="renewed";r.proof.token="renewed"},
        "BReused"|"BFresh"=>{b.identity.binding="bind-new";b.identity.generation=2;b.sequence=1;return b},
        "BSlot1"=>{b.sequence=1;return b},
        "Clash"=>{let mut f=first.clone();f.fact.token="tampered-fact";b.group.members=vec![f];return b},
        "MissingParent"=>r.group.members=vec![second.clone(),other.clone()],
        "Duplicate"=>r.group.members=vec![first.clone(),first.clone()],
        "OldProtocol"=>r.identity.protocol="R0",
        "MapV2"=>r.mapping_version=2,
        "RawV2"=>{r.group.members=vec![first.clone()];r.group.members[0].raw.version=2},
        "FactV2"=>{r.group.members=vec![first.clone()];r.group.members[0].fact.version=2},
        "GroupV2"=>r.group.proof.version=2,
        "WireV2"=>r.proof.version=2,
        "ForeignFact"=>{r.group.members=vec![first.clone()];r.group.members[0].origin=origin("foreign")},
        "DomainFact"=>{r.group.members=vec![first.clone()];r.group.members[0].origin=origin("otherDomain")},
        "RebindClash"=>{let mut x=fixture("Clash");x.identity=fixture("ARenew").identity;x.sequence=1;return x},
        "Fork"|"Next"|"Stale"=>{b.group.members=vec![revision(origin("manual"),"r3",Some(if name=="Fork"{"r1"}else{"r2"}),if name=="Stale"{2}else{3},"raw-r3","fact-r3")];return b},
        "ExactFact"=>{b.group.members=vec![first.clone()];return b},
        "Limit100"|"Limit101"=>{let n=if name=="Limit100"{100}else{101};r.group.members=(0..n).map(|i|{let mut o=origin("manual");o.source=Source::Manual{replica:"replica-a",original_id:Box::leak(format!("native-{}",i+1).into_boxed_str())};revision(o,"initial",None,1,"raw-initial","fact-initial")}).collect()},
        "Reordered"=>r.group.members.reverse(),
        "ReorderedOther"=>{r=fixture("AOtherBatch");r.group.members.reverse()},
        "OtherTarget"=>r.identity.scope.target="target-b",
        _=>panic!("unknown batch")
    }r
}
fn permit(name:&str,b:&Batch,mode:&str)->Permit{
    let mut identity=b.identity.clone();if mode=="wrongTarget"{identity.scope.target="wrong"}
    let mut expected=b.clone();if mode=="wrongBody"{expected.proof.token="unapproved"}
    Permit{current:mode!="revoked",identity,partition:if matches!(name,"A"|"AChanged"|"AGroup"|"ASeq"|"ARenew"|"BReused"|"OtherTarget"){"permit-a".to_string()}else{format!("permit-{name}")},expected}
}
fn read_proof(b:&Batch,mode:&str)->ReadProof{
    let mut scope=b.identity.scope.clone();if mode=="wrongScope"{scope.target="wrong"}
    ReadProof{current:!matches!(mode,"denied"|"revoked"),scope,original_binding:b.identity.binding,original_generation:if mode=="wrongGeneration"{b.identity.generation+1}else{b.identity.generation}}
}
fn main(){
    let file=std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();let mut pass=0usize;let mut total=0usize;
    for line in file.lines().filter(|l|!l.is_empty()&&!l.starts_with('#')).skip(1){
        let row:Vec<_>=line.split('\t').collect();assert_eq!(row.len(),3);let mut ledger=Ledger::new();
        let actual=row[1].split(';').map(|command|{
            let p:Vec<_>=command.split_whitespace().collect();let name=*p.get(1).unwrap_or(&"");let mode=*p.get(2).unwrap_or(&"");
            match p[0]{
                "origin"=>if origin(name)==origin(mode){"SAME"}else{"DISTINCT"}.to_string(),
                "identity"=>if fixture(name).identity==fixture(mode).identity{"SAME"}else{"DISTINCT"}.to_string(),
                "operation"=>if fixture(name).group.key==fixture(mode).group.key{"SAME"}else{"DISTINCT"}.to_string(),
                "stats"=>ledger.stats(),
                _=>{let batch=fixture(name);let grant=permit(name,&batch,mode);let proof=read_proof(&batch,mode);
                    match p[0]{
                        "stage"=>ledger.stage(&batch,&grant).to_string(),
                        "commit"=>ledger.settle(&batch,&grant,true,mode=="failSecond").to_string(),
                        "reject"=>ledger.settle(&batch,&grant,false,false).to_string(),
                        "lookup"=>ledger.lookup(&batch,&proof,false).to_string(),
                        "reconcile"=>ledger.lookup(&batch,&proof,true).to_string(),
                        "history"=>ledger.history(&batch,&proof).to_string(),
                        "water"=>ledger.water(&batch,&proof),
                        _=>panic!("unknown command")
                    }
                }
            }
        }).collect::<Vec<_>>().join("|");
        total+=1;if actual==row[2]{pass+=1}else{eprintln!("FAIL {} expected={} actual={}",row[0],row[2],actual)}
        println!("{}\t{}",row[0],actual);
    }
    println!("RESULT {pass}/{total}");assert_eq!(pass,total);
}
