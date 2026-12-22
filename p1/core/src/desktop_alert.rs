//! Anonymous reminder queue. Only opaque occurrence keys and deadlines live here.
//! The queue is built by Rust from committed follow-ups, routine plans and manual dose rules; the front end only edits settings.
use std::{sync::{Mutex,OnceLock},time::{SystemTime,UNIX_EPOCH}};
use serde::Serialize;
use windows_sys::Win32::{Foundation::HWND,System::LibraryLoader::GetModuleHandleW,UI::{Shell::*,WindowsAndMessaging::*}};
use healthdesk::{Alerts,ReminderOccurrence,Result,in_delivery_window};

#[derive(Clone,Debug,PartialEq,Serialize)]
#[serde(rename_all="camelCase")]
pub struct PendingReminder{
 pub key:String,pub at:i64,pub kind:String,pub until:Option<i64>,
 pub banner_failed:bool,pub snooze_blocked:bool,
 #[serde(skip)] pub local_day:Option<chrono::NaiveDate>
}

#[derive(Default)]
struct Queue{items:Vec<ReminderOccurrence>,attempted:Vec<String>,pending:Vec<PendingReminder>,english:bool,in_app_only:bool,enabled:bool,armed:bool,rebuild_pending:bool,configuring:bool,generation:u64}
static QUEUE:Mutex<Queue>=Mutex::new(Queue{items:Vec::new(),attempted:Vec::new(),pending:Vec::new(),english:false,in_app_only:false,enabled:false,armed:false,rebuild_pending:false,configuring:false,generation:0});
static WINDOW:OnceLock<tauri::WebviewWindow>=OnceLock::new();
static DRY:OnceLock<bool>=OnceLock::new();
const CALLBACK:u32=WM_APP+0x3b4;
const ID:usize=0x4844;
const BRAND_TITLE:&str="HealthDesk";
fn now()->i64{SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as i64}
pub fn snooze(key:&str,minutes:u32)->Result<i64>{
 QUEUE.lock().map_err(|_|healthdesk::error_codes::INTERNAL_UNAVAILABLE)?.snooze(key,minutes,now())
}
pub fn acknowledge_batch(keys:&[String])->Result<()>{
 QUEUE.lock().map_err(|_|healthdesk::error_codes::INTERNAL_UNAVAILABLE)?.acknowledge_batch(keys)
}
pub fn scheduled()->Result<Vec<PendingReminder>>{
 Ok(QUEUE.lock().map_err(|_|healthdesk::error_codes::INTERNAL_UNAVAILABLE)?.scheduled(now()))
}
pub fn agenda_items()->Result<Vec<PendingReminder>>{
 let q=QUEUE.lock().map_err(|_|healthdesk::error_codes::INTERNAL_UNAVAILABLE)?;
 if !q.armed||q.configuring{return Err(healthdesk::error_codes::ALERT_PAUSED)}
 Ok(q.scheduled(now()))
}
pub fn needs_rebuild()->Result<bool>{Ok(QUEUE.lock().map_err(|_|healthdesk::error_codes::INTERNAL_UNAVAILABLE)?.rebuild_pending)}
pub fn generation()->Result<u64>{Ok(QUEUE.lock().map_err(|_|healthdesk::error_codes::INTERNAL_UNAVAILABLE)?.generation)}
fn check_generation(q:&Queue,expected:u64)->Result<()>{
 if q.generation==expected{Ok(())}else{Err(healthdesk::error_codes::ALERT_PAUSED)}
}
impl Queue{
 // An unavailable source is not a deleted source. Only an explicit
 // category disable suppresses inbox items before a successful verification.
 fn retain_enabled_inbox(&mut self,settings:&Alerts){
  self.pending.retain(|item|settings.enabled&&match item.kind.as_str(){
   "follow"=>settings.follow,
   "medication"=>settings.medication,
   "bed"|"wake"=>settings.routine,
   _=>false
  });
 }
 fn retain_delivered(&mut self,verified:&std::collections::HashSet<String>){
  self.pending.retain(|p|verified.contains(&p.key));
 }
 fn fail_settings_rebuild(&mut self,settings:&Alerts){
  self.pause_for_clock_change();
  self.enabled=settings.enabled;
  self.in_app_only=settings.in_app_only;
  self.retain_enabled_inbox(settings);
 }
 // A stale wall clock invalidates deadlines, not the tray preference or inbox.
 fn pause_for_clock_change(&mut self){
  self.items.clear();
  self.armed=false;
  self.rebuild_pending=true;
  for item in &mut self.pending{item.until=None;}
  self.generation=self.generation.wrapping_add(1);
 }
 // Preview only what the running scheduler can still deliver. Do not consume deadlines.
 fn scheduled(&self,time:i64)->Vec<PendingReminder>{
  if !self.armed{return Vec::new()}
  let mut rows:Vec<_>=self.items.iter().filter(|item|item.at>time)
   .map(|item|PendingReminder{key:item.key.clone(),kind:item.kind.clone(),at:item.at,until:None,banner_failed:false,snooze_blocked:false,local_day:None}).collect();
  rows.extend(self.pending.iter().filter(|p|p.until.is_some_and(|until|until>time&&in_delivery_window(p.at,until,&p.kind))).cloned());
  rows.sort_by(|a,b|(a.until.unwrap_or(a.at),&a.key).cmp(&(b.until.unwrap_or(b.at),&b.key)));
  rows
 }
 fn acknowledge_batch(&mut self,keys:&[String])->Result<()>{
  if keys.is_empty()||keys.len()>20000{return Err(healthdesk::error_codes::INPUT_INVALID)}
  let selected:std::collections::HashSet<_>=keys.iter().collect();
  if selected.len()!=keys.len(){return Err(healthdesk::error_codes::INPUT_INVALID)}
  let eligible=self.pending.iter().filter(|p|p.until.is_none()&&selected.contains(&p.key)).count();
  if eligible!=keys.len(){return Err(healthdesk::error_codes::RECORD_STATE_CONFLICT)}
  self.pending.retain(|p|!selected.contains(&p.key));
  Ok(())
 }
 // A committed edit changes the clock for future follow-ups only. Existing
 // inbox entries still identify the delivered item, but cannot re-arm its old time.
 fn cancel_follow_snoozes(&mut self){
  for p in self.pending.iter_mut().filter(|p|p.kind=="follow"){
   p.until=None;
   p.snooze_blocked=true;
  }
 }
 fn snooze(&mut self,key:&str,minutes:u32,time:i64)->Result<i64>{
  if !self.armed||!matches!(minutes,1|5|10|30|60){return Err(healthdesk::error_codes::INPUT_INVALID)}
  let p=self.pending.iter_mut().find(|p|p.key==key&&p.until.is_none()&&!p.snooze_blocked).ok_or(healthdesk::error_codes::INPUT_INVALID)?;
  let until=time.checked_add(i64::from(minutes)*60_000).ok_or(healthdesk::error_codes::INPUT_INVALID)?;
  if time<p.at||!in_delivery_window(p.at,until,&p.kind){return Err(healthdesk::error_codes::ALERT_SNOOZE_OUTSIDE_WINDOW)}
  p.until=Some(until);
  Ok(until)
 }
 // Deferred items stay in pending so acknowledgement and rule removal cancel them too.
 fn dispatch_batch(&mut self,time:i64)->Vec<String>{
  if self.configuring{return Vec::new()}
  let before=self.pending.len();
  let _=self.due(time);
  let mut keys:Vec<_>=self.pending[before..].iter().map(|p|p.key.clone()).collect();
  for p in &mut self.pending{
   if p.until.is_some_and(|until|until<=time){
    p.until=None;
    if self.armed&&in_delivery_window(p.at,time,&p.kind){keys.push(p.key.clone());}
   }
  }
  if self.in_app_only{keys.clear();}
  keys
 }
 #[cfg(test)]
 fn dispatch(&mut self,time:i64)->bool{!self.dispatch_batch(time).is_empty()}
 fn record_banner_result(&mut self,keys:&[String],accepted:bool){
  let batch:std::collections::HashSet<_>=keys.iter().map(String::as_str).collect();
  for p in &mut self.pending{
   if batch.contains(p.key.as_str()){p.banner_failed=!accepted;}
  }
 }
 fn due(&mut self,time:i64)->Option<ReminderOccurrence>{
  let mut picked:Option<ReminderOccurrence>=None;
  let mut i=0;
  while i<self.items.len(){
   if self.items[i].at>time{i+=1;continue}
   let item=self.items.remove(i);
   if !self.armed||self.attempted.iter().any(|k|k==&item.key){continue}
   if !in_delivery_window(item.at,time,&item.kind){continue}
   // All valid items enter the inbox. The caller sends one neutral banner per tick.
   self.attempted.push(item.key.clone());
   self.pending.push(PendingReminder{key:item.key.clone(),at:item.at,kind:item.kind.clone(),until:None,banner_failed:false,snooze_blocked:false,local_day:chrono::DateTime::from_timestamp_millis(item.at).map(|t|t.with_timezone(&chrono::Local).date_naive())});
   if picked.is_none(){picked=Some(item)}
  }
  picked
 }
}
pub struct SettingsUpdate;
impl SettingsUpdate{
 pub fn begin()->Result<Self>{
  let mut q=QUEUE.lock().map_err(|_|healthdesk::error_codes::INTERNAL_UNAVAILABLE)?;
  q.configuring=true;
  Ok(Self)
 }
 pub fn cancel_follow_snoozes(&self){
  if let Ok(mut q)=QUEUE.lock(){q.cancel_follow_snoozes();}
 }
 pub fn fail(&self,settings:&Alerts){
  if let Ok(mut q)=QUEUE.lock(){q.fail_settings_rebuild(settings);}
 }
}
impl Drop for SettingsUpdate{
 fn drop(&mut self){if let Ok(mut q)=QUEUE.lock(){q.configuring=false;}}
}
pub fn set_language(english:bool){if let Ok(mut q)=QUEUE.lock(){q.english=english;}}
pub fn is_enabled()->bool{QUEUE.lock().map(|q|q.enabled).unwrap_or(false)}
pub fn pause_for_clock_change(){
 if let Ok(mut q)=QUEUE.lock(){q.pause_for_clock_change();}
}
pub fn invalidate(){
 if let Ok(mut q)=QUEUE.lock(){q.items.clear();q.pending.clear();q.armed=false;q.rebuild_pending=false;q.enabled=false;q.generation=q.generation.wrapping_add(1);}
}
/// Replace the candidate set after an ordinary unlocked change. Already attempted keys never return.
pub fn arm(settings:&Alerts,occurrences:&[ReminderOccurrence],verified:&std::collections::HashSet<String>,generation:u64)->Result<()>{
 let mut q=QUEUE.lock().map_err(|_|healthdesk::error_codes::INTERNAL_UNAVAILABLE)?;
 check_generation(&q,generation)?;
 let was_armed=q.armed;
 q.generation=q.generation.wrapping_add(1);
 q.in_app_only=settings.in_app_only;
 q.enabled=settings.enabled;
 q.armed=settings.enabled&&(settings.follow||settings.medication||settings.routine);
 q.retain_enabled_inbox(settings);
 if !q.armed{q.items.clear();q.pending.clear();q.rebuild_pending=false;return Ok(());}
 if WINDOW.get().is_none(){return Err(healthdesk::error_codes::ALERT_SHOW_FAILED);}
 if occurrences.len()>20000{q.items.clear();return Err(healthdesk::error_codes::INPUT_INVALID);}
 q.retain_delivered(verified);
 let t=now();
 let previous:Vec<String>=q.items.iter().map(|o|o.key.clone()).collect();
 let attempted=q.attempted.clone();
 q.items=if was_armed{
  occurrences.iter().filter(|o|!attempted.iter().any(|k|k==&o.key)&&(o.at>t||(previous.contains(&o.key)&&in_delivery_window(o.at,t,&o.kind)))).cloned().collect()
 }else{future_only(occurrences,&attempted,t)};
 q.items.sort_by(|a,b|(a.at,&a.key).cmp(&(b.at,&b.key)));
 q.rebuild_pending=false;
 Ok(())
}
fn future_only(occurrences:&[ReminderOccurrence],attempted:&[String],t:i64)->Vec<ReminderOccurrence>{
 occurrences.iter().filter(|o|o.at>t&&!attempted.iter().any(|k|k==&o.key)).cloned().collect()
}
// Match live candidates by their original timestamp; a deferred inbox row
// has already been delivered and instead resolves through its historical source.
pub fn resolve_agenda_source(item:&PendingReminder,scheduled:&std::collections::HashMap<String,(i64,String)>,delivered:&std::collections::HashMap<String,String>)->Option<String>{
 if item.until.is_some(){return delivered.get(&item.key).cloned()}
 scheduled.get(&item.key).filter(|(at,_)|*at==item.at).map(|(_,source)|source.clone())
}
pub fn pending()->Vec<PendingReminder>{QUEUE.lock().map(|q|q.pending.clone()).unwrap_or_default()}
pub fn acknowledge(key:&str){if let Ok(mut q)=QUEUE.lock(){q.pending.retain(|p|p.key!=key);}}
fn icon(hwnd:HWND)->NOTIFYICONDATAW{
 NOTIFYICONDATAW{cbSize:std::mem::size_of::<NOTIFYICONDATAW>() as u32,hWnd:hwnd,uID:ID as u32,..Default::default()}
}
fn text(target:&mut [u16],value:&str){
 for (slot,c) in target.iter_mut().zip(value.encode_utf16()){*slot=c;}
}
// Tauri embeds the configured Windows ICO at resource 32512 (its primary application icon).
// LoadIconW returns a shared module resource. It remains valid until process exit.
fn notification_brand_icon()->HICON{
 unsafe{
  let module=GetModuleHandleW(std::ptr::null());
  if module.is_null(){return std::ptr::null_mut();}
  LoadIconW(module,32512usize as *const u16)
 }
}
fn set_balloon_icon(data:&mut NOTIFYICONDATAW,brand:HICON){
 data.hBalloonIcon=brand;
 data.dwInfoFlags=NIIF_RESPECT_QUIET_TIME|if brand.is_null(){NIIF_INFO}else{NIIF_USER|NIIF_LARGE_ICON};
}
fn show(hwnd:HWND,english:bool)->bool{
 if DRY.get()==Some(&true){return true;}
 let mut data=icon(hwnd);
 data.uFlags=NIF_ICON|NIF_MESSAGE|NIF_TIP;
 data.uCallbackMessage=CALLBACK;
 text(&mut data.szTip,"HealthDesk");
 let brand=notification_brand_icon();
 unsafe{
 data.hIcon=if brand.is_null(){LoadIconW(std::ptr::null_mut(),IDI_INFORMATION)}else{brand};
 Shell_NotifyIconW(NIM_ADD,&data);
 data.uFlags=NIF_INFO;
 set_balloon_icon(&mut data,brand);
 text(&mut data.szInfoTitle,BRAND_TITLE);
 text(&mut data.szInfo,if english{"HealthDesk has an item to review."}else{"HealthDesk 有一项待查看"});
 Shell_NotifyIconW(NIM_MODIFY,&data)!=0
 }
}
pub fn locked_has_reminders()->bool{
 QUEUE.lock().map(|q|!q.in_app_only&&q.pending.iter().any(|p|p.until.is_none())).unwrap_or(false)
}
pub fn preview()->Result<()>{
 if QUEUE.lock().map(|q|q.configuring||q.in_app_only).unwrap_or(true){return Err(healthdesk::error_codes::INPUT_INVALID)}
 if DRY.get()==Some(&true){return Ok(())}
 let window=WINDOW.get().ok_or(healthdesk::error_codes::ALERT_SHOW_FAILED)?;
 let handle=window.hwnd().map_err(|_|healthdesk::error_codes::ALERT_SHOW_FAILED)?;
 let english=QUEUE.lock().map(|q|q.english).unwrap_or(false);
 if show(handle.0 as HWND,english){Ok(())}else{Err(healthdesk::error_codes::ALERT_SHOW_FAILED)}
}
use windows_sys::Win32::System::RemoteDesktop::{
 WTSRegisterSessionNotification,WTSUnRegisterSessionNotification,NOTIFY_FOR_THIS_SESSION,
 WTSQuerySessionInformationW,WTSFreeMemory,WTSINFOEXW,WTS_CURRENT_SERVER_HANDLE,
 WTS_CURRENT_SESSION,WTSSessionInfoEx,WTS_SESSIONSTATE_LOCK,WTS_SESSIONSTATE_UNLOCK,
};
use tauri::Manager;

