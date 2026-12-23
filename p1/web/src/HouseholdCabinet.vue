<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref, shallowRef, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { invoke } from '@tauri-apps/api/core'
import DoseSharing from './DoseSharing.vue'
import { localDate } from './model'
import {parseLinkBook,visiblePairs,pairState,type LinkBook} from './cabinet-links'
import { errorMessageKey, isLockedError, normalizeError } from './errors'
import { expiryBand,filterCabinet,type CabinetAction,type CabinetBook,type CabinetEntry,type Change,type Filters } from './household-cabinet'
import type { Lot,Movement } from './cabinet'
import CabinetEditor from './CabinetEditor.vue'
import CabinetLot from './CabinetLot.vue'

const props=defineProps<{token:string;readGeneration:()=>number;memberScope?:boolean;targetLot?:string}>()
const emit=defineEmits<{lock:[];'open-dose':[id:string];publishing:[active:boolean]}>()
const {t,locale}=useI18n()
const token=props.token,epoch=props.readGeneration()
let alive=true
const current=()=>alive&&token===props.token&&epoch===props.readGeneration()
const memberLinks=shallowRef<LinkBook|null>(null)
const doseIndex=computed(()=>{
 const index=new Map<string,Array<{id:string;label:string}>>(),b=memberLinks.value
 if(!b||!props.memberScope)return index
 const doses=new Map(b.doses.map(d=>[d.id,d]))
 for(const p of visiblePairs(b)){const xs=index.get(p.lotId)??[];xs.push(doses.get(p.doseId)!);index.set(p.lotId,xs)}
 return index
})
let linkRequest=0,initialFocus=true
async function refreshLinks(){
 memberLinks.value=null
 if(props.memberScope!==true||!current())return
 const serial=++linkRequest
 try{
  const raw=await invoke<unknown>('cabinet_links',{token})
  if(current()&&serial===linkRequest)memberLinks.value=parseLinkBook(raw)
 }catch(e){if(current()&&serial===linkRequest)fail(e)} // Never fall back to a stale member projection.
}
async function followDose(lotId:string,doseId:string){
 await refreshLinks()
 if(current()&&props.memberScope&&pairState(memberLinks.value,doseId,lotId)?.linked)emit('open-dose',doseId)
}
const book=shallowRef<CabinetBook>({items:[]}),loaded=ref(false),busy=ref(false),error=ref(''),message=ref(''),messageValue=ref('')
const heading=ref<HTMLElement>(),opener=shallowRef<HTMLElement>(),file=shallowRef<File>()
const backups=ref<string[]>([]),backupId=ref(''),pass=ref(''),repeat=ref('')
const action=ref<CabinetAction|'export'|'backup'|'restoreBackup'>()
const selected=shallowRef<CabinetEntry>(),latest=shallowRef<CabinetEntry>(),conflict=ref(false)
const reason=ref(''),target=ref(''),history=ref(false),files=ref<string[]>([]),confirmed=ref(false)
const pending=shallowRef<{change:Change;data?:string}>(),unknown=ref(false),publishing=ref(false)
// Unknown write acknowledgements keep the exact operation until retry or explicit
// dismissal into a fresh read. Ordinary navigation must not discard that state.
watch(()=>publishing.value||unknown.value,active=>{if(current())emit('publishing',active)},{flush:'sync'})
const today=ref(localDate(new Date()))
const timer=setInterval(()=>{today.value=localDate(new Date())},60000)
const filters=ref<Filters>({search:'',category:'',location:'',owner:'',expiry:'',voided:false,sort:'expiryAsc'})
const rows=computed(()=>filterCabinet(book.value.items,filters.value,today.value))
const activeRows=computed(()=>book.value.items.filter(r=>!r.voided))
const soon=computed(()=>activeRows.value.filter(r=>expiryBand(r.lot.expires,today.value)==='soon').length)
const expired=computed(()=>activeRows.value.filter(r=>expiryBand(r.lot.expires,today.value)==='expired').length)
const options=(k:'owner'|'location')=>[...new Set(book.value.items.map(r=>r.lot[k]))].sort((a,b)=>a.localeCompare(b))
const preview=ref<{owner:string;url:string}|null>(null)
const clearPreview=()=>{if(preview.value)URL.revokeObjectURL(preview.value.url);preview.value=null}
onBeforeUnmount(()=>{alive=false;++linkRequest;memberLinks.value=null;clearInterval(timer);clearPreview();pass.value=repeat.value='';pending.value=undefined;file.value=undefined})
function fail(e:unknown){
 if(!current())return
 if(isLockedError(e)){emit('lock');return}
 error.value=errorMessageKey(e)
}
async function run(fn:()=>Promise<void>){
 if(!current()||busy.value)return
 busy.value=true;error.value=message.value=''
 try{await fn()}catch(e){fail(e)}finally{if(current())busy.value=false}
}
async function publish(fn:()=>Promise<void>){
 if(!current()||busy.value)return
 publishing.value=true
 try{await run(fn)}finally{if(current())publishing.value=false}
}
async function refresh(){
 clearPreview()
 const b=await invoke<CabinetBook>('read_household_cabinet',{token})
 if(!current())return
 book.value=b;loaded.value=true
 if(initialFocus){initialFocus=false;const target=props.targetLot
  if(target&&b.items.some(r=>r.id===target&&!r.voided))void nextTick(()=>{if(current())document.getElementById('hh-lot-'+target)?.focus()})
 }
 await refreshLinks()
}
void run(refresh)
function clearDraft(){
 clearPreview();latest.value=selected.value=undefined;pending.value=file.value=undefined
 conflict.value=unknown.value=history.value=confirmed.value=false;files.value=[]
 reason.value=target.value=pass.value=repeat.value=backupId.value='';backups.value=[]
}
function open(op:typeof action.value,row?:CabinetEntry,targetId='',el?:HTMLElement){
 if(busy.value)return
 opener.value=el??(document.activeElement instanceof HTMLElement?document.activeElement:undefined)
 clearDraft();action.value=op;selected.value=row;target.value=targetId;error.value=message.value=''
 void nextTick(()=>heading.value?.focus())
 if(op==='restoreBackup')void run(loadBackups)
}
async function loadBackups(){
 const ids=await invoke<string[]>('list_household_cabinet_backups',{token})
 if(current()){backups.value=ids;if(!ids.includes(backupId.value))backupId.value=ids[0]??'';confirmed.value=false}
}
function close(){
 clearDraft();action.value=undefined;error.value=message.value=''
 void nextTick(()=>{if(opener.value?.isConnected)opener.value.focus();else heading.value?.focus()})
}
function cancel(){
 if(!unknown.value){close();return}
 // An unacknowledged write may already exist. Dismiss the draft only into a
 // freshly read inventory, never into the old balance from before the attempt.
 void publish(async()=>{close();loaded.value=false;book.value={items:[]};await refresh()})
}
function status(key:string,value=''){message.value=key;messageValue.value=value}
const id=()=>crypto.randomUUID().replaceAll('-','')
function readImage(row:CabinetEntry,fileId:string){
 if(row.voided||!row.files.some(f=>f.id===fileId))return
 void run(async()=>{
  clearPreview()
  const raw=await invoke<ArrayBuffer|number[]>('household_cabinet_original',{token,owner:row.id,file:fileId})
  if(!current())return
  const bytes=new Uint8Array(raw)
  const url=URL.createObjectURL(new Blob([bytes],{type:bytes[0]===255?'image/jpeg':'image/png'}))
  preview.value={owner:row.id,url}
 })
}
function encode(bytes:Uint8Array){let raw='';for(let i=0;i<bytes.length;i+=8192)raw+=String.fromCharCode(...bytes.subarray(i,i+8192));return btoa(raw)}
async function inspectConflict(){
 latest.value=undefined
 await refresh()
 if(!current())return
 latest.value=book.value.items.find(r=>r.id===selected.value?.id)
 error.value='hhConflict'
}
const exportHistory=computed(()=>selected.value?.history.filter(h=>h.edit.action!=='attach'&&h.edit.action!=='detach')??[])
const mayRebase=computed(()=>!!latest.value&&(action.value==='restore'?latest.value.voided:!latest.value.voided)
 &&(action.value!=='detach'||latest.value.files.some(f=>f.id===target.value)))
