<script setup lang="ts">
import {errorMessageKey,isLockedError,presentError} from './errors.ts'
import {computed,ref,nextTick,onBeforeUnmount,watch} from 'vue'
import {useI18n} from 'vue-i18n'
import {invoke} from '@tauri-apps/api/core'
import {FileUp} from 'lucide-vue-next'
import Dialog from './P2Dialog.vue'
import {parseSleepCsv,sourceKey,overlap,sleepHeader,zoneHeader} from './sleepCsv'
import {duration,sleepBatches,sleepSources,type Sleep,type SleepEvent,type SleepRecord,type SleepSource} from './sleep'

const props=defineProps<{records:SleepRecord[],events:SleepEvent[],token:string,member:string,refresh:()=>Promise<boolean>}>()
const emit=defineEmits<{update:[SleepEvent[]],lock:[]}>()
const {t,locale}=useI18n()
const open=ref(false),reading=ref(false),saving=ref(false),error=ref(''),saved=ref(false),undo=ref('')
const trigger=ref<HTMLButtonElement>(),input=ref<HTMLInputElement>()
type Candidate={key:string,source:SleepSource,row:Sleep,decision:string}
const entries=ref<Candidate[]>([])
const invalid=ref<{file:string,index:number,error:string}[]>([])
const batches=computed(()=>sleepBatches(props.events))
const savedKeys=computed(()=>new Set(batches.value.flatMap(b=>b.items.map(e=>sourceKey(e.source!)))))
const groups=computed(()=>props.records.filter(r=>!r.voided&&sleepSources(r).length>1))
const audit=computed(()=>props.events.filter(e=>e.edit.action.startsWith('sleep')).reverse())
const busy=computed(()=>saving.value||reading.value)
let generation=0
function clear(){
 generation++
 entries.value=[]
 invalid.value=[]
 saved.value=reading.value=saving.value=false
 error.value=undo.value=''
}
function close(){
 if(saving.value)return
 open.value=false
 clear()
 void nextTick(()=>trigger.value?.focus())
}
watch(()=>props.token,()=>{open.value=false;clear()},{flush:'sync'})
onBeforeUnmount(clear)
const describe=(s?:SleepSource)=>s?[s.device,s.algorithm,s.id].join(' · '):t('manual')
const range=(r:Sleep)=>[t(r.kind==='night'?'sleepNight':'sleepNap'),r.start.date,r.start.time,r.start.zone,'→',r.end.date,r.end.time,r.end.zone,'·',duration(r),t('sleepMinutes')].join(' ')
async function read(event:Event){
 const picker=event.target as HTMLInputElement
 const file=picker.files?.[0]
 picker.value=''
 if(!file||!open.value||busy.value)return
 const ticket=generation
 error.value=undo.value=''
 saved.value=false
 reading.value=true
 try{
  if(!/\.csv$/i.test(file.name)||file.size>1024*1024)throw Error('import.sleepCsvInvalid')
  const bytes=await file.arrayBuffer()
  if(ticket!==generation)return
  let text:string
  try{text=new TextDecoder('utf-8',{fatal:true}).decode(bytes)}
  catch{throw Error('import.sleepCsvInvalid')}
  const rows=parseSleepCsv(text,file.name)
  if(entries.value.length+invalid.value.length+rows.length>100)throw Error('import.sleepCsvInvalid')
  for(const item of rows){
   if('error' in item)invalid.value.push({file:file.name,...item})
   else entries.value.push({...item,key:crypto.randomUUID().replaceAll('-',''),decision:''})
  }
 }catch(err){if(ticket===generation)error.value=errorMessageKey(err instanceof Error?err.message:err)}
 finally{if(ticket===generation)reading.value=false}
}
const review=computed(()=>entries.value.map(item=>{
 const duplicate=savedKeys.value.has(sourceKey(item.source))
 const existing=props.records.filter(r=>!r.voided&&overlap(item.row,r.row))
 const related=entries.value.filter(e=>e!==item&&overlap(item.row,e.row))
 const repeated=entries.value.some(e=>e!==item&&sourceKey(e.source)===sourceKey(item.source)&&e.decision&&e.decision!=='skip')
 const links=existing.map(r=>({key:r.id,label:describe(r.primary?.source)+' · '+r.row.end.date+' '+r.row.end.time}))
 for(const e of related){
  if(e.decision==='keep')links.push({key:e.key,label:describe(e.source)+' · '+e.source.file+' #'+e.source.index})
 }
 const action=item.decision
  const issue=!action||action==='skip'||duplicate?'':repeated?errorMessageKey('import.sleepCsvDuplicate'):
   (action==='keep'?links.length>0:!links.some(l=>l.key===action))?errorMessageKey('import.sleepCsvRangeMismatch'):''
 return {item,duplicate,existing,related,links,issue}
}))
const pending=computed(()=>review.value.filter(r=>!r.duplicate&&!r.item.decision).length)
const chosen=computed(()=>review.value.filter(r=>!r.duplicate&&r.item.decision&&r.item.decision!=='skip'))
const canSave=computed(()=>!busy.value&&!pending.value&&chosen.value.length>0&&!chosen.value.some(r=>r.issue))
async function change(request:object){
 if(busy.value)return
 const ticket=generation
 saving.value=true
 saved.value=false
 error.value=''
 try{
  const events=await invoke<SleepEvent[]>('change_sleep_sources',{token:props.token,expected:props.events.length,request})
  if(ticket!==generation)return
  emit('update',events)
  clear()
  saved.value=true
 }catch(e){
  if(ticket!==generation)return
  if(isLockedError(e))emit('lock')
  else{
   const presented=presentError(e)
   if(presented.ui==='reload'){
    await props.refresh()
    if(ticket!==generation)return
    for(const item of entries.value)item.decision=''
    undo.value=''
   }
   error.value=presented.messageKey
  }
 }finally{if(ticket===generation)saving.value=false}
}
function confirm(){
 if(!canSave.value)return
 const choices=chosen.value.map(({item})=>({
  source:item.source,attach:item.decision!=='keep',target:item.decision==='keep'?item.key:item.decision
 }))
 void change({action:'Import',choices})
}
</script>
<template>
 <button ref="trigger" class="outline" data-test="sleep-import" @click="open=true"><FileUp/>{{t('sleepCsv')}}</button>
 <Dialog :visible="open" :header="t('sleepCsv')+' · '+member" width="740px" :footer="false" :close-on-overlay-click="false" destroy-on-close @close="close">
  <div v-if="open" class="stack sleep-import">
   <p>{{t('sleepCsvHint')}}</p>
   <details>
    <summary>{{t('sleepCsvFormat')}}</summary>
    <p>{{t('sleepCsvSchema')}}</p>
    <code>{{sleepHeader}}</code>
    <p>{{t('sleepCsvZones')}} <code>{{zoneHeader}}</code></p>
   </details>
   <div class="row wrap">
    <input hidden ref="input" type="file" accept=".csv" data-test="sleep-file" @change="read">
    <button class="primary" :disabled="busy" @click="input?.click()">{{t('sleepCsvAdd')}}</button>
    <small role="status">{{t('sleepCsvCount',{n:entries.length,p:pending})}}</small>
   </div>
   <p v-if="saved" role="status">{{t('sleepCsvSaved')}}</p>
   <p v-if="error" role="alert">{{t(error)}}</p>
   <p v-for="(bad,i) in invalid" :key="i" role="alert">{{bad.file}} #{{bad.index}} · {{t(errorMessageKey(bad.error))}}</p>
   <article v-for="{item,duplicate,existing,related,links,issue} in review" :key="item.key" class="stack" data-test="sleep-candidate">
    <strong>{{describe(item.source)}}</strong>
    <small>{{item.source.file}} #{{item.source.index}}</small>
    <p>{{range(item.row)}}</p>
    <b v-if="duplicate" data-test="sleep-duplicate">{{t(errorMessageKey('import.sleepCsvDuplicate'))}}</b>
    <template v-else>
     <div v-if="existing.length||related.length" class="matches">
      <b>{{t('sleepCsvCompare')}}</b>
      <p v-for="r in existing" :key="r.id">{{describe(r.primary?.source)}} · {{range(r.row)}}</p>
      <p v-for="e in related" :key="e.key">{{describe(e.source)}} · {{range(e.row)}}</p>
     </div>
     <label class="row wrap">{{t('sleepCsvReview')}}
      <select v-model="item.decision" :disabled="busy">
       <option value="">{{t('sleepCsvPending')}}</option>
       <option value="keep">{{t('sleepCsvKeep')}}</option>
       <option v-for="link in links" :key="link.key" :value="link.key">{{t('sleepLink')}} · {{link.label}}</option>
       <option value="skip">{{t('sleepCsvSkip')}}</option>
      </select>
     </label>
     <p v-if="issue" role="alert">{{t(issue)}}</p>
    </template>
   </article>
   <button v-if="entries.length" :disabled="!canSave" class="primary" data-test="sleep-confirm" @click="confirm">{{t('sleepCsvConfirm',{n:chosen.length})}}</button>
   <template v-if="!entries.length&&!invalid.length">
    <h3 v-if="groups.length">{{t('sleepCsvPrimary')}}</h3>
    <article v-for="r in groups" :key="r.id" class="stack">
     <div v-for="e in sleepSources(r)" :key="e.edit.operation" class="stack source">
      <strong>{{describe(e.source)}}</strong>
      <p>{{range(e.edit.row!)}}</p>
      <b v-if="e.edit.operation===r.primary?.edit.operation" data-test="sleep-primary">{{t('sleepCsvPrimary')}}</b>
      <button v-else class="outline" :disabled="busy" data-test="sleep-select" @click="change({action:'Select',target:r.id,operation:e.edit.operation})">{{t('sleepSelect')}}</button>
     </div>
    </article>
    <h3 v-if="batches.length">{{t('sleepCsvBatches')}}</h3>
    <article class="stack" v-for="{batch,items,conflicts} in batches" :key="batch" data-test="sleep-batch">
     <strong>{{new Date(items[0].at).toLocaleString(locale)}} · {{batch.slice(0,8)}}</strong>
     <details v-for="e in items" :key="e.edit.operation">
      <summary>{{describe(e.source)}} · {{e.source?.file}} #{{e.source?.index}}</summary>
      <p>{{range(e.edit.row!)}}</p>
     </details>
     <template v-if="undo===batch">
      <div v-if="conflicts.length" role="alert">{{t(errorMessageKey('import.sleepCsvUndoConflict'))}}
       <p v-for="e in conflicts" :key="e.edit.operation">{{describe(items.find(source=>source.edit.id===e.edit.id)?.source)}} · {{t(e.edit.action)}} · {{new Date(e.at).toLocaleString(locale)}}</p>
      </div>
      <template v-else>
       <p>{{t('sleepCsvUndoHint')}}</p>
       <button class="primary" :disabled="busy" data-test="sleep-undo-confirm" @click="change({action:'Undo',batch})">{{t('sleepCsvUndoConfirm')}}</button>
      </template>
      <button class="outline" @click="undo=''">{{t('cancel')}}</button>
     </template>
     <button v-else class="outline" :disabled="busy" data-test="sleep-undo" @click="undo=batch">{{t('sleepUndo')}}</button>
    </article>
    <details v-if="audit.length">
     <summary>{{t('revisionLog')}} · CSV ({{audit.length}})</summary>
     <p v-for="e in audit" :key="e.edit.operation">{{new Date(e.at).toLocaleString(locale)}} · {{t(e.edit.action)}} · {{e.edit.reason.slice(0,8)}} <span v-if="e.source">· {{describe(e.source)}}</span></p>
    </details>
   </template>
   <button class="outline" :disabled="saving" @click="close">{{t('close')}}</button>
  </div>
 </Dialog>
</template>
<style scoped>
.sleep-import{overflow-wrap:anywhere}
.sleep-import article{border:1px solid var(--edge);padding:14px;border-radius:12px;gap:8px}
.source{gap:5px}
.source+.source{border-top:1px solid var(--rule);padding-top:10px}
.matches{background:var(--sub);padding:10px;max-height:130px;overflow:auto;border-radius:8px}
summary{cursor:pointer;color:var(--main)}
select{max-width:100%;background:var(--sub);color:inherit;border:1px solid var(--edge);border-radius:6px;padding:6px}
</style>
