use std::{env,fs};
use base64::{Engine,engine::general_purpose::STANDARD};
use minisign_verify::{PublicKey,Signature};
fn decoded(p:&str) -> String {
    String::from_utf8(STANDARD.decode(fs::read_to_string(p).expect("read public input").trim()).expect("base64 decode")).expect("utf8 decode")
}
fn matches_version(sig:&Signature, expected:&str) -> bool {
    sig.trusted_comment().split('\t').find_map(|f|f.strip_prefix("version:"))==Some(expected)
}
fn main() {
    let a:Vec<String>=env::args().collect();
    assert_eq!(a.len(),5,"public key, signature, installer and expected version only");
    let pk=PublicKey::decode(&decoded(&a[1])).expect("public key decode");
    let sig=Signature::decode(&decoded(&a[2])).expect("signature decode");
    let mut data=fs::read(&a[3]).expect("candidate read");
    pk.verify(&data,&sig,true).expect("signature verification");
    assert!(matches_version(&sig,&a[4]),"required signed version mismatch");
    assert!(!matches_version(&sig,"999.0.0"),"wrong version accepted");
    data[0]^=1;
    assert!(pk.verify(&data,&sig,true).is_err(),"changed installer accepted");
    println!("Exact signed installer verified; signed version {}; wrong version rejected; changed bytes rejected", &a[4]);
}