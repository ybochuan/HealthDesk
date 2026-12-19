//! Only anonymous deadlines and a language flag leave the unlocked profile.
use std::{sync::{Mutex,OnceLock},time::{SystemTime,UNIX_EPOCH}};
use windows_sys::Win32::{Foundation::HWND,UI::{Shell::*,WindowsAndMessaging::*}};
use healthdesk::{Alerts,Result};

#[derive(Default)]
struct Queue{times:Vec<i64>,allow_locked:bool,english:bool,delivered:i64}
static QUEUE:Mutex<Queue>=Mutex::new(Queue{times:Vec::new(),allow_locked:false,english:false,delivered:0});
static WINDOW:OnceLock<tauri::WebviewWindow>=OnceLock::new();
static DRY:OnceLock<bool>=OnceLock::new();
const CALLBACK:u32=WM_APP+0x3b4;
const ID:usize=0x4844;
fn now()->i64{SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as i64}
impl Queue{
 fn due(&mut self,time:i64)->bool{
 let i=self.times.partition_point(|v|*v<=time);
 if i==0{return false;}
 let last=self.times[i-1];
 self.times.drain(..i);
 if last<=self.delivered||time-last>90000{return false;}
 self.delivered=last;
 true
 }
}
pub fn clear(lock:bool){
 if let Ok(mut q)=QUEUE.lock(){
 if !lock||!q.allow_locked{*q=Queue::default();}
 }
}
pub fn arm(settings:&Alerts,mut times:Vec<i64>,english:bool)->Result<()>{
 let mut q=QUEUE.lock().map_err(|_|"storage")?;
 q.times.clear();
 q.allow_locked=settings.enabled&&settings.desktop&&settings.locked;
 if !settings.enabled||!settings.desktop{return Ok(());}
 if WINDOW.get().is_none(){return Err("alarmFailed");}
 let t=now();
 if times.len()>20000{return Err("input");}
 times.retain(|v|*v>t-30000&&*v<=t+8*86400000&&*v>q.delivered);
 times.sort_unstable();times.dedup();
 q.english=english;q.times=times;
 Ok(())
}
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
unsafe extern "system" fn proc(hwnd:HWND,msg:u32,w:usize,l:isize,_:usize,_:usize)->isize{
 if msg==WM_TIMER&&w==ID{
 let alert=QUEUE.lock().ok().and_then(|mut q|q.due(now()).then_some(q.english));
 if let Some(en)=alert{
 if !show(hwnd,en){if let Some(window)=WINDOW.get(){let _=window.eval("window.dispatchEvent(new Event('hd-alert-error'))");}}
 }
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
 #[test]
 fn once_per_deadline_and_skip_stale(){
 let mut q=Queue{times:vec![10,100000,100000,120000],..Default::default()};
 assert!(!q.due(95000));assert!(q.due(100000));assert!(!q.due(100001));assert!(q.due(120000));
 }
}