function rebase(){
 if(!mayRebase.value)return
 selected.value=latest.value
 conflict.value=false;pending.value=undefined;latest.value=undefined;confirmed.value=false;error.value=''
}
async function deliver(){
 const payload=pending.value
 if(!payload)return
 try{
  const data=await invoke<CabinetBook>('save_household_cabinet',{token,...payload})
  if(!current())return
  book.value=data;filters.value.voided=payload.change.action==='void';close();status('success');await refreshLinks()
 }catch(e){
  if(!current())return
  if(isLockedError(e)){fail(e);return}
  const code=normalizeError(e).code
  if(code==='record.revisionConflict'||code==='record.stateConflict'){
   pending.value=undefined;unknown.value=false
   if(selected.value){conflict.value=true;await inspectConflict()}
   else{await refresh();if(current())error.value='lotConflict'}
  }else if(code==='app.unexpected'||code==='storage.failed'){
   unknown.value=true;error.value='hhReceiptUnknown'
  }else{pending.value=undefined;unknown.value=false;fail(e)}
 }
}
function save(lot?:Lot,movement?:Movement,why=reason.value){
 const a=action.value,r=selected.value
 if(!a||['export','backup','restoreBackup'].includes(a)||conflict.value||unknown.value)return
 if(a!=='create'&&!why.trim()){error.value='psReason';return}
 void publish(async()=>{
  let data:string|undefined,name:string|undefined
  if(a==='attach'){
   const input=file.value
   if(!confirmed.value||!input||!input.size||input.size>1048576){error.value='errPrivateFileInvalid';return}
   data=encode(new Uint8Array(await input.arrayBuffer()));if(!current())return;name=input.name
  }
  pending.value={change:{action:a as CabinetAction,operation:id(),id:r?.id??id(),expected:r?.history.length??0,reason:why,
   ...(lot?{lot}:{}),...(movement?{movement}:{}),...(a==='detach'?{target:target.value}:{}),...(name?{name}:{})},...(data?{data}:{})}
  await deliver()
 })
}
function exportLot(){
 const r=selected.value
 if(!r||!confirmed.value||r.voided)return
 void publish(async()=>{
  try{
   const name=await invoke<string>('export_household_cabinet',{token,scope:{id:r.id,version:r.history.length,history:history.value,files:[...files.value]}})
   if(current()){close();status('pvExported',name)}
  }catch(e){
   if(!current())return
   if(!['record.revisionConflict','record.stateConflict'].includes(normalizeError(e).code))throw e
   // Old consent and file IDs cannot carry over to a new export snapshot.
   close()
   await refresh()
   if(!current())return
   const fresh=book.value.items.find(x=>x.id===r.id&&!x.voided)
   if(fresh){action.value='export';selected.value=fresh;void nextTick(()=>heading.value?.focus())}
   error.value='hhExportChanged'
  }
 })
}
function backup(){
 const restore=action.value==='restoreBackup'
 if(!pass.value||(!restore&&([...pass.value.trim()].length<10||pass.value!==repeat.value))
  ||(restore&&(!confirmed.value||book.value.items.length||!backupId.value))){error.value='hhBackupCheck';return}
 void publish(async()=>{
  if(restore){
   const b=await invoke<CabinetBook>('restore_household_cabinet',{token,id:backupId.value,pass:pass.value})
   if(current()){book.value=b;close();status('hhRestored');await refreshLinks()}
  }else{
   const name=await invoke<string>('backup_household_cabinet',{token,pass:pass.value})
   if(current()){close();status('hhBackedUp',name)}
  }
 })
}
function folder(kind:'backups'|'exports'){void run(()=>invoke('open_household_cabinet_folder',{token,kind}))}
</script>
<template>
 <section class="hc stack" data-test="household-cabinet">
  <div class="spread wrap"><div><h2 ref="heading" tabindex="-1">{{t('hhTitle')}}</h2><p>{{t('hhIntro')}}</p></div>
   <button v-if="action" type="button" class="outline" :disabled="busy" @click="cancel">{{t('cancel')}}</button>
   <button v-else type="button" class="primary" data-test="lot-create" :disabled="!loaded||busy" @click="open('create')">{{t('lotCreate')}}</button></div>
  <p v-if="error" role="alert">{{t(error)}}</p><p v-if="message" role="status">{{t(message,{name:messageValue})}}</p>
  <div v-if="unknown" class="panel"><button type="button" data-test="hh-retry" :disabled="busy" @click="publish(deliver)">{{t('hhRetryReceipt')}}</button></div>
  <div v-if="conflict" class="panel stack" data-test="hh-conflict">
   <strong>{{t('hhLatest')}}</strong><CabinetLot v-if="latest" :lot="latest.lot"/>
   <div class="row wrap"><button type="button" :disabled="busy" @click="run(inspectConflict)">{{t('reload')}}</button>
    <button type="button" data-test="hh-rebase" :disabled="busy||!mayRebase" @click="rebase">{{t('hhRebase')}}</button></div>
  </div>
  <CabinetEditor v-if="action==='create'||action==='edit'||action==='stock'" :lot="selected?.lot" :stock="action==='stock'" :busy="busy||conflict||unknown" @cancel="cancel" @save="save"/>
  <form v-else-if="action==='backup'||action==='restoreBackup'" class="panel stack" @submit.prevent="backup">
   <h3>{{t(action==='backup'?'hhBackup':'hhRestoreBackup')}}</h3><p>{{t('hhBackupScope')}}</p>
   <template v-if="action==='restoreBackup'">
    <p>{{t('hhTransfer')}}</p><p v-if="book.items.length">{{t('hhNonEmpty')}}</p>
    <div class="row wrap"><button type="button" :disabled="busy" @click="folder('backups')">{{t('hhBackupFolder')}}</button><button type="button" :disabled="busy" @click="run(loadBackups)">{{t('reload')}}</button></div>
    <label class="field">{{t('archive')}}<select v-model="backupId" required data-test="hh-backup-id" @change="confirmed=false"><option v-for="bid in backups" :key="bid" :value="bid">{{bid}}</option></select></label>
    <small v-if="!busy&&!backups.length">{{t('hhNoBackups')}}</small>
   </template>
   <label class="field">{{t('passBackup')}}<input v-model="pass" type="password" autocomplete="new-password" required maxlength="512" data-test="hh-pass"/></label>
   <label v-if="action==='backup'" class="field">{{t('confirmPass')}}<input v-model="repeat" required type="password" autocomplete="new-password" maxlength="512" data-test="hh-pass-again"/></label>
   <label v-else><input v-model="confirmed" type="checkbox"/> {{t('hhRestoreConsent')}}</label>
   <button class="primary" data-test="hh-copy-submit" :disabled="busy||(action==='restoreBackup'&&(!confirmed||!!book.items.length||!backupId))">{{t(action==='backup'?'hhBackup':'hhRestoreBackup')}}</button>
  </form>
  <form v-else-if="action&&selected" class="panel stack" @submit.prevent="action==='export'?exportLot():save()">
   <h3>{{t(action==='export'?'pvExport':'psAction_'+action)}}</h3><CabinetLot :lot="selected.lot"/>
   <template v-if="action==='export'">
    <p>{{t('hhExportScope')}}</p>
    <label><input v-model="history" type="checkbox" @change="confirmed=false"/> {{t('hhBusinessHistory')}} · {{exportHistory.length}}</label>
    <label v-for="f in selected.files" :key="f.id"><input v-model="files" type="checkbox" :value="f.id" @change="confirmed=false"/> {{f.name}}</label>
    <small v-if="history||files.length">{{t('hhExportMetadata')}}</small>
    <small>{{t('hhExportCounts',{n:files.length,h:history?exportHistory.length:0})}}</small>
    <details v-if="history"><summary>{{t('hhBusinessHistory')}}</summary>
     <div v-for="h in exportHistory" :key="h.edit.operation" class="line">
      <strong>{{t('psAction_'+h.edit.action)}}</strong> · {{new Date(h.at).toLocaleString(locale==='zh'?'zh-CN':'en')}}
      <p>{{t('hhActor')}} · {{h.actor.principalId.slice(0,8)}} · {{h.actor.memberContextId?t('hhContext',{name:h.actor.memberContextName??'—'}):t('hhMenu')}}</p>
      <p>{{h.before}} → {{h.after}} {{selected.lot.unit}} · {{t('lotDiff')}}: {{h.delta}}</p><p v-if="h.edit.reason">{{h.edit.reason}}</p>
      <p v-if="h.edit.movement">{{h.edit.movement.date}} · {{t('lot_'+h.edit.movement.direction)}} · {{h.edit.movement.amount}} {{selected.lot.unit}}</p>
      <CabinetLot v-if="h.edit.lot" :lot="h.edit.lot"/>
     </div>
    </details>
    <label><input v-model="confirmed" type="checkbox" data-test="hh-confirm"/> {{t('hhPlainConsent')}}</label>
   </template>
   <template v-else>
    <label v-if="action==='attach'" class="field">{{t('lotImage')}}<input required type="file" data-test="hh-file" accept="image/png,image/jpeg" @change="file=($event.target as HTMLInputElement).files?.[0];confirmed=false"/>{{t('lotImageHint')}}</label>
    <label v-if="action==='attach'"><input v-model="confirmed" type="checkbox" data-test="hh-confirm"/> {{t('hhShareConsent')}}</label>
    <span v-if="action==='detach'">{{selected.files.find(f=>f.id===target)?.name}} · {{t('psKeepHistory')}}</span>
    <label class="field">{{t('psReason')}}<input required v-model="reason" maxlength="120" data-test="hh-reason"/></label>
   </template>
   <button class="primary" data-test="hh-apply" :disabled="busy||conflict||unknown||((action==='export'||action==='attach')&&!confirmed)">{{t(action==='export'?'pvPublish':'psApply')}}</button>
  </form>
  <template v-else-if="!action">
   <DoseSharing v-if="loaded" :token="token" :read-generation="props.readGeneration" @lock="emit('lock')"/>
   <div class="row wrap">
    <button type="button" class="outline" :disabled="busy" @click="run(refresh)">{{t('reload')}}</button>
    <button type="button" class="outline" :disabled="busy||!loaded" data-test="hh-backup" @click="open('backup')">{{t('hhBackup')}}</button>
    <button type="button" class="outline" :disabled="busy||!loaded" data-test="hh-restore" @click="open('restoreBackup')">{{t('hhRestoreBackup')}}</button>
    <button type="button" class="link" :disabled="busy" @click="folder('backups')">{{t('hhBackupFolder')}}</button>
    <button type="button" class="link" :disabled="busy" @click="folder('exports')">{{t('hhExportFolder')}}</button>
   </div>
   <section v-if="loaded" class="panel stack">
    <div class="spread wrap"><strong>{{t('hhInventory')}}</strong><small>{{t('hhSummary',{n:activeRows.length,soon,expired})}}</small></div>
    <div class="filters">
     <label class="field">{{t('hhSearch')}}<input v-model="filters.search" type="search" data-test="hh-search"/></label>
     <label class="field">{{t('lotCategory')}}<select v-model="filters.category"><option value="">{{t('hhAll')}}</option><option value="medicine">{{t('lot_medicine')}}</option><option value="supplement">{{t('lot_supplement')}}</option></select></label>
     <label v-for="k in (['location','owner'] as const)" :key="k" class="field">{{t(k==='owner'?'lotOwner':'lotLocation')}}<select v-model="filters[k]"><option value="">{{t('hhAll')}}</option><option v-for="v in options(k)" :value="v" :key="v">{{v}}</option></select></label>
     <label class="field">{{t('lotExpiry')}}<select v-model="filters.expiry"><option value="">{{t('hhAll')}}</option><option value="expired">{{t('lotExpired')}}</option><option value="soon">{{t('hhSoon')}}</option><option value="later">{{t('hhLater')}}</option></select></label>
     <label class="field">{{t('hhSort')}}<select v-model="filters.sort"><option value="expiryAsc">{{t('hhAsc')}}</option><option value="expiryDesc">{{t('hhDesc')}}</option><option value="name">{{t('lotName')}}</option></select></label>
    </div>
    <label><input type="checkbox" v-model="filters.voided" data-test="hh-voided"/> {{t('hhOnlyVoided')}}</label>
   </section>
   <p v-if="loaded&&!rows.length&&!busy">{{t('mrEmpty')}}</p>
   <article v-for="r in rows" :key="r.id" :id="'hh-lot-'+r.id" tabindex="-1" class="panel stack" data-test="hh-row">
    <strong v-if="r.voided">{{t('psVoided')}}</strong><CabinetLot :lot="r.lot"/>
    <div class="row wrap">
     <button v-if="r.voided" type="button" :disabled="busy" @click="open('restore',r)">{{t('psAction_restore')}}</button>
     <template v-else>
      <button type="button" :disabled="busy" data-test="lot-stock" @click="open('stock',r)">{{t('psAction_stock')}}</button>
      <button type="button" :disabled="busy" @click="open('edit',r)">{{t('lotEdit')}}</button>
      <button type="button" :disabled="busy" @click="open('attach',r)">{{t('lotAttach')}}</button>
      <button type="button" :disabled="busy" data-test="hh-export" @click="open('export',r)">{{t('pvExport')}}</button>
      <button type="button" :disabled="busy" data-test="hh-void" @click="open('void',r)">{{t('psAction_void')}}</button>
     </template>
    </div>
    <div v-if="memberScope&&!r.voided&&doseIndex.has(r.id)" class="stack" data-test="lot-current-doses"><h3>{{t('cabLinkFromCurrent')}}</h3>
     <button v-for="d in doseIndex.get(r.id)" :key="d.id" class="link" data-test="lot-open-dose" :disabled="busy" @click="run(()=>followDose(r.id,d.id))">{{d.label}}</button>
    </div>
    <div v-for="f in r.files" :key="f.id" class="row wrap">
     <span v-if="r.voided">{{f.name}}</span>
     <template v-else><button class="link" :disabled="busy" data-test="hh-preview" @click="readImage(r,f.id)">{{t('pvPreview')}} · {{f.name}}</button>
      <button class="link" :disabled="busy" @click="open('detach',r,f.id)">{{t('psAction_detach')}}</button></template>
    </div>
    <div v-if="preview?.owner===r.id&&!r.voided" class="stack"><img :src="preview.url" :alt="t('pvPreview')"/><button @click="clearPreview">{{t('pvClearPreview')}}</button></div>
    <details><summary>{{t('lotHistory')}} · {{r.history.length}}</summary>
     <section v-for="h in r.history" :key="h.edit.operation" class="line">
      <strong>{{t('psAction_'+h.edit.action)}}</strong> · {{new Date(h.at).toLocaleString(locale==='zh'?'zh-CN':'en')}}
      <p>{{t('hhActor')}} · {{h.actor.principalId.slice(0,8)}} · {{h.actor.memberContextId?t('hhContext',{name:h.actor.memberContextName??'—'}):t('hhMenu')}}</p>
      <p v-if="h.edit.movement">{{h.edit.movement.date}} · {{t('lot_'+h.edit.movement.direction)}} · {{h.edit.movement.amount}} {{r.lot.unit}}</p>
      <p>{{t('lotBalance')}}: {{h.before}} → {{h.after}} {{r.lot.unit}} · {{t('lotDiff')}}: {{h.delta}} {{r.lot.unit}}</p>
      <p v-if="h.edit.reason">{{t('psReason')}} · {{h.edit.reason}}</p><p v-if="h.edit.name">{{h.edit.name}}</p>
      <CabinetLot v-if="h.edit.lot" :lot="h.edit.lot"/>
     </section>
    </details>
   </article>
  </template>
 </section>
</template>
<style scoped>
.hc,.hc>*{min-width:0;overflow-wrap:anywhere}.hc .panel{background:var(--sub);border-radius:20px;padding:clamp(10px,1.4vw,16px);min-width:0}.hc .filters{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(170px,100%),1fr));gap:10px}.hc .field,.hc .field>*{width:100%;min-width:0}.hc h2,.hc h3,.hc p{margin:0}.hc h2:focus{outline:none}.hc small,.hc h2+p{color:var(--muted)}.hc img{object-fit:contain;max-width:100%;max-height:44vh}.hc button{min-height:36px;height:auto;white-space:normal}.hc summary{cursor:pointer;padding:8px 0}.hc .line{padding:10px 0;border-top:1px solid var(--edge)}
</style>
