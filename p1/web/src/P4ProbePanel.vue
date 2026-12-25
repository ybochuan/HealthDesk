<script setup lang="ts">
import {ref,onMounted,onBeforeUnmount,nextTick} from 'vue'
import {useI18n} from 'vue-i18n'
import {invoke} from '@tauri-apps/api/core'
import {listen,type UnlistenFn} from '@tauri-apps/api/event'
import {readPreview,readStatus,finalReceipt,safeError,probeStages,actions,type Stage,type Preview,type ProbeStatus} from './p4-probe'
import type {Profile} from './p4-settings'
import {probeCopy,type ProbeCopyKey} from './p4-probe-copy'
import './p4-probe.css'
const props=defineProps<{profile:Profile,token:string,keyAvailable:boolean,readGeneration:()=>number}>()
const emit=defineEmits<{lock:[]}>()
const {t,locale}=useI18n(),copy=(k:ProbeCopyKey)=>probeCopy[k][locale.value.startsWith('en')?1:0]
const available=ref(false),status=ref<ProbeStatus|null>(null),preview=ref<Preview|null>(null)
const phase=ref<'idle'|'reading'|'preparing'|'preview'|'running'|'cancelling'>('idle')
const fault=ref<ReturnType<typeof safeError>|null>(null),billing=ref(false),confirmButton=ref<HTMLButtonElement>(),consentInput=ref<HTMLInputElement>()
const token=props.token,profile=props.profile,gen=props.readGeneration()
let alive=true,epoch=0,lastTrigger:HTMLButtonElement|null=null,unlisten:UnlistenFn|null=null
const clipboardNotice=ref<{stage:Stage,epoch:number,ok:boolean}|null>(null)
const releaseListener=(f:UnlistenFn)=>{void Promise.resolve().then(f).catch(()=>{})}
const fresh=(n:number)=>alive&&n===epoch&&gen===props.readGeneration()&&token===props.token&&profile.id===props.profile.id&&profile.revision===props.profile.revision&&profile.keyRevision===props.profile.keyRevision
const request=()=>({token,id:profile.id,expectedRevision:profile.revision})
const row=(s:Stage)=>status.value?.stages.find(v=>v.stage===s)
function error(e:unknown){status.value=null;fault.value=safeError(e);if(fault.value.locked)emit('lock')}
async function copyDiagnostics(s:Stage){
 const r=row(s),n=epoch
 if(!fresh(n)||!r?.code||!r.traceId)return
 // Both fields have been allow-listed by readStatus; do not copy model, origin, or response.
 try{await navigator.clipboard.writeText(r.code+' · '+r.traceId);if(fresh(n))clipboardNotice.value={stage:s,epoch:n,ok:true}}
 catch{if(fresh(n))clipboardNotice.value={stage:s,epoch:n,ok:false}}
}
function drop(taskId:string){void invoke('p4_probe_cancel',{token,taskId}).catch(()=>{})}
function currentTask(){return preview.value?.taskId??status.value?.stages.find(x=>x.state==='running')?.taskId}
function forget(){
 ++epoch;const id=currentTask();preview.value=null;status.value=null;fault.value=null;phase.value='idle';billing.value=false
 if(id)drop(id)
}
async function refresh(){
 if(!available.value||!fresh(epoch)||phase.value!=='idle'||document.hidden)return
 const n=++epoch;phase.value='reading';status.value=null;fault.value=null
 try{const raw=await invoke('p4_probe_status',request());if(fresh(n))status.value=readStatus(raw,profile)}
 catch(e){if(fresh(n))error(e)}finally{if(fresh(n))phase.value='idle'}
}
async function capability(){
 const n=++epoch
 try{const v=await invoke('p4_probe_available');if(!fresh(n)||v!==true)return;available.value=true
  if(!unlisten) {const release=await listen('p4-probe-invalidated',()=>{if(!alive)return;forget();if(!document.hidden)void refresh()}).catch(()=>null)
   if(release){if(!alive){releaseListener(release);return}unlisten=release}}
  if(fresh(n))await refresh()}catch{ /* no runtime capability: no actions */ }
}
function keyBlock(stage:Stage){return stage!=='reachability'&&(profile.needsRevoke||profile.cleanupPending?'pendingKey':profile.draft.authKind!=='noKey'&&!props.keyAvailable?'missingStore':profile.draft.authKind!=='noKey'&&!profile.hasKey?'missingKey':null)}
function canPrepare(stage:Stage){return available.value&&fresh(epoch)&&phase.value==='idle'&&status.value&&!fault.value&&!keyBlock(stage)&&row(stage)?.state!=='unavailable'&&!status.value.stages.some(s=>s.state==='running')}
async function prepare(stage:Stage,ev:MouseEvent){
 if(!canPrepare(stage))return
 lastTrigger=ev.currentTarget as HTMLButtonElement;const n=++epoch;phase.value='preparing';billing.value=false;fault.value=null
 try{const v=readPreview(await invoke('p4_probe_prepare',{...request(),stage}),profile,stage)
  if(!fresh(n)){drop(v.taskId);return}preview.value=v;phase.value='preview';await nextTick()
  if(fresh(n))(v.mayCharge?consentInput.value:confirmButton.value)?.focus({preventScroll:true})
 }catch(e){if(fresh(n)){phase.value='idle';error(e)}}
}
async function refocus(n:number){await nextTick();if(fresh(n)&&lastTrigger?.isConnected&&!lastTrigger.disabled)lastTrigger.focus({preventScroll:true})}
async function start(){
 const v=preview.value;if(!v||phase.value!=='preview'||!fresh(epoch)||v.mayCharge&&!billing.value)return
 const n=++epoch;phase.value='running';billing.value=false
 try{const raw=await invoke('p4_probe_start',{token,taskId:v.taskId,action:actions[v.stage]})
  if(fresh(n))status.value=finalReceipt(raw,profile,v.stage,v.taskId)
 }catch(e){if(fresh(n)){drop(v.taskId);error(e)}}finally{if(fresh(n)){phase.value='idle';preview.value=null;await refocus(n)}}
}
async function cancel(){
 const id=currentTask()
 if(!id||!fresh(epoch)||phase.value==='cancelling')return
 const n=++epoch;phase.value='cancelling';billing.value=false;preview.value=null;status.value=null
 try{const receipt=await invoke('p4_probe_cancel',{token,taskId:id});if(!fresh(n))return;if(receipt!==null&&receipt!==undefined)throw 'app.unexpected'
  phase.value='idle';await refresh();await refocus(n+1)
 }catch(e){if(fresh(n)){error(e);phase.value='idle'}}
}
function visible(){if(document.hidden)forget();else if(available.value)void refresh();else void capability()}
function focus(){if(!document.hidden&&available.value&&phase.value==='idle')void refresh()}
onMounted(()=>{void capability();document.addEventListener('visibilitychange',visible);window.addEventListener('focus',focus)})
onBeforeUnmount(()=>{alive=false;forget();if(unlisten)releaseListener(unlisten);document.removeEventListener('visibilitychange',visible);window.removeEventListener('focus',focus)})
</script>
<template>
<section v-if="available" class="p4-probe" data-test="p4-probe" :aria-label="copy('title')">
 <header><h4>{{copy('title')}}</h4><button class="sc-action" data-test="probe-refresh" type="button" :disabled="phase!=='idle'" @click="refresh">{{copy('refresh')}}</button></header>
 <p class="p4-note">{{copy('intro')}}</p>
 <ol class="probe-stages">
  <li v-for="s,i in probeStages" :key="s">
   <div class="probe-stage-main"><span class="probe-num" aria-hidden="true">{{i+1}}</span><strong>{{copy(s)}}</strong><button class="sc-action" type="button" :data-test="'probe-prepare-'+s" :disabled="!canPrepare(s)" :aria-label="copy('prepare')+' · '+copy(s)" @click="prepare(s,$event)">{{copy('prepare')}}</button></div>
   <p class="p4-note">{{copy((s+'Hint') as ProbeCopyKey)}}<template v-if="keyBlock(s)"> {{copy(keyBlock(s) as ProbeCopyKey)}}</template></p>
   <div v-if="row(s)&&!(phase==='running'&&preview?.stage===s)" class="probe-result" :data-test="'probe-state-'+s" :data-state="row(s)!.state" role="status">
    <span>{{copy(row(s)!.evidence??row(s)!.state)}}</span>
    <span v-if="row(s)!.elapsedMs!==null"> · {{copy('elapsed')}} {{row(s)!.elapsedMs}} ms</span>
    <p v-if="s==='syntheticInference'&&['passed','failed','cancelled'].includes(row(s)!.state)" data-test="probe-usage-unknown">{{copy('usageUnknown')}}</p>
    <p v-if="row(s)!.actualModelIfVerified">{{copy('actualModel')}}: <bdi>{{row(s)!.actualModelIfVerified}}</bdi></p>
    <p v-if="row(s)!.code">{{t(safeError(row(s)!.safeActionKey).messageKey)}} <span v-if="row(s)!.code==='ai.permissionDenied'">{{copy('permissionHint')}}</span> <code>{{row(s)!.code}}</code></p>
    <small v-if="row(s)!.traceId">{{copy('trace')}}: <bdi>{{row(s)!.traceId}}</bdi></small>
    <button v-if="row(s)!.code&&row(s)!.traceId" type="button" class="sc-action" :data-test="'probe-copy-'+s" @click="copyDiagnostics(s)">{{copy('copyDiagnostic')}}</button>
    <small v-if="clipboardNotice?.stage===s&&clipboardNotice.epoch===epoch">{{copy(clipboardNotice.ok?'copied':'copyDenied')}}</small>
   </div>
  </li>
 </ol>
 <div v-if="phase==='preview'&&preview" class="probe-preview" data-test="probe-preview" role="group" :aria-label="copy('preview')">
  <strong>{{copy('preview')}} · {{copy(preview.stage)}}</strong>
  <p>{{copy('recipient')}}: <bdi>{{preview.origin}}{{preview.pathPrefix}}</bdi></p>
  <p>{{copy('requestModel')}}: <bdi>{{preview.modelId}}</bdi> · {{copy(preview.usesKey?'keyYes':'keyNo')}}</p>
  <p>{{copy((preview.stage+'Hint') as ProbeCopyKey)}}</p>
  <label v-if="preview.mayCharge" class="probe-consent"><input ref="consentInput" v-model="billing" type="checkbox" data-test="probe-billing-consent"><span>{{copy('charge')}}</span></label>
  <div class="p4-actions"><button ref="confirmButton" type="button" class="sc-action" data-test="probe-confirm" :disabled="preview.mayCharge&&!billing" @click="start">{{copy(preview.mayCharge?'confirmPaid':'confirm')}}</button>
   <button type="button" class="sc-action" data-test="probe-cancel" @click="cancel">{{copy('dismiss')}}</button></div>
 </div>
 <p v-if="phase==='reading'||phase==='preparing'||phase==='cancelling'" role="status">{{copy(phase==='reading'?'read':phase==='preparing'?'preparing':'cancelling')}}</p>
 <div v-if="phase==='running'||phase==='idle'&&status?.stages.some(r=>r.state==='running')" class="p4-actions" role="status">
  <span>{{copy('runningNote')}}</span><button type="button" class="sc-action" data-test="probe-cancel" @click="cancel">{{copy('cancel')}}</button></div>
 <p v-if="fault" class="probe-error" data-test="probe-error" role="alert">{{t(fault.messageKey)}} <span v-if="fault.code==='ai.permissionDenied'">{{copy('permissionHint')}}</span> <code>{{fault.code}}</code><small v-if="fault.traceId">{{copy('trace')}}: {{fault.traceId}}</small></p>
</section>
</template>
