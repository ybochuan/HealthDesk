use super::*;
use crate::error_codes as ec;
use std::collections::{HashMap,HashSet};
use chrono::{Local,TimeZone};
pub const SQL:&str="BEGIN IMMEDIATE; CREATE TABLE alert_settings(id INTEGER PRIMARY KEY CHECK(id=1),payload TEXT NOT NULL); PRAGMA user_version=11; COMMIT;";

#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct DoseRule{id:String,name:String,time:String,start:String,end:String,enabled:bool}

#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Mark{until:i64,at:i64}

#[derive(Clone,Debug,Default,PartialEq,Serialize,Deserialize)]
#[serde(rename_all="lowercase")]
enum RoutineMode{#[default] Both,Bed,Wake}

#[derive(Clone,Debug,Default,PartialEq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Alerts{
 #[serde(default,rename="inAppOnly")]
 pub in_app_only:bool,
 pub version:u32,pub enabled:bool,pub desktop:bool,pub locked:bool,
 pub follow:bool,pub medication:bool,pub routine:bool,pub preview:bool,pub clock:String,
 #[serde(default,rename="routineMode")]
 routine_mode:RoutineMode,
 rules:Vec<DoseRule>,marks:HashMap<String,Mark>
}
impl Alerts{
 fn validate(&self)->Result<()>{
 let time=|s:&str|chrono::NaiveTime::parse_from_str(s,"%H:%M").is_ok_and(|t|t.format("%H:%M").to_string()==s);
 let date=|s:&str|NaiveDate::parse_from_str(s,"%Y-%m-%d").is_ok_and(|d|d.to_string()==s);
 let mut ids=HashSet::new();
 if !time(&self.clock)||self.rules.len()>100||self.marks.len()>10000{return Err(ec::INPUT_INVALID);}
 for r in &self.rules{
 if !is_id(&r.id)||!ids.insert(&r.id)||!time(&r.time)||!date(&r.start)||(!r.end.is_empty()&&(!date(&r.end)||r.end<r.start))||r.name.trim().is_empty()||r.name.chars().count()>100||r.name.chars().any(char::is_control){return Err(ec::INPUT_INVALID);}
 }
 for (key,m) in &self.marks{
 if key.is_empty()||key.len()>180||!key.bytes().all(|b|b.is_ascii_alphanumeric()||b":-".contains(&b))||m.at<=0||m.at>8640000000000000||m.until!=0&&(!(m.at+60000..=m.at+3600000).contains(&m.until)){return Err(ec::INPUT_INVALID);}
 }
 Ok(())
 }
}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
pub struct ReminderOccurrence{pub key:String,pub at:i64,pub kind:String}
fn local_millis(date:&str,clock:&str)->Option<i64>{
 let d=NaiveDate::parse_from_str(date,"%Y-%m-%d").ok()?;
 let t=chrono::NaiveTime::parse_from_str(clock,"%H:%M").ok()?;
 match Local.from_local_datetime(&d.and_time(t)){
  chrono::LocalResult::None=>None,
  chrono::LocalResult::Single(value)=>Some(value.timestamp_millis()),
  // Choose by UTC instant: native timezone backends need not order both results alike.
  chrono::LocalResult::Ambiguous(a,b)=>Some(a.timestamp_millis().min(b.timestamp_millis())),
 }
}
fn occurrence_key(profile:&str,plan:&str,due:&str)->String{
 use sha2::{Digest,Sha256};
 let mut h=Sha256::new();h.update(b"healthdesk.follow.v2:");h.update(profile.as_bytes());h.update(b":");h.update(plan.as_bytes());h.update(b":");h.update(due.as_bytes());
 h.finalize().iter().map(|b|format!("{b:02x}")).collect()
}
pub fn delivery_window(kind:&str)->i64{if kind=="follow"{2*3600*1000}else{15*60*1000}}
pub fn in_delivery_window(at:i64,now:i64,kind:&str)->bool{
 if now<at||now-at>delivery_window(kind){return false}
 let a=Local.timestamp_millis_opt(at).earliest().map(|v|v.date_naive());
 let b=Local.timestamp_millis_opt(now).earliest().map(|v|v.date_naive());
 a.is_some()&&a==b
}
fn follow_occurrences(db:&Connection,profile:&str,settings:&Alerts)->Result<Vec<ReminderOccurrence>>{
 Ok(follow_targets(db,profile,settings)?.into_iter().map(|(item,_)|item).collect())
}
// Source identity is a local plan/date, independent of whether that date
// can be converted to a future instant in the current time zone.
fn open_follow_plans(db:&Connection)->Result<HashMap<String,String>>{
 let mut states:HashMap<String,(String,String)>=HashMap::new();
 for event in follow::list(db,None)?{
  let e=&event.edit;
  match e.action.as_str(){
   "create"=>{states.insert(e.plan.clone(),("open".into(),e.due.clone()));}
   "postpone"=>{if let Some(s)=states.get_mut(&e.plan){s.1=e.due.clone();}}
   "dismiss"=>{if let Some(s)=states.get_mut(&e.plan){s.0="dismissed".into();}}
   "finish"=>{if let Some(s)=states.get_mut(&e.plan){s.0="finished".into();}}
   "restore"=>{if let Some(s)=states.get_mut(&e.plan){s.0="open".into();}}
   _=>{}
  }
 }
 Ok(states.into_iter().filter_map(|(plan,(state,due))|(state=="open").then_some((plan,due))).collect())
}
fn follow_targets(db:&Connection,profile:&str,settings:&Alerts)->Result<Vec<(ReminderOccurrence,String)>>{
 if !settings.enabled||!settings.follow{return Ok(vec![]);}
 let mut out=vec![];
 for (plan,due) in open_follow_plans(db)?{
  let Some(at)=local_millis(&due,&settings.clock)else{continue};
  out.push((ReminderOccurrence{key:occurrence_key(profile,&plan,&due),at,kind:"follow".into()},plan));
 }
 out.sort_by(|(a,_),(b,_)|(a.at,&a.key).cmp(&(b.at,&b.key)));Ok(out)
}
// A local calendar day, not a fixed 24-hour interval. Only opaque keys leave the vault.
const REMINDER_DAYS:u64=28;
fn dose_key(profile:&str,rule:&DoseRule,date:NaiveDate)->String{
 use sha2::{Digest,Sha256};
 let id=format!("healthdesk.dose.v1:{profile}:{}:{date}:{}",rule.id,rule.time);
 Sha256::digest(id.as_bytes()).iter().map(|b|format!("{b:02x}")).collect()
}
fn applies(rule:&DoseRule,date:&str)->bool{
 rule.enabled&&rule.start.as_str()<=date&&(rule.end.is_empty()||date<=rule.end.as_str())
}
fn dose_occurrences(profile:&str,settings:&Alerts,today:NaiveDate)->Vec<ReminderOccurrence>{
 dose_targets(profile,settings,today).into_iter().map(|(item,_)|item).collect()
}
fn dose_targets(profile:&str,settings:&Alerts,today:NaiveDate)->Vec<(ReminderOccurrence,String)>{
 let mut result=vec![];
 if !settings.enabled||!settings.medication{return result}
 for offset in 0..REMINDER_DAYS{
  let Some(date)=today.checked_add_days(chrono::Days::new(offset)) else{break};
  let day=date.to_string();
  for r in settings.rules.iter().filter(|r|applies(r,&day)){
   if let Some(at)=local_millis(&day,&r.time){
    result.push((ReminderOccurrence{key:dose_key(profile,r,date),at,kind:"medication".into()},r.id.clone()));
   }
  }
 }
 result
}
fn routine_occurrences(profile:&str,settings:&Alerts,today:NaiveDate,events:&[RoutineEvent])->Vec<ReminderOccurrence>{
 routine_targets(profile,settings,today,events,REMINDER_DAYS).into_iter().map(|(item,_)|item).collect()
}
fn routine_definitions(settings:&Alerts,today:NaiveDate,events:&[RoutineEvent],days:u64)->Vec<(NaiveDate,&'static str,String,NaiveDate)>{
 if !settings.enabled||!settings.routine{return vec![]}
 routine::reminder_times(events,today,days).into_iter().filter(|(_,kind,_,_)|{
  !matches!((&settings.routine_mode,*kind),(RoutineMode::Wake,"bed")|(RoutineMode::Bed,"wake"))
 }).collect()
}
fn routine_key(profile:&str,kind:&str,date:NaiveDate,time:&str)->String{
 use sha2::{Digest,Sha256};
 let id=format!("healthdesk.routine.v1:{profile}:{kind}:{date}:{time}");
 Sha256::digest(id.as_bytes()).iter().map(|b|format!("{b:02x}")).collect()
}
fn routine_history(profile:&str,settings:&Alerts,date:NaiveDate,events:&[RoutineEvent])->HashMap<String,String>{
 routine_definitions(settings,date,events,1).into_iter().map(|(day,kind,time,wake)|{
  (routine_key(profile,kind,day,&time),wake.to_string())
 }).collect()
}
fn routine_targets(profile:&str,settings:&Alerts,today:NaiveDate,events:&[RoutineEvent],days:u64)->Vec<(ReminderOccurrence,NaiveDate)>{
 let mut seen=HashSet::new();
 routine_definitions(settings,today,events,days).into_iter().filter_map(|(date,kind,time,wake_date)|{
  let at=local_millis(&date.to_string(),&time)?;
  if !seen.insert((kind,at)){return None}
  let key=routine_key(profile,kind,date,&time);
  Some((ReminderOccurrence{key,at,kind:kind.into()},wake_date))
 }).collect()
}
fn write(db:&Connection,a:&Alerts)->Result<()>{
 db.execute("INSERT OR REPLACE INTO alert_settings(id,payload) VALUES(1,?)",[serde_json::to_string(a).storage()?]).storage()?;
 Ok(())
}
pub fn load(db:&Connection,copy:Option<&Connection>)->Result<Alerts>{
 use rusqlite::OptionalExtension;
 let version=db.query_row("PRAGMA user_version",[],|r|r.get::<_,i64>(0)).storage()?;
 let raw=if version>=11{db.query_row("SELECT payload FROM alert_settings WHERE id=1",[],|r|r.get::<_,String>(0)).optional().storage()?}else{None};
 let a:Alerts=match raw{Some(value)=>serde_json::from_str(&value).map_err(|_|ec::INPUT_INVALID)?,None=>Alerts{clock:"09:00".into(),..Alerts::default()}};
 a.validate()?;
 if let Some(target)=copy{write(target,&a)?;}
 Ok(a)
}
/// A restored copy must not start system notifications without the user turning them on again.
pub fn disable_after_restore(db:&Connection)->Result<()> {
 let mut a=load(db,None)?;
 if a.enabled{a.enabled=false;write(db,&a)?;}
 Ok(())
}
impl Vault{
 // Background timer maintenance must never extend the inactivity deadline.
 pub fn read_alerts(&self,token:&str)->Result<Alerts>{
 let guard=self.operation_guard_ref(token)?;
 let active=self.active.as_ref().ok_or(ec::SESSION_LOCKED)?;
 let result=load(&active.db,None)?;
 guard.check()?;
 Ok(result)
 }
 pub fn save_alerts(&mut self,token:&str,mut value:Alerts)->Result<Alerts>{
 value.validate()?;
 let guard=self.operation_guard(token)?;
 let tx=self.db(token)?.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate).storage()?;
 if load(&tx,None)?.version!=value.version{return Err(ec::RECORD_REVISION_CONFLICT);}
 value.version=value.version.checked_add(1).ok_or(ec::INPUT_INVALID)?;
 write(&tx,&value)?;
 guard.check()?;
 tx.commit().storage()?;
 guard.check()?;
 Ok(value)
 }
 pub fn reminder_occurrences(&self,token:&str)->Result<Vec<ReminderOccurrence>>{
  let guard=self.operation_guard_ref(token)?;
  let active=self.active.as_ref().ok_or(ec::SESSION_LOCKED)?;
  let settings=load(&active.db,None)?;
  let mut items=follow_occurrences(&active.db,&active.profile,&settings)?;
  let today=Local::now().date_naive();
  items.extend(dose_occurrences(&active.profile,&settings,today));
  if settings.enabled&&settings.routine{
    let events=routine::list(&active.db,None)?;
    items.extend(routine_occurrences(&active.profile,&settings,today,&events));
  }
  items.sort_by(|a,b|(a.at,&a.key).cmp(&(b.at,&b.key)));
  guard.check()?;
  Ok(items)
 }
 // Batch resolve once per schedule change, never once per row or per timer tick.
 pub fn reminder_sources(&self,token:&str)->Result<HashMap<String,(i64,String)>>{
  let guard=self.operation_guard_ref(token)?;
  let settings=self.read_alerts(token)?;
  let active=self.active.as_ref().ok_or(crate::error_codes::SESSION_LOCKED)?;
  let today=Local::now().date_naive();
  let mut sources=follow_targets(&active.db,&active.profile,&settings)?;
  sources.extend(dose_targets(&active.profile,&settings,today));
  if settings.enabled&&settings.routine{
   sources.extend(routine_targets(&active.profile,&settings,today,&routine::list(&active.db,None)?,REMINDER_DAYS)
    .into_iter().map(|(item,date)|(item,date.to_string())));
  }
  guard.check()?;
  Ok(sources.into_iter().map(|(item,id)|(item.key,(item.at,id))).collect())
 }
 // Resolve the inbox using only the original logical day and source identity.
 // A DST gap can suppress a future deadline, never erase an already received item.
 pub fn delivered_reminder_sources(&self,token:&str,queries:&[(String,String,NaiveDate)])->Result<HashMap<String,String>>{
  let guard=self.operation_guard_ref(token)?;
  let settings=self.read_alerts(token)?;
  let active=self.active.as_ref().ok_or(crate::error_codes::SESSION_LOCKED)?;
  let profile=&active.profile;
  let mut sources=HashMap::new();
  if !settings.enabled||queries.is_empty(){return Ok(sources)}
  if settings.follow&&queries.iter().any(|(_,kind,_)|kind=="follow"){
   let plans:HashMap<_,_>=open_follow_plans(&active.db)?.into_iter()
    .map(|(plan,due)|(occurrence_key(profile,&plan,&due),plan)).collect();
   for (key,_,_) in queries.iter().filter(|(_,kind,_)|kind=="follow"){
    if let Some(plan)=plans.get(key){sources.insert(key.clone(),plan.clone());}
   }
  }
  if settings.medication{
   for (key,_,date) in queries.iter().filter(|(_,kind,_)|kind=="medication"){
    let day=date.to_string();
    if let Some(rule)=settings.rules.iter().find(|r|applies(r,&day)&&dose_key(profile,r,*date)==*key){
     sources.insert(key.clone(),rule.id.clone());
    }
   }
  }
  if settings.routine&&queries.iter().any(|(_,kind,_)|matches!(kind.as_str(),"bed"|"wake")){
   let events=routine::list(&active.db,None)?;
   let mut by_day=HashMap::new();
   for (key,_,date) in queries.iter().filter(|(_,kind,_)|matches!(kind.as_str(),"bed"|"wake")){
    let day=by_day.entry(*date).or_insert_with(||routine_history(profile,&settings,*date,&events));
    if let Some(wake)=day.get(key){sources.insert(key.clone(),wake.clone());}
   }
  }
  guard.check()?;
  Ok(sources)
 }
 pub fn reminder_target(&self,token:&str,key:&str,at:i64,kind:&str)->Result<String>{
  self.reminder_target_on(token,key,at,kind,None)
 }
 pub fn reminder_target_on(&self,token:&str,key:&str,at:i64,kind:&str,delivered_day:Option<NaiveDate>)->Result<String>{
  let guard=self.operation_guard_ref(token)?;
  if let Some(day)=delivered_day{
   return self.delivered_reminder_sources(token,&[(key.into(),kind.into(),day)])?
    .remove(key).ok_or(ec::RECORD_STATE_CONFLICT);
  }
  let settings=self.read_alerts(token)?;
  let active=self.active.as_ref().ok_or(crate::error_codes::SESSION_LOCKED)?;
  let date=Local.timestamp_millis_opt(at).single().map(|d|d.date_naive()).ok_or(ec::INPUT_INVALID)?;
  let matches=|item:&ReminderOccurrence|item.key==key&&item.at==at&&item.kind==kind;
  let result=match kind{
   "follow"=>follow_targets(&active.db,&active.profile,&settings)?.into_iter().find(|(item,_)|matches(item)).map(|(_,plan)|plan),
   "medication" if settings.enabled&&settings.medication=>{
    let day=date.to_string();
    settings.rules.iter().find(|rule|applies(rule,&day)&&local_millis(&day,&rule.time)==Some(at)
     &&dose_key(&active.profile,rule,date)==key).map(|rule|rule.id.clone())
   }
   "bed"|"wake"=>routine_targets(&active.profile,&settings,date,&routine::list(&active.db,None)?,1)
    .into_iter().find(|(item,_)|matches(item)).map(|(_,wake)|wake.to_string()),
   _=>None
  }.ok_or(ec::RECORD_STATE_CONFLICT)?;
  guard.check()?;
  Ok(result)
 }
 #[cfg(test)]
 pub fn dose_labels(&self,token:&str,pending:&[(String,i64)])->Result<HashMap<String,String>>{
  let logical=pending.iter().filter_map(|(key,at)|Local.timestamp_millis_opt(*at).single().map(|d|(key.clone(),d.date_naive()))).collect::<Vec<_>>();
  self.dose_labels_on(token,&logical)
 }
 pub fn dose_labels_on(&self,token:&str,pending:&[(String,NaiveDate)])->Result<HashMap<String,String>>{
  let guard=self.operation_guard_ref(token)?;
  let settings=self.read_alerts(token)?;
  let profile=&self.active.as_ref().ok_or(crate::error_codes::SESSION_LOCKED)?.profile;
  let mut labels=HashMap::new();
  if settings.enabled&&settings.medication{
   for (key,date) in pending{
    let day=date.to_string();
    if let Some(rule)=settings.rules.iter().find(|r|applies(r,&day)&&dose_key(profile,r,*date)==*key){
     labels.insert(key.clone(),rule.name.clone());
    }
   }
  }
  guard.check()?;
  Ok(labels)
 }
}
#[cfg(test)]
mod tests{
 use super::*;
 fn plan(date:&str,weekday:Option<(&str,&str)>,weekend:Option<(&str,&str)>)->RoutineEvent{
  let target=|(bed,wake):(&str,&str)|serde_json::json!({"bed":bed,"wake":wake,"window":30});
  serde_json::from_value(serde_json::json!({"edit":{"date":date,"expected":0,"operation":"synthetic",
   "rule":{"kind":"plan","weekday":weekday.map(target),"weekend":weekend.map(target)}},"at":"2026-12-18T00:00:00Z"})).unwrap()
 }
 #[test]
 fn restored_profile_has_separate_follow_reminder_identity(){
  let original=occurrence_key("original","same-plan","2026-12-20");
  let restored=occurrence_key("restored","same-plan","2026-12-20");
  assert_ne!(original,restored);
  assert_eq!(original,occurrence_key("original","same-plan","2026-12-20"));
 }
 #[test]
 fn routine_by_wake_date_and_last_effective_revision(){
  let friday=NaiveDate::from_ymd_opt(2026,12,18).unwrap();
  let mut events=vec![
   plan("2026-12-18",Some(("22:00","06:00")),None),
   plan("2026-12-19",None,Some(("23:00","09:00"))),
   plan("2026-12-21",None,None),
   plan("2026-12-19",None,Some(("23:30","08:00")))];
  let mut a=Alerts{enabled:true,..Default::default()};
  let run=|a:&Alerts,events:&[RoutineEvent]|routine_occurrences("a",a,friday,events);
  assert!(run(&a,&events).is_empty());
  a.routine=true;
  let all=run(&a,&events);
  assert_eq!(all.len(),5);
  assert!(all.iter().any(|r|r.kind=="bed"&&r.at==local_millis("2026-12-18","23:30").unwrap()));
  assert!(all.iter().any(|r|r.kind=="wake"&&r.at==local_millis("2026-12-19","08:00").unwrap()));
  assert_eq!(all,run(&a,&events));
  assert_ne!(all[0].key,routine_occurrences("b",&a,friday,&events)[0].key);
  a.routine_mode=RoutineMode::Bed;
  assert_eq!(run(&a,&events).len(),2);
  a.routine_mode=RoutineMode::Wake;
  assert_eq!(run(&a,&events).len(),3);
  a.enabled=false;
  assert!(run(&a,&events).is_empty());
  events.clear();
  a.enabled=true;
  assert!(run(&a,&events).is_empty());
 }
 #[test]
 fn bedtime_target_is_the_correct_wake_day(){
  let day=NaiveDate::from_ymd_opt(2026,12,18).unwrap();
  let a=Alerts{enabled:true,routine:true,..Default::default()};
  for (hours,wake) in [(("23:00","07:00"),day.succ_opt().unwrap()),(("01:00","07:00"),day)]{
   let rows=routine_targets("a",&a,day,&[plan("2026-12-18",Some(hours),Some(hours))],1);
   assert_eq!(rows.iter().find(|(item,_)|item.kind=="bed").unwrap().1,wake);
   assert_eq!(rows.iter().find(|(item,_)|item.kind=="wake").unwrap().1,day);
  }
 }
 #[test]
 fn routine_full_horizon_and_same_day_sleep(){
  let today=NaiveDate::from_ymd_opt(2026,12,18).unwrap();
  let mut a=Alerts{enabled:true,routine:true,..Default::default()};
  let mut legacy=serde_json::to_value(&a).unwrap();
  legacy.as_object_mut().unwrap().remove("routineMode");
  legacy.as_object_mut().unwrap().remove("inAppOnly");
  a=serde_json::from_value(legacy).unwrap();
  assert!(!a.in_app_only);
  for hours in [Some(("23:00","07:00")),Some(("01:00","08:00"))]{
   let rows=routine_occurrences("a",&a,today,&[plan("2026-12-18",hours,hours)]);
   assert_eq!(rows.len(),56);
   assert_eq!(rows.iter().map(|r|&r.key).collect::<HashSet<_>>().len(),56);
   assert!(rows.iter().all(|r|r.at>=local_millis("2026-12-18","00:00").unwrap()&&r.at<local_millis("2027-01-15","00:00").unwrap()));
  }
 }
 #[test]
 fn yesterday_inbox_survives_refresh_only_while_its_plan_is_valid(){
  let yesterday=NaiveDate::from_ymd_opt(2026,12,19).unwrap();
  let a=Alerts{enabled:true,routine:true,..Alerts::default()};
  let target=Some(("23:00","07:00"));
  let events=[plan("2026-12-18",target,target)];
  let old=routine_targets("profile",&a,yesterday,&events,1).into_iter().find(|(item,_)|item.kind=="bed").unwrap().0;
  assert!(routine_history("profile",&a,yesterday,&events).contains_key(&old.key));
  let altered=Some(("22:00","08:00"));
  assert!(!routine_history("profile",&a,yesterday,&[plan("2026-12-18",altered,altered)]).contains_key(&old.key));
 }
 #[test]
 fn routine_inbox_identity_survives_a_missing_local_time(){
  let date=NaiveDate::from_ymd_opt(2026,3,8).unwrap();
  let settings=Alerts{enabled:true,routine:true,..Alerts::default()};
  let hours=Some(("22:00","02:30"));
  let events=[plan("2026-03-07",hours,hours)];
  let key=routine_key("profile","wake",date,"02:30");
  if local_millis("2026-03-08","02:30").is_none(){
   assert!(!routine_targets("profile",&settings,date,&events,1).iter().any(|(item,_)|item.key==key));
  }
  assert_eq!(routine_history("profile",&settings,date,&events).get(&key),Some(&date.to_string()));
  assert!(!routine_history("other",&settings,date,&events).contains_key(&key));
 }
 #[test]
 fn local_clock_skips_missing_time_and_uses_earliest_repeat(){
  use chrono::LocalResult;
  let spring=Local.with_ymd_and_hms(2026,3,8,2,30,0);
  let fall=Local.with_ymd_and_hms(2026,11,1,1,30,0);
  if std::env::var("TZ").as_deref()==Ok("America/New_York") && cfg!(unix){
   assert!(matches!(spring,LocalResult::None));
   assert!(matches!(fall,LocalResult::Ambiguous(_, _)));
  }
  if let LocalResult::None=spring{
   assert_eq!(local_millis("2026-03-08","02:30"),None);
  }
  if let LocalResult::Ambiguous(first,second)=fall{
   assert_eq!(local_millis("2026-11-01","01:30"),Some(first.timestamp_millis().min(second.timestamp_millis())));
  }
 }
 #[test]
 fn dose_calendar_identity_and_switches(){
  let day=NaiveDate::from_ymd_opt(2026,12,31).unwrap();
  let mut a=Alerts{enabled:true,medication:true,..Default::default()};
  let r=DoseRule{id:id().unwrap(),name:"private sample".into(),time:"10:15".into(),start:"2027-01-01".into(),end:"2027-01-02".into(),enabled:true};
  a.rules.push(r.clone());
  let run=|s:&Alerts|dose_occurrences("profile",s,day);
  let items=run(&a);
  assert_eq!(items.len(),2);
  assert_eq!(items,run(&a));
  assert_ne!(items[0].key,items[1].key);
  assert_ne!(items[0].key,dose_occurrences("other",&a,day)[0].key);
  assert!(!serde_json::to_string(&items).unwrap().contains("private"));
  a.rules[0].time="10:16".into();
  assert_ne!(items[0].key,run(&a)[0].key);
  a.rules[0].end.clear();
  assert_eq!(run(&a).len(),REMINDER_DAYS as usize-1);
  a.enabled=false;assert!(run(&a).is_empty());
  a.enabled=true;a.medication=false;assert!(run(&a).is_empty());
  a.medication=true;a.rules[0].enabled=false;assert!(run(&a).is_empty());
  a.rules.clear();assert!(run(&a).is_empty());
  let at=items[0].at;
  assert!(in_delivery_window(at,at+900000,"medication"));
  assert!(!in_delivery_window(at,at+900001,"medication"));
  let late=local_millis("2026-12-31","23:59").unwrap();
  assert!(!in_delivery_window(late,late+60000,"medication"));
 }
 #[test]
 fn dose_label_requires_current_member_and_valid_rule()->Result<()>{
  let directory=std::env::temp_dir().join(format!("healthdesk-dose-{}",id()?));
  let result=(||{
   let mut vault=Vault::new(directory.clone())?;
   let s=vault.unlock(None,"synthetic-password")?;
   let mut settings=vault.read_alerts(&s.token)?;
   settings.enabled=true;
   settings.medication=true;
   settings.rules.push(DoseRule{id:id()?,name:"Private synthetic".into(),time:"12:00".into(),start:Local::now().date_naive().to_string(),end:String::new(),enabled:true});
   let mut settings=vault.save_alerts(&s.token,settings)?;
   let items=vault.reminder_occurrences(&s.token)?;
   let item=items.first().ok_or("missing")?;
   let pending=vec![(item.key.clone(),item.at)];
   assert_eq!(vault.reminder_sources(&s.token)?[&item.key],(item.at,settings.rules[0].id.clone()));
   assert!(vault.reminder_sources("expired").is_err());
   assert_eq!(vault.reminder_target(&s.token,&item.key,item.at,"medication")?,settings.rules[0].id);
   let original_day=Local.timestamp_millis_opt(item.at).single().unwrap().date_naive();
   assert_eq!(vault.reminder_target_on(&s.token,&item.key,item.at+86_400_000,"medication",Some(original_day))?,settings.rules[0].id);
   assert!(vault.reminder_target("expired",&item.key,item.at,"medication").is_err());
   assert!(vault.reminder_target(&s.token,&item.key,item.at+1,"medication").is_err());
   let before=vault.active.as_ref().unwrap().last;
   assert_eq!(vault.dose_labels(&s.token,&pending)?[&item.key],"Private synthetic");
   assert_eq!(before,vault.active.as_ref().unwrap().last);
   settings.rules[0].time="13:00".into();
   let mut settings=vault.save_alerts(&s.token,settings)?;
   assert!(vault.reminder_target(&s.token,&item.key,item.at,"medication").is_err());
   assert!(!vault.reminder_sources(&s.token)?.contains_key(&item.key));
   assert!(vault.dose_labels(&s.token,&pending)?.is_empty());
   assert!(!vault.reminder_occurrences(&s.token)?.iter().any(|v|v.key==item.key));
   settings.rules.clear();
   vault.save_alerts(&s.token,settings)?;
   assert!(vault.reminder_occurrences(&s.token)?.is_empty());
   vault.lock();
   assert!(vault.dose_labels(&s.token,&pending).is_err());
   let other=vault.unlock(None,"another-synthetic-password")?;
   assert!(vault.dose_labels(&other.token,&pending)?.is_empty());
   Ok(())
  })();
  fs::remove_dir_all(directory).storage()?;
  result
 }
 #[test]
 fn alert_defaults_conflict_backup_isolation()->Result<()>{
 let directory=std::env::temp_dir().join(format!("healthdesk-alerts-{}",id()?));
 let result=(||{
 let mut v=Vault::new(directory.clone())?;
 let s=v.unlock(None,"synthetic-password")?;
 let before=v.active.as_ref().unwrap().last;
 let mut a=v.read_alerts(&s.token)?;
 assert_eq!(before,v.active.as_ref().unwrap().last);
 assert!(!a.enabled&&!a.desktop&&!a.follow&&!a.routine&&!a.medication&&!a.locked&&!a.preview);
 a.enabled=true;a.medication=true;
 a.rules.push(DoseRule{id:id()?,name:"Synthetic".into(),time:"08:00".into(),start:"2026-12-19".into(),end:"".into(),enabled:true});
 a.marks.insert("test".into(),Mark{at:1000,until:601000});
 let saved=v.save_alerts(&s.token,a.clone())?;
 assert_eq!(v.save_alerts(&s.token,a).unwrap_err(),ec::RECORD_REVISION_CONFLICT);
 let file=v.backup(&s.token,"synthetic-backup-pass")?;
 v.lock();
 assert!(v.read_alerts(&s.token).is_err());
 let next=v.unlock(None,"synthetic-password")?;
 assert!(!v.read_alerts(&next.token)?.enabled);
 v.lock();
 let restored=v.restore(&file,"synthetic-backup-pass","synthetic-password")?;
 let token=v.unlock(Some(restored),"synthetic-password")?.token;
  assert!(!v.read_alerts(&token)?.enabled);
  assert!(saved.enabled);
 Ok(())
 })();
 fs::remove_dir_all(directory).storage()?;
 result
 }
 #[test]
 fn follow_reminders_are_stable_and_invalidated_by_postpone()->Result<()>{
  let directory=std::env::temp_dir().join(format!("healthdesk-follow-reminder-{}",id()?));
  let result=(||{
   let mut v=Vault::new(directory.clone())?;
   let s=v.unlock(None,"synthetic-password")?;
   let mut a=v.read_alerts(&s.token)?;a.enabled=true;a.desktop=true;a.follow=true;a.clock="09:00".into();
   let saved=v.save_alerts(&s.token,a)?;
   assert!(v.reminder_occurrences(&s.token)?.is_empty());
   let plan=id()?;
   v.follow_up(&s.token,Follow{plan:plan.clone(),operation:id()?,expected:0,action:"create".into(),due:"2099-01-01".into(),reason:"Synthetic".into(),link:"".into()})?;
   let first=v.reminder_occurrences(&s.token)?;
   assert_eq!(first.len(),1);assert_eq!(first[0].kind,"follow");assert_eq!(first, v.reminder_occurrences(&s.token)?);
   v.follow_up(&s.token,Follow{plan:plan.clone(),operation:id()?,expected:1,action:"postpone".into(),due:"2099-01-02".into(),reason:"Synthetic".into(),link:"".into()})?;
   assert!(!v.reminder_sources(&s.token)?.contains_key(&first[0].key));
   let old_day=NaiveDate::from_ymd_opt(2099,1,1).unwrap();
   assert!(!v.delivered_reminder_sources(&s.token,&[(first[0].key.clone(),"follow".into(),old_day)])?.contains_key(&first[0].key));
   assert!(v.reminder_target(&s.token,&first[0].key,first[0].at,"follow").is_err());
   let second=v.reminder_occurrences(&s.token)?;
   assert_eq!(v.reminder_target(&s.token,&second[0].key,second[0].at,"follow")?,plan);
   let new_day=NaiveDate::from_ymd_opt(2099,1,2).unwrap();
   assert_eq!(v.reminder_target_on(&s.token,&second[0].key,second[0].at+3_600_000,"follow",Some(new_day))?,plan);
   assert_eq!(second.len(),1);assert_ne!(first[0].key,second[0].key);
   v.follow_up(&s.token,Follow{plan:plan.clone(),operation:id()?,expected:2,action:"dismiss".into(),due:"".into(),reason:"".into(),link:"".into()})?;
   assert!(v.reminder_occurrences(&s.token)?.is_empty());
   assert!(saved.enabled&&saved.follow);
   assert!(!in_delivery_window(1000,1000+7_200_001,"follow"));
   assert!(in_delivery_window(1000,1000+7_200_000,"follow"));
   let late=Local.with_ymd_and_hms(2026,1,1,22,30,0).earliest().unwrap().timestamp_millis();
   let midnight=Local.with_ymd_and_hms(2026,1,2,0,0,0).earliest().unwrap().timestamp_millis();
   assert!(in_delivery_window(late,late+60*60*1000,"follow"));
   assert!(!in_delivery_window(late,midnight,"follow"));
   assert!(!in_delivery_window(late,late-1,"follow"));
   Ok(())
  })();
  fs::remove_dir_all(directory).storage()?;result
 }
}
