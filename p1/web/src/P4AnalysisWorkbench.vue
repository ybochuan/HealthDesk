<script setup lang="ts">
import {computed,ref,watch,onBeforeUnmount,onMounted,nextTick} from 'vue'
import {invoke} from '@tauri-apps/api/core'
import {listen,type UnlistenFn} from '@tauri-apps/api/event'
import {useI18n} from 'vue-i18n'
import P4Archive from './P4Archive.vue'
import P4AnalysisSendPanel from './P4AnalysisSendPanel.vue'
import {Files,ShieldCheck} from 'lucide-vue-next'
import {presentError} from './errors'
import {parseProfiles,type Profile} from './p4-settings'
import {activeEvidenceReports,canPreview,confirmedLocally,makeSelection,parsePreview,previewTicket,type LocalRow,type Preview,type Scope} from './p4-analysis'
import {evidenceCopy} from './p4-analysis-copy'
import {timelineCopy} from './p4-timeline-copy'
import {sendCopy} from './p4-analysis-send-copy'
import type {Report} from './reports'
const props=defineProps<{token:string,memberId:string,reports:Report[],readGeneration:()=>number}>()
const emit=defineEmits<{configure:[],lock:[],timeline:[]}>()
const {locale,t}=useI18n(),w=computed(()=>evidenceCopy[locale.value==='zh'?'zh':'en'])
const choices=computed(()=>activeEvidenceReports(props.reports))
const profiles=ref<Profile[]|null>(null),service=ref(''),first=ref(''),second=ref(''),scope=ref<Scope>('singleReport')
const picked=ref<LocalRow[]>([]),preview=ref<Preview|null>(null),consent=ref(false),verified=ref(false),expired=ref(false)
const profile=computed(()=>profiles.value?.find(p=>p.id===service.value))
const reportLabels=computed(()=>new Map(choices.value.map(r=>[r.id,choices.value.some(x=>x.id!==r.id&&x.name===r.name)?r.name+' · '+r.id.slice(-8):r.name])))
const originReadings=computed(()=>(preview.value?.origins??[]).map(o=>({...o,label:reportLabels.value.get(o.reportId),row:picked.value.find(r=>r.reportId===o.reportId&&r.index===o.index)?.row})))
const panels=computed(()=>[choices.value.find(r=>r.id===first.value),...(scope.value==='compareReports'?[choices.value.find(r=>r.id===second.value)]:[])])
const eligible=computed(()=>!!profile.value&&canPreview(scope.value,picked.value))
const reading=ref(false),busy=ref(false),error=ref(''),reviewHeading=ref<HTMLElement>(),prepareButton=ref<HTMLButtonElement>()
const token=props.token,member=props.memberId,generation=props.readGeneration()
const sendAvailable=ref(false),sendEpoch=ref(0)
// Synchronous invalidation even during the gap before Vue removes a stale child.
const sendGuard=computed(()=>{const epoch=sendEpoch.value;return ()=>authorized()&&sendEpoch.value===epoch})
const visible=ref(!document.hidden)
let alive=true,seq=0,readSeq=0,timer=0,unlisten:UnlistenFn|null=null
const release=(f:UnlistenFn)=>{void Promise.resolve().then(f).catch(()=>{})}
function authorized(){return alive&&visible.value&&!document.hidden&&props.token===token&&props.memberId===member&&props.readGeneration()===generation}
function fail(e:unknown){const v=presentError(e);error.value=v.messageKey;if(v.ui==='lock')emit('lock')}
function retire(id:string|null|undefined){if(id)void invoke('p4_analysis_cancel',{token,previewId:id}).catch(()=>{})}
function invalidate(){
 ++seq;window.clearTimeout(timer);retire(preview.value?.previewId);preview.value=null;consent.value=false;verified.value=false;expired.value=false;busy.value=false;error.value=''
}
function reset(){++sendEpoch.value;invalidate();picked.value=[];first.value='';second.value=''}
watch(scope,reset,{flush:'sync'})
watch([first,second],()=>{++sendEpoch.value;invalidate();picked.value=[]},{flush:'sync'})
watch(service,()=>{++sendEpoch.value;invalidate()},{flush:'sync'})
// Report replacement, edits, voids and member transitions discard frozen locators, even before the next click.
watch(()=>props.reports,reset,{deep:true,flush:'sync'})
watch(()=>[props.token,props.memberId,props.readGeneration()],()=>{++readSeq;reading.value=false;service.value='';profiles.value=null;reset()},{flush:'sync'})
function chosen(r:LocalRow){return picked.value.some(v=>v.reportId===r.reportId&&v.index===r.index)}
function toggle(r:LocalRow){
 ++sendEpoch.value;invalidate()
 if(chosen(r))picked.value=picked.value.filter(v=>v.reportId!==r.reportId||v.index!==r.index)
 else if(picked.value.length<32)picked.value=[...picked.value,r]
}
async function load(){
 if(!authorized()||!unlisten)return
 const id=++readSeq;invalidate();service.value='';profiles.value=null;reading.value=true
 try{const raw=await invoke('p4_list_ai_profiles',{token});if(authorized()&&id===readSeq)profiles.value=parseProfiles(raw).filter(p=>!p.cleanupPending&&!p.needsRevoke)}
 catch(e){if(authorized()&&id===readSeq)fail(e)}
 finally{if(authorized()&&id===readSeq)reading.value=false}
}
async function prepare(){
 const p=profile.value;if(!authorized()||busy.value||!p||!eligible.value)return
 invalidate();const id=seq,start=performance.now(),selection=makeSelection(scope.value,picked.value)
 busy.value=true;let ticket:string|null=null
 try{
  const raw=await invoke('p4_analysis_prepare',{token,serviceId:p.id,expectedRevision:p.revision,selection});ticket=previewTicket(raw)
  if(!authorized()||id!==seq){retire(ticket);return}
  const v=parsePreview(raw,scope.value,picked.value,p.origin+p.pathPrefix,p.draft.modelId)
  const ttl=v.expiresInSeconds*1000-(performance.now()-start)
  if(v.canConfirm&&ttl<=0){retire(ticket);expired.value=true;return}
  preview.value=v
  if(v.canConfirm)timer=window.setTimeout(()=>{if(authorized()&&id===seq){invalidate();expired.value=true}},ttl)
  void nextTick(()=>{if(authorized()&&id===seq)reviewHeading.value?.focus({preventScroll:false})})
 }catch(e){retire(ticket);if(authorized()&&id===seq)fail(e)}
 finally{if(authorized()&&id===seq)busy.value=false}
}
async function verify(){
 const p=profile.value,v=preview.value
 if(!authorized()||busy.value||!p||!v?.canConfirm||!v.previewId||!consent.value||!eligible.value)return
 const id=seq;busy.value=true
 try{
  const receipt=await invoke('p4_analysis_confirm',{token,serviceId:p.id,expectedRevision:p.revision,selection:makeSelection(scope.value,picked.value),previewId:v.previewId,digest:v.digest})
  if(!authorized()||id!==seq)return
  if(!confirmedLocally(receipt))throw 'app.unexpected'
  window.clearTimeout(timer);preview.value=null;consent.value=false;verified.value=true
  void nextTick(()=>{if(authorized()&&id===seq)prepareButton.value?.focus({preventScroll:true})})
 }catch(e){if(authorized()&&id===seq){invalidate();fail(e)}}
 finally{if(authorized()&&id===seq)busy.value=false}
}
function cancel(){invalidate();void nextTick(()=>prepareButton.value?.focus({preventScroll:true}))}
function forgetLocal(){++readSeq;reading.value=false;reset();service.value='';profiles.value=null}
function visibility(){visible.value=!document.hidden;forgetLocal();if(visible.value&&unlisten&&authorized())void load()}
onMounted(async()=>{
 document.addEventListener('visibilitychange',visibility)
 try{
  const remove=await listen('p4-probe-invalidated',()=>{if(alive){forgetLocal();if(authorized()&&unlisten)void load()}})
  if(!alive){release(remove);return}
  unlisten=remove;if(authorized()){void load();void invoke<unknown>('p4_analysis_send_available').then(v=>{if(alive)sendAvailable.value=v===true}).catch(()=>{})}
 }catch(e){if(authorized())fail(e)}
})
onBeforeUnmount(()=>{alive=false;forgetLocal();document.removeEventListener('visibilitychange',visibility);if(unlisten)release(unlisten)})
</script>
<template>
 <section v-if="visible" class="card evidence-workbench" data-test="p4-analysis-workbench" :aria-label="w.heading">
  <header><span class="badge"><ShieldCheck aria-hidden="true"/>{{sendAvailable?sendCopy[locale==='zh'?'zh':'en'].kicker:w.kicker}}</span><h2>{{w.heading}}</h2><p>{{w.intro}}</p></header>
  <button type="button" class="outline" data-test="open-timeline" @click="emit('timeline')">{{timelineCopy[locale==='zh'?'zh':'en'].open}}</button>
  <P4Archive v-if="sendAvailable&&visible" :key="'history'+sendEpoch" :token="token" :labels="reportLabels" :valid="sendGuard" @lock="emit('lock')"/>
  <div class="service"><label><strong>01 · {{w.services}}</strong><select v-model="service" data-test="analysis-service" :disabled="!profiles?.length"><option value="">{{w.chooseService}}</option><option v-for="p in profiles" :key="p.id" :value="p.id">{{p.draft.modelId}} · {{p.origin}}{{p.pathPrefix}}</option></select></label>
   <div class="tools"><button class="link" type="button" :disabled="reading" @click="load">{{w.refresh}}</button><button class="link" type="button" @click="emit('configure')">{{w.configure}}</button></div>
   <p v-if="reading" role="status">{{w.loading}}</p><p v-if="profiles?.length===0">{{w.emptyServices}}</p></div>
  <fieldset><legend>02 · {{w.sources}}</legend><div class="seg"><label v-for="mode in (['singleReport','compareReports'] as const)" :key="mode"><input type="radio" v-model="scope" :value="mode" name="analysis-scope" :data-test="'analysis-'+mode"/>{{mode==='singleReport'?w.single:w.compare}}</label></div>
   <p>{{w.checked}}</p><p v-if="!choices.length">{{w.none}}</p>
   <div v-else class="pair">
    <div v-for="(report,i) in panels" :key="i" class="report">
     <label><span>{{i===0?w.report:w.second}}</span>
      <select :value="i===0?first:second" :data-test="'analysis-report-'+i" @change="i===0?first=($event.target as HTMLSelectElement).value:second=($event.target as HTMLSelectElement).value"><option value="">{{w.select}}</option><option v-for="r in choices.filter(v=>v.id!==(i===0?second:first))" :key="r.id" :value="r.id">{{reportLabels.get(r.id)}}</option></select>
     </label>
     <div v-if="report" class="rows"><label v-for="r in report.rows" :key="r.index" class="reading"><input type="checkbox" :data-test="'analysis-row-'+i+'-'+r.index" :checked="chosen(r)" :disabled="!chosen(r)&&picked.length>=32" @change="toggle(r)"/><span><strong>{{r.row.metric}} · {{r.row.value}} {{r.row.unit}}</strong><small>{{r.row.date}} · {{w.page}} {{r.row.page}} · {{w.row}} {{r.index+1}} · {{w.revision}} {{r.expectedRevision}}</small></span></label></div>
    </div>
   </div>
   <p v-if="scope==='compareReports'" data-test="analysis-not-comparable">{{w.limited}}</p>
  </fieldset>
  <div class="tools"><button ref="prepareButton" class="primary" type="button" data-test="analysis-prepare" :disabled="!eligible||busy||!!preview" @click="prepare">{{w.review}}</button><span>{{w.selected}} {{picked.length}} / 32</span>
   <button v-if="busy||preview" class="outline" type="button" data-test="analysis-cancel" @click="cancel">{{w.cancel}}</button></div>
  <p v-if="busy||expired||verified" role="status" data-test="analysis-status">{{busy?w.waiting:expired?w.expired:w.verified}}</p><p v-if="error" role="alert">{{t(error)}}</p>
  <section v-if="preview" class="receipt" data-test="analysis-preview">
   <h3 ref="reviewHeading" tabindex="-1"><Files aria-hidden="true"/>{{w.preview}}</h3>
   <dl><div><dt>{{w.recipient}}</dt><dd>{{preview.recipient}}<small>{{w[preview.routeDisclosure]}}</small></dd></div><div><dt>{{w.model}}</dt><dd>{{preview.modelId}}</dd></div><div><dt>{{w.reference}}</dt><dd>{{preview.referenceVersion}}</dd></div></dl>
   <div><h4>{{w.local}}</h4><p>{{w.localHint}}</p><ul>
    <li v-for="o in originReadings" :key="o.evidenceId">{{o.label}} · {{w.page}} {{o.page}} · {{w.row}} {{o.index+1}} · {{w.revision}} {{o.revision}} · {{o.row?.metric}} · {{o.row?.value}} {{o.row?.unit}} · {{o.row?.date}} <code>{{o.evidenceId}}</code></li>
   </ul></div>
   <div v-if="preview.omitted.length" data-test="analysis-omitted"><h4>{{w.missing}}</h4><p v-for="o in preview.omitted" :key="o.reason">{{w[o.reason]}}: {{o.count}}</p></div>
   <div><h4>{{w.outbound}}</h4><p>{{w.outHint}}</p><pre tabindex="0" data-test="analysis-facts">{{preview.payloadJson}}</pre></div>
   <p v-if="!preview.canConfirm" data-test="analysis-incomplete">{{w.incomplete}}</p>
   <label v-else class="accept"><input v-model="consent" type="checkbox" data-test="analysis-consent"/>{{w.consent}}</label>
   <button v-if="preview.canConfirm" class="outline" type="button" :disabled="!consent||busy" data-test="analysis-confirm" @click="verify">{{w.confirm}}</button>
  </section>
  <P4AnalysisSendPanel v-if="sendAvailable&&profile&&eligible" :key="sendEpoch" :token="token" :profile="profile" :scope="scope" :picked="picked" :labels="reportLabels" :valid="sendGuard" @configure="emit('configure')" @lock="emit('lock')"/>
 </section>