static WATCH_LOCK:OnceLock<()>=OnceLock::new();
fn session_is_locked()->Result<bool>{
 unsafe {
  let mut buffer=std::ptr::null_mut();
  let mut size=0;
  if WTSQuerySessionInformationW(WTS_CURRENT_SERVER_HANDLE,WTS_CURRENT_SESSION,WTSSessionInfoEx,&mut buffer,&mut size)==0 {
   return Err(healthdesk::error_codes::ALERT_SESSION_LISTENER_FAILED);
  }
  let result=(||{
   if buffer.is_null() || (size as usize)<std::mem::size_of::<WTSINFOEXW>(){return None;}
   let info=&*buffer.cast::<WTSINFOEXW>();
   if info.Level!=1{return None;}
   match info.Data.WTSInfoExLevel1.SessionFlags as u32 {
    WTS_SESSIONSTATE_LOCK=>Some(true), WTS_SESSIONSTATE_UNLOCK=>Some(false), _=>None
   }
  })();
  WTSFreeMemory(buffer.cast());
  result.ok_or(healthdesk::error_codes::ALERT_SESSION_LISTENER_FAILED)
 }
}
pub fn watch_lock(window:&tauri::WebviewWindow)->Result<()> {
 let hwnd=window.hwnd().map_err(|_|healthdesk::error_codes::APP_WINDOW_UNAVAILABLE)?.0 as HWND;
 if WINDOW.get().is_none() || unsafe{WTSRegisterSessionNotification(hwnd,NOTIFY_FOR_THIS_SESSION)}==0{return Err(healthdesk::error_codes::ALERT_SESSION_LISTENER_FAILED)}
 WATCH_LOCK.set(()).map_err(|_|healthdesk::error_codes::ALERT_SESSION_LISTENER_FAILED)?;
 // Registration alone misses the case where the app was started in an already-locked session.
 if session_is_locked()? {request_lock(window,crate::session_runtime::WTS);}
 Ok(())
}
pub(crate) fn notify_locked(){
 if let Some(w)=WINDOW.get(){
  let _=w.eval("window.dispatchEvent(new CustomEvent('hd-session-lock',{detail:{nativeLocked:true}}))");
 }
}
pub(crate) fn request_lock(window:&tauri::WebviewWindow,reason:u8){
 let first=crate::OS.inhibit(reason);
 crate::BARRIER.invalidate();
 crate::private_preview::interrupt_all();
 if !first {return;}
 notify_locked();
 let Some(state)=window.try_state::<Mutex<healthdesk::Accounts>>() else{return;};
 if let Ok(mut accounts)=state.try_lock(){crate::cleanup_pending(&mut accounts);return;}
 // The window proc cannot wait behind an export or OCR task. The barrier already
 // denies delivery. Coalesce outstanding cleanup; normal IPC and the timer also drain it.
 let w=window.clone();
 tauri::async_runtime::spawn_blocking(move||{
  if let Some(state)=w.try_state::<Mutex<healthdesk::Accounts>>(){
   if let Ok(mut accounts)=state.lock(){crate::cleanup_pending(&mut accounts);}
  }
 });
}
fn idle_tick(){
 let Some(w)=WINDOW.get() else{return;};
 let Some(s)=w.try_state::<Mutex<healthdesk::Accounts>>() else{return;};
 let expired=if let Ok(mut accounts)=s.try_lock(){
  crate::cleanup_pending(&mut accounts);
  crate::native_expired(&mut accounts)
 }else{false};
 if expired{notify_locked();}
}
unsafe extern "system" fn proc(hwnd:HWND,msg:u32,w:usize,l:isize,_:usize,_:usize)->isize{
 if WATCH_LOCK.get().is_some(){
  if let Some(window)=WINDOW.get(){
   match (msg,w as u32) {
    (WM_WTSSESSION_CHANGE,WTS_SESSION_LOCK)=>request_lock(window,crate::session_runtime::WTS),
    (WM_WTSSESSION_CHANGE,WTS_SESSION_UNLOCK)=>crate::OS.release(crate::session_runtime::WTS),
    (WM_POWERBROADCAST,PBT_APMSUSPEND)=>request_lock(window,crate::session_runtime::ASLEEP),
    (WM_POWERBROADCAST,PBT_APMRESUMEAUTOMATIC|PBT_APMRESUMESUSPEND|PBT_APMRESUMECRITICAL|PBT_APMRESUMESTANDBY)=>{
     // A power resume can arrive without a suspend message. Invalidate in either
     // case. A wake is not a WTS unlock; the latter clears only on its own event.
     request_lock(window,crate::session_runtime::ASLEEP);
     if session_is_locked().unwrap_or(true){ request_lock(window,crate::session_runtime::WTS); }
     crate::OS.release(crate::session_runtime::ASLEEP);
    },
    _=>{}
   }
  }
 }
 if msg==WM_TIMER&&w==ID{
  idle_tick();
  let alert=QUEUE.lock().ok().and_then(|mut q|{
   let batch=q.dispatch_batch(now());
   (!batch.is_empty()).then_some((q.english,batch))
  });
  if let Some((en,batch))=alert{
   let accepted=show(hwnd,en);
   // Do not hold the queue mutex while calling the Windows Shell. A failure
   // affects the inbox display only, not the schedule or the attempted keys.
   if let Ok(mut q)=QUEUE.lock(){q.record_banner_result(&batch,accepted);}
  }
  return 0;
 }
 if msg==WM_TIMECHANGE{
  pause_for_clock_change();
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
 if WATCH_LOCK.get().is_some(){WTSUnRegisterSessionNotification(hwnd);}
 KillTimer(hwnd,ID);
 Shell_NotifyIconW(NIM_DELETE,&icon(hwnd));
 RemoveWindowSubclass(hwnd,Some(proc),ID);
 }
 DefSubclassProc(hwnd,msg,w,l)
}
pub(crate) fn report_instance_unavailable(){
 // The release binary has no console. This pre-login message contains no path or account metadata.
 let message:Vec<u16>="无法独占打开 HealthDesk 数据目录。请关闭已运行的 HealthDesk，或检查文件夹权限。\nHealthDesk could not open the data folder exclusively. Close the other instance or check folder permissions."
     .encode_utf16().chain(std::iter::once(0)).collect();
 let title:Vec<u16>=BRAND_TITLE.encode_utf16().chain(std::iter::once(0)).collect();
 unsafe{MessageBoxW(std::ptr::null_mut(),message.as_ptr(),title.as_ptr(),MB_OK|MB_ICONINFORMATION);}
}
pub fn install(window:tauri::WebviewWindow,dry:bool)->Result<()>{
 let handle=window.hwnd().map_err(|_|healthdesk::error_codes::APP_WINDOW_UNAVAILABLE)?;
 let hwnd=handle.0 as HWND;
 unsafe{
  if SetWindowSubclass(hwnd,Some(proc),ID,0)==0{return Err(healthdesk::error_codes::ALERT_SESSION_LISTENER_FAILED);}
  if SetTimer(hwnd,ID,2000,None)==0{
   RemoveWindowSubclass(hwnd,Some(proc),ID);
   return Err(healthdesk::error_codes::ALERT_SESSION_LISTENER_FAILED);
  }
 }
 DRY.set(dry).map_err(|_|healthdesk::error_codes::ALERT_SESSION_LISTENER_FAILED)?;
 WINDOW.set(window).map_err(|_|healthdesk::error_codes::ALERT_SESSION_LISTENER_FAILED)
}
#[cfg(test)]
mod tests{
 use super::*;
 fn item(key:&str,at:i64)->ReminderOccurrence{ReminderOccurrence{key:key.into(),at,kind:"follow".into()}}
 #[test]
 fn follow_clock_edit_cancels_only_existing_follow_snoozes(){
  let at=local_time(10,0);
  let mut dose=item("dose",at);dose.kind="medication".into();
  let mut q=Queue{armed:true,items:vec![item("follow",at),dose],..Default::default()};
  assert!(q.dispatch(at));
  q.snooze("follow",1,at).unwrap();
  q.snooze("dose",5,at).unwrap();
  q.cancel_follow_snoozes();
  let follow=q.pending.iter().find(|p|p.key=="follow").unwrap();
  assert_eq!((follow.at,follow.until),(at,None));
  assert_eq!(q.snooze("follow",1,at),Err(healthdesk::error_codes::INPUT_INVALID));
  assert!(!q.dispatch(at+60000));
  assert!(q.dispatch(at+300000));
  assert_eq!(q.pending.len(),2);
 }
 #[test]
 fn rejecting_banner_marks_only_that_batch_without_retrying(){
  let at=local_time(10,0);
  let mut q=Queue{armed:true,items:vec![item("a",at),item("b",at),item("c",at+1000)],..Default::default()};
  let batch=q.dispatch_batch(at);
  assert_eq!(batch,["a","b"]);
  q.record_banner_result(&batch,false);
  assert!(q.pending.iter().all(|p|p.banner_failed));
  assert!(q.dispatch_batch(at).is_empty());
  let next=q.dispatch_batch(at+1000);
  q.record_banner_result(&next,true);
  assert_eq!(q.pending.iter().map(|p|p.banner_failed).collect::<Vec<_>>(),[true,true,false]);
  q.snooze("a",1,at+1000).unwrap();
  let retry=q.dispatch_batch(at+61000);
  assert_eq!(retry,["a"]);
  q.record_banner_result(&retry,true);
  assert_eq!(q.pending.iter().map(|p|p.banner_failed).collect::<Vec<_>>(),[false,true,false]);
 }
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
   assert_eq!(q.snooze("x",5,time),Err(healthdesk::error_codes::ALERT_SNOOZE_OUTSIDE_WINDOW));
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
 fn wake_keeps_all_valid_items_but_only_signals_once(){
  let at=local_time(10,0);
  let mut medicine=item("medicine",at+60000);medicine.kind="medication".into();
  let mut q=Queue{armed:true,items:vec![item("follow",at),medicine,item("later",at+180000)],..Default::default()};
  assert!(q.dispatch(at+120000));
  assert!(!q.dispatch(at+120001));
  assert_eq!(q.pending.iter().map(|p|p.key.as_str()).collect::<Vec<_>>(),["follow","medicine"]);
  assert_eq!(q.items.len(),1);
  assert_eq!(q.attempted.len(),2);
 }
 #[test]
 fn configuration_pause_and_failed_rebuild_respect_saved_policy(){
  let at=local_time(10,0);
  let mut med=item("medicine",at);med.kind="medication".into();
  let mut q=Queue{armed:true,enabled:true,items:vec![item("follow",at),med,item("old-future",at+120000)],..Default::default()};
  q.configuring=true;
  assert!(!q.dispatch(at));
  assert_eq!(q.items.len(),3);
  q.configuring=false; // unsuccessful database save leaves the old schedule intact
  assert!(q.dispatch(at));
  assert_eq!(q.pending.len(),2);
  let mut saved=Alerts::default();saved.enabled=true;saved.follow=true;saved.in_app_only=true;
  q.fail_settings_rebuild(&saved);
  assert!(q.enabled);
  assert!(q.in_app_only);
  assert!(!q.armed);
  assert_eq!(q.pending.iter().map(|p|p.key.as_str()).collect::<Vec<_>>(),["follow"]);
  assert!(!q.dispatch(at+120000));
  assert!(q.scheduled(at).is_empty());
  let off=Alerts::default();
  q.fail_settings_rebuild(&off);
  assert!(!q.enabled);
  assert!(q.pending.is_empty());
 }
 #[test]
 fn transient_source_read_failure_keeps_unreviewed_inbox(){
  let at=local_time(10,0);
  let mut q=Queue{armed:true,enabled:true,items:vec![item("follow",at)],..Default::default()};
  assert!(q.dispatch(at));
  q.snooze("follow",5,at).unwrap();
  let mut saved=Alerts::default();saved.enabled=true;saved.follow=true;
  q.fail_settings_rebuild(&saved);
  assert_eq!(q.pending.len(),1,"an unavailable source is not a removed source");
  assert_eq!(q.pending[0].until,None);
  assert!(!q.dispatch(at+300000));
  let rebuilt=[item("follow",at+600000)];
  assert!(future_only(&rebuilt,&q.attempted,at+300000).is_empty());
 }
 #[test]
 fn explicit_resnooze_after_retime_is_visible_and_rings_once(){
  let at=local_time(10,0);
  let mut q=Queue{armed:true,items:vec![item("follow",at)],..Default::default()};
  assert!(q.dispatch(at));
  q.pause_for_clock_change();
  q.retain_delivered(&std::collections::HashSet::from(["follow".to_owned()]));
  q.armed=true;
  let until=q.snooze("follow",5,at+1000).unwrap();
  let rows=q.scheduled(at+1000);
  assert_eq!(rows[0].until,Some(until));
  let new_schedule=std::collections::HashMap::from([("follow".into(),(at+3_600_000,"plan".into()))]);
  let history=std::collections::HashMap::from([("follow".into(),"plan".into())]);
  assert_eq!(resolve_agenda_source(&rows[0],&new_schedule,&history),Some("plan".into()));
  assert_eq!(resolve_agenda_source(&rows[0],&new_schedule,&Default::default()),None);
  let mut live=rows[0].clone();live.until=None;
  assert_eq!(resolve_agenda_source(&live,&new_schedule,&history),None);
  assert_eq!(q.dispatch_batch(until),["follow"]);
  assert!(q.dispatch_batch(until+1).is_empty());
 }
 #[test]
 fn clock_pause_keeps_tray_and_inbox_but_drops_stale_schedule(){
  let at=local_time(10,0);
  let mut q=Queue{armed:true,enabled:true,items:vec![item("seen",at),item("stale",at+60000)],..Default::default()};
  assert!(q.dispatch(at));
  q.snooze("seen",1,at).unwrap();
  q.pause_for_clock_change();
  assert!(q.enabled,"the configured close-to-tray behavior must remain enabled");
  assert!(q.rebuild_pending,"only a failed or paused schedule needs a retry");
  assert!(!q.armed);
  assert!(q.items.is_empty());
  assert_eq!(q.pending.len(),1);
  assert_eq!(q.pending[0].until,None);
  assert!(!q.dispatch(at+60000));
  let rebuilt=[item("seen",at+120000),item("new",at+180000)];
  let upcoming=future_only(&rebuilt,&q.attempted,at+60000);
  assert_eq!(upcoming,vec![rebuilt[1].clone()]);
 }
 #[test]
 fn retimed_delivered_reminder_keeps_its_original_day_and_time(){
  let at=local_time(10,0);
  let mut q=Queue{armed:true,enabled:true,items:vec![item("follow",at)],..Default::default()};
  assert!(q.dispatch(at));
  let original=q.pending[0].clone();
  assert!(original.local_day.is_some());
  q.pause_for_clock_change();
  q.retain_delivered(&std::collections::HashSet::from(["follow".to_owned()]));
  assert_eq!(q.pending,vec![original]);
  q.retain_delivered(&std::collections::HashSet::from(["rescheduled-different-day".to_owned()]));
  assert!(q.pending.is_empty());
 }
 #[test]
 fn clock_generation_rejects_a_snapshot_taken_before_pause(){
  let at=local_time(10,0);
  let mut q=Queue{armed:true,enabled:true,items:vec![item("before",at)],..Default::default()};
  let old=q.generation;
  assert!(check_generation(&q,old).is_ok());
  q.pause_for_clock_change();
  assert_eq!(check_generation(&q,old),Err(healthdesk::error_codes::ALERT_PAUSED));
  assert!(check_generation(&q,q.generation).is_ok());
  assert!(q.items.is_empty());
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

#[cfg(test)]
mod brand_icon_tests {
 use super::*;
 #[test]
 fn keeps_quiet_time_with_custom_icon_and_system_fallback(){
  let mut data=NOTIFYICONDATAW::default();
  let marker=1usize as HICON;
  set_balloon_icon(&mut data,marker);
  assert_eq!(data.hBalloonIcon,marker);
  assert_eq!(data.dwInfoFlags,NIIF_USER|NIIF_LARGE_ICON|NIIF_RESPECT_QUIET_TIME);
  set_balloon_icon(&mut data,std::ptr::null_mut());
  assert!(data.hBalloonIcon.is_null());
  assert_eq!(data.dwInfoFlags,NIIF_INFO|NIIF_RESPECT_QUIET_TIME);
 }
}
