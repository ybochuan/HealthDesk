<script setup lang="ts">
import {computed,nextTick,onBeforeUnmount,ref,shallowRef} from 'vue'
import {useI18n} from 'vue-i18n'
import {invoke} from '@tauri-apps/api/core'
import {memberDisplayName} from './family-members'
import {errorMessageKey,isLockedError,normalizeError} from './errors'
import type {Family,Member} from './model'
import ImportRecordView from './ImportRecordView.vue'

type Group={groupId:string;slotId:string;slotLabel:string;claimedMode:string;eventCount:number}
type Preview={ticket:string;expiresInSeconds:number;groups:Group[]}
type Review={reviewTicket:string;groupId:string;slotId:string;slotLabel:string;claimedMode:string;memberId:string;memberName:string;memberLabel:string;memberRevision:number;
 batchId:string;sourceNamespace:string;sourceInstance:string;sourceChannel:string;groupDigest:string;wireDigest:string;submitterVerified:false;events:unknown[];projections:unknown[]}
type Receipt={groupId:string;slotId:string;memberId:string;receipt:{batchId:string;replayed:boolean;inserted:number;revised:number;unchanged:number}}
const props=defineProps<{family:Family;readGeneration:()=>number}>()
const emit=defineEmits<{lock:[];publishing:[active:boolean]}>()
const {t}=useI18n()
const token=props.family.token,accountId=props.family.accountId,epoch=props.readGeneration()
let alive=true,timer:ReturnType<typeof setTimeout>|undefined,expired=false
const current=()=>alive&&props.readGeneration()===epoch&&props.family.accountId===accountId&&props.family.token===token
const active=computed(()=>props.family.members.filter(m=>m.state==='active'&&m.profileAvailable===true))
const file=shallowRef<File>(),preview=shallowRef<Preview>(),review=shallowRef<Review>(),receipts=shallowRef<Receipt[]>([])
const heading=ref<HTMLElement>(),fileInput=ref<HTMLInputElement>(),confirmed=ref(false),busy=ref(false),saving=ref(false),error=ref(''),note=ref('')
const selected=ref<Record<string,string>>(Object.create(null))
const rejected=ref<Record<string,string>>(Object.create(null))
const completed=computed(()=>new Set(receipts.value.map(r=>r.groupId)))
const lockedSlots=computed(()=>new Set(receipts.value.map(r=>r.slotId)))
const release=(ticket:string)=>{if(ticket)void invoke('cancel_ingest_package',{token,ticket}).catch(()=>{})}
function resetReview(){review.value=undefined;confirmed.value=false}
function clear(preserveReceipts=false){
 clearTimeout(timer);expired=false
 const ticket=preview.value?.ticket
 preview.value=undefined;resetReview();selected.value=Object.create(null);rejected.value=Object.create(null);file.value=undefined
 if(fileInput.value)fileInput.value.value=''
 if(!preserveReceipts)receipts.value=[]
 if(ticket)release(ticket)
}
onBeforeUnmount(()=>{alive=false;clear();if(saving.value)emit('publishing',false)})
function focus(){void nextTick(()=>heading.value?.focus())}
function failed(e:unknown){
 if(!current())return
 if(isLockedError(e)){clear();emit('lock');return}
 error.value=errorMessageKey(e)
}
async function run(work:()=>Promise<void>){
 if(!current()||busy.value)return
 busy.value=true;error.value=note.value=''
 try{await work()}catch(e){failed(e)}finally{if(current())busy.value=false}
}
function cancel(){
 if(busy.value)return
 clear(true);note.value='ofiCancelled';error.value='';focus()
}
function picked(event:Event){
 const input=event.target as HTMLInputElement, next=input.files?.[0]
 error.value=''
 if(next&&(!/\.(hdi|json)$/i.test(next.name)||!next.size||next.size>8*1024*1024)){
  file.value=undefined;input.value='';error.value='ofiFileInvalid';return
 }
 file.value=next
}
function previewFile(){
 const input=file.value;if(!input||!active.value.length)return
 void run(async()=>{
  const bytes=new Uint8Array(await input.arrayBuffer())
  if(!current()){bytes.fill(0);return}
  try{
   const loaded=await invoke<Preview>('ingest_package_preview',bytes,{headers:{'x-healthdesk-token':token}})
   if(!current()){release(loaded.ticket);return}
   receipts.value=[];selected.value=Object.create(null);preview.value=loaded;file.value=undefined
   timer=setTimeout(()=>{if(!current()||preview.value?.ticket!==loaded.ticket)return
    if(saving.value){expired=true;resetReview();return}
    clear(true);error.value='ofiExpired'
   },Math.max(0,Math.min(300,loaded.expiresInSeconds))*1000)
   focus()
  }finally{bytes.fill(0)}
 })
}
function decline(){
 const pkg=preview.value,r=review.value
 if(busy.value||!pkg||!r)return
 resetReview();focus()
 void run(()=>invoke<void>('cancel_ingest_review',{token,ticket:pkg.ticket,reviewTicket:r.reviewTicket}))
}
const targetConflict=(code:string)=>['import.targetConflict','record.revisionConflict','record.stateConflict','operation.conflict'].includes(code)
function memberFor(id:string){return active.value.find(m=>m.id===id)}
function prepare(group:Group){
 const ticket=preview.value?.ticket, member=memberFor(selected.value[group.slotId]??'')
 if(!ticket||!member||completed.value.has(group.groupId))return
 resetReview()
 void run(async()=>{
  delete rejected.value[group.groupId]
  let p:Review
  try{p=await invoke<Review>('ingest_group_prepare',{token,ticket,groupId:group.groupId,memberId:member.id,expectedRevision:member.revision})}
  catch(e){
   if(!current()||preview.value?.ticket!==ticket)return
   const code=normalizeError(e).code
   if(targetConflict(code)){rejected.value[group.groupId]=errorMessageKey(e);return}
   if(code==='import.reviewExpired'){clear(true);error.value='ofiExpired';return}
   throw e
  }
  if(!current()||preview.value?.ticket!==ticket)return
  const fresh=memberFor(p.memberId)
  if(!fresh||p.memberId!==member.id||p.memberRevision!==member.revision||p.memberRevision!==fresh.revision||p.memberName!==fresh.name||
     p.memberLabel!==fresh.label||p.groupId!==group.groupId||p.slotId!==group.slotId||p.slotLabel!==group.slotLabel||p.claimedMode!==group.claimedMode||p.events.length!==group.eventCount||
     p.projections.length!==p.events.length||p.submitterVerified!==false||
     !p.reviewTicket||![p.groupDigest,p.wireDigest].every(v=>/^[0-9a-f]{64}$/.test(v))){
   error.value='ofiScopeChanged';return
  }
  review.value=p;focus()
 })
}
function modeLabel(mode:string){return t(mode==='self'?'ofiClaimedSelf':mode==='delegate'?'ofiClaimedDelegate':'ofiClaimedOther')}
function renderName(id:string){
 const m:Member|undefined=memberFor(id)
 return m?memberDisplayName(m):'—'
}
function commit(){
 const pkg=preview.value,r=review.value
 if(!pkg||!r||!confirmed.value||busy.value||completed.value.has(r.groupId))return
 const member=memberFor(r.memberId)
 if(member?.revision!==r.memberRevision||member.name!==r.memberName||member.label!==r.memberLabel){resetReview();error.value='ofiScopeChanged';return}
 void run(async()=>{
  saving.value=true;emit('publishing',true)
  try{
   const result=await invoke<Receipt>('ingest_group_commit',{token,ticket:pkg.ticket,reviewTicket:r.reviewTicket})
   if(!current()||preview.value?.ticket!==pkg.ticket)return
   if(result.groupId!==r.groupId||result.slotId!==r.slotId||result.memberId!==r.memberId||result.receipt.batchId!==r.batchId){
    clear(true);error.value='ofiUnknown';return
   }
   receipts.value=[...receipts.value,result];resetReview()
   note.value=result.receipt.replayed?'ofiReplay':'ofiImported'
   if(expired||receipts.value.length===pkg.groups.length)clear(true)
   focus()
  }catch(e){
   if(!current())return
   const code=normalizeError(e).code
   resetReview()
   if(isLockedError(e)){failed(e);return}
   if(targetConflict(code)){
    rejected.value[r.groupId]=errorMessageKey(e)
    focus()
    return
   }
   clear(true)
   error.value=code==='import.reviewExpired'?'ofiExpired':code==='app.unexpected'||code==='storage.failed'?'ofiUnknown':errorMessageKey(e)
  }finally{
   if(current()){saving.value=false;emit('publishing',false)}
  }
 })
}
</script>
<template>
 <section class="stack ofi" data-test="offline-family-import">
  <header><h2 tabindex="-1" ref="heading">{{t(review?'ofiReview':'offlineFamilyImport')}}</h2><p>{{t('ofiIntro')}}</p><small>{{t('ofiPlainFile')}}</small></header>
  <p v-if="error" role="alert">{{t(error)}}</p><p v-if="note" role="status">{{t(note)}}</p>
  <p v-if="saving" role="status">{{t('ofiWorking')}}</p>
  <section v-if="receipts.length" class="card stack" data-test="ofi-receipts" :aria-label="t('ofiPrevious')">
   <div v-for="r in receipts" :key="r.groupId">
    <strong>{{r.slotId}} · {{renderName(r.memberId)}} · {{r.receipt.batchId}}</strong>
    <p>{{t(r.receipt.replayed?'ofiPriorReceipt':'ofiReceipt',r.receipt)}}</p><p v-if="r.receipt.replayed">{{t('ofiReplay')}}</p>
   </div>
  </section>
  <template v-if="!preview">
   <form v-if="active.length" class="card stack" @submit.prevent="previewFile">
    <label class="field">{{t('ofiFile')}}<input type="file" ref="fileInput" accept=".hdi,.json,application/json" @change="picked" :disabled="busy" data-test="ofi-file"/></label>
    <button type="submit" class="primary" data-test="ofi-preview" :disabled="busy||!file">{{t('ofiPreview')}}</button>
   </form>
   <p v-else>{{t('ofiBlocked')}}</p>
  </template>
  <template v-else>
   <p>{{t('ofiScopeWarning')}}</p>
   <form v-if="review" class="stack card" @submit.prevent="commit" data-test="ofi-review">
    <h3>{{t('ofiTo',{name:renderName(review.memberId)})}}</h3>
    <dl class="ofi-meta">
     <div><dt>{{t('ofiSlot')}}</dt><dd>{{review.slotLabel}} · {{modeLabel(review.claimedMode)}}</dd></div>
     <div><dt>{{t('ofiUnverified')}}</dt><dd>{{review.sourceNamespace}} / {{review.sourceInstance}} / {{review.sourceChannel}}</dd></div>
     <div><dt>{{t('ofiBatch')}}</dt><dd>{{review.batchId}}</dd></div>
    </dl>
    <section v-for="(event,i) in review.events" :key="i" class="ofi-record"><ImportRecordView :raw="event" :projection="review.projections[i]"/></section>
    <details class="ofi-technical" data-test="ofi-technical">
     <summary>{{t('ofiTechnical')}}</summary>
     <dl class="ofi-meta">
      <div><dt>{{t('ofiSlot')}}</dt><dd><code>{{review.slotId}}</code></dd></div>
      <div><dt>{{t('ofiDigest')}}</dt><dd><code>{{review.groupDigest}}</code></dd></div>
      <div><dt>{{t('ofiWireDigest')}}</dt><dd><code>{{review.wireDigest}}</code></dd></div>
     </dl>
    </details>
    <label><input type="checkbox" v-model="confirmed" :disabled="busy" data-test="ofi-confirm"/> {{t('ofiConfirm')}}</label>
    <div class="row wrap">
     <button type="submit" class="primary" :disabled="!confirmed||busy" data-test="ofi-commit">{{t('ofiCommit')}}</button>
     <button type="button" :disabled="busy" @click="decline" data-test="ofi-back-to-groups">{{t('lotBack')}}</button>
    </div>
   </form>
   <template v-else>
    <article v-for="(g,index) in preview.groups" class="card stack" :key="g.groupId" data-test="ofi-group">
     <h3>{{g.slotLabel}} · {{t('ofiSequence',{n:index+1})}}</h3><p v-if="rejected[g.groupId]" role="alert">{{t(rejected[g.groupId])}}</p><small>{{g.slotId}}</small><small>{{t('ofiClaimedMode')}}: {{modeLabel(g.claimedMode)}}</small><small>{{t('ofiRows',{n:g.eventCount})}}</small>
     <template v-if="!completed.has(g.groupId)">
      <label class="field">{{t('ofiTarget')}}<select :value="selected[g.slotId]??''" @change="selected[g.slotId]=($event.target as HTMLSelectElement).value" :disabled="busy||lockedSlots.has(g.slotId)" data-test="ofi-member">
       <option value="">{{t('ofiChoose')}}</option><option v-for="m in active" :key="m.id" :value="m.id">{{memberDisplayName(m)}}</option>
      </select></label>
      <small v-if="lockedSlots.has(g.slotId)">{{t('ofiFixedTarget')}}</small>
      <button type="button" :disabled="!selected[g.slotId]||busy" data-test="ofi-prepare" @click="prepare(g)">{{t('ofiReview')}}</button>
     </template>
    </article>
   </template>
   <button type="button" class="link" :disabled="busy" data-test="ofi-cancel" @click="cancel">{{t('cancel')}}</button>
  </template>
 </section>
</template>
<style scoped>
.ofi,.ofi>*{min-width:0;overflow-wrap:anywhere}
.ofi h2,.ofi h3,.ofi p,.ofi dd{margin:0}
.ofi .card{padding:clamp(12px,2vw,20px)}
.ofi .field,.ofi .field>*{width:100%;min-width:0}
.ofi button{min-height:36px;height:auto;white-space:normal}
.ofi-meta{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(140px,100%),1fr));gap:6px 12px;margin:0}
.ofi-meta>*{min-width:0}
.ofi-meta dt{color:var(--muted);font-size:.875em}
.ofi-record{min-width:0;padding-top:8px;border-top:1px solid var(--edge)}
.ofi-technical summary{cursor:pointer;color:var(--main);width:fit-content}
.ofi-technical .ofi-meta{grid-template-columns:minmax(0,1fr);margin-top:6px}
.ofi-technical code{overflow-wrap:anywhere;user-select:all}
</style>