</template>
<style scoped>
.evidence-workbench{display:grid;gap:1.1rem;max-inline-size:60rem;min-inline-size:0;padding:clamp(1rem,2.6vw,2rem);margin-block:1rem;overflow-wrap:anywhere}
.evidence-workbench h2,.evidence-workbench h3,.evidence-workbench h4,.evidence-workbench p,.evidence-workbench dd,.evidence-workbench dl{margin:0}
.evidence-workbench h2{margin-block:.35rem;font-size:clamp(1.3rem,2.6vw,1.8rem)}.evidence-workbench p,.reading small,dt{color:var(--muted);line-height:1.6}
.badge,h3,.tools,.seg,.accept{display:flex;gap:.55rem;align-items:center}.badge{color:var(--main);font-size:.82rem;font-weight:600}.badge svg,h3 svg{inline-size:1.2rem}
.tools,.seg{flex-wrap:wrap}.tools>*,select{min-inline-size:0;max-inline-size:100%}.service,.service>label,.report>label,fieldset,.receipt,.receipt>div{display:grid;gap:.45rem}
fieldset{min-inline-size:0;margin:0;padding:.85rem;border:1px solid var(--edge);border-radius:var(--control-radius)}legend,h4,.report>label>span{font-weight:650}
select{background:var(--card);color:var(--ink);border:1px solid var(--edge);border-radius:var(--control-radius);padding:.45rem;inline-size:100%}
.seg>label,.reading{display:flex;gap:.6rem;align-items:center;cursor:pointer;padding:.32rem}
.pair,.receipt dl{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,15rem),1fr));gap:.65rem}
.report,.receipt{min-inline-size:0}.rows{margin-block:.4rem;max-block-size:18rem;overflow:auto;overscroll-behavior:contain}
.reading+ .reading{border-top:1px solid var(--edge)}.receipt dd small,.reading small,.reading strong{display:block}.receipt{border-top:1px solid var(--edge);padding-top:1rem;gap:1rem}
.receipt ul{margin:0;padding-inline-start:1.3rem}.receipt code{color:var(--muted);font-size:.8rem}
.receipt pre{margin:0;padding:.7rem;border:1px solid var(--edge);border-radius:var(--control-radius);max-block-size:15rem;overflow:auto;white-space:pre-wrap;overflow-wrap:anywhere;word-break:break-word}
.receipt>button{justify-self:start}.accept{align-items:flex-start}.evidence-workbench input[type=checkbox],.evidence-workbench input[type=radio]{flex:none;width:1rem;height:1rem}
</style>
