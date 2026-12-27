<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, shallowRef } from 'vue'
import { useI18n } from 'vue-i18n'
import { invoke } from '@tauri-apps/api/core'
import { errorMessageKey,isLockedError,normalizeError } from './errors'
import ImportRecordView from './ImportRecordView.vue'

type Row={pendingId:string;batchId:string;digest:string;bindingId:string;eventCount:number}
type Review=Row&{ticket:string;sourceNamespace:string;sourceInstance:string;mode:'self'|'delegate';events:object[];projections:unknown[]}
const props=defineProps<{token:string;member:string;readGeneration:()=>number}>()
const emit=defineEmits<{lock:[]}>()
const {t}=useI18n()
const token=props.token,epoch=props.readGeneration()
let alive=true,generation=0,timer=0,polling=false
const stale=()=>!alive||token!==props.token||epoch!==props.readGeneration()
const current=(captured:number)=>!stale()&&captured===generation
const rows=ref<Row[]>([]),review=shallowRef<Review>(),rejecting=shallowRef<Row>()
const submitting=ref(false),busy=ref(false),loaded=ref(false),checked=ref(false),visibleCount=ref(10)
const error=ref(''),done=ref<{key:string;name:string}>()
const heading=ref<HTMLElement>(),opener=shallowRef<HTMLElement>()
const visibleEvents=computed(()=>review.value?.events.slice(0,visibleCount.value)??[])
const isObject=(x:unknown):x is Record<string,unknown>=>!!x&&typeof x==='object'&&!Array.isArray(x)
const nonempty=(x:unknown):x is string=>typeof x==='string'&&x.length>0
function rowValid(x:unknown):x is Row{
 return isObject(x)&&['pendingId','batchId','digest','bindingId'].every(k=>nonempty(x[k]))
  &&typeof x.eventCount==='number'&&Number.isSafeInteger(x.eventCount)&&x.eventCount>0
}
const same=(a:Row,b:Row)=>a.pendingId===b.pendingId&&a.batchId===b.batchId&&a.bindingId===b.bindingId&&a.digest===b.digest&&a.eventCount===b.eventCount
function reviewValid(x:unknown,wanted:Row):x is Review{
 if(!isObject(x))return false
 return nonempty(x.ticket)&&nonempty(x.sourceNamespace)&&nonempty(x.sourceInstance)
  &&(x.mode==='self'||x.mode==='delegate')&&Array.isArray(x.events)&&Array.isArray(x.projections)
  &&x.events.length===wanted.eventCount&&x.projections.length===wanted.eventCount&&x.events.every(isObject)&&rowValid(x)&&same(x,wanted)
}
function cancelTicket(r:Review){void invoke('r3_inbox_cancel',{token,pendingId:r.pendingId,ticket:r.ticket}).catch(()=>{})}
function clear(revoke=true){
 const r=review.value
 review.value=undefined;rejecting.value=undefined;checked.value=false;visibleCount.value=10
 if(revoke&&r)cancelTicket(r)
}
function restoreFocus(){
 const original=opener.value,stamp=generation
 opener.value=undefined
 void nextTick(()=>{if(current(stamp)){if(original?.isConnected)original.focus();else heading.value?.focus()}})
}
function stopForLock(){++generation;clear();rows.value=[];loaded.value=false;done.value=undefined;emit('lock')}
function showError(e:unknown){if(isLockedError(e))stopForLock();else error.value=errorMessageKey(e)}
function validList(data:unknown):data is Row[]{
 return Array.isArray(data)&&data.every(rowValid)&&new Set(data.map(r=>r.pendingId)).size===data.length
}
async function read(stamp:number){
 try{
  const list=await invoke<unknown>('r3_inbox_list',{token})
  if(!current(stamp))return
  if(!validList(list)){
   const hadControlled=!!(review.value||rejecting.value)
   clear();rows.value=[];loaded.value=false;error.value='r3InboxBad';if(hadControlled)restoreFocus();return
  }
  rows.value=list;loaded.value=true
  const open=review.value??rejecting.value
  if(open&&!list.some(r=>same(r,open))){clear();error.value='r3InboxExpired';restoreFocus()}
 }catch(e){
  if(!current(stamp))return
  if(isLockedError(e)){stopForLock();return}
  const hadControlled=!!(review.value||rejecting.value)
  clear();rows.value=[];loaded.value=false;if(hadControlled)restoreFocus()
  showError(e)
 }
}
async function refresh(){
 if(stale()||busy.value)return
 const stamp=++generation
 busy.value=true;error.value=''
 try{await read(stamp)}finally{if(current(stamp))busy.value=false}
}
function startReview(row:Row,event:MouseEvent){
 if(stale()||busy.value||!rows.value.some(r=>same(r,row)))return
 opener.value=event.currentTarget as HTMLElement
 ++generation;clear();error.value='';done.value=undefined
 const stamp=generation
 busy.value=true
 void (async()=>{
  try{
   const data=await invoke<unknown>('r3_inbox_review',{token,pendingId:row.pendingId})
   if(!current(stamp)){if(reviewValid(data,row))cancelTicket(data);return}
   if(!reviewValid(data,row)){error.value='r3InboxBad';return}
   // Re-read authorization before rendering the response. Never show a review
   // whose pending binding disappeared while the response was in flight.
   await read(stamp)
   if(!current(stamp)||!rows.value.some(r=>same(r,row))){cancelTicket(data);if(current(stamp)&&!error.value){error.value='r3InboxExpired';restoreFocus()}return}
   review.value=data
   void nextTick(()=>{if(current(stamp))heading.value?.focus()})
  }catch(e){if(current(stamp))showError(e)}
  finally{if(current(stamp))busy.value=false}
 })()
}
function cancel(){
 if(stale()||busy.value)return
 ++generation;clear();error.value='';restoreFocus()
}
function beginReject(row:Row,event:MouseEvent){
 if(stale()||busy.value||!rows.value.some(r=>same(r,row)))return
 ++generation;clear();error.value='';done.value=undefined
 opener.value=event.currentTarget as HTMLElement
 rejecting.value=row
 const stamp=generation
 void nextTick(()=>{if(current(stamp))heading.value?.focus()})
}
async function submit(action:'confirm'|'reject'){
 if(stale()||busy.value)return
 const accepted=review.value
 const row=action==='confirm'?accepted:rejecting.value
 if(!row||(action==='confirm'&&!checked.value)||!rows.value.some(r=>same(r,row)))return
 const stamp=++generation
 submitting.value=true
 busy.value=true;error.value='';done.value=undefined
 try{
  if(action==='confirm'){
   const receipt=await invoke<unknown>('r3_inbox_confirm',{token,pendingId:row.pendingId,ticket:accepted!.ticket})
   if(!current(stamp))return
   if(!isObject(receipt)||receipt.status!=='committed'||receipt.batchId!==row.batchId||receipt.digest!==row.digest){error.value='r3InboxChanged';return}
   done.value={key:'r3InboxSent',name:row.batchId}
  }else{
   await invoke('r3_inbox_reject',{token,pendingId:row.pendingId})
   if(!current(stamp))return
   done.value={key:'r3InboxRejected',name:row.batchId}
  }
 }catch(e){
  if(!current(stamp))return
  if(isLockedError(e)){stopForLock();return}
  error.value=['operation.conflict','record.revisionConflict','record.stateConflict'].includes(normalizeError(e).code)?'r3BatchConflict':'r3InboxChanged'
 }finally{
  if(current(stamp))submitting.value=false
  if(current(stamp)){
   clear();rows.value=[];loaded.value=false
   await read(stamp)
   if(current(stamp)){busy.value=false;restoreFocus()}
  }
 }
}
function onHidden(){
 if(!document.hidden)return
 ++generation;clear();rows.value=[];submitting.value=false;busy.value=false;loaded.value=false;done.value=undefined;error.value='';opener.value=undefined
}
onMounted(()=>{
 document.addEventListener('visibilitychange',onHidden)
 void refresh()
 timer=window.setInterval(()=>{
  if(stale()||busy.value||polling||!review.value&&!rejecting.value||document.hidden)return
  polling=true;void read(generation).finally(()=>polling=false)
 },2500)
})
onBeforeUnmount(()=>{document.removeEventListener('visibilitychange',onHidden);alive=false;++generation;clearInterval(timer);clear();rows.value=[];done.value=undefined})
</script>

