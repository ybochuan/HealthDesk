<script setup lang="ts">
import {computed,onBeforeUnmount,ref,shallowRef} from 'vue'
import {invoke} from '@tauri-apps/api/core'
import {useI18n} from 'vue-i18n'
import type {Family} from './model'
import {memberDisplayName} from './family-members'
import {errorMessageKey,isLockedError,normalizeError} from './errors'
const props=defineProps<{family:Family;readGeneration:()=>number}>()
const emit=defineEmits<{lock:[];publishing:[active:boolean]}>()
const {t}=useI18n()
type Action='pause'|'resume'|'revoke'
type Binding={bindingId:string;deviceId:string;slotId:string;memberId:string;mode:'self'|'delegate';capture:'manual'|'file'|'system';sourceNamespace:string;sourceInstance:string;metrics:string[];fromUtc:string;toUtc:string;oneTime:boolean;validUntil:string;generation:number;status:'active'|'paused'|'withdrawn'|'expired'|'invalidated';peerFingerprint:string}
type Scope={memberId:string;expectedRevision:number;mode:'self'|'delegate';capture:'manual'|'file'|'system';sourceNamespace:string;sourceInstance:string;metrics:string[];fromUtc:string;toUtc:string;oneTime:boolean;validDays:number;consentConfirmed:boolean}
type Registry={accountId:string;desktopId:string;windowOpen:boolean;bindings:Binding[];pending:null|{pairingId:string;peerFingerprint:string;memberId:string;deviceId:string;slotId:string;scope:Scope}}
const token=props.family.token,epoch=props.readGeneration(),account=props.family.accountId
let alive=true,timer:ReturnType<typeof setTimeout>|undefined
const current=()=>alive&&props.readGeneration()===epoch&&props.family.token===token&&props.family.accountId===account
const registry=shallowRef<Registry>(),challenge=ref(''),requestId=ref(''),error=ref(''),busy=ref(false),editing=ref(false)
const change=shallowRef<{binding:Binding;action:Action}>()
const active=computed(()=>props.family.members.filter(m=>m.state==='active'&&m.profileAvailable===true))
const memberId=ref(''),mode=ref<'self'|'delegate'|''>(''),capture=ref<'manual'|'file'|'system'|''>('')
const namespace=ref(''),instance=ref(''),metric=ref(''),from=ref(''),to=ref(''),once=ref(false),days=ref(90),consent=ref(false),approved=ref(false)
const sources={'android.manual.weight':'weight','fixture.scale':'weight','fixture.pedometer':'steps','fixture.sleep':'sleep'} as const
const metricForSource=computed(()=>sources[namespace.value as keyof typeof sources])
const act={pause:'r3Pause',resume:'r3Resume',revoke:'r3Revoke'}
const statuses={active:'r3Active',paused:'r3Paused',withdrawn:'r3Revoked',expired:'r3Expired',invalidated:'r3Invalidated'}
const metricNames:Record<string,string>={weight:'weight',steps:'r3Steps',sleep:'sleep'}
const captures={system:'r3System',manual:'r3Manual',file:'r3File'}
function name(id:string){const m=props.family.members.find(m=>m.id===id);return m?memberDisplayName(m):t('r3Missing')}
function resetDraft(){memberId.value=mode.value=capture.value=namespace.value=instance.value=metric.value=from.value=to.value='';once.value=consent.value=false;days.value=90}
function release(expectedId:string){if(expectedId)void invoke('device_pair_cancel',{token,expectedId}).catch(()=>{})}
onBeforeUnmount(()=>{alive=false;clearTimeout(timer);release(registry.value?.pending?.pairingId??requestId.value);challenge.value=requestId.value='';approved.value=false;registry.value=undefined;resetDraft()})
function accept(r:Registry){if(current()){if(r.accountId!==account){emit('lock');return};registry.value=r;approved.value=false}}
async function refresh(){accept(await invoke<Registry>('device_registry',{token}))}
async function run(work:()=>Promise<void>,writing=false){
 if(!current()||busy.value)return
 busy.value=true;error.value='';if(writing)emit('publishing',true)
 try{await work()}catch(e){if(current()){if(isLockedError(e))emit('lock');else error.value=errorMessageKey(e)}}finally{if(current()){busy.value=false;if(writing)emit('publishing',false)}}
}
void run(refresh)
function begin(){
 const target=active.value.find(m=>m.id===memberId.value)
 if(registry.value?.windowOpen!==true||!target||!mode.value||!capture.value||!consent.value||!instance.value.trim()||!metricForSource.value||metric.value!==metricForSource.value||
   !from.value||!to.value||from.value>to.value||(!once.value&&(!Number.isInteger(days.value)||days.value<1||days.value>90))||
   (namespace.value==='android.manual.weight'&&capture.value!=='manual')||
   (mode.value==='delegate'&&capture.value==='system')){error.value='r3Invalid';return}
 const scope:Scope={memberId:target.id,expectedRevision:target.revision,mode:mode.value,capture:capture.value,sourceNamespace:namespace.value,sourceInstance:instance.value.trim(),
  metrics:[metric.value],fromUtc:from.value+'T00:00:00.000Z',toUtc:to.value+'T23:59:59.999Z',oneTime:once.value,validDays:once.value?1:days.value,consentConfirmed:true}
 void run(async()=>{
  const next=await invoke<{challenge:string;requestId:string;expiresInSeconds:number;desktopId:string}>('device_pair_begin',{token,scope})
  if(!current()){release(next.requestId);return}
  if(next.desktopId!==registry.value?.desktopId){release(next.requestId);emit('lock');return}
  requestId.value=next.requestId;challenge.value=next.challenge;editing.value=false;resetDraft()
  clearTimeout(timer);timer=setTimeout(()=>{challenge.value='';approved.value=false;void run(refresh)},Math.min(300,next.expiresInSeconds)*1000)
 },true)
}
function cancel(){
 const expectedId=registry.value?.pending?.pairingId??requestId.value
 if(!expectedId)return
 challenge.value='';approved.value=false;clearTimeout(timer)
 void run(async()=>{await invoke('device_pair_cancel',{token,expectedId});if(current()&&requestId.value===expectedId)requestId.value='';await refresh()},true)
}
const approvable=computed(()=>{
 const p=registry.value?.pending
 return !!p?.scope&&registry.value?.windowOpen===true&&p.scope.memberId===p.memberId&&
 p.scope.consentConfirmed===true&&active.value.some(m=>m.id===p.memberId&&m.revision===p.scope.expectedRevision)
})
function approve(){
 const pending=registry.value?.pending;if(!pending||!approvable.value||!approved.value)return
 approved.value=false
 void run(async()=>{await invoke('device_pair_approve',{token,pairingId:pending.pairingId,peerFingerprint:pending.peerFingerprint});if(!current())return;challenge.value=requestId.value='';clearTimeout(timer);await refresh()},true)
}
function confirmChange(){
 const draft=change.value;if(!draft)return
 void run(async()=>{
  try{accept(await invoke<Registry>('device_binding_change',{token,bindingId:draft.binding.bindingId,expectedGeneration:draft.binding.generation,action:draft.action}));change.value=undefined}
  catch(e){if(!current())return;if(['record.revisionConflict','record.stateConflict','operation.conflict'].includes(normalizeError(e).code)){change.value=undefined;await refresh();if(current())error.value='r3Conflict';return};throw e}
 },true)
}
</script>
<template>
<section class="r3-panel stack" data-test="r3-family">
 <h2>{{t('r3FamilyTitle')}}</h2><p>{{t('r3Intro')}}</p><p v-if="error" role="alert">{{t(error)}}</p>
 <div class="row wrap">
  <button type="button" :disabled="busy" data-test="r3-reload" @click="run(refresh)">{{t('reload')}}</button>
  <button type="button" :disabled="registry?.windowOpen!==true||busy||!!challenge||!!registry?.pending" data-test="r3-new" @click="editing=true;change=undefined">{{t('r3New')}}</button>
 </div>
 <p v-if="registry&&registry.windowOpen!==true">{{t('r3WindowClosed')}}</p>
 <form v-if="editing&&registry?.windowOpen===true" class="card stack" @submit.prevent="begin" @input="consent=false">
  <div class="r3-fields">
   <label class="field">{{t('r3Profile')}}<select v-model="memberId" data-test="r3-member" required><option value="">{{t('r3Choose')}}</option><option v-for="m in active" :key="m.id" :value="m.id">{{memberDisplayName(m)}}</option></select></label>
   <label class="field">{{t('r3Mode')}}<select v-model="mode" data-test="r3-mode" required @change="capture=''"><option value="">{{t('r3Choose')}}</option><option value="self">{{t('r3Self')}}</option><option value="delegate">{{t('r3Delegate')}}</option></select></label>
   <label class="field">{{t('r3Capture')}}<select v-model="capture" data-test="r3-capture" required @change="namespace=metric=''"><option value="">{{t('r3Choose')}}</option><option v-if="mode==='self'" value="system">{{t('r3System')}}</option><option value="manual">{{t('r3Manual')}}</option><option value="file">{{t('r3File')}}</option></select></label>
   <label class="field">{{t('r3Source')}}<select v-model="namespace" data-test="r3-namespace" required @change="metric=''"><option value="">{{t('r3Choose')}}</option><option v-for="(_,source) in sources" :key="source" :value="source" :disabled="source==='android.manual.weight'&&capture!=='manual'">{{source==='android.manual.weight'?t('r3ManualWeight'):source}}</option></select></label>
   <label class="field">{{t('r3Instance')}}<input v-model="instance" data-test="r3-instance" maxlength="80" required/></label>
   <label class="field">{{t('r3From')}}<input v-model="from" data-test="r3-from" type="date" required/></label>
   <label class="field">{{t('r3To')}}<input v-model="to" data-test="r3-to" type="date" :min="from" required/></label>
   <label v-if="!once" class="field">{{t('r3Days')}}<input v-model.number="days" type="number" min="1" max="90" required/></label>
  </div>
  <label v-if="metricForSource">{{t('r3Scope')}} · <input type="checkbox" :data-test="'r3-metric-'+metricForSource" :checked="metric===metricForSource" @change="metric=($event.target as HTMLInputElement).checked?metricForSource:''"/> {{t(metricNames[metricForSource]??metricForSource)}}</label>
  <label><input v-model="once" type="checkbox"/> {{t('r3Once')}}</label>
  <label @input.stop><input type="checkbox" v-model="consent" data-test="r3-consent"/> {{t('r3Consent')}}</label>
  <div class="row wrap"><button class="primary" data-test="r3-begin" :disabled="busy||!consent">{{t('r3New')}}</button><button type="button" :disabled="busy" @click="editing=false;resetDraft()">{{t('cancel')}}</button></div>
 </form>
 <section v-if="challenge||registry?.pending" class="card stack">
  <template v-if="challenge"><strong>{{t('r3Challenge')}}</strong><code data-test="r3-challenge">{{challenge}}</code><small>{{t('r3ChallengeHint')}}</small></template>
  <template v-if="registry?.pending"><strong>{{t('r3Pending')}} · {{name(registry.pending.memberId)}}</strong><code>{{registry.pending.peerFingerprint}}</code><small>{{registry.pending.deviceId}} · {{registry.pending.slotId}}</small>
   <div v-if="registry.pending.scope" data-test="r3-pending-scope" class="stack">
    <span>{{t(registry.pending.scope.mode==='self'?'r3Self':'r3Delegate')}} · {{t(captures[registry.pending.scope.capture])}} · {{registry.pending.scope.metrics.map(m=>t(metricNames[m]??m)).join(' · ')}}</span>
    <span>{{registry.pending.scope.sourceNamespace}} / {{registry.pending.scope.sourceInstance}}</span>
    <span>{{registry.pending.scope.fromUtc}} → {{registry.pending.scope.toUtc}} · {{registry.pending.scope.oneTime?t('r3Once'):t('r3Lifetime',{n:registry.pending.scope.validDays})}}</span>
   </div>
   <p v-if="!approvable">{{t('r3ReviewUnavailable')}}</p>
   <label><input type="checkbox" v-model="approved" :disabled="busy||!approvable" data-test="r3-peer-consent"/> {{t('r3Approve')}}</label>
   <button type="button" data-test="r3-peer-approve" :disabled="busy||!approved||!approvable" @click="approve">{{t('r3Approve')}}</button>
  </template>
  <button type="button" data-test="r3-cancel" :disabled="busy" @click="cancel">{{t('r3Clear')}}</button>
 </section>
 <p v-if="registry&&!registry.bindings.length">{{t('r3Empty')}}</p>
 <article v-for="b in registry?.bindings" :key="b.bindingId" class="card stack">
  <strong>{{name(b.memberId)}} · {{t(statuses[b.status]??'r3UnknownStatus')}}</strong>
  <small>{{t(b.mode==='self'?'r3Self':'r3Delegate')}} · {{t(captures[b.capture])}} · <span v-if="b.sourceNamespace==='android.manual.weight'">{{t('r3ManualWeight')}} · </span>{{b.sourceNamespace}} / {{b.sourceInstance}} · {{b.metrics.map(m=>t(metricNames[m]??m)).join(' · ')}}</small>
  <small>{{b.fromUtc}} → {{b.toUtc}} · {{t('r3Until')}} {{b.validUntil}}<template v-if="b.oneTime"> · {{t('r3Once')}}</template></small>
  <details><summary>{{t('r3Fingerprint')}}</summary><code>{{b.deviceId}} · {{b.peerFingerprint}} · {{t('externalHistorySlot')}}: {{b.slotId}}</code></details>
  <div v-if="b.status!=='withdrawn' && Object.hasOwn(statuses,b.status)" class="row wrap">
   <button v-if="b.status==='active'||b.status==='paused'" type="button" :data-test="b.status==='active'?'r3-pause':'r3-resume'" :disabled="busy" @click="change={binding:b,action:b.status==='active'?'pause':'resume'}">{{t(b.status==='active'?'r3Pause':'r3Resume')}}</button>
   <button type="button" data-test="r3-revoke" :disabled="busy" @click="change={binding:b,action:'revoke'}">{{t('r3Revoke')}}</button>
  </div>
  <div v-if="change?.binding.bindingId===b.bindingId" class="stack"><p>{{t('r3Change')}} · {{t(act[change.action])}}</p><div class="row wrap"><button type="button" class="primary" data-test="r3-change-confirm" :disabled="busy" @click="confirmChange">{{t('psApply')}}</button><button type="button" :disabled="busy" @click="change=undefined">{{t('cancel')}}</button></div></div>
 </article>
</section>
</template>
<style scoped>
.r3-panel,.r3-panel>*{min-width:0;overflow-wrap:anywhere}.r3-panel h2,.r3-panel p{margin:0}.r3-panel .card{padding:16px}.r3-fields{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(180px,100%),1fr));gap:10px}.r3-fields .field,.r3-fields .field>*{min-width:0;width:100%}.r3-panel button{height:auto;min-height:36px;white-space:normal}.r3-panel summary{cursor:pointer}
</style>
