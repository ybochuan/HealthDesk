"""Exact-source Rust oracle extractor; only pure selected structs/functions. No product writes.
The wrapper below constructs synthetic inputs, not storage or session authority."""
from pathlib import Path
import hashlib,sys
src=Path(sys.argv[1])/"p1/core/src"; dst=Path(sys.argv[2]); dst.mkdir(parents=True,exist_ok=True)
locked={"lib.rs":"d8ac3b8dd06542d61a5595350cf2402e427cb7d6","error_codes.rs":"038197f73672e71e8eb88962a2181987099b89b4","sleep.rs":"a8c74313a18da79295b99c644f31aa005da5ede9","medication.rs":"0d4dcb4437114ec61774f7b413cd268922d42522","episode.rs":"2eabae5a3bff9fac5f0bbd6a53642a207678aee5","alerts.rs":"87c5cecf9a32152f07ab4cbb85a3946373e2f408","lifestyle.rs":"b67b4699cd46fd9ffd39e15d83309cc874709aeb"}
data={}
for path,expected in locked.items():
    raw=(src/path).read_bytes()
    actual=hashlib.sha1(b"blob "+str(len(raw)).encode()+b"\0"+raw).hexdigest()
    if actual!=expected: raise SystemExit(f"source mismatch {path}: {actual}")
    data[path]=raw.decode("utf-8").splitlines(keepends=True)
def cut(n,lo,hi): return "".join(data[n][lo-1:hi])
out=[]
out.append("use serde::{Serialize,Deserialize};\nmod error_codes;\n")
out.append(cut("lib.rs",132,132))
out.append(cut("lib.rs",216,218))
out.append("mod sleep { use super::*; use crate::error_codes as ec; use chrono::NaiveDateTime;\n")
out.append(cut("sleep.rs",9,35))
out.append("}\n")
out.append("mod medication { use super::*; use crate::error_codes as ec; use std::collections::{HashMap,HashSet};\n")
out.append(cut("medication.rs",6,99))
out.append(cut("medication.rs",111,127))
out.append(cut("medication.rs",149,188))
out.append(r'''
fn med(d:&str,t:&str,z:&str,off:i32,utc:&str) -> Medication {
 Medication{kind:"medication".into(),name:"synthetic".into(),date:d.into(),time:t.into(),zone:z.into(),offset:off,utc:utc.into(),
 dose:"0003.00 unit".into(),frequency:String::new(),start:String::new(),end:String::new(),adherence:"unknown".into(),stop:String::new(),note:String::new(),links:vec![]}
}
pub fn admitted(d:&str,t:&str,z:&str,off:i32,utc:&str)->bool {med(d,t,z,off,utc).check().is_ok()}
pub fn cas(expected:usize)->Result<()> {
 let x=med("2026-11-01","01:30","America/New_York",-240,"2026-11-01T05:30:00Z");
 let mut changed=x.clone(); changed.dose="0003.000 unit".into();
 let mk=|r:u64,o:u64,e:usize,a:&str,value:Medication|MedicationEvent{
   edit:MedicationChange{id:format!("{r:032x}"),operation:format!("{o:032x}"),expected:e,action:a.into(),row:Some(value),reason:if a=="create"{String::new()}else{"synthetic".into()}},at:"2026-12-29T00:00:00Z".into()};
 validate(&[mk(1,10,0,"create",x.clone()),mk(2,11,0,"create",x),mk(1,12,expected,"correct",changed)])
}
}
''')
out.append("mod episode { use super::*;use crate::error_codes as ec;\n")
out.append(cut("episode.rs",6,106))
out.append(r'''
pub fn admitted(d:&str,t:&str,z:&str,off:i32,utc:&str)->bool {
 Episode::Symptom{parent:"00000000000000000000000000000001".into(),name:"synthetic".into(),date:d.into(),time:t.into(),zone:z.into(),offset:off,utc:utc.into(),level:"unknown".into(),note:String::new()}.check().is_ok()
}
}
''')
out.append("mod alerts {use super::*;use crate::error_codes as ec;use std::collections::{HashMap,HashSet};use chrono::NaiveDate;\n")
out.append(cut("alerts.rs",7,44))
out.append(r'''
pub fn admitted(total:usize,active:usize)->bool {
 let rows=(0..total).map(|n|DoseRule{id:format!("{n:032x}"),name:"synthetic".into(),time:"09:00".into(),start:"2026-12-28".into(),end:String::new(),enabled:n<active}).collect();
 let model=Alerts{clock:"09:00".into(),rules:rows,..Default::default()}; model.validate().is_ok()
}
}
''')
out.append("mod lifestyle {use super::*;use crate::error_codes::INPUT_INVALID as INVALID;\n")
out.append(cut("lifestyle.rs",6,13))
out.append(cut("lifestyle.rs",24,31))
out.append(cut("lifestyle.rs",80,130))
out.append(r'''
pub fn admitted(kind:&str,date:&str,time:&str,value:Option<&str>,cutoff:&str)->bool {
 let kind=match kind{"quantity"=>Kind::Quantity,"duration"=>Kind::Duration,"state"=>Kind::State,"event"=>Kind::Event,_=>return false};
 let cut=chrono::NaiveDateTime::parse_from_str(cutoff,"%Y-%m-%dT%H:%M").unwrap();
 Reading{date:date.into(),time:time.into(),value:value.map(str::to_owned),note:String::new()}.validate(&kind,Some(cut)).is_ok()
}
}
''')
(dst/"native_slices.rs").write_text("".join(out))
(dst/"error_codes.rs").write_bytes((src/"error_codes.rs").read_bytes())
print("Actual Rust slices generated from locked blobs: Moment, Medication check/validate, Episode check, Alerts validate, Life Reading validate; source bodies unchanged.")
