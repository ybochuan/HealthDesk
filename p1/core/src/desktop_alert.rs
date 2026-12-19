//! Anonymous reminder queue. Only opaque occurrence keys and deadlines live here.
//! The queue is built by Rust from committed follow-up records; the front end only edits settings.
use std::{sync::{Mutex,OnceLock},time::{SystemTime,UNIX_EPOCH}};
use serde::Serialize;
use windows_sys::Win32::{Foundation::HWND,UI::{Shell::*,WindowsAndMessaging::*}};
use healthdesk::{Alerts,ReminderOccurrence,Result,in_delivery_window};

#[derive(Clone,Debug,PartialEq,Serialize)]
pub struct PendingReminder{pub key:String,pub at:i64,pub kind:String}

#[derive(Default)]
struct Queue{items:Vec<ReminderOccurrence>,attempted:Vec<String>,pending:Vec<PendingReminder>,english:bool,enabled:bool,armed:bool,generation:u64}
static QUEUE:Mutex<Queue>=Mutex::new(Queue{items:Vec::new(),attempted:Vec::new(),pending:Vec::new(),english:false,enabled:false,armed:false,generation:0});
static WINDOW:OnceLock<tauri::WebviewWindow>=OnceLock::new();
static DRY:OnceLock<bool>=OnceLock::new();
const CALLBACK:u32=WM_APP+0x3b4;
const ID:usize=0x4844;
fn now()->i64{SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as i64}
impl Queue{
 fn due(&mut self,time:i64)->Option<ReminderOccurrence>{
  let mut picked=None;
  let mut i=0;
  while i<self.items.len(){
   if self.items[i].at>time{i+=1;continue}
   let item=self.items.remove(i);
   if !self.armed||self.attempted.iter().any(|k|k==&item.key){continue}
   if !in_delivery_window(item.at,time,&item.kind){continue}
   if picked.is_none(){picked=Some(item)}
  }
  let item=picked?;
  self.attempted.push(item.key.clone());
  self.pending.push(PendingReminder{key:item.key.clone(),at:item.at,kind:item.kind.clone()});
  Some(item)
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
 q.enabled=settings.enabled;
 q.armed=settings.enabled&&settings.follow;
 if !q.armed{q.items.clear();q.pending.clear();return Ok(());}
 if WINDOW.get().is_none(){return Err("alarmFailed");}
 if occurrences.len()>20000{return Err("input");}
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
 q.enabled=settings.enabled;
 q.armed=settings.enabled&&settings.follow;
 if !q.armed{q.items.clear();q.pending.clear();return Ok(());}
 if WINDOW.get().is_none(){return Err("alarmFailed");}
 if occurrences.len()>20000{return Err("input");}
 let t=now();
 let attempted=q.attempted.clone();
 q.items=future_only(occurrences,&attempted,t);
 q.items.sort_by(|a,b|(a.at,&a.key).cmp(&(b.at,&b.key)));
 Ok(())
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
pub fn preview()->Result<()>{
 if DRY.get()==Some(&true){return Ok(())}
 let window=WINDOW.get().ok_or("alarmFailed")?;
 let handle=window.hwnd().map_err(|_|"alarmFailed")?;
 let english=QUEUE.lock().map(|q|q.english).unwrap_or(false);
 if show(handle.0 as HWND,english){Ok(())}else{Err("alarmFailed")}
}
unsafe extern "system" fn proc(hwnd:HWND,msg:u32,w:usize,l:isize,_:usize,_:usize)->isize{
 if msg==WM_TIMER&&w==ID{
  loop{
   let alert=QUEUE.lock().ok().and_then(|mut q|q.due(now()).map(|_|q.english));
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
