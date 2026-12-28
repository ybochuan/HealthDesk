struct Ledger;
impl Ledger{
    fn new()->Self{Self}
    fn stage(&mut self,_:&Batch,_:&Permit)->&'static str{"UNIMPLEMENTED"}
    fn settle(&mut self,_:&Batch,_:&Permit,_:bool,_:bool)->&'static str{"UNIMPLEMENTED"}
    fn lookup(&mut self,_:&Batch,_:&ReadProof,_:bool)->&'static str{"NOT_PROVEN"}
    fn history(&self,_:&Batch,_:&ReadProof)->&'static str{"UNRESOLVED"}
    fn water(&self,_:&Batch,_:&ReadProof)->String{"0,0,-".into()}
    fn stats(&self)->String{"0,0,0,0".into()}
}
