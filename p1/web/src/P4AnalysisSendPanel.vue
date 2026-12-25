<script setup lang="ts">
import {computed,nextTick,onBeforeUnmount,ref,watch} from 'vue'
import {invoke} from '@tauri-apps/api/core'
import {useI18n} from 'vue-i18n'
import fixed from '../../core/src/network_policy/endpoint/analysis-instructions-v1.txt?raw'
import {makeSelection,type Scope,type LocalRow} from './p4-analysis'
import {parseSendPreview,parseSendResult,sendRoute,sendTicket,type SendPreview,type SendResult} from './p4-analysis-send'
import {sendCopy} from './p4-analysis-send-copy'
import {presentError} from './errors'
import type {Profile} from './p4-settings'
const props=defineProps<{token:string,profile:Profile,scope:Scope,picked:LocalRow[],labels:Map<string,string>,valid:()=>boolean}>()
const emit=defineEmits<{lock:[],configure:[]}>()
const {locale,t}=useI18n(),w=computed(()=>sendCopy[locale.value==='zh'?'zh':'en'])
const route=computed(()=>sendRoute(props.profile))
const phase=ref<'idle'|'prepare'|'review'|'send'|'done'|'failed'>('idle'),note=ref<''|'expired'|'cancelled'|'closed'>('')
const snapshot=ref<SendPreview|null>(null),result=ref<SendResult|null>(null)
const error=ref(''),errorCode=ref(''),errorTrace=ref(''),prepareRejected=ref(false),hint=ref(false),sensitive=ref(false),cost=ref(false),forward=ref(false)
const prepBtn=ref<HTMLButtonElement>(),title=ref<HTMLElement>(),resultHeading=ref<HTMLElement>()
const ready=computed(()=>phase.value==='review'&&sensitive.value&&cost.value&&(route.value!=='loopbackMayForward'||forward.value))
const local=computed(()=>snapshot.value?.origins.map(o=>({id:o.evidenceId,name:props.labels.get(o.reportId),index:o.index,page:o.page,revision:o.revision,row:props.picked.find(r=>r.reportId===o.reportId&&r.index===o.index)?.row}))??[])
const token=props.token
let live=true,seq=0,timer=0,ticket:string|null=null,deadline=0
const owns=(n:number)=>live&&props.valid()&&n===seq&&!document.hidden
function retire(id:string|null){if(id)void invoke('cancel_p4_analysis_send',{token,taskId:id}).catch(()=>{})}
const saving=ref(false),saved=ref(0)
async function save(){
 const n=seq,taskId=snapshot.value?.taskId
 if(!owns(n)||!taskId||saving.value||saved.value||!result.value)return
 saving.value=true
 try{
  const version=await invoke<number>('save_p4_analysis',{token,taskId})
  if(owns(n))saved.value=version
 }catch(e){if(owns(n))fail(e)}
 finally{if(owns(n))saving.value=false}
}
function clear(){
 if(result.value&&!saved.value&&snapshot.value)retire(snapshot.value.taskId)
 saving.value=false;saved.value=0
 ++seq;window.clearTimeout(timer);retire(ticket);ticket=null;deadline=0
 snapshot.value=null;result.value=null;error.value='';errorCode.value='';errorTrace.value='';prepareRejected.value=false;hint.value=false;sensitive.value=false;cost.value=false;forward.value=false;phase.value='idle';note.value=''
}
function cancel(){const inFlight=phase.value==='send';clear();note.value=inFlight?'closed':'cancelled';void nextTick(()=>prepBtn.value?.focus())}
function expired(){clear();note.value='expired'}
function fail(e:unknown){
 const v=presentError(e);error.value=v.messageKey;errorCode.value=v.code;errorTrace.value=typeof v.traceId==='string'&&/^[0-9a-f]{32}$/.test(v.traceId)?v.traceId:'';prepareRejected.value=phase.value==='prepare'&&v.code==='ai.evidenceRejected';hint.value=v.code==='ai.permissionDenied'||v.code==='ai.authorizationChanged'||v.code==='ai.modelUnavailable'
 if(v.ui==='lock'){clear();emit('lock');return}
 if(v.ui==='clear'){clear();error.value=v.messageKey;errorCode.value=v.code;errorTrace.value=typeof v.traceId==='string'&&/^[0-9a-f]{32}$/.test(v.traceId)?v.traceId:'';hint.value=v.code==='ai.authorizationChanged'}
 phase.value='failed'
}
function args(){return {token,serviceId:props.profile.id,expectedRevision:props.profile.revision,selection:makeSelection(props.scope,props.picked)}}
async function prepare(){
 if(!owns(seq)||!route.value||['prepare','review','send'].includes(phase.value))return
 clear();const n=seq,begin=performance.now();phase.value='prepare';let pending:string|null=null
 try{
  const raw=await invoke('prepare_p4_analysis_send',args());pending=sendTicket(raw)
  if(!owns(n)){retire(pending);return}
  const v=parseSendPreview(raw,props.profile,props.scope,props.picked,fixed)
  ticket=v.taskId;pending=null;deadline=begin+v.expiresInSeconds*1000;const left=deadline-performance.now()
  if(left<=0){expired();return}
  snapshot.value=v;phase.value='review';timer=window.setTimeout(()=>{if(owns(n))expired()},left)
  void nextTick(()=>{if(owns(n))title.value?.focus()})
 }catch(e){retire(pending);if(owns(n))fail(e)}
}
async function start(){
 const v=snapshot.value,n=seq
 if(!v||!owns(n)||!ready.value||v.taskId!==ticket)return
 if(performance.now()>=deadline){expired();return}
 const consent={sendSensitiveData:sensitive.value,acceptPossibleCharge:cost.value,acknowledgeForwarding:v.routeDisclosure==='loopbackMayForward'&&forward.value}
 phase.value='send';sensitive.value=false;cost.value=false;forward.value=false
 try{
  const raw=await invoke('start_p4_analysis_send',{...args(),taskId:v.taskId,digest:v.digest,consent})
  if(!owns(n))return
  if(performance.now()>=deadline){expired();return}
  result.value=parseSendResult(raw,v);phase.value='done'
  void nextTick(()=>{if(owns(n))resultHeading.value?.focus()})
 }catch(e){if(owns(n)){if(performance.now()>=deadline){expired();return}fail(e)}}
 finally{if(owns(n)){if(!result.value)retire(ticket);ticket=null;window.clearTimeout(timer)}}
}
function focusFact(id:string){if(owns(seq))document.getElementById('analysis-source-'+id)?.focus()}
watch(()=>[props.token,props.profile,props.scope,props.picked],clear,{deep:true,flush:'sync'})
onBeforeUnmount(()=>{live=false;clear()})
</script>
<template>
 <section class="send" data-test="analysis-send-panel" :aria-label="w.heading">
  <h3>{{w.heading}}</h3><p>{{w.intro}}</p>
  <p v-if="!route" data-test="send-unsupported">{{w.blocked}}</p>
  <button v-else-if="phase==='idle'||phase==='done'||phase==='failed'" ref="prepBtn" type="button" class="outline" data-test="send-prepare" @click="prepare">{{w.prepare}}</button>
  <p v-if="note||phase==='prepare'||phase==='send'" role="status" data-test="send-state">{{note?w[note]:phase==='prepare'?w.preparing:w.sending}}</p>
  <div v-if="phase==='failed'" role="alert" data-test="send-failure"><strong>{{w.failure}}</strong><p>{{prepareRejected?w.prepareRejected:t(error)}} <code v-if="errorCode">{{errorCode}}</code></p><small v-if="errorTrace">{{w.trace}}: <bdi>{{errorTrace}}</bdi></small><p v-if="hint">{{w.hint}} <button type="button" class="link" @click="emit('configure')">{{w.settings}}</button></p></div>
  <template v-if="snapshot">
   <div v-if="phase==='review'" class="review" data-test="send-review">
    <h4 ref="title" tabindex="-1">{{w.title}}</h4>
    <dl><div><dt>{{w.recipient}}</dt><dd><code>POST {{snapshot.recipient}}</code></dd></div><div><dt>{{w.model}}</dt><dd>{{snapshot.modelId}}</dd></div><div><dt>{{w.version}}</dt><dd>{{snapshot.referenceVersion}}</dd></div></dl>
    <p>{{snapshot.routeDisclosure==='namedService'?w.named:w.forward}} <strong v-if="snapshot.recipient.startsWith('http:')">{{w.plain}}</strong></p>
    <p>{{w.charge}}</p><h5>{{w.body}}</h5><pre tabindex="0" data-test="send-body">{{snapshot.payloadJson}}</pre>
    <ul v-if="snapshot.omitted.length"><li v-for="o in snapshot.omitted" :key="o.reason">{{w.excluded}} · {{w[o.reason]}}: {{o.count}}</li></ul>
    <label><input v-model="sensitive" type="checkbox" data-test="send-sensitive"/>{{w.sensitive}}</label>
    <label><input v-model="cost" type="checkbox" data-test="send-cost"/>{{w.cost}}</label>
    <label v-if="snapshot.routeDisclosure==='loopbackMayForward'"><input v-model="forward" type="checkbox" data-test="send-forward"/>{{w.relay}}</label>
    <button class="primary" type="button" data-test="send-start" :disabled="!ready" @click="start">{{w.send}}</button>
   </div>
   <div v-if="phase==='done'&&result" data-test="send-result">
    <h4 ref="resultHeading" tabindex="-1">{{w.result}}</h4><p>{{w.limited}}</p>
    <p data-test="send-usage-unknown">{{w.usageUnknown}}</p>
    <p role="status" v-if="saved">{{w.saved}} #{{saved}}</p>
    <button v-else type="button" data-test="archive-save" class="outline" :disabled="saving" @click="save">{{w.save}}</button>
    <ul><li v-for="id in result.observationIds" :key="id">{{w.observation}}: <template v-for="o in local.filter(x=>x.id===id)" :key="o.id">{{o.row?.metric}} · {{o.row?.value}} {{o.row?.unit}} · {{o.row?.date}} <button type="button" class="link" data-test="send-evidence-link" @click="focusFact(id)">{{w.jump}}</button></template></li></ul>
    <p v-for="question in result.questions" :key="question">{{w[question]}}</p>
   </div>
   <div data-test="send-local-facts"><h5>{{w.facts}}</h5><ul><li v-for="o in local" :id="'analysis-source-'+o.id" :key="o.id" tabindex="-1">{{o.name}} · {{w.page}} {{o.page}} · {{w.row}} {{o.index+1}} · {{w.revision}} {{o.revision}} · {{o.row?.metric}} · {{o.row?.value}} {{o.row?.unit}} · {{o.row?.date}}</li></ul></div>
  </template>
  <div v-if="phase==='prepare'||phase==='review'||phase==='send'"><button type="button" class="outline" data-test="send-cancel" @click="cancel">{{w.cancel}}</button><small v-if="phase==='send'">{{w.cancelNote}}</small></div>
 </section>
</template>
<style scoped>
.send,.review{display:grid;gap:.65rem;min-inline-size:0}.send{border-top:1px solid var(--edge);padding-top:1rem}.send h3,.send h4,.send h5,.send p,.send ul,.send dl,.send dd{margin:0}.send dl{display:grid;gap:.6rem;grid-template-columns:repeat(auto-fit,minmax(min(100%,12rem),1fr))}.send dt,.send small,.send p{color:var(--muted)}.send button{justify-self:start}.send ul{padding-inline-start:1.4rem}.send small{display:block}.send pre{margin:0;padding:.7rem;max-block-size:16rem;overflow:auto;border:1px solid var(--edge);border-radius:var(--control-radius);white-space:pre-wrap;overflow-wrap:anywhere;word-break:break-word}.send li:focus,.send h4:focus-visible{outline:2px solid var(--main);outline-offset:2px}.send label{display:flex;align-items:flex-start;gap:.5rem}.send input{flex:none;width:1rem;height:1rem}
</style>
