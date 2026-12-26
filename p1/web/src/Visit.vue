<script setup lang="ts">
import {isLockedError,errorMessageKey} from './errors.ts'
import {computed,ref,shallowRef,watch,onBeforeUnmount,nextTick} from 'vue'
import {useI18n} from 'vue-i18n'
import {invoke} from '@tauri-apps/api/core'
import DatePicker from 'tdesign-vue-next/es/date-picker'
import Dialog from './P2Dialog.vue'
import {Download,Printer,FolderOpen} from 'lucide-vue-next'
import {kinds} from './model'
import {addPrompt} from './p4-timeline'
import {timelineCopy} from './p4-timeline-copy'
import {numbered,comparisons,type Category} from './visit'
import {catalogFacts,selectRefs,validCatalog,validPreview,previewFacts,type Catalog,type CatalogRequest,type PrepareRequest,type Preview,type Selection,type ExportFormat} from './ordinary-export'
const props=defineProps<{token:string,member:string,end:string,initial?:import("./p4-timeline").ReviewRange}>()
const emit=defineEmits<{lock:[]}>()
const {t,locale}=useI18n()
const from=ref(props.initial?.from??new Date(Date.parse(props.end)-89*86400000).toISOString().slice(0,10)),to=ref(props.initial?.to??props.end)
const categories:Category[]=[...kinds,'labs','plans','sleep','activity','routine','episode','encounter','medication','reaction']
const enabled=ref(props.initial?.categories.slice()??categories.filter(kind=>kind!=='sleep'&&kind!=='activity'&&kind!=='routine'&&kind!=='episode'&&kind!=='encounter'&&kind!=='medication'&&kind!=='reaction') as Category[]),excluded=ref(new Set<string>()),notes=ref(new Set<string>())
const prompts=computed(()=>timelineCopy[locale.value==='zh'?'zh':'en'])
const question=ref(''),named=ref(false),format=ref<ExportFormat>('print')
const snapshot=shallowRef<Catalog>()
const frozen=shallowRef<Preview>(),dialogOpen=ref(false)
const error=ref(''),saved=ref(''),busy=ref(false),loading=ref(false),armed=ref(false)
const paper=ref<HTMLElement>(),frame=ref<HTMLElement>(),zoom=ref(1),overflow=ref(false)
const outputButton=ref<HTMLButtonElement>(),scopeHeading=ref<HTMLElement>(),confirmation=ref<HTMLElement>()
const print=computed(()=>format.value==='print')
const dateFormat=computed(()=>locale.value==='zh'?'YYYY年M月D日':'MM/DD/YYYY')
const fmt=(d:string)=>new Date(d+'T12:00').toLocaleDateString(locale.value==='zh'?'zh-CN':'en-US')
const range=computed(()=>fmt(from.value)+' – '+fmt(to.value))
const invalid=computed(()=>!from.value||!to.value||from.value>to.value)
const rows=computed(()=>snapshot.value?catalogFacts(snapshot.value.rows):[])
const eligible=computed(()=>invalid.value?[]:rows.value.filter(r=>r.date>=from.value&&r.date<=to.value&&enabled.value.includes(r.category)))
const selected=computed(()=>eligible.value.filter(r=>!excluded.value.has(r.id)))
const chosen=computed(()=>print.value?selected.value.slice(0,10):selected.value)
const output=computed(()=>numbered(chosen.value,notes.value))
const included=computed(()=>new Set(output.value.map(r=>r.id)))
const data=computed(()=>({
 headers:['visitRef','visitDate','time','visitZone','metric','visitValue','labUnit','context','visitSource','visitRelated','note',...named.value?['memberName']:[]].map(k=>t(k)),
 rows:output.value.map(r=>[r.ref,r.date,r.time,r.zone,r.metric,r.value,r.unit,r.context,r.source,r.related,r.note,...named.value?[props.member]:[]])
}))
const catalogRequest=computed<CatalogRequest>(()=>({schemaVersion:1,locale:locale.value==='zh'?'zh':'en',from:from.value,to:to.value}))
const request=computed<PrepareRequest|undefined>(()=>{
 if(!snapshot.value||invalid.value||!chosen.value.length)return
 const selection:Selection={...catalogRequest.value,format:format.value,categories:[...enabled.value],
  selected:selectRefs(chosen.value,notes.value),includeMemberName:named.value,...print.value?{printQuestion:question.value}:{}}
 return {stamp:snapshot.value.stamp,selection}
})
const selectionKey=computed(()=>JSON.stringify(request.value))
const displayRows=computed(()=>frozen.value?previewFacts(frozen.value):output.value)
const displayData=computed(()=>frozen.value?{headers:frozen.value.headers,rows:frozen.value.rows}:data.value)
const displayName=computed(()=>frozen.value?frozen.value.memberName:named.value?props.member:null)
const displayQuestion=computed(()=>frozen.value?frozen.value.printQuestion??'':question.value)
const trends=computed(()=>comparisons(displayRows.value).slice(0,3))
const counts=computed(()=>t('visitOmit',{n:frozen.value?.selectedCount??output.value.length,m:frozen.value?.omittedCount??eligible.value.length-output.value.length}))
let live=true,catalogSeq=0,frozenToken=''
const resize=new ResizeObserver(measure)
function measure(){
 if(!frame.value||!paper.value)return
 zoom.value=Math.min(1,frame.value.clientWidth/794)
 overflow.value=paper.value.scrollHeight>paper.value.clientHeight+1||paper.value.scrollWidth>paper.value.clientWidth+1
}
watch(frame,(el)=>{resize.disconnect();if(el)resize.observe(el);else overflow.value=false})
watch([enabled,from,to],()=>{notes.value.clear()},{deep:true})
function clearConsent(id:string){
 notes.value.delete(id)
 for(const f of eligible.value.find(r=>r.id===id)?.privateFields??[])notes.value.delete(id+':'+f.key)
}
function pick(id:string){
 if(print.value){
  const keep=new Set(included.value)
  if(keep.has(id))keep.delete(id)
  else if(keep.size<10)keep.add(id)
  excluded.value=new Set(eligible.value.filter(r=>!keep.has(r.id)).map(r=>r.id))
 }else toggle(excluded.value,id)
 if(excluded.value.has(id))clearConsent(id)
}
function selectGroup(){
 notes.value.clear()
 const clear=output.value.length>0
 for(const r of eligible.value){
  if(clear){excluded.value.add(r.id);notes.value.delete(r.id)}
  else excluded.value.delete(r.id)
 }
}
// This is a best-effort retire operation bound to the exact old native nonce.
// The original scope is never reused; a late cancel cannot consume a newer permit.
function cancel(p:Preview,token:string){void invoke<boolean>('cancel_export',{token,request:{permit:p.permit}}).catch(()=>{})}
function clearPreview(){
 const p=frozen.value
 frozen.value=undefined;dialogOpen.value=false
 if(p)cancel(p,frozenToken)
 frozenToken=''
}
watch(selectionKey,()=>{clearPreview();saved.value='';void nextTick(measure)},{flush:'sync'})
onBeforeUnmount(()=>{live=false;catalogSeq++;clearPreview();resize.disconnect()})
function fail(e:unknown){
 if(!live)return
 if(isLockedError(e))emit('lock')
 else error.value=errorMessageKey(e)
}
function unavailable(){return {code:'export.confirmationExpired'}}
async function loadCatalog(reset:boolean){
 const seq=++catalogSeq,token=props.token,q={...catalogRequest.value}
 snapshot.value=undefined;error.value=''
 if(reset){excluded.value.clear();notes.value.clear();named.value=false}
 if(invalid.value){loading.value=false;return}
 loading.value=true
 try{
  const result=await invoke<Catalog>('ordinary_export_catalog',{token,request:q})
  if(!live||seq!==catalogSeq||token!==props.token)return
  if(!validCatalog(result,q))throw unavailable()
  snapshot.value=result
 }catch(e){if(seq===catalogSeq&&token===props.token)fail(e)}
 finally{if(seq===catalogSeq)loading.value=false}
}
function load(){if(!busy.value)void loadCatalog(true)}
watch([from,to,locale,()=>props.token],()=>void loadCatalog(false))
void loadCatalog(true)
function toggle(set:Set<string>,id:string){if(set.has(id))set.delete(id);else set.add(id)}
async function prepare(){
 const req=request.value
 if(busy.value||loading.value||!req)return
 measure()
 if(print.value&&overflow.value)return
 busy.value=true;error.value='';saved.value=''
 const key=selectionKey.value,token=props.token,eligibleCount=eligible.value.length
 try{
  const p=await invoke<Preview>('prepare_export',{token:props.token,request:req})
  if(!live||token!==props.token||key!==selectionKey.value){if(p?.permit)cancel(p,token);return}
  if(!validPreview(p,req,eligibleCount)){if(p?.permit)cancel(p,token);throw unavailable()}
  frozenToken=token;frozen.value=p;busy.value=false;dialogOpen.value=true
  await nextTick();measure()
 }catch(e){if(token===props.token&&key===selectionKey.value)fail(e)}
 finally{busy.value=false}
}
function restoreOutputFocus(){
 void nextTick(()=>{
  if(!live||dialogOpen.value||busy.value)return
  const opener=outputButton.value
  if(opener?.isConnected&&!opener.disabled&&opener.getClientRects().length)opener.focus({preventScroll:true})
  else scopeHeading.value?.focus({preventScroll:true})
 })
}
function dismissPermit(){
 if(busy.value||!frozen.value)return
 clearPreview()
 restoreOutputFocus()
}
async function commit(){
 const p=frozen.value
 if(!p||!dialogOpen.value||busy.value||(p.format==='print'&&overflow.value))return
 confirmation.value?.focus({preventScroll:true})
 busy.value=true
 const key=selectionKey.value,token=props.token
 try{
  const name=await invoke<string>('commit_export',{token:props.token,request:{permit:p.permit,digest:p.digest}})
  if(!live||token!==props.token||key!==selectionKey.value||frozen.value!==p)return
  if(typeof name!=='string'||(p.format==='print'?name!=='':!name))throw unavailable()
  dialogOpen.value=false
  if(p.format==='print'){
   armed.value=true
   await nextTick()
   if(live&&token===props.token&&key===selectionKey.value&&frozen.value===p)window.print()
  }else saved.value=name
 }catch(e){if(token===props.token&&key===selectionKey.value)fail(e)}
 finally{armed.value=false;busy.value=false;dialogOpen.value=false;frozen.value=undefined;frozenToken='';restoreOutputFocus()}
}
const folder=()=>invoke('export_folder',{token:props.token}).catch(fail)
</script>

