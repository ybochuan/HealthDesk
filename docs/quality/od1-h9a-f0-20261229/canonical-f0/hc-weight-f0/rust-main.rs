use sha2::{Digest,Sha256};
include!("d2.rs");
include!("fixtures.rs");
include!("model.rs");
fn main(){
    let data=std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let(mut ok,mut total)=(0,0);
    for line in data.lines().skip(1){
        let (id,expected)=line.split_once('\t').unwrap();let got=evaluate_d3(id);total+=1;
        if expected==got{ok+=1}else{eprintln!("FAIL {id} expected={} actual={}",expected.split('|').next().unwrap(),got.split('|').next().unwrap())}
        println!("{id}\t{got}");
    }
    println!("RESULT {ok}/{total}");assert_eq!(ok,total)
}
