use std::collections::{HashMap,HashSet};
#[derive(Clone,Copy,Debug,Eq,PartialEq,Hash)] enum Domain{Observation,Session}
#[derive(Clone,Debug,Eq,PartialEq,Hash)] enum Source{
    Manual{replica:&'static str,original_id:&'static str},
    Provider{provider:&'static str,region:&'static str,issuer:&'static str,instance:&'static str,original_id:&'static str},
    File{raw_byte_id:&'static str,locator:&'static str}
}
#[derive(Clone,Debug,Eq,PartialEq,Hash)] struct OriginKey{subject:&'static str,domain:Domain,source:Source}
#[derive(Clone,Debug,Eq,PartialEq,Hash)] struct OperationKey{subject:&'static str,domain:Domain,author_replica:&'static str,operation_id:&'static str}
#[derive(Clone,Debug,Eq,PartialEq,Hash)] struct Scope{target:&'static str,subject:&'static str}
#[derive(Clone,Debug,Eq,PartialEq,Hash)] struct BatchIdentity{protocol:&'static str,direction:&'static str,scope:Scope,binding:&'static str,generation:i32,source_instance:&'static str,batch_id:&'static str}
#[derive(Clone,Debug,Eq,PartialEq,Hash)] struct RawProof{version:i32,token:&'static str}
#[derive(Clone,Debug,Eq,PartialEq,Hash)] struct FactProof{version:i32,token:&'static str}
#[derive(Clone,Debug,Eq,PartialEq,Hash)] struct GroupProof{version:i32,token:&'static str}
#[derive(Clone,Debug,Eq,PartialEq,Hash)] struct BatchProof{version:i32,token:&'static str}
#[derive(Clone,Copy,Debug,Eq,PartialEq,Hash)] enum Action{Add,Edit}
#[derive(Clone,Debug,Eq,PartialEq,Hash)] struct Revision{origin:OriginKey,revision:&'static str,parent:Option<&'static str>,action:Action,source_version:i32,raw:RawProof,fact:FactProof}
#[derive(Clone,Debug,Eq,PartialEq)] struct Group{key:OperationKey,proof:GroupProof,members:Vec<Revision>}
#[derive(Clone,Debug,Eq,PartialEq)] struct Batch{identity:BatchIdentity,sequence:i32,domain_version:i32,canonical_version:i32,mapping_version:i32,proof:BatchProof,group:Group}
struct Permit{current:bool,identity:BatchIdentity,partition:String,expected:Batch}
struct ReadProof{current:bool,scope:Scope,original_binding:&'static str,original_generation:i32}
