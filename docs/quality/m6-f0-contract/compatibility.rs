// F0 compatibility probes only. Inputs must come from actual local validators and
// independently inspected authority in a future native integration. Never wire-provided approval.
const MAX_SOURCE_VERSION:i64=9_007_199_254_740_991;
pub fn admission(source:bool,target:bool,scope:bool,known:bool,wall:bool,raw:&str)->String{
 if !source||!scope{return "DENIED".into()}
 let status=if !target||(!wall&&!known){"REVIEW"}else if wall{"WALL_LOCAL"}else{"ELIGIBLE"};
 format!("{status}|{raw}") // retain original evidence only after inspected scope; no rewriting.
}
pub fn target_cas(target:&str,source:i64,approved:i64,reviewed:i32,actual:i32,record:i32,journal:i32,parent:&str,current:&str)->String{
 if !matches!(target,"ANDROID"|"DESKTOP")||!(1..=MAX_SOURCE_VERSION).contains(&source)||
     !(1..=MAX_SOURCE_VERSION).contains(&approved)||[reviewed,actual,record,journal].iter().any(|n|*n<0)||
     (target=="ANDROID"&&record>journal){return "DENIED".into()}
 if source!=approved||reviewed!=actual||parent!=current||(target=="ANDROID"&&record>0&&parent=="_"){return "REVIEW".into()}
 // Preserve source version for evidence. Select target CAS from target's own verified state.
 let(expected,p)=if target=="ANDROID"{(journal,current)}else{(record,"_")};
 format!("ELIGIBLE:{source}:{expected}:{p}")
}
pub fn plan_capacity(old:i32,new:i32)->String{
 if old<0||new<0{return "DENIED".into()}
 let Some(total)=old.checked_add(new)else{return "DENIED".into()};
 // The count includes disabled definitions. Never slice or mutate history.
 let status=if total>100{"REVIEW"}else{"ELIGIBLE"};
 format!("{status}:{old}:{total}")
}
