import {computed,ref} from 'vue'
import {invoke} from '@tauri-apps/api/core'
import {errorMessageKey} from './errors.ts'

type Status={configured:boolean;activeVersion:number;rollbackVersion:number|null;revoked:boolean}
type Check={version:number;available:boolean;summaryZh:string;summaryEn:string}
export type UpdateAction='check'|'install'|'rollback'

// One update operation per app window, not per dialog. Only public catalog metadata lives here.
const status=ref<Status|null>(null),candidate=ref<number|null>(null)
const busy=ref<UpdateAction|'status'|null>(null),note=ref('')
const releaseNote=ref<{zh:string,en:string}|null>(null)
const uncertain=ref(false)
const availability=computed(()=>uncertain.value?'uncertain':status.value?.revoked?'revoked':'ready')
const version=computed(()=>status.value?.activeVersion)
const localStatus=()=>invoke<Status>('medical_update_status')
let pollTimer:ReturnType<typeof setTimeout>|undefined,pollEpoch=0

function accept(s:Status){status.value=s;uncertain.value=false}
function unknown(){status.value=null;uncertain.value=true}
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
async function run(kind:UpdateAction){
 if(busy.value||!status.value)return
 const next=candidate.value,last=status.value.rollbackVersion
 if((kind==='install'&&next===null)||(kind==='rollback'&&last===null))return
 busy.value=kind;note.value='';candidate.value=null;releaseNote.value=null
 if(kind!=='rollback')watchWithdrawal()
 try{
  if(kind==='check'){
   const found=await invoke<Check>('medical_update_check',{consent:true})
   stopPoll()
   const current=await localStatus()
   accept(current)
   candidate.value=found.available?found.version:null
   releaseNote.value=found.available?{zh:found.summaryZh,en:found.summaryEn}:null
   note.value=found.available?'available':current.revoked?'':'current'
  }else{
   const s=kind==='install'
    ?await invoke<Status>('medical_update_install',{consent:true,expectedVersion:next})
    :await invoke<Status>('medical_update_rollback',{expectedVersion:last})
   stopPoll();accept(s);note.value='changed'
  }
 }catch(e){
  stopPoll()
  try{accept(await localStatus())}
  catch{unknown()}
  note.value=errorMessageKey(e)
 }finally{busy.value=null}
}

export const referenceUpdate={status,candidate,busy,note,releaseNote,availability,version,read,run}
