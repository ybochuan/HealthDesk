<script setup lang="ts">
import {computed,ref,onBeforeUnmount} from 'vue'
import {useI18n} from 'vue-i18n'
import {invoke} from '@tauri-apps/api/core'
import {presentError} from './errors'
import {sendCopy} from './p4-analysis-send-copy'
const props=defineProps<{token:string,labels:Map<string,string>,valid:()=>boolean}>()
const emit=defineEmits<{lock:[]}>()
const {locale,t}=useI18n()
const w=computed(()=>sendCopy[locale.value==='zh'?'zh':'en'])
type Summary={seq:number,saved:number,model:string}
type Fact={evidenceId:string,metricCode:string,value:string,unit:string,date:string}
type Detail={deleteTicket:string,nonce:string|null,report:{version:number,model:string,saved:number,reference:number,sourcesCurrent:boolean,referenceCurrent:boolean,
 origins:{reportId:string,evidenceId:string,page:number,index:number,revision:number}[],
 result:{observations:Fact[],comparisons:{from:Fact,to:Fact}[],clinicianQuestions:('measurementConditions'|'referenceApplicability')[]}}}
const rows=ref<Summary[]>([]),detail=ref<Detail>(),busy=ref(false),more=ref(false),opened=ref(false)
const deleting=ref(false)
const consent=ref(false),error=ref(''),file=ref('')
let live=true
onBeforeUnmount(()=>{live=false})
async function run(fn:()=>Promise<()=>void>){
 if(busy.value||!props.valid())return
 busy.value=true;deleting.value=false;error.value='';file.value='';consent.value=false
 try{const apply=await fn();if(live&&props.valid())apply()}
 catch(e){if(live&&props.valid()){detail.value=undefined;const v=presentError(e);if(v.ui==='lock')emit('lock');else error.value=v.messageKey}}
 finally{busy.value=false}
}
function load(before=0){
 void run(async()=>{
  const page=await invoke<Summary[]>('p4_analysis_history',{token:props.token,before})
  return ()=>{rows.value=before?rows.value.concat(page):page;more.value=page.length===20;opened.value=true;detail.value=undefined}
 })
}
function show(seq:number,nonce:string|null=null){
 if(nonce!==null&&!consent.value)return
 void run(async()=>{
  const args={token:props.token,seq,nonce}
  if(nonce===null){
   const v=await invoke<Detail>('p4_analysis_detail',args)
   return ()=>{detail.value=v}
  }
  const name=await invoke<string>('p4_analysis_detail',args)
  return ()=>{file.value=name;detail.value=undefined}
 })
}
function remove(){
 const v=detail.value
 if(!v||!deleting.value)return
 void run(async()=>{
  await invoke('delete_p4_analysis',{token:props.token,seq:v.report.version,deleteTicket:v.deleteTicket})
  return ()=>{rows.value=rows.value.filter(r=>r.seq!==v.report.version);detail.value=undefined;if(!rows.value.length)opened.value=false}
 })
}
const report=computed(()=>detail.value?.report)
const date=(n:number)=>new Date(n).toLocaleString(locale.value)
</script>
<template>
 <section class="archive" data-test="archive">
  <button type="button" class="outline" :disabled="busy" @click="load()">{{opened?w.refresh:w.history}}</button>
  <p v-if="error" role="alert">{{t(error)}}</p>
  <p v-if="file" role="status">{{w.exported}} {{file}}</p>
  <template v-if="opened">
   <p v-if="!rows.length">{{w.empty}}</p>
   <div class="versions">
    <button v-for="r in rows" :key="r.seq" type="button" class="link" :disabled="busy" @click="show(r.seq)">#{{r.seq}} · {{date(r.saved)}} · {{r.model}}</button>
    <button v-if="more" type="button" :disabled="busy" @click="load(rows[rows.length-1].seq)">{{w.more}}</button>
   </div>
  </template>
  <article v-if="report">
   <h4>#{{report.version}} · {{date(report.saved)}} · {{report.model}}</h4>
   <p>{{w.version}} {{report.reference}} · {{w.limited}}</p>
   <strong v-if="!report.sourcesCurrent" role="status">{{w.stale}}</strong>
   <strong v-if="!report.referenceCurrent" role="status">{{w.referenceStale}}</strong>
   <p v-for="f in report.result.observations" :key="f.evidenceId">
    {{f.metricCode}} · {{f.date}} · {{f.value}} {{f.unit}}
    <small v-for="o in report.origins.filter(x=>x.evidenceId===f.evidenceId)" :key="o.evidenceId">
     {{labels.get(o.reportId)||o.reportId.slice(-8)}} · {{w.page}} {{o.page}} · {{w.row}} {{o.index+1}} · {{w.revision}} {{o.revision}}
    </small>
   </p>
   <p v-for="(p,i) in report.result.comparisons" :key="i">{{p.from.metricCode}} · {{p.from.date}} {{p.from.value}} {{p.from.unit}} → {{p.to.date}} {{p.to.value}} {{p.to.unit}}</p>
   <p v-for="q in report.result.clinicianQuestions" :key="q">{{w[q]}}</p>
   <template v-if="detail?.nonce && report.sourcesCurrent && report.referenceCurrent">
    <details><summary>{{w.contents}}</summary><pre tabindex="0">{{JSON.stringify(report,null,2)}}</pre></details>
    <label><input v-model="consent" @change="deleting=false" type="checkbox" :disabled="busy"/> {{w.plainExport}}</label>
    <button type="button" class="outline" :disabled="busy||!consent" @click="show(report.version,detail.nonce)">{{w.exportOne}}</button>
   </template>
   <label><input v-model="deleting" type="checkbox" :disabled="busy" @change="consent=false"/> {{w.removeHint}}</label>
   <button type="button" :disabled="busy||!deleting" @click="remove">{{w.remove}}</button>
  </article>
 </section>
</template>
<style scoped>
.archive,.versions,article{display:grid;gap:10px;justify-items:start;min-width:0;overflow-wrap:anywhere}
.versions{max-height:12rem;overflow:auto;width:100%}
.versions button{white-space:normal;text-align:start;min-height:36px}
details,pre{min-width:0;max-width:100%;white-space:pre-wrap;overflow-wrap:anywhere}
small{display:block}
</style>
