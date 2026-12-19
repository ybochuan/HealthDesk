//! Anonymous reminder queue. Only opaque occurrence keys and deadlines live here.
//! The queue is built by Rust from committed follow-ups, routine plans and manual dose rules; the front end only edits settings.
use std::{sync::{Mutex,OnceLock},time::{SystemTime,UNIX_EPOCH}};
use serde::Serialize;
use windows_sys::Win32::{Foundation::HWND,UI::{Shell::*,WindowsAndMessaging::*}};
use healthdesk::{Alerts,ReminderOccurrence,Result,in_delivery_window};

#[derive(Clone,Debug,PartialEq,Serialize)]
pub struct PendingReminder{pub key:String,pub at:i64,pub kind:String,pub until:Option<i64>}

#[derive(Default)]
struct Queue{items:Vec<ReminderOccurrence>,attempted:Vec<String>,pending:Vec<PendingReminder>,english:bool,in_app_only:bool,enabled:bool,armed:bool,generation:u64}
static QUEUE:Mutex<Queue>=Mutex::new(Queue{items:Vec::new(),attempted:Vec::new(),pending:Vec::new(),english:false,in_app_only:false,enabled:false,armed:false,generation:0});
static WINDOW:OnceLock<tauri::WebviewWindow>=OnceLock::new();
static DRY:OnceLock<bool>=OnceLock::new();
const CALLBACK:u32=WM_APP+0x3b4;
const ID:usize=0x4844;
fn now()->i64{SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as i64}
pub fn snooze(key:&str,minutes:u32)->Result<i64>{
 QUEUE.lock().map_err(|_|"storage")?.snooze(key,minutes,now())
}
pub fn acknowledge_batch(keys:&[String])->Result<()>{
 QUEUE.lock().map_err(|_|"storage")?.acknowledge_batch(keys)
}
pub fn scheduled()->Result<Vec<PendingReminder>>{
 Ok(QUEUE.lock().map_err(|_|"storage")?.scheduled(now()))
}
impl Queue{
 // Preview only what the running scheduler can still deliver. Do not consume deadlines.
 fn scheduled(&self,time:i64)->Vec<PendingReminder>{
  if !self.armed{return Vec::new()}
  let mut rows:Vec<_>=self.items.iter().filter(|item|item.at>time)
   .map(|item|PendingReminder{key:item.key.clone(),kind:item.kind.clone(),at:item.at,until:None}).collect();
  rows.extend(self.pending.iter().filter(|p|p.until.is_some_and(|until|until>time&&in_delivery_window(p.at,until,&p.kind))).cloned());
  rows.sort_by(|a,b|(a.until.unwrap_or(a.at),&a.key).cmp(&(b.until.unwrap_or(b.at),&b.key)));
  rows
 }
 fn acknowledge_batch(&mut self,keys:&[String])->Result<()>{
  if keys.is_empty()||keys.len()>20000{return Err("input")}
  let selected:std::collections::HashSet<_>=keys.iter().collect();
  if selected.len()!=keys.len(){return Err("input")}
  let eligible=self.pending.iter().filter(|p|p.until.is_none()&&selected.contains(&p.key)).count();
  if eligible!=keys.len(){return Err("revisionConflict")}
  self.pending.retain(|p|!selected.contains(&p.key));
  Ok(())
 }
 fn snooze(&mut self,key:&str,minutes:u32,time:i64)->Result<i64>{
  if !self.armed||!matches!(minutes,1|5|10|30|60){return Err("input")}
  let p=self.pending.iter_mut().find(|p|p.key==key&&p.until.is_none()).ok_or("input")?;
  let until=time.checked_add(i64::from(minutes)*60_000).ok_or("input")?;
  if time<p.at||!in_delivery_window(p.at,until,&p.kind){return Err("snoozeWindow")}
  p.until=Some(until);
  Ok(until)
 }
 // Deferred items stay in pending so acknowledgement and rule removal cancel them too.
 fn dispatch(&mut self,time:i64)->bool{
  let mut notify=self.due(time).is_some();
  for p in &mut self.pending{
   if p.until.is_some_and(|until|until<=time){
    p.until=None;
    notify|=self.armed&&in_delivery_window(p.at,time,&p.kind);
   }
  }
  notify&&!self.in_app_only
 }
 fn due(&mut self,time:i64)->Option<ReminderOccurrence>{
  let mut picked:Option<ReminderOccurrence>=None;
  let mut i=0;
  while i<self.items.len(){
   if self.items[i].at>time{i+=1;continue}
   let item=self.items.remove(i);
   if !self.armed||self.attempted.iter().any(|k|k==&item.key){continue}
   if !in_delivery_window(item.at,time,&item.kind){continue}
   // One wake-up gives one banner, including every distinct item at that deadline.
   if picked.as_ref().is_some_and(|first|first.at!=item.at){continue}
   self.attempted.push(item.key.clone());
   self.pending.push(PendingReminder{key:item.key.clone(),at:item.at,kind:item.kind.clone(),until:None});
   if picked.is_none(){picked=Some(item)}
  }
  picked
 }
}
pub fn set_language(english:bool){if let Ok(mut q)=QUEUE.lock(){q.english=english;}}
pub fn is_enabled()->bool{QUEUE.lock().map(|q|q.enabled).unwrap_or(false)}
pub fn invalidate(){
 if let Ok(mut q)=QUEUE.lock(){q.items.clear();q.pending.clear();q.armed=false;q.enabled=false;q.generation=q.generation.wrapping_add(1);}
}
/// Replace the candidate set after an ordinary unlocked change. Already attempted keys never return.
pub fn arm(settings:&Alerts,occurrences:&[ReminderOccurrence])->Result<()>{
 let mut q=QUEUE.lock().map_err(|_|"storage")?;
 let was_armed=q.armed;
 q.generation=q.generation.wrapping_add(1);
 q.in_app_only=settings.in_app_only;
 q.enabled=settings.enabled;
 q.armed=settings.enabled&&(settings.follow||settings.medication||settings.routine);
 q.pending.retain(|p|match p.kind.as_str(){
  "bed"|"wake"=>settings.routine&&occurrences.iter().any(|o|o.key==p.key&&o.at==p.at),
  "medication"=>settings.medication,
  "follow"=>settings.follow&&occurrences.iter().any(|o|o.key==p.key&&o.at==p.at),
  _=>false
 });
 if !q.armed{q.items.clear();q.pending.clear();return Ok(());}
 if WINDOW.get().is_none(){return Err("alarmFailed");}
 if occurrences.len()>20000{q.items.clear();return Err("input");}
 let t=now();
 let previous:Vec<String>=q.items.iter().map(|o|o.key.clone()).collect();
 let attempted=q.attempted.clone();
 q.items=occurrences.iter().filter(|o|!attempted.iter().any(|k|k==&o.key)&&(o.at>t||(was_armed&&previous.contains(&o.key)&&in_delivery_window(o.at,t,&o.kind)))).cloned().collect();
 q.items.sort_by(|a,b|(a.at,&a.key).cmp(&(b.at,&b.key)));
 Ok(())
}
fn future_only(occurrences:&[ReminderOccurrence],attempted:&[String],t:i64)->Vec<ReminderOccurrence>{
 occurrences.iter().filter(|o|o.at>t&&!attempted.iter().any(|k|k==&o.key)).cloned().collect()
}
/// Rebuild after a system clock or timezone jump. Only strictly future, never attempted keys survive.
pub fn retime(settings:&Alerts,occurrences:&[ReminderOccurrence])->Result<()>{
 let mut q=QUEUE.lock().map_err(|_|"storage")?;
 q.generation=q.generation.wrapping_add(1);
 q.in_app_only=settings.in_app_only;
 q.enabled=settings.enabled;
 q.armed=settings.enabled&&(settings.follow||settings.medication||settings.routine);
 q.pending.retain(|p|match p.kind.as_str(){
  "bed"|"wake"=>settings.routine&&occurrences.iter().any(|o|o.key==p.key&&o.at==p.at),
  "medication"=>settings.medication,
  "follow"=>settings.follow&&occurrences.iter().any(|o|o.key==p.key&&o.at==p.at),
  _=>false
 });
 if !q.armed{q.items.clear();q.pending.clear();return Ok(());}
 if WINDOW.get().is_none(){return Err("alarmFailed");}
 if occurrences.len()>20000{q.items.clear();return Err("input");}
 let t=now();
 let attempted=q.attempted.clone();
 for p in &mut q.pending{p.until=None;}
 q.items=future_only(occurrences,&attempted,t);
 q.items.sort_by(|a,b|(a.at,&a.key).cmp(&(b.at,&b.key)));
 Ok(())
}
pub fn prune_doses(valid:&std::collections::HashMap<String,String>){
 if let Ok(mut q)=QUEUE.lock(){q.pending.retain(|p|p.kind!="medication"||valid.contains_key(&p.key));}
}
pub fn pending()->Vec<PendingReminder>{QUEUE.lock().map(|q|q.pending.clone()).unwrap_or_default()}
pub fn acknowledge(key:&str){if let Ok(mut q)=QUEUE.lock(){q.pending.retain(|p|p.key!=key);}}
fn icon(hwnd:HWND)->NOTIFYICONDATAW{
 NOTIFYICONDATAW{cbSize:std::mem::size_of::<NOTIFYICONDATAW>() as u32,hWnd:hwnd,uID:ID as u32,..Default::default()}
}
fn text(target:&mut [u16],value:&str){
 for (slot,c) in target.iter_mut().zip(value.encode_utf16()){*slot=c;}
}
fn show(hwnd:HWND,english:bool)->bool{
 if DRY.get()==Some(&true){return true;}
 let mut data=icon(hwnd);
 data.uFlags=NIF_ICON|NIF_MESSAGE|NIF_TIP;
 data.uCallbackMessage=CALLBACK;
 text(&mut data.szTip,"HealthDesk");
 // Shared system icon. Shell copies the UTF-16 buffers during this call.
 unsafe{
 data.hIcon=LoadIconW(std::ptr::null_mut(),IDI_INFORMATION);
 Shell_NotifyIconW(NIM_ADD,&data);
 data.uFlags=NIF_INFO;
 data.dwInfoFlags=NIIF_INFO|NIIF_RESPECT_QUIET_TIME;
 text(&mut data.szInfoTitle,"HealthDesk");
 text(&mut data.szInfo,if english{"HealthDesk has an item to review."}else{"HealthDesk 有一项待查看"});
 Shell_NotifyIconW(NIM_MODIFY,&data)!=0
 }
}
pub fn in_app_only()->bool{QUEUE.lock().map(|q|q.in_app_only).unwrap_or(true)}
pub fn preview()->Result<()>{
 if in_app_only(){return Err("input")}
 if DRY.get()==Some(&true){return Ok(())}
 let window=WINDOW.get().ok_or("alarmFailed")?;
 let handle=window.hwnd().map_err(|_|"alarmFailed")?;
 let english=QUEUE.lock().map(|q|q.english).unwrap_or(false);
 if show(handle.0 as HWND,english){Ok(())}else{Err("alarmFailed")}
}
unsafe extern "system" fn proc(hwnd:HWND,msg:u32,w:usize,l:isize,_:usize,_:usize)->isize{
 if msg==WM_TIMER&&w==ID{
  loop{
   let alert=QUEUE.lock().ok().and_then(|mut q|q.dispatch(now()).then_some(q.english));
   let Some(en)=alert else{break};
   if !show(hwnd,en){if let Some(window)=WINDOW.get(){let _=window.eval("window.dispatchEvent(new Event('hd-alert-error'))");}}
  }
  return 0;
 }
 if msg==0x001E{
  if let Some(window)=WINDOW.get(){let _=window.eval("window.dispatchEvent(new Event('hd-clock-changed'))");}
  return 0;
 }
 if msg==CALLBACK&&w==ID{
 match l as u32{
 NIN_BALLOONUSERCLICK|WM_LBUTTONUP=>{
 Shell_NotifyIconW(NIM_DELETE,&icon(hwnd));
 if let Some(window)=WINDOW.get(){
 let _=window.unminimize();let _=window.show();let _=window.set_focus();
 let _=window.eval("window.dispatchEvent(new Event('hd-alert-open'))");
 }
 },
 NIN_BALLOONTIMEOUT|NIN_BALLOONHIDE=>{Shell_NotifyIconW(NIM_DELETE,&icon(hwnd));},
 _=>{}
 }
 return 0;
 }
 if msg==WM_NCDESTROY{
 KillTimer(hwnd,ID);
 Shell_NotifyIconW(NIM_DELETE,&icon(hwnd));
 RemoveWindowSubclass(hwnd,Some(proc),ID);
 }
 DefSubclassProc(hwnd,msg,w,l)
}
pub fn install(window:tauri::WebviewWindow,dry:bool){
 let Ok(handle)=window.hwnd() else{return};
 let hwnd=handle.0 as HWND;
 // Called from Tauri setup on the owning UI thread. No raw pointers to Rust data are retained.
 unsafe{
 if SetWindowSubclass(hwnd,Some(proc),ID,0)==0||SetTimer(hwnd,ID,2000,None)==0{return;}
 }
 let _=DRY.set(dry);
 let _=WINDOW.set(window);
}
#[cfg(test)]
mod tests{
 use super::*;
 fn item(key:&str,at:i64)->ReminderOccurrence{ReminderOccurrence{key:key.into(),at,kind:"follow".into()}}
 #[test]
 fn preview_orders_by_actual_deadline_without_consuming_items(){
  let at=local_time(10,0);
  let mut q=Queue{armed:true,items:vec![item("a",at),item("b",at),item("c",at+60000),item("d",at+300000)],..Default::default()};
  assert!(q.dispatch(at));
  q.snooze("a",5,at).unwrap();
  let rows=q.scheduled(at);
  assert_eq!(rows.iter().map(|p|p.key.as_str()).collect::<Vec<_>>(),["c","a","d"]);
  assert_eq!(rows[1].until,Some(at+300000));
  assert_eq!(rows[1].at,at);
  assert_eq!(q.scheduled(at),rows);
  assert!(q.dispatch(at+60000));
  assert_eq!(q.scheduled(at+60000).len(),2);
  assert!(q.scheduled(at+300000).is_empty());
  q.armed=false;
  assert!(q.scheduled(at).is_empty());
 }
 #[test]
 fn batch_is_atomic_and_skips_deferred_and_new_arrivals(){
  let at=local_time(10,0);
  let mut q=Queue{armed:true,items:vec![item("a",at),item("b",at),item("c",at),item("later",at+1000)],..Default::default()};
  assert!(q.dispatch(at));
  q.snooze("c",1,at).unwrap();
  for keys in [vec![],vec!["a","a"],vec!["a","c"],vec!["a","missing"]]{
   assert!(q.acknowledge_batch(&keys.into_iter().map(String::from).collect::<Vec<_>>()).is_err());
   assert_eq!(q.pending.len(),3);
  }
  assert!(q.dispatch(at+1000));
  q.acknowledge_batch(&["a".into(),"b".into()]).unwrap();
  assert_eq!(q.pending.iter().map(|p|p.key.as_str()).collect::<Vec<_>>(),["c","later"]);
  assert!(q.dispatch(at+60000));
 }
 #[test]
 fn in_app_only_suppresses_banners_but_keeps_items(){
  let at=local_time(10,0);
  let mut q=Queue{armed:true,in_app_only:true,items:vec![item("a",at)],..Default::default()};
  assert!(!q.dispatch(at));
  q.snooze("a",1,at).unwrap();
  assert!(!q.dispatch(at+60000));
  assert_eq!(q.pending[0].until,None);
 }
 #[test]
 fn snooze_is_individual_and_coalesces_with_a_new_deadline(){
  let at=local_time(10,0);
  let mut q=Queue{armed:true,items:vec![item("a",at),item("b",at),item("c",at+60000)],..Default::default()};
  assert!(q.dispatch(at));
  assert_eq!(q.snooze("a",1,at),Ok(at+60000));
  assert!(q.snooze("a",5,at).is_err());
  assert_eq!(q.pending[1].until,None);
  assert!(!q.dispatch(at+59999));
  assert!(q.dispatch(at+60000));
  assert_eq!(q.pending.len(),3);
  assert!(q.pending.iter().all(|p|p.until.is_none()));
  assert!(!q.dispatch(at+60001));
  q.snooze("a",1,at+60001).unwrap();
  assert!(q.dispatch(at+120001));
  assert!(!q.dispatch(at+120002));
 }
 fn local_time(h:u32,m:u32)->i64{
  use chrono::TimeZone;
  chrono::Local.with_ymd_and_hms(2026,12,20,h,m,0).earliest().unwrap().timestamp_millis()
 }
 #[test]
 fn snooze_never_extends_the_original_window(){
  for (kind,at,elapsed) in [("bed",local_time(22,0),14),("wake",local_time(7,0),14),("medication",local_time(10,0),14),("follow",local_time(10,0),119),("follow",local_time(23,58),0)]{
   let mut event=item("x",at);event.kind=kind.into();
   let mut q=Queue{armed:true,items:vec![event],..Default::default()};
   assert!(q.dispatch(at));
   let time=at+elapsed*60000;
   assert_eq!(q.snooze("x",5,time),Err("snoozeWindow"));
   assert!(q.snooze("x",0,time).is_err());
   assert!(q.snooze("other",1,time).is_err());
   assert!(q.snooze("x",1,time).is_ok());
   assert!(!q.dispatch(time+120000));
   assert_eq!(q.pending[0].until,None);
  }
 }
 #[test]
 fn once_per_deadline_and_skip_stale(){
  let mut q=Queue{armed:true,items:vec![item("a",10),item("b",100000),item("b",100000),item("c",120000)],..Default::default()};
  assert_eq!(q.due(10).unwrap().key,"a");assert!(q.due(10).is_none());
  let got=q.due(100000).unwrap();assert_eq!(got.key,"b");assert!(!q.due(100001).is_some());
  let got=q.due(120000).unwrap();assert_eq!(got.key,"c");
  assert!(q.due(120001).is_none());
 }
 #[test]
 fn expires_after_window_and_never_retries(){
  let mut q=Queue{armed:true,items:vec![item("late",1)],..Default::default()};
  assert!(q.due(7_200_002).is_none());assert!(q.pending.is_empty());
 }
 #[test]
  fn invalidate_drops_queue_and_pending(){
  let mut q=Queue{armed:true,enabled:true,items:vec![item("x",10)],..Default::default()};
  assert!(q.due(10).is_some());assert_eq!(q.pending.len(),1);
  q.items.push(item("y",20));q.pending.clear();q.armed=false;q.enabled=false;
  assert!(q.due(20).is_none());assert!(q.items.is_empty());
  assert!(!q.enabled);
 }
 #[test]
 fn mixed_batch_keeps_all_distinct_items(){
  let mut med=item("dose",1000);med.kind="medication".into();
  let mut second=med.clone();second.key="other".into();
  let mut q=Queue{armed:true,items:vec![med.clone(),med.clone(),item("follow",1000),second],..Default::default()};
  assert!(q.due(1000).is_some());assert!(q.due(1000).is_none());
  assert_eq!(q.pending.len(),3);
  q.items.push(med);assert!(q.due(1001).is_none());
  assert_eq!(q.attempted.len(),3);
 }
 #[test]
 fn wake_gives_at_most_one_notification(){
  let mut q=Queue{armed:true,items:vec![item("a",10),item("b",20),item("c",30)],..Default::default()};
  assert_eq!(q.due(30).unwrap().key,"a");
  assert_eq!(q.pending.len(),1);assert!(q.due(30).is_none());assert!(q.items.is_empty());
  assert_eq!(q.attempted.len(),1);
 }
 #[test]
 fn retime_only_keeps_unattempted_future_occurrences(){
  let t=now();
  let occurrences=vec![item("old",t-1000),item("future",t+1000)];
  let kept=future_only(&occurrences,&[],t);
  assert_eq!(kept.len(),1);assert_eq!(kept[0].key,"future");
  assert!(future_only(&occurrences,&["future".into()],t).is_empty());
 }
}
