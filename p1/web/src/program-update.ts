import {isErrorCode} from './errors.ts'

export type UpdateInfo={enabled:boolean,currentVersion:string,lastAttempt?:{targetVersion:string,applied:boolean|null}|null}
type Release={version:string,notes:string,downloaded?:boolean}
type Phase='idle'|'checking'|'current'|'available'|'downloading'|'downloaded'|'installing'
type UpdateError=''|'appUpdateCheckError'|'appUpdateDownloadError'|'appUpdateInstallError'|'appUpdateCheckRetained'|'appUpdateInstallRecheckError'|'appUpdateInstallChanged'|'appUpdateUnverifiedPackage'|'appUpdateCancelError'
export type TransferProgress={transferId:string,version:string,received:number,total:number|null,phase:'receiving'|'verifying',cancelled:boolean}
export type CheckReceipt={at:number,outcome:'current'|'available'|'failed'}
export type UpdateState={
 info:UpdateInfo|null
 infoError:boolean
 release:Release|null
 phase:Phase
 error:UpdateError
 lastCheck:CheckReceipt|null
 transfer:TransferProgress|null
 cancelRequested:boolean
 cancelled:boolean
}
const MAX_PACKAGE=512*1024*1024
const validId=(v:unknown):v is string=>typeof v==='string'&&/^[a-f0-9]{32}$/i.test(v)
export function decodeTransfer(v:unknown,id:string,version:string):TransferProgress|null{
 if(!v||typeof v!=='object'||Array.isArray(v))return null
 const p=v as Record<string,unknown>,integer=(n:unknown):n is number=>typeof n==='number'&&Number.isSafeInteger(n)&&n>=0&&n<=MAX_PACKAGE
 if(Object.keys(p).length!==6||p.transferId!==id||p.version!==version||!integer(p.received)||(p.total!==null&&(!integer(p.total)||p.total===0||p.total<p.received))||(p.phase!=='receiving'&&p.phase!=='verifying')||typeof p.cancelled!=='boolean')return null
 return {transferId:id,version,received:p.received,total:p.total as number|null,phase:p.phase,cancelled:p.cancelled}
}
const validVersion=(v:unknown):v is string=>typeof v==='string'&&v.length<=64&&/^\d+\.\d+\.\d+(?:[-+][a-zA-Z0-9.+-]+)?$/.test(v)
function infoValue(v:unknown):UpdateInfo|null{
 if(!v||typeof v!=='object')return null
 const p=v as UpdateInfo
 if(typeof p.enabled!=='boolean'||!validVersion(p.currentVersion))return null
 if(p.lastAttempt!=null&&(!validVersion(p.lastAttempt.targetVersion)||(p.lastAttempt.applied!==null&&typeof p.lastAttempt.applied!=='boolean')))return null
 if(p.lastAttempt&&p.lastAttempt.applied!==null&&p.lastAttempt.applied!==(p.lastAttempt.targetVersion===p.currentVersion))return null
 return {enabled:p.enabled,currentVersion:p.currentVersion,lastAttempt:p.lastAttempt?{targetVersion:p.lastAttempt.targetVersion,applied:p.lastAttempt.applied}:null}
}
function releaseValue(v:unknown):Release|null{
 if(v===null)return null
 if(!v||typeof v!=='object')throw Error('invalid offer')
 const p=v as Release
 if(!validVersion(p.version)||typeof p.notes!=='string'||(p.downloaded!==undefined&&typeof p.downloaded!=='boolean'))throw Error('invalid offer')
 return {version:p.version,notes:p.notes.slice(0,1600),...(p.downloaded===undefined?{}:{downloaded:p.downloaded})}
}
export function programUpdate(
 invoke:<T>(command:string,args?:Record<string,unknown>)=>Promise<T>,
 signedOut:()=>boolean,
 wrap:(state:UpdateState)=>UpdateState=state=>state,
 makeId:()=>string=()=>globalThis.crypto.randomUUID().replaceAll('-',''),
){
 const state=wrap({info:null,infoError:false,release:null,phase:'idle',error:'',lastCheck:null,transfer:null,cancelRequested:false,cancelled:false})
 const allowed=()=>state.info?.enabled===true&&signedOut()
 const busy=()=>state.phase==='checking'||state.phase==='downloading'||state.phase==='installing'
 let epoch=0,infoEpoch=0,transferId:string|null=null,timer:ReturnType<typeof setTimeout>|undefined,reading=false,cancelBusy=false
 const stopPoll=()=>{clearTimeout(timer);timer=undefined}
 function clearTransfer(){
  stopPoll();transferId=null;state.transfer=null;state.cancelRequested=false;reading=false;cancelBusy=false
 }
 function resetAccess(){
  if(signedOut())return
  ++epoch;clearTransfer();state.phase='idle';state.release=null;state.error='';state.cancelled=false
 }
 const current=(n:number)=>n===epoch&&allowed()
 async function readTransfer(){
  if(reading||!allowed()||state.phase!=='downloading'||!transferId||!state.release)return
  const n=epoch,id=transferId,version=state.release.version
  reading=true
  try{
   const progress=decodeTransfer(await invoke('app_update_transfer_status'),id,version)
   if(!current(n)||transferId!==id)return
   // Missing/invalid data is indeterminate, never an invented byte count.
   state.transfer=progress
   if(progress?.cancelled)state.cancelRequested=true
  }catch{if(current(n)&&transferId===id)state.transfer=null}
  finally{if(current(n)&&transferId===id)reading=false}
 }
 const poll=()=>{stopPoll();if(state.phase!=='downloading'||!transferId)return
  const n=epoch;timer=setTimeout(async()=>{if(!current(n))return;await readTransfer();if(current(n))poll()},400)}
 return {
  state,busy,resetAccess,readTransfer,
  lastResult(){
   const attempt=state.info?.lastAttempt
   return attempt?(attempt.applied===null?'appUpdatePreviousUnknown':attempt.applied?'appUpdatePreviousApplied':'appUpdatePreviousNotApplied'):''
  },
  async loadInfo(){
   const n=++infoEpoch
   try{const value=infoValue(await invoke('app_update_info'));if(n!==infoEpoch)return;state.info=value;state.infoError=!value}
   catch{if(n===infoEpoch){state.info=null;state.infoError=true}}
  },
  async check(){
   if(!allowed()||busy())return
   const n=++epoch,previous=state.phase
   state.phase='checking';state.error='';state.cancelled=false
   try{
    const result=releaseValue(await invoke('app_update_check'))
    if(!current(n))return
    state.release=result
    state.phase=result?(result.downloaded?'downloaded':'available'):'current'
    state.lastCheck={at:Date.now(),outcome:result?'available':'current'}
   }catch{
    if(!current(n))return
    state.phase=previous
    state.lastCheck={at:Date.now(),outcome:'failed'}
    state.error=previous==='downloaded'?'appUpdateCheckRetained':'appUpdateCheckError'
   }
  },
  async download(){
   if(!allowed()||state.phase!=='available'||!state.release)return
   const expectedVersion=state.release.version,id=makeId()
   if(!validId(id)){state.error='appUpdateDownloadError';return}
   const n=++epoch;transferId=id
   state.phase='downloading';state.error='';state.cancelled=false;state.transfer=null;state.cancelRequested=false
   poll()
   try{
    const result=await invoke<unknown>('app_update_download',{expectedVersion,transferId:id})
    if(!current(n)||transferId!==id)return
    if(result===true){state.phase='downloaded';state.error=''}
    else if(result===false){state.phase='available';state.cancelled=true;state.error=''}
    else{state.phase='available';state.error='appUpdateDownloadError'}
   }catch(error){
    if(!current(n)||transferId!==id)return
    state.phase='available'
    state.error=isErrorCode(error,'appUpdate.package')?'appUpdateUnverifiedPackage':'appUpdateDownloadError'
   }finally{if(current(n)&&transferId===id)clearTransfer()}
  },
  async cancelDownload(){
   if(!allowed()||state.phase!=='downloading'||!transferId||state.transfer?.transferId!==transferId||state.cancelRequested||cancelBusy)return
   const n=epoch,id=transferId;cancelBusy=true
   try{const accepted=await invoke<boolean>('app_update_cancel_download',{transferId:id})
    if(current(n)&&transferId===id&&accepted===true){state.cancelRequested=true;state.error=''}
   }catch{if(current(n)&&transferId===id)state.error='appUpdateCancelError'}
   finally{if(current(n)&&transferId===id)cancelBusy=false}
  },
  async install(){
   if(!allowed()||state.phase!=='downloaded'||!state.release)return
   const expectedVersion=state.release.version,n=++epoch
   state.phase='installing';state.error=''
   try{
    // A successful native invocation hands off to the installer and exits.
    await invoke('app_update_install',{expectedVersion})
   }catch(error){
    if(!current(n))return
    if(isErrorCode(error,'appUpdate.changed')||isErrorCode(error,'appUpdate.stale')){
     state.release=null;state.phase='idle';state.error='appUpdateInstallChanged'
    }else{
     state.phase='downloaded'
     state.error=isErrorCode(error,'appUpdate.network')||isErrorCode(error,'appUpdate.source')?'appUpdateInstallRecheckError':'appUpdateInstallError'
    }
   }
  },
 }
}
