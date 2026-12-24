import {computed,ref} from 'vue'
import {invoke} from '@tauri-apps/api/core'
import {errorMessageKey} from './errors.ts'

type Status={configured:boolean;activeVersion:number;rollbackVersion:number|null;revoked:boolean}
type Check={version:number;available:boolean;summaryZh:string;summaryEn:string}
export type UpdateAction='check'|'install'|'rollback'
export type RollbackTarget={activeVersion:number,rollbackVersion:number}
type CheckReceipt={at:number,outcome:'available'|'current'|'failed'|'revoked'}
type ChangeReceipt={kind:'install'|'rollback',from:number,to:number,at:number}
const versionNumber=(v:unknown):v is number=>typeof v==='number'&&Number.isSafeInteger(v)&&v>0&&v<=4294967295
function decodeStatus(v:unknown):Status{
 if(!v||typeof v!=='object')throw 'app.unexpected'
 const s=v as Status
 if(typeof s.configured!=='boolean'||typeof s.revoked!=='boolean'||!versionNumber(s.activeVersion)||(s.rollbackVersion!==null&&(!versionNumber(s.rollbackVersion)||s.rollbackVersion>=s.activeVersion)))throw 'app.unexpected'
 return {configured:s.configured,activeVersion:s.activeVersion,rollbackVersion:s.rollbackVersion,revoked:s.revoked}
}
function decodeCheck(v:unknown):Check{
 if(!v||typeof v!=='object')throw 'app.unexpected'
 const c=v as Check
 if(!versionNumber(c.version)||typeof c.available!=='boolean'||typeof c.summaryZh!=='string'||typeof c.summaryEn!=='string')throw 'app.unexpected'
 return {version:c.version,available:c.available,summaryZh:c.summaryZh,summaryEn:c.summaryEn}
}
// One update operation per app window, not per dialog. Only public catalog metadata lives here.
const status=ref<Status|null>(null),candidate=ref<number|null>(null)
const busy=ref<UpdateAction|'status'|null>(null),note=ref('')
const releaseNote=ref<{zh:string,en:string}|null>(null)
const lastCheck=ref<CheckReceipt|null>(null),lastChange=ref<ChangeReceipt|null>(null)
const uncertain=ref(false)
const availability=computed(()=>uncertain.value?'uncertain':status.value?.revoked?'revoked':'ready')
const version=computed(()=>status.value?.activeVersion)
const localStatus=async()=>decodeStatus(await invoke('medical_update_status'))
let pollTimer:ReturnType<typeof setTimeout>|undefined,pollEpoch=0
function clearOffer(){candidate.value=null;releaseNote.value=null}
function accept(s:Status){
 if(!s.configured||status.value&&status.value.activeVersion!==s.activeVersion||
    status.value&&status.value.revoked!==s.revoked)clearOffer()
 status.value=s;uncertain.value=false
}
function unknown(){status.value=null;uncertain.value=true;clearOffer()}
async function read(){
 if(busy.value)return
 busy.value='status';note.value=''
 try{accept(await localStatus())}
 catch(e){unknown();note.value=errorMessageKey(e)}
 finally{busy.value=null}
}
function stopPoll(){++pollEpoch;clearTimeout(pollTimer)}
function watchWithdrawal(){
 const epoch=++pollEpoch
 const active=()=>epoch===pollEpoch
 const poll=async()=>{
  try{
   const current=await localStatus()
   if(active()&&current.revoked){accept(current);return}
  }catch{/* Recheck local status on completion before keeping any old content. */}
  if(active())pollTimer=setTimeout(poll,500)
 }
 pollTimer=setTimeout(poll,500)
}
async function run(kind:UpdateAction,rollback?:RollbackTarget){
 if(busy.value||!status.value)return
 const before=status.value,next=candidate.value,last=before.rollbackVersion
 if((kind==='check'||kind==='install')&&!before.configured)return
 if(kind==='install'&&next===null)return
 if(kind==='rollback'&&(last===null||rollback?.activeVersion!==before.activeVersion||rollback.rollbackVersion!==last))return
 busy.value=kind;note.value='';clearOffer()
 if(kind!=='rollback')watchWithdrawal()
 try{
  if(kind==='check'){
   const found=decodeCheck(await invoke('medical_update_check',{consent:true}))
   stopPoll()
   const current=await localStatus()
   accept(current)
   if(found.available&&current.configured){candidate.value=found.version;releaseNote.value={zh:found.summaryZh,en:found.summaryEn}}
   lastCheck.value={at:Date.now(),outcome:candidate.value!==null?'available':current.revoked?'revoked':'current'}
   note.value=candidate.value!==null?'available':current.revoked?'':'current'
  }else{
   const expected=kind==='install'?next:last
   const s=decodeStatus(kind==='install'
    ?await invoke('medical_update_install',{consent:true,expectedVersion:expected})
    :await invoke('medical_update_rollback',{expectedVersion:expected,expectedActiveVersion:before.activeVersion}))
   stopPoll();accept(s)
   if(s.activeVersion!==expected||s.revoked){note.value='errUpdate';return}
   lastChange.value={kind,from:before.activeVersion,to:s.activeVersion,at:Date.now()}
   note.value='changed'
  }
 }catch(e){
  stopPoll()
  try{accept(await localStatus())}
  catch{unknown()}
  if(kind==='check')lastCheck.value={at:Date.now(),outcome:'failed'}
  note.value=errorMessageKey(e)
 }finally{busy.value=null}
}
export const referenceUpdate={status,candidate,busy,note,releaseNote,availability,version,lastCheck,lastChange,read,run}