<template>
<section class="visit-page">
 <div class="stack card controls">
 <div class="spread wrap"><h3 ref="scopeHeading" tabindex="-1">{{t('visitScope')}}</h3><button class="link" :disabled="busy||loading" @click="load">{{t('visitReload')}}</button></div>
 <div class="dates">
 <label class="field">{{t('visitFrom')}}<DatePicker v-model="from" :key="locale" value-type="YYYY-MM-DD" :format="dateFormat" :clearable="false"/></label>
 <label class="field">{{t('visitTo')}}<DatePicker v-model="to" :key="locale" value-type="YYYY-MM-DD" :format="dateFormat" :clearable="false"/></label>
 </div>
 <div class="choices">
 <label class="row" v-for="k in categories" :key="k"><input type="checkbox" :data-test="'scope-'+k" v-model="enabled" :value="k">{{t(k==='labs'?'visitLabs':k==='plans'?'followTitle':k)}}</label>
 </div>
 <small>{{t('visitRule')}}</small>
 <details v-if="initial&&print" class="prompts" data-test="visit-prompts">
  <summary>{{prompts.prompts}}</summary><p>{{prompts.promptHint}}</p>
  <button v-for="q in prompts.questions" :key="q" type="button" class="outline" :disabled="addPrompt(question,q)===question" @click="question=addPrompt(question,q)">{{q}}</button>
 </details>
 <label class="field" v-if="print">{{t('visitQuestion')}}<textarea rows="2" maxlength="240" v-model="question" data-test="visit-question"/></label>
 <label class="row"><input type="checkbox" v-model="named" data-test="visit-name">{{t('visitName')}} · {{member}}</label>
 <small>{{t('visitPrivacy')}}</small>
 <div class="spread wrap"><b>{{t('visitRecords')}}</b><button class="link" @click="selectGroup">{{t(output.length?'visitNone':print?'visitLatest':'visitAll')}}</button></div>
 <div v-if="invalid||!eligible.length" class="small">{{t(invalid?'visitInvalid':'visitEmpty')}}</div>
 <div v-else class="pick-list">
 <small v-if="print&&eligible.length>10">{{t('visitSwap')}}</small>
 <div class="pick" v-for="r in eligible" :key="r.id">
 <label class="row"><input type="checkbox" :checked="included.has(r.id)" :disabled="print&&!included.has(r.id)&&output.length>=10" @change="pick(r.id)"><span>{{fmt(r.date)}} {{r.time}} · {{r.metric}} {{r.value}} {{r.unit}} {{r.context}}</span></label>
 <template v-if="r.privateFields&&included.has(r.id)">
 <label v-for="f in r.privateFields" :key="f.key" class="row small"><input type="checkbox" :data-test="'share-'+f.key" :checked="notes.has(r.id+':'+f.key)" @change="toggle(notes,r.id+':'+f.key)">{{f.text}}</label>
 </template>
 <label v-if="r.note&&included.has(r.id)" class="row small"><input type="checkbox" :checked="notes.has(r.id)" @change="toggle(notes,r.id)">{{t('visitNote')}} · {{r.note}}</label>
 </div>
 </div>
 </div>
 <div class="preview stack">
 <div class="card stack toolbar">
 <div class="spread wrap">
 <div class="segment"><button v-for="f in (['print','csv','json'] as const)" :key="f" :data-test="'format-'+f" :class="{on:format===f}" @click="format=f">{{f==='print'?'A4':f.toUpperCase()}}</button></div>
 <button ref="outputButton" class="primary" data-test="visit-output" :disabled="busy||loading||!output.length||(print&&overflow)" @click="prepare"><Printer v-if="print"/><Download v-else/>{{t(print?'visitPrint':'visitExport')}}</button>
 </div>
 <div class="spread wrap"><b>{{counts}}</b><small>{{t('visitScopeNow')}}</small></div>
 <div v-if="busy||loading" role="status">{{t('waiting')}}</div>
 <div v-if="error" role="alert">{{t(error)}}</div>
 <div v-if="print&&overflow" role="alert">{{t('visitFit')}}</div>
 <div class="spread wrap" v-if="!print"><small v-if="saved" data-test="exported">{{t('visitSaved')}} · {{saved}}</small><button class="link" @click="folder"><FolderOpen/>{{t('visitFolder')}}</button></div>
 </div>
 <div class="frame" v-if="print" ref="frame">
 <article class="visit-paper" ref="paper" :class="{armed}" :style="{zoom}" :aria-label="t('visitPreview')">
 <div class="spread mast"><strong>HealthDesk</strong><span>{{range}}</span></div>
 <h1>{{t('visit')}}<span v-if="displayName"> · {{displayName}}</span></h1>
 <div v-if="displayQuestion.trim()" class="question"><b>{{t('visitQuestion')}}</b><p>{{displayQuestion}}</p></div>
 <h3>{{t('visitTimeline')}}</h3>
 <table><thead><tr><th>{{t('visitRef')}}</th><th>{{t('visitDate')}}</th><th>{{t('metric')}} / {{t('context')}}</th><th>{{t('visitValue')}}</th><th>{{t('visitSource')}}</th></tr></thead>
 <tbody><template v-for="r in displayRows" :key="r.id">
 <tr><td>{{r.ref}}</td><td>{{fmt(r.date)}} {{r.time}}</td><td>{{r.metric}} {{r.context}}</td><td><b>{{r.value}} {{r.unit}}</b></td><td>{{r.source}} {{r.related}}</td></tr>
 <tr v-if="r.note"><td></td><td colspan="4" class="detail">{{r.note}}</td></tr>
 </template></tbody></table>
 <template v-if="trends.length"><h3>{{t('visitTrend')}}</h3>
 <div v-for="group in trends" :key="group[0].id" class="comparison">
 <b>{{group[0].metric}} {{group[0].context}}</b> · {{t('visitLines',{n:group.length})}} · {{group.at(-1)!.value}} → {{group[0].value}} {{group[0].unit}}
 </div></template>
 <footer><div>{{counts}} · {{t('visitScopeNow')}}</div>{{t('visitRedacted')}}</footer>
 </article>
 </div>
 <div v-else class="card detail-grid"><table><thead><tr><th v-for="h in displayData.headers" :key="h">{{h}}</th></tr></thead><tbody><tr v-for="row in displayData.rows" :key="row[0]"><td v-for="(cell,i) in row" :key="i">{{cell}}</td></tr></tbody></table></div>
 </div>
 <Dialog :visible="dialogOpen" :header="t('visitAsk')" width="min(760px, 94vw)" :footer="false" destroy-on-close :close-on-overlay-click="false" :close-btn="!busy" :close-on-esc-keydown="!busy" @close="dismissPermit">
 <div ref="confirmation" tabindex="-1" class="stack"><b>{{member}} · {{range}} · {{print?'A4':format.toUpperCase()}}</b><span>{{counts}}</span>
 <p>{{t('visitWarn')}}</p>
 <div v-if="frozen" class="confirm-preview" tabindex="0" :aria-label="t('visitPreview')" data-test="visit-native-preview">
 <table><thead><tr><th v-for="h in frozen.headers" :key="h">{{h}}</th></tr></thead>
 <tbody><tr v-for="row in frozen.rows" :key="row[0]"><td v-for="(cell,i) in row" :key="i">{{cell}}</td></tr></tbody></table>
 </div>
 <p v-if="frozen?.printQuestion" class="small">{{t('visitQuestion')}} · {{frozen.printQuestion}}</p>
 <div v-if="print&&overflow" role="alert">{{t('visitFit')}}</div>
 <div class="row wrap"><button class="outline" :disabled="busy" data-dialog-initial-focus @click="dismissPermit">{{t('cancel')}}</button><button class="primary" data-test="visit-accept" :disabled="busy||(print&&overflow)" @click="commit">{{t('visitAccept')}}</button></div>
 </div></Dialog>
