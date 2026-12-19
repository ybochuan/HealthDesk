use super::*;
use std::collections::{HashMap,HashSet};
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
 follow:bool,medication:bool,routine:bool,preview:bool,clock:String,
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
 assert_eq!(v.read_alerts(&token)?,saved);
 Ok(())
 })();
 fs::remove_dir_all(directory).storage()?;
 result
 }
}
