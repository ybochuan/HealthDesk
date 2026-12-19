use super::*;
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
#[serde(deny_unknown_fields)]
pub struct Alerts{
 pub version:u32,pub enabled:bool,pub desktop:bool,pub locked:bool,
 pub follow:bool,pub medication:bool,pub routine:bool,pub preview:bool,pub clock:String,
 rules:Vec<DoseRule>,marks:HashMap<String,Mark>
}
impl Alerts{
 fn validate(&self)->Result<()>{
 let time=|s:&str|chrono::NaiveTime::parse_from_str(s,"%H:%M").is_ok_and(|t|t.format("%H:%M").to_string()==s);
 let date=|s:&str|NaiveDate::parse_from_str(s,"%Y-%m-%d").is_ok_and(|d|d.to_string()==s);
 let mut ids=HashSet::new();
 if !time(&self.clock)||self.rules.len()>100||self.marks.len()>10000{return Err("input");}
 for r in &self.rules{
 if !is_id(&r.id)||!ids.insert(&r.id)||!time(&r.time)||!date(&r.start)||(!r.end.is_empty()&&(!date(&r.end)||r.end<r.start))||r.name.trim().is_empty()||r.name.chars().count()>100||r.name.chars().any(char::is_control){return Err("input");}
 }
 for (key,m) in &self.marks{
 if key.is_empty()||key.len()>180||!key.bytes().all(|b|b.is_ascii_alphanumeric()||b":-".contains(&b))||m.at<=0||m.at>8640000000000000||m.until!=0&&(!(m.at+60000..=m.at+3600000).contains(&m.until)){return Err("input");}
 }
 Ok(())
 }
}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
pub struct ReminderOccurrence{pub key:String,pub at:i64,pub kind:String}
fn local_millis(date:&str,clock:&str)->Option<i64>{
 let d=NaiveDate::parse_from_str(date,"%Y-%m-%d").ok()?;
 let t=chrono::NaiveTime::parse_from_str(clock,"%H:%M").ok()?;
 Local.from_local_datetime(&d.and_time(t)).earliest().map(|v|v.timestamp_millis())
}
fn occurrence_key(plan:&str,due:&str)->String{
 use sha2::{Digest,Sha256};
 let mut h=Sha256::new();h.update(b"healthdesk.follow.v1:");h.update(plan.as_bytes());h.update(b":");h.update(due.as_bytes());
 h.finalize().iter().map(|b|format!("{b:02x}")).collect()
}
pub fn delivery_window(kind:&str)->i64{if kind=="follow"{2*3600*1000}else{15*60*1000}}
pub fn in_delivery_window(at:i64,now:i64,kind:&str)->bool{
 if now<at||now-at>delivery_window(kind){return false}
 let a=Local.timestamp_millis_opt(at).earliest().map(|v|v.date_naive());
 let b=Local.timestamp_millis_opt(now).earliest().map(|v|v.date_naive());
 a.is_some()&&a==b
}
pub fn follow_occurrences(db:&Connection,settings:&Alerts)->Result<Vec<ReminderOccurrence>>{
 if !settings.enabled||!settings.follow{return Ok(vec![]);}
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
 let mut out=vec![];
 for (plan,(state,due)) in states{
  if state!="open"{continue}
  let Some(at)=local_millis(&due,&settings.clock)else{continue};
  out.push(ReminderOccurrence{key:occurrence_key(&plan,&due),at,kind:"follow".into()});
 }
 out.sort_by(|a,b|(a.at,&a.key).cmp(&(b.at,&b.key)));Ok(out)
}
fn write(db:&Connection,a:&Alerts)->Result<()>{
 db.execute("INSERT OR REPLACE INTO alert_settings(id,payload) VALUES(1,?)",[serde_json::to_string(a).storage()?]).storage()?;
 Ok(())
}
pub fn load(db:&Connection,copy:Option<&Connection>)->Result<Alerts>{
 use rusqlite::OptionalExtension;
 let version=db.query_row("PRAGMA user_version",[],|r|r.get::<_,i64>(0)).storage()?;
 let raw=if version>=11{db.query_row("SELECT payload FROM alert_settings WHERE id=1",[],|r|r.get::<_,String>(0)).optional().storage()?}else{None};
 let a:Alerts=match raw{Some(value)=>serde_json::from_str(&value).map_err(|_|"invalid")?,None=>Alerts{clock:"09:00".into(),..Alerts::default()}};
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
 let active=self.active.as_ref().filter(|s|s.token==token&&s.last.elapsed()<=Duration::from_secs(900)).ok_or("locked")?;
 load(&active.db,None)
 }
 pub fn save_alerts(&mut self,token:&str,mut value:Alerts)->Result<Alerts>{
 value.validate()?;
 let tx=self.db(token)?.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate).storage()?;
 if load(&tx,None)?.version!=value.version{return Err("revisionConflict");}
 value.version=value.version.checked_add(1).ok_or("input")?;
 write(&tx,&value)?;
 tx.commit().storage()?;
 Ok(value)
 }
 pub fn reminder_occurrences(&self,token:&str)->Result<Vec<ReminderOccurrence>>{
  let active=self.active.as_ref().filter(|s|s.token==token&&s.last.elapsed()<=Duration::from_secs(900)).ok_or("locked")?;
  let settings=load(&active.db,None)?;
  follow_occurrences(&active.db,&settings)
 }
}
#[cfg(test)]
mod tests{
 use super::*;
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
 assert_eq!(v.save_alerts(&s.token,a).unwrap_err(),"revisionConflict");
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
   let second=v.reminder_occurrences(&s.token)?;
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