</section>
</template>
<style scoped>
.prompts button{display:block;min-height:36px;height:auto;max-width:100%;white-space:normal;margin-block:6px;text-align:start}
.visit-page{display:grid;grid-template-columns:minmax(340px,32%) minmax(0,1fr);gap:var(--gap);align-items:start;overflow-wrap:anywhere}
.controls,.toolbar{padding:18px;gap:12px;grid-template-columns:minmax(0,1fr)}
.dates,.choices{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:8px}
label{font-size:13px;min-width:0}
input[type=checkbox]{flex:none}
.pick-list,.detail-grid{overflow:auto;max-height:50vh}
.pick{border-top:1px solid var(--rule);padding:9px 0}
.pick .small{margin:6px 0 0 22px}
.preview{grid-template-columns:minmax(0,1fr)}
[role=alert]{color:var(--amber)}
.visit-paper{background:white;color:#202a2c;color-scheme:light;width:794px;height:1118px;margin:auto;padding:48px;display:flex;flex-direction:column;overflow:hidden;font-size:14px;line-height:1.5}
.visit-paper>*{flex:none}
.mast{color:#176b5d;border-bottom:2px solid;padding-bottom:12px}
.mast strong{font-size:21px}
.visit-paper h1{margin:22px 0 8px}
.visit-paper h3{margin:22px 0 8px;color:#176b5d}
.question,.comparison{background:#f2f6f5;padding:10px 14px;margin-top:6px;white-space:pre-wrap}
table{width:100%;border-collapse:collapse;text-align:left;font-size:13px}
th,td{padding:9px 6px;vertical-align:top;border-bottom:1px solid #dce4e1}
.visit-paper table{table-layout:fixed}
.visit-paper th:first-child{width:9%}
.visit-paper th:nth-child(2){width:23%}
.visit-paper th{background:#eef4f1}
footer{margin-top:auto;border-top:1px solid #dce4e1;color:#526663;font-size:12px;padding-top:12px}
.detail,.detail-grid td,.confirm-preview td{white-space:pre-wrap}
.confirm-preview{overflow:auto;max-height:32vh;border:1px solid var(--rule);border-radius:10px}
.confirm-preview:focus-visible{outline:2px solid var(--accent);outline-offset:2px}
.confirm-preview table{min-width:1180px}
.confirm-preview th,.confirm-preview td{min-width:82px;max-width:240px;border-color:var(--rule);overflow-wrap:anywhere}
.detail-grid{padding:10px;max-height:72vh}
.detail-grid table{min-width:1180px}
.detail-grid th,.detail-grid td{border-color:var(--rule);min-width:82px;max-width:270px}
@media(max-width:1030px){.visit-page{grid-template-columns:minmax(0,1fr)}.pick-list{max-height:210px}.choices{grid-template-columns:repeat(4,minmax(0,1fr))}}
</style>
<style>
@page{size:A4;margin:0}
@media print{
 body:has(.visit-page) *{visibility:hidden!important}
 body:has(.visit-page) #root,body:has(.visit-page) #app,body:has(.visit-page) main,.visit-page,.visit-page .preview,.visit-page .frame{display:block!important;padding:0!important;margin:0!important;width:100%!important;height:auto!important;min-height:0!important}
 body:has(.visit-page)>:not(#root),.visit-page .toolbar,.visit-page .controls,.visit-page .detail-grid{display:none!important}
 .visit-page .visit-paper.armed,.visit-page .visit-paper.armed *{visibility:visible!important}
 .visit-page .visit-paper{zoom:1!important;width:210mm!important;height:296mm!important;print-color-adjust:exact}
}
</style>
