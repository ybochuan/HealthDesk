fn evaluate(id:&str)->String {
    if id!="sha-abc"{return "UNIMPLEMENTED".into()}
    let b=b"abc";
    format!("SHA|{}|{:x}|616263",b.len(),Sha256::digest(b))
}