<template>
 <section class="r3-inbox stack" data-test="r3-member-inbox" :aria-busy="busy">
  <div class="spread wrap">
   <div><h2 ref="heading" tabindex="-1">{{t('r3Inbox')}}</h2><p>{{t('r3InboxOwner',{name:member})}}</p></div>
   <button type="button" class="outline" data-test="r3-inbox-refresh" :disabled="busy" @click="refresh">{{t('reload')}}</button>
  </div>
  <p>{{t('r3OfflineCandidate')}}</p><p>{{t('r3InboxIntro')}}</p>
  <p v-if="error" role="alert">{{t(error)}}</p>
  <p v-if="done" role="status">{{t(done.key,{name:done.name})}}</p>
  <p v-if="busy" role="status">{{t(submitting?'r3AwaitReceipt':'r3InboxLoading')}}</p>
  <template v-if="review">
   <section class="r3-inbox-panel stack" data-test="r3-inbox-review">
    <h3>{{t('r3InboxReview')}}</h3><p>{{t('r3InboxProvenance')}}</p>
    <dl class="r3-inbox-meta">
     <div><dt>{{t('r3InboxBatch')}}</dt><dd>{{review.batchId}}</dd></div>
     <div><dt>{{t('r3InboxBinding')}}</dt><dd>{{review.bindingId}}</dd></div>
     <div><dt>{{t('r3InboxSource')}}</dt><dd><span v-if="review.sourceNamespace==='android.manual.weight'">{{t('r3ManualWeight')}} · </span>{{review.sourceNamespace}} · {{review.sourceInstance}}</dd></div>
     <div><dt>{{t('r3InboxMode')}}</dt><dd>{{t(review.mode==='self'?'r3InboxSelf':'r3InboxDelegate')}}</dd></div>
     <div><dt>{{t('r3InboxDigest')}}</dt><dd>{{review.digest}}</dd></div>
    </dl>
    <ImportRecordView v-for="(raw,i) in visibleEvents" :key="i" :raw="raw" :projection="review.projections[i]"/>
    <button v-if="visibleCount<review.eventCount" type="button" class="outline" @click="visibleCount+=10">{{t('r3InboxMore')}}</button>
    <label><input v-model="checked" type="checkbox" data-test="r3-inbox-checked" :disabled="busy||visibleCount<review.eventCount"/> {{t('r3InboxReviewed')}}</label>
    <div class="row wrap">
     <button type="button" class="primary" data-test="r3-inbox-confirm" :disabled="busy||!checked" @click="submit('confirm')">{{t('r3InboxConfirm')}}</button>
     <button type="button" class="outline" :disabled="busy" data-test="r3-inbox-cancel" @click="cancel">{{t('cancel')}}</button>
    </div>
   </section>
  </template>
  <section v-else-if="rejecting" class="r3-inbox-panel stack" data-test="r3-inbox-reject-review">
   <h3>{{t('r3InboxDecline')}}</h3><p>{{t('r3InboxDeclineBody')}}</p><b>{{rejecting.batchId}}</b>
   <div class="row wrap">
    <button type="button" class="outline" :disabled="busy" data-test="r3-inbox-reject-confirm" @click="submit('reject')">{{t('r3InboxDeclineConfirm')}}</button>
    <button type="button" class="link" :disabled="busy" data-test="r3-inbox-cancel" @click="cancel">{{t('cancel')}}</button>
   </div>
  </section>
  <template v-else>
   <p v-if="loaded&&!rows.length&&!busy">{{t('r3InboxEmpty')}}</p>
   <article v-for="row in rows" :key="row.pendingId" class="r3-inbox-panel stack" data-test="r3-inbox-row">
    <div class="spread wrap"><h3>{{t('r3InboxCandidate')}} · {{row.batchId}}</h3><p>{{t('r3InboxItems',{n:row.eventCount})}}</p></div>
    <p>{{t('r3InboxBinding')}} · {{row.bindingId}}</p>
    <div class="row wrap">
     <button type="button" class="outline" data-test="r3-inbox-open" :disabled="busy" @click="startReview(row,$event)">{{t('r3InboxReview')}}</button>
     <button type="button" class="link" data-test="r3-inbox-reject" :disabled="busy" @click="beginReject(row,$event)">{{t('r3InboxDecline')}}</button>
    </div>
   </article>
  </template>
 </section>
</template>

<style scoped>
.r3-inbox,.r3-inbox *{min-width:0;overflow-wrap:anywhere}
.r3-inbox p,.r3-inbox h2,.r3-inbox h3,.r3-inbox dl,.r3-inbox dd{margin:0}
.r3-inbox button{min-height:36px;height:auto;white-space:normal}
.r3-inbox-panel{display:grid;grid-template-columns:minmax(0,1fr);gap:12px;background:var(--sub);border-radius:20px;padding:12px}
.r3-inbox-meta{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,174px),1fr));gap:10px}
.r3-inbox-meta>div{background:var(--card);border-radius:10px;padding:9px}
.r3-inbox-meta dt{color:var(--muted)}
:global(#app .r3-inbox-panel .ir > header){min-height:0;padding:0}
</style>
