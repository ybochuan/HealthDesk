//! Standalone harness of the actual pure decoder, with no Vault/DB/keys.
#[path="p1/core/src/private_space/sexual_health.rs"]
mod actual;
mod error_codes {
    pub const INPUT_INVALID:&str="input.invalid";
}
type Result<T> = std::result::Result<T,&'static str>;
use chrono::NaiveDate;
use serde_json::{Value,from_slice,to_value};
use std::{env,fs};

fn main() {
    let path=env::args().nth(1).expect("explicit synthetic fixture required");
    let root:Value=from_slice(&fs::read(path).expect("read synthetic fixture")).expect("fixture JSON");
    assert!(matches!(root["fixture"].as_str(),Some("synthetic-b2-x1/1"|"synthetic-b2-x1-edge/1")));
    let today=NaiveDate::parse_from_str(root["today"].as_str().expect("fixture day"),"%Y-%m-%d").expect("fixture day");
    for v in root["validation"].as_array().expect("synthetic validation rows") {
        let id=v["id"].as_str().expect("id");
        // Standalone wrapper version/mode has no corresponding desktop Event
        // argument. Do not call the old parser for unsupported wrapper modes.
        if v["contract"].as_str()!=Some("b2-desktop-event-v15/1")
            || !matches!(v["mode"].as_str(),Some("new"|"legacy-fixture-read")) {
            println!("{id}\tSKIP\t-");continue;
        }
        let raw=if let Some(hex)=v["rawHex"].as_str(){
            assert!(hex.len()%2==0);
            (0..hex.len()).step_by(2).map(|i|u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect::<Vec<_>>()
        }else{v["raw"].as_str().expect("raw").as_bytes().to_vec()};
        match actual::Event::decode(&raw,today) {
            Ok(event)=>{
                let (summary_day,summary_text)=event.summary_fields();
                let stored=to_value(event).expect("pure serialized projection");
                assert_eq!(stored["date"].as_str().unwrap(),summary_day);
                assert_eq!(stored["summary"].as_str().unwrap_or_default(),summary_text);
                let ok=v["project"].as_object().map_or(true,|expected|{
                    expected.iter().all(|(key,value)|{
                        // The TS unit helper derives the standard unit; not a persisted Event field.
                        if key=="unit" {return true;}
                        stored.get(key).or_else(||stored["details"].get(key))==Some(value)
                    })
                }) && v["rustProject"].as_object().map_or(true,|expected|{
                    expected.iter().all(|(key,value)|stored.get(key).or_else(||stored["details"].get(key))==Some(value))
                });
                println!("{id}\t1\t{}",if ok {"1"} else {"0"});
            }
            Err(_)=>println!("{id}\t0\t-")
        }
    }
}
