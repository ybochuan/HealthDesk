<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { invoke } from '@tauri-apps/api/core'
import { errorMessageKey, isLockedError } from './errors'
import LocalReceiptCheck from './LocalReceiptCheck.vue'
import ImportRecordView from './ImportRecordView.vue'

type Provenance={
 seq:number;sourceNamespace:string;sourceInstance:string;slotId:string;slotLabel:string;batchId:string;
 claimedMode:'self'|'delegate';submitterVerified:false;deviceBound?:boolean
}
type HistoryRow=Provenance&{receivedAt:string;version:number;event:object;projection:unknown}
type ReceiptRow=Provenance&{confirmedAt:string;inserted:number;revised:number;unchanged:number}
type Collection='records'|'receipts'
type Row=HistoryRow|ReceiptRow
const props=defineProps<{token:string;member:string;readGeneration:()=>number;initialCollection?:Collection;r3Candidate?:boolean}>()
const emit=defineEmits<{lock:[]}>()
const {t}=useI18n()
const token=props.token, epoch=props.readGeneration()
const pageSize=20
let alive=true, request=0
const current=(number:number)=>alive&&request===number&&token===props.token&&epoch===props.readGeneration()
const cursors=ref<(number|null)[]>([null]),rows=ref<Row[]>([])
const collection=ref<Collection>(props.initialCollection==='receipts'?'receipts':'records')
const hasMore=ref(false),busy=ref(false),loaded=ref(false),error=ref('')
const title=ref<HTMLElement>()
const expanded=ref(new Set<number>()),snapshot=ref(0)
const page=computed(()=>cursors.value.length)
const available=()=>!busy.value&&alive&&epoch===props.readGeneration()&&token===props.token
onBeforeUnmount(()=>{alive=false;++request;rows.value=[];expanded.value.clear()})
function validRows(value:unknown,before:number|null,kind:Collection): value is Row[]{
 if(!Array.isArray(value)||value.length>pageSize+1)return false
 let last=before??Infinity
 for(const row of value){
  if(!row||typeof row!=='object'||!Number.isSafeInteger(row.seq)||row.seq<1||row.seq>=last
   ||row.submitterVerified!==false||(Object.hasOwn(row,'deviceBound')&&typeof row.deviceBound!=='boolean')||(row.claimedMode!=='self'&&row.claimedMode!=='delegate')
   ||['sourceNamespace','sourceInstance','slotId','slotLabel','batchId'].some(k=>typeof row[k]!=='string'))return false
  if(kind==='records'){
   if(typeof row.receivedAt!=='string'||!Number.isSafeInteger(row.version)||row.version<1||!row.event||typeof row.event!=='object'
     ||Array.isArray(row.event)||!Object.hasOwn(row,'projection'))return false
  }else if(typeof row.confirmedAt!=='string'||['inserted','revised','unchanged'].some(k=>!Number.isSafeInteger(row[k])||row[k]<0))return false
  last=row.seq
 }
 return true
}
async function load(next:(number|null)[],focus=true){
 if(!available())return
 const before=next.at(-1)??null,kind=collection.value
 const id=++request
 busy.value=true;error.value=''
 try{
  const value=await invoke<unknown>(kind==='records'?'ingest_history':'ingest_receipts',{token,before,limit:pageSize+1})
  if(!current(id))return
  if(!validRows(value,before,kind)){error.value='externalHistoryBad';return}
  cursors.value=next;rows.value=value.slice(0,pageSize);expanded.value.clear();snapshot.value=id
  hasMore.value=value.length>pageSize;loaded.value=true
  if(focus)void nextTick(()=>{if(current(id))title.value?.focus({preventScroll:false})})
 }catch(e){
  if(!current(id))return
  if(isLockedError(e)){rows.value=[];hasMore.value=false;loaded.value=false;emit('lock')}
  else error.value=errorMessageKey(e)
 }finally{if(current(id))busy.value=false}
}
function switchCollection(next:Collection){
 if(next===collection.value||!alive||epoch!==props.readGeneration()||token!==props.token)return
 ++request;collection.value=next;busy.value=false;loaded.value=false;hasMore.value=false;rows.value=[];expanded.value.clear();cursors.value=[null]
 void load([null],false)
}
function forward(){
 const cursor=rows.value.at(-1)?.seq
 if(hasMore.value&&cursor)void load([...cursors.value,cursor])
}
function back(){if(page.value>1)void load(cursors.value.slice(0,-1))}
void load([null],false)
</script>

