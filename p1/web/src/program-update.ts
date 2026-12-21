import {isErrorCode} from './errors.ts'

type UpdateInfo={enabled:boolean,currentVersion:string,lastAttempt?:{targetVersion:string,applied:boolean}|null}
type Release={version:string,notes:string,downloaded?:boolean}
type Phase='idle'|'checking'|'current'|'available'|'downloading'|'downloaded'|'installing'
type UpdateError=''|'appUpdateCheckError'|'appUpdateDownloadError'|'appUpdateInstallError'|'appUpdateCheckRetained'|'appUpdateInstallRecheckError'|'appUpdateInstallChanged'|'appUpdateUnverifiedPackage'

export type UpdateState={
 info:UpdateInfo|null
 release:Release|null
 phase:Phase
 error:UpdateError
}

export function programUpdate(
 invoke:<T>(command:string,args?:{expectedVersion:string})=>Promise<T>,
 signedOut:()=>boolean,
 wrap:(state:UpdateState)=>UpdateState=state=>state,
){
 const state=wrap({info:null,release:null,phase:'idle',error:''})
 const allowed=()=>state.info?.enabled===true&&signedOut()
 const busy=()=>state.phase==='checking'||state.phase==='downloading'||state.phase==='installing'
 return {
  state,
  lastResult(){
   const attempt=state.info?.lastAttempt
   return attempt?(attempt.applied?'appUpdatePreviousApplied':'appUpdatePreviousNotApplied'):''
  },
  async loadInfo(){
   try{state.info=await invoke<UpdateInfo>('app_update_info')}
   catch{state.info=null}
  },
  async check(){
   if(!allowed()||busy())return
   const previous=state.phase
   state.phase='checking';state.error=''
   try{
    state.release=await invoke<Release|null>('app_update_check')
    state.phase=state.release?(state.release.downloaded?'downloaded':'available'):'current'
   }catch{
    state.phase=previous
    state.error=previous==='downloaded'?'appUpdateCheckRetained':'appUpdateCheckError'
   }
  },
  async download(){
   if(!allowed()||state.phase!=='available'||!state.release)return
   const expectedVersion=state.release.version
   state.phase='downloading';state.error=''
   try{
    await invoke('app_update_download',{expectedVersion})
    state.phase='downloaded'
   }catch(error){
    state.phase='available'
    state.error=isErrorCode(error,'appUpdate.package')?'appUpdateUnverifiedPackage':'appUpdateDownloadError'
   }
  },
  async install(){
   if(!allowed()||state.phase!=='downloaded'||!state.release)return
   const expectedVersion=state.release.version
   state.phase='installing';state.error=''
   try{
    // A successful native invocation hands off to the installer and exits.
    await invoke('app_update_install',{expectedVersion})
   }catch(error){
    if(isErrorCode(error,'appUpdate.changed')||isErrorCode(error,'appUpdate.stale')){
     state.release=null
     state.phase='idle'
     state.error='appUpdateInstallChanged'
    }else{
     state.phase='downloaded'
     state.error=isErrorCode(error,'appUpdate.network')||isErrorCode(error,'appUpdate.source')?'appUpdateInstallRecheckError':'appUpdateInstallError'
    }
   }
  },
 }
}
