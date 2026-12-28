use sha2::{Digest,Sha256};
include!("model.rs");
fn main(){
    let data=std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let (mut pass,mut total)=(0,0);
    for line in data.lines().skip(1){
        let (id,expected)=line.split_once('\t').unwrap();let got=evaluate(id);total+=1;
        if got==expected{pass+=1}else{eprintln!("FAIL {id} expected-class={} actual-class={}",expected.split('|').next().unwrap(),got.split('|').next().unwrap())}
        println!("{id}\t{got}");
    }
    println!("RESULT {pass}/{total}");assert_eq!(pass,total);
}
