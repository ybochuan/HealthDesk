type UpdateInfo={enabled:boolean,currentVersion:string}
type Release={version:string,notes:string}
type Phase='idle'|'checking'|'current'|'available'|'downloading'|'downloaded'|'installing'
type UpdateError=''|'appUpdateCheckError'|'appUpdateDownloadError'|'appUpdateInstallError'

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
  async loadInfo(){
   try{state.info=await invoke<UpdateInfo>('app_update_info')}
   catch{state.info=null}
  },
  async check(){
   if(!allowed()||busy())return
   state.phase='checking';state.error='';state.release=null
   try{
    state.release=await invoke<Release|null>('app_update_check')
    state.phase=state.release?'available':'current'
   }catch{state.phase='idle';state.error='appUpdateCheckError'}
  },
  async download(){
   if(!allowed()||state.phase!=='available'||!state.release)return
   const expectedVersion=state.release.version
   state.phase='downloading';state.error=''
   try{
    await invoke('app_update_download',{expectedVersion})
    state.phase='downloaded'
   }catch{state.phase='available';state.error='appUpdateDownloadError'}
  },
  async install(){
   if(!allowed()||state.phase!=='downloaded'||!state.release)return
   const expectedVersion=state.release.version
   state.phase='installing';state.error=''
   try{
    // A successful native invocation hands off to the installer and exits.
    await invoke('app_update_install',{expectedVersion})
   }catch{state.phase='downloaded';state.error='appUpdateInstallError'}
  },
 }
}