<template>
 <section class="external-history stack" data-test="member-external-history" :aria-busy="busy">
  <div class="eh-heading spread wrap">
   <div><h2 ref="title" tabindex="-1">{{t('externalHistory')}}</h2><p>{{t('externalHistoryOwner',{name:member})}}</p></div>
   <button type="button" class="outline" data-test="external-history-refresh" :disabled="busy" @click="load([null])">{{t('reload')}}</button>
  </div>
  <p>{{t('externalHistoryIntro')}}</p>
  <p class="source-warning">{{t('externalHistoryTrust')}}</p>
  <div role="group" class="segment" :aria-label="t('externalHistory')">
   <button type="button" data-test="external-history-records" :class="{on:collection==='records'}" :aria-pressed="collection==='records'" @click="switchCollection('records')">{{t('externalHistoryRecords')}}</button>
   <button type="button" data-test="external-history-receipts" :class="{on:collection==='receipts'}" :aria-pressed="collection==='receipts'" @click="switchCollection('receipts')">{{t('externalHistoryReceipts')}}</button>
  </div>
  <p v-if="collection==='receipts'">{{t('externalHistoryReceiptIntro')}}</p>
  <LocalReceiptCheck v-if="r3Candidate&&collection==='receipts'" :token="token" :read-generation="readGeneration" @lock="emit('lock')"/>
  <p v-if="error" role="alert">{{t(error)}}</p>
  <p v-if="busy" role="status">{{t('externalHistoryLoad')}}</p>
  <p v-else-if="loaded&&!rows.length">{{t('externalHistoryEmpty')}}</p>
  <nav v-if="loaded" class="row wrap" :aria-label="t('externalHistory')">
   <button type="button" data-test="external-history-previous" :disabled="busy||page===1" @click="back">{{t('externalHistoryPrev')}}</button>
   <span data-test="external-history-page">{{t('externalHistoryPage',{n:page})}}</span>
   <button type="button" data-test="external-history-next" :disabled="busy||!hasMore" @click="forward">{{t('externalHistoryNext')}}</button>
  </nav>
  <article v-for="row in rows" :key="snapshot+':'+row.seq" class="eh-entry" :data-test="'event' in row?'external-history-row':'external-receipt-row'">
   <div class="eh-row-title spread wrap">
    <strong>{{row.slotLabel||row.slotId}}</strong>
    <span class="source-warning">{{t(row.deviceBound===true?'externalHistoryPaired':'externalHistoryUnverified')}}</span>
   </div>
   <dl class="eh-fields">
    <div><dt>{{t(row.deviceBound===true?'externalHistoryPairedSource':'externalHistoryOrigin')}}</dt><dd><span v-if="row.sourceNamespace==='android.manual.weight'">{{t('r3ManualWeight')}} · </span>{{row.sourceNamespace}} · {{row.sourceInstance}}</dd></div>
    <div><dt>{{t('externalHistorySlot')}}</dt><dd>{{row.slotId}}</dd></div>
    <div><dt>{{t('externalHistoryBatch')}}</dt><dd>{{row.batchId}}</dd></div>
    <div><dt>{{t(row.deviceBound===true?'externalHistoryPairedMode':'externalHistoryMode')}}</dt><dd>{{t(row.claimedMode==='self'?'externalHistorySelf':'externalHistoryDelegate')}}</dd></div>
    <div v-if="'event' in row"><dt>{{t('externalHistoryRevision')}}</dt><dd>{{row.version}}</dd></div>
    <div><dt>{{t('externalHistoryAt')}}</dt><dd><time :datetime="'event' in row?row.receivedAt:row.confirmedAt">{{'event' in row?row.receivedAt:row.confirmedAt}}</time></dd></div>
   </dl>
   <details class="eh-details" v-if="'event' in row" @toggle="($event.target as HTMLDetailsElement).open?expanded.add(row.seq):expanded.delete(row.seq)">
    <summary>{{t('externalHistoryRead')}}</summary>
    <ImportRecordView v-if="expanded.has(row.seq)" :raw="row.event" :projection="row.projection"/>
   </details>
   <div v-else class="row wrap" data-test="external-receipt-counts">
    <span>{{t('externalReceiptInserted',{n:row.inserted})}}</span>
    <span>{{t('externalReceiptRevised',{n:row.revised})}}</span>
    <span>{{t('externalReceiptUnchanged',{n:row.unchanged})}}</span>
   </div>
  </article>
 </section>
</template>

<style scoped>
.external-history,.external-history *{min-width:0;overflow-wrap:anywhere}
.external-history p,.external-history h2,.external-history dl,.external-history dd{margin:0}
.external-history button{min-height:36px;height:auto;white-space:normal}
.eh-heading{padding-block:8px;gap:10px}
.eh-entry{display:grid;grid-template-columns:minmax(0,1fr);gap:10px;background:var(--sub);border-radius:20px;padding:12px}
.eh-row-title{display:flex;justify-content:space-between;align-items:center;gap:8px 12px}
.eh-details,.eh-details :deep(.ir){width:100%;max-width:none}
:global(#app .eh-details .ir > header){min-height:0;padding:0}
.eh-fields{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(175px,100%),1fr));gap:10px}
.eh-fields>div{background:var(--card);border-radius:10px;padding:9px}
.eh-fields dt,.source-warning{color:var(--muted);font-size:.9em}
.external-history summary{cursor:pointer;min-height:36px;padding:8px 0}
</style>
