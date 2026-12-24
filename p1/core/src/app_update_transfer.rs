//! Candidate package transfer bookkeeping. No endpoint, signature, path or user data leaves here.
use crate::{Result,error_codes as ec};
use serde::Serialize;
use std::{io::Read,sync::{Arc,Mutex}};
pub const MAX_PACKAGE:u64=512*1024*1024;
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize)]
#[serde(rename_all="camelCase")]
pub enum TransferPhase {Receiving,Verifying}
#[derive(Clone,Debug,PartialEq,Eq,Serialize)]
#[serde(rename_all="camelCase")]
pub struct TransferProgress{
    pub transfer_id:String,pub version:String,pub received:u64,pub total:Option<u64>,
    pub phase:TransferPhase,pub cancelled:bool,
}
#[derive(Clone,Default)]
pub struct DownloadTracker(Arc<Mutex<Option<TransferProgress>>>);
pub struct TransferLease{tracker:DownloadTracker,id:String}
impl Drop for TransferLease{
    fn drop(&mut self){
        if let Ok(mut state)=self.tracker.0.lock(){if state.as_ref().is_some_and(|s|s.transfer_id==self.id){*state=None;}}
    }
}
fn valid_id(s:&str)->bool{s.len()==32&&s.bytes().all(|c|c.is_ascii_hexdigit())}
impl DownloadTracker{
    pub fn begin(&self,id:&str,version:&str)->Result<TransferLease>{
        if !valid_id(id){return Err(ec::INPUT_INVALID);}
        let mut s=self.0.lock().map_err(|_|ec::APP_UPDATE_BUSY)?;
        if s.is_some(){return Err(ec::APP_UPDATE_BUSY);}
        *s=Some(TransferProgress{transfer_id:id.into(),version:version.into(),received:0,total:None,phase:TransferPhase::Receiving,cancelled:false});
        Ok(TransferLease{tracker:self.clone(),id:id.into()})
    }
    pub fn status(&self)->Result<Option<TransferProgress>>{Ok(self.0.lock().map_err(|_|ec::APP_UPDATE_BUSY)?.clone())}
    pub fn cancel(&self,id:&str)->Result<bool>{
        if !valid_id(id){return Err(ec::INPUT_INVALID);}
        let mut s=self.0.lock().map_err(|_|ec::APP_UPDATE_BUSY)?;
        if let Some(p)=s.as_mut().filter(|p|p.transfer_id==id){p.cancelled=true;Ok(true)}else{Ok(false)}
    }
    fn update(&self,id:&str,action:impl FnOnce(&mut TransferProgress)->Result<()>)->Result<bool>{
        let mut s=self.0.lock().map_err(|_|ec::APP_UPDATE_BUSY)?;
        let p=s.as_mut().filter(|p|p.transfer_id==id).ok_or(ec::APP_UPDATE_STALE)?;
        if p.cancelled{return Ok(false);}
        action(p)?;Ok(true)
    }
    pub fn active(&self,id:&str)->Result<bool>{self.update(id,|_|Ok(()))}
    pub fn set_total(&self,id:&str,total:Option<u64>)->Result<bool>{
        self.update(id,|p|{if total.is_some_and(|n|n==0||n>MAX_PACKAGE){return Err(ec::APP_UPDATE_PACKAGE);}
            p.total=total;Ok(())})
    }
    fn advance(&self,id:&str,received:u64)->Result<bool>{
        self.update(id,|p|{if received<p.received||received>MAX_PACKAGE||p.total.is_some_and(|t|received>t){return Err(ec::APP_UPDATE_PACKAGE);}
            p.received=received;Ok(())})
    }
    fn verifying(&self,id:&str)->Result<bool>{
        self.update(id,|p|{if p.received==0||p.total.is_some_and(|n|n!=p.received){return Err(ec::APP_UPDATE_PACKAGE);}
            p.phase=TransferPhase::Verifying;Ok(())})
    }
    /// The final cancel check and package publication are serialized. Once committed,
    /// cancellation returns false; an old request can never cancel a new transfer.
    pub fn publish(&self,id:&str,publish:impl FnOnce()->Result<()>)->Result<bool>{
        let mut s=self.0.lock().map_err(|_|ec::APP_UPDATE_BUSY)?;
        let p=s.as_ref().filter(|p|p.transfer_id==id).ok_or(ec::APP_UPDATE_STALE)?;
        if p.cancelled{return Ok(false);}
        if p.phase!=TransferPhase::Verifying{return Err(ec::APP_UPDATE_STALE);}
        publish()?;*s=None;Ok(true)
    }
}
/// Bounded streaming only. A cancellation requested while an OS read is blocked is
/// observed immediately after that read, never marked complete until the worker exits.
/// The caller verifies the signature before using publish().
pub fn receive_package(mut input:impl Read,tracker:&DownloadTracker,id:&str,total:Option<u64>)->Result<Option<Vec<u8>>>{
    if !tracker.set_total(id,total)?{return Ok(None);}
    let mut out=Vec::new();let mut buffer=[0u8;64*1024];
    loop{
        if !tracker.active(id)?{return Ok(None);}
        let read=input.read(&mut buffer);
        if !tracker.active(id)?{return Ok(None);}
        let n=read.map_err(|_|ec::APP_UPDATE_NETWORK)?;
        if n==0{break;}
        let count=(out.len() as u64).checked_add(n as u64).ok_or(ec::APP_UPDATE_PACKAGE)?;
        if !tracker.advance(id,count)?{return Ok(None);}
        out.try_reserve(n).map_err(|_|ec::APP_UPDATE_PACKAGE)?;
        out.extend_from_slice(&buffer[..n]);
    }
    if !tracker.verifying(id)?{return Ok(None);}
    Ok(Some(out))
}
#[cfg(test)]
mod tests{
    use super::*;
    const A:&str="aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const B:&str="bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    #[test]
    fn known_unknown_and_wrong_length_are_not_false_verified() -> Result<()>{
        let t=DownloadTracker::default();
        let lease=t.begin(A,"0.1.1")?;
        assert!(receive_package(&b"abc"[..],&t,A,Some(4)).is_err());
        drop(lease);
        let _lease=t.begin(A,"0.1.1")?;
        assert_eq!(receive_package(&b"abc"[..],&t,A,None)?,Some(b"abc".to_vec()));
        let p=t.status()?.unwrap();assert_eq!((p.received,p.total,p.phase),(3,None,TransferPhase::Verifying));
        assert!(t.publish(A,||Ok(()))?);assert!(t.status()?.is_none());assert!(!t.cancel(A)?);
        Ok(())
    }
    #[test]
    fn cancellation_during_read_and_signature_boundary_cannot_publish()->Result<()>{
        struct Cancelling{tracker:DownloadTracker}
        impl Read for Cancelling{fn read(&mut self,b:&mut [u8])->std::io::Result<usize>{b[0]=42;self.tracker.cancel(A).unwrap();Ok(1)}}
        let t=DownloadTracker::default();
        let lease=t.begin(A,"0.1.1")?;
        assert_eq!(receive_package(Cancelling{tracker:t.clone()},&t,A,None)?,None);
        assert!(t.status()?.unwrap().cancelled);drop(lease);
        let _lease=t.begin(B,"0.1.2")?;
        assert!(!t.cancel(A)?);
        assert_eq!(receive_package(&b"abc"[..],&t,B,Some(3))?,Some(b"abc".to_vec()));
        assert!(t.cancel(B)?);
        assert!(!t.publish(B,||panic!("cancelled package published"))?);
        Ok(())
    }
    #[test]
    fn bound_and_bad_id_rejected()->Result<()>{
        let t=DownloadTracker::default();
        assert!(t.begin("bad","0.1.1").is_err());
        let _lease=t.begin(A,"0.1.1")?;
        assert!(t.begin(B,"0.1.2").is_err());
        assert!(receive_package(&b"abc"[..],&t,A,Some(MAX_PACKAGE+1)).is_err());
        assert!(t.publish(A,||panic!("unverified package published")).is_err());
        Ok(())
    }
}
