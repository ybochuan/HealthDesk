<script setup lang="ts">
import {errorMessageKey,isLockedError,presentError} from './errors.ts'
import {shallowRef,computed,nextTick,onBeforeUnmount,ref,watch} from 'vue'
import {useI18n} from 'vue-i18n'
import {FileUp} from 'lucide-vue-next'
import ActivityCurve from './ActivityCurve.vue'
import {utcLabel} from './dailyTime'
import Dialog from './P2Dialog.vue'
import type {Track} from './activity-files'
import {parseFit,parseGpx,batchDuplicateKeys,compare,matchingRecords,parseTcx,statisticalSpan,type Preview} from './tcx'
import {invoke} from '@tauri-apps/api/core'
import {minute} from './sleep'
import {importBatches,sources,type ActivityEvent,type ActivityRecord} from './activity'

const emit=defineEmits<{update:[ActivityEvent[]],lock:[]}>()
const props=defineProps<{events:ActivityEvent[],refresh:()=>Promise<boolean>,records:ActivityRecord[],token:string,member:string}>()
const {t,locale}=useI18n()
const success=ref(false)
const open=ref(false),busy=ref(false),notice=ref('')
const trigger=ref<HTMLButtonElement>(),input=ref<HTMLInputElement>()
type Entry=Preview & {file:string,name:string,key:string,hash:string,decision:string}
const entries=ref<Entry[]>([])
const tracks=shallowRef<(Track & {file:string})[]>([])
const files=new Map<string,string>()
let generation=0
function clear(){
 generation++
 saving.value=false
 undo.value=''
 entries.value=[]
 files.clear()
 tracks.value=[]
 open.value=busy.value=false
 success.value=false
 notice.value=''
}
function close(){
 if(saving.value)return
 clear()
 void nextTick(()=>trigger.value?.focus())
}
watch(()=>props.token,clear,{flush:'sync'})
onBeforeUnmount(clear)

async function read(event:Event){
 const picker=event.target as HTMLInputElement
 const file=picker.files?.[0]
 picker.value=''
 if(!file||saving.value||busy.value||!open.value)return
 const request=generation
 success.value=false
 notice.value=''
 const format=/\.(tcx|fit|gpx)$/i.exec(file.name)?.[1].toLowerCase()
 if(!format||file.size>8*1024*1024){notice.value=t('tcxFileError');return}
 busy.value=true
 try{
  const bytes=await file.arrayBuffer()
  if(request!==generation)return
  const key=Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256',bytes))).map(b=>b.toString(16).padStart(2,'0')).join('')
  if(request!==generation)return
  if(files.has(key)){notice.value=t('tcxAgain',{file:files.get(key)});return}
  const source=(files.size+1)+' · '+file.name
  const remaining=50000-entries.value.reduce((n,r)=>n+(r.points?.length??0),0)
   -tracks.value.reduce((n,r)=>n+r.points.length,0)
  if(format!=='tcx'){
   const rows=format==='fit'?[parseFit(bytes)]:parseGpx(bytes)
   const all=[...tracks.value,...rows.map((track,i)=>({...track,file:source+' #'+(i+1)}))]
   if(entries.value.length+all.length>100||rows.reduce((n,r)=>n+r.points.length,0)>remaining||all.reduce((n,r)=>n+r.laps.length+(r.sessions?.length??0),0)>500){
    notice.value=t('trackLimit')
    return
   }
   files.set(key,source)
   tracks.value=all
   return
  }
  const incoming=parseTcx(bytes,remaining)
  if(entries.value.length+tracks.value.length+incoming.length>100){notice.value=t('tcxLimit');return}
  files.set(key,source)
  entries.value.push(...incoming.map(item=>({...item,file:source,name:file.name,hash:key,key:crypto.randomUUID().replaceAll('-',''),decision:''})))
 }catch(err){
  if(request===generation)notice.value=format!=='tcx'?t('trackInvalid'):t(errorMessageKey(err instanceof Error?err.message:err))
 }finally{if(request===generation)busy.value=false}
}
const matches=computed(()=>entries.value.map(({row})=>{
 if(!row)return []
 const results=matchingRecords(row,props.records).map(({row:r})=>{
  const time=(m:typeof r.start)=>m.date+' '+m.time+' '+utcLabel(m.offset)+' ('+m.zone+')'
  return t('tcxExisting')+' · '+t('sport_'+r.kind)+' · '+time(r.start)+' → '+time(r.end)+(r.distance?' · '+r.distance+' km':'')
 })
 for(const saved of imported.value){
  const s=saved.tcx
  if(s&&row.id&&row.device&&row.id===s.id&&row.device===s.device){
   const same=row.sport===s.sport&&JSON.stringify(row.laps)===JSON.stringify(s.laps)
   results.push(t(same?'tcxRepeat':'tcxRevision')+' · '+label(saved))
  }
 }
 for(const item of entries.value){
  if(!item.row||item.row===row)continue
  const reason=compare(row,item.row)
  if(reason)results.push(t(reason)+' · '+item.file+' #'+item.index+' · '+item.row.sport+' · '+item.row.laps[0].start+' → '+item.row.finish+' · '+(item.row.metres===null?'—':item.row.metres+' m'))
 }
 return results
}))
const saving=ref(false),undo=ref('')
const batches=computed(()=>importBatches(props.events))
const audit=computed(()=>{
 const byOperation=new Map(props.events.map(e=>[e.edit.operation,e]))
 return props.events.filter(e=>e.edit.action.startsWith('tcx')).reverse().map(e=>({
  event:e,source:e.edit.action==='tcxSelect'?byOperation.get(e.edit.reason):e.tcx?e:undefined
 }))
})
const targets=computed(()=>props.records.filter(r=>!r.voided&&sources(r).length>1))
const imported=computed(()=>batches.value.flatMap(b=>b.items))
const reviewed=computed(()=>entries.value.map(item=>{
 const row=item.row
 if(!row)return {item,links:[],duplicate:false,blocked:false}
 const span=statisticalSpan(row)
 const duplicate=imported.value.some(({tcx:s})=>s&&(s.hash===item.hash&&s.index===item.index||
  s.device===row.device&&s.id===row.id&&s.sport===row.sport&&JSON.stringify(s.laps)===JSON.stringify(row.laps)))
 const links=props.records.filter(r=>!r.voided&&minute(r.row.start)<span.end&&minute(r.row.end)>span.start)
  .map(r=>({id:r.id,label:t('sport_'+r.row.kind)+' · '+r.row.start.date+' '+r.row.start.time+' '+utcLabel(r.row.start.offset)+' '+r.row.start.zone}))
 for(const other of entries.value){
  if(!other.row||other===item||other.decision!=='keep')continue
  const candidate=statisticalSpan(other.row)
  if(candidate.start<span.end&&candidate.end>span.start)links.push({id:other.key,label:other.file+' #'+other.index})
 }
 const blocked=item.decision==='keep'?links.length>0:!['skip',''].includes(item.decision)&&!links.some(l=>l.id===item.decision)
 return {item,links,duplicate,blocked,span}
}))
const pending=computed(()=>reviewed.value.filter(r=>r.item.row&&!r.duplicate&&!r.item.decision).length)
const chosen=computed(()=>reviewed.value.filter(r=>r.item.row&&!r.duplicate&&r.item.decision&&r.item.decision!=='skip'))
const batchConflicts=computed(()=>batchDuplicateKeys(chosen.value.map(r=>r.item)))
const canConfirm=computed(()=>!saving.value&&!busy.value&&!pending.value&&!!chosen.value.length&&
 !batchConflicts.value.size&&!chosen.value.some(r=>r.blocked))
async function change(request:object){
 if(saving.value||busy.value)return
 const ticket=generation
 saving.value=true
 success.value=false
 notice.value=''
 try{
  const events=await invoke<ActivityEvent[]>('change_tcx',{token:props.token,expected:props.events.length,request})
  if(ticket!==generation)return
  emit('update',events)
  entries.value=[]
  files.clear()
  tracks.value=[]
  undo.value=''
  success.value=true
  notice.value=t('tcxSaved')
 }catch(error){
  if(ticket!==generation)return
  if(isLockedError(error))emit('lock')
  else{
   const presented=presentError(error)
   if(presented.ui==='reload'){
    await props.refresh()
    if(ticket!==generation)return
    for(const item of entries.value)item.decision=''
   }
   notice.value=t(presented.messageKey)
  }
 }finally{if(ticket===generation)saving.value=false}
}
function confirmImport(){
 if(!canConfirm.value)return
 const choices=chosen.value.map(({item})=>{
  const {id,device,sport,laps}=item.row!
  const attach=item.decision!=='keep'
  return {target:attach?item.decision:item.key,attach,source:{id,device,sport,laps,index:item.index,file:item.name,hash:item.hash}}
 })
 void change({action:'Import',choices})
}
const label=(e:ActivityEvent)=>[e.tcx?e.tcx.file+' #'+e.tcx.index+' · '+e.tcx.device:t('manual'),e.edit.row?.start.date,e.edit.row?.start.time,e.edit.row&&utcLabel(e.edit.row.start.offset),e.edit.row?.start.zone,e.edit.row?.distance&&e.edit.row.distance+' km'].filter(Boolean).join(' · ')
</script>
<template>
 <button ref="trigger" class="outline" data-test="tcx-open" @click="open=true"><FileUp/>{{t('tcxTitle')}}</button>
 <Dialog :visible="open" :header="t('tcxTitle')+' · '+member" width="720px" :footer="false" :close-on-overlay-click="false" destroy-on-close @close="close">
  <div v-if="open" class="stack tcx">
   <p>{{t('tcxHint')}}</p>
   <small>{{t('trackHint')}}</small>
   <div class="row wrap">
    <input hidden type="file" accept=".tcx,.fit,.gpx" ref="input" data-test="tcx-file" @change="read">
    <button class="primary" :disabled="busy||saving" @click="input?.click()">{{t('tcxChoose')}}</button>
    <small role="status">{{t('tcxCount',{n:entries.length,p:pending})}}</small>
   </div>
   <p v-if="notice" :role="success?'status':'alert'">{{notice}}</p>
   <article v-for="track in tracks" :key="track.file" class="stack" data-test="offline-row">
    <strong>{{track.format}} · {{track.file}} · {{t('previewOnly')}}</strong>
    <span>{{track.source||'—'}} · {{t('trackCount',{n:track.points.length})}}</span>
    <span v-if="track.points.length">{{track.points[0].time||'—'}} → {{track.points.at(-1)?.time||'—'}}</span>
    <p v-for="(session,j) in track.sessions" :key="j">{{t('trackSession')}} #{{j+1}} · {{session.start||'—'}} · {{session.seconds?session.seconds+' s':'—'}} · {{session.metres?session.metres+' m':'—'}}</p>
    <ActivityCurve v-if="track.points.length" :points="track.points"/>
    <small v-else>{{t('curveUnavailable')}}</small>
    <details open>
     <summary>{{t(track.format==='FIT'?'trackLaps':'trackSegments',{n:track.laps.length})}}</summary>
     <p v-for="(lap,j) in track.laps" :key="j">#{{j+1}} · {{lap.start||'—'}} · {{lap.seconds?lap.seconds+' s':'—'}} · {{lap.metres?lap.metres+' m':'—'}}</p>
    </details>
   </article>
   <article v-for="(item,i) in entries" :key="i" class="stack" data-test="tcx-row">
    <strong>{{item.file}} #{{item.index}}</strong>
    <p v-if="!item.row" role="alert">{{t(errorMessageKey(item.error!))}}</p>
    <template v-else>
     <div>{{item.row.sport}} · {{item.row.device||'—'}} · ID {{item.row.id||'—'}}</div>
     <div>{{item.row.laps[0].start}} → {{item.row.finish}}</div>
     <b data-test="tcx-total">{{item.row.seconds}} s · {{item.row.metres===null?'—':item.row.metres+' m'}} · {{t('sportSteps')}} {{item.row.steps??'—'}}</b>
     <small v-if="item.row.parts.length>1">{{t('tcxSpan')}} · {{item.row.parts.map(p=>p.date+' / '+p.seconds+' s').join(' · ')}}</small>
     <details><summary>{{t('tcxLaps',{n:item.row.laps.length})}}</summary>
      <p v-for="(lap,j) in item.row.laps" :key="j">{{lap.start}} · {{lap.seconds}} s · {{lap.metres?lap.metres+' m':'—'}} · {{t('sportSteps')}} {{lap.steps||'—'}}</p>
     </details>
     <ActivityCurve v-if="item.points?.length" :points="item.points"/>
     <small v-else>{{t(item.omitted?'curveOmitted':'curveUnavailable')}}</small>
     <div v-if="matches[i].length" class="comparison" data-test="tcx-match">
      <b>{{t('tcxCheck')}}</b>
      <p v-for="(text,k) in matches[i]" :key="k">{{text}}</p>
     </div>
     <small v-else>{{t('tcxNew')}}</small>
     <small>{{t('tcxRounded')}} · {{reviewed[i].span?.from}} → {{reviewed[i].span?.to}} · {{reviewed[i].span?.minutes}} {{t('sleepMinutes')}} · {{item.row.metres===null?'—':item.row.roundedMetres+' m'}}</small>
     <strong v-if="reviewed[i].duplicate" data-test="tcx-duplicate">{{t(errorMessageKey('import.tcxDuplicate'))}}</strong>
     <label v-else class="row wrap">{{t('tcxReview')}}
      <select :disabled="saving" v-model="item.decision" data-test="tcx-decision">
       <option value="">{{t('tcxPending')}}</option>
       <option value="keep">{{t('tcxKeep')}}</option>
       <option v-for="link in reviewed[i].links" :key="link.id" :value="link.id">{{t('tcxAttach')}} · {{link.label}}</option>
       <option value="skip">{{t('tcxSkip')}}</option>
      </select>
     </label>
     <small v-if="batchConflicts.has(item.key)" data-test="tcx-batch-duplicate-row">{{t('tcxBatchDuplicateRow')}}</small>
     <small v-if="reviewed[i].blocked&&!reviewed[i].duplicate" role="alert">{{t(errorMessageKey('import.tcxRangeMismatch'))}}</small>
    </template>
   </article>
   <p v-if="batchConflicts.size" role="alert" data-test="tcx-batch-duplicate">{{t('tcxBatchDuplicate')}}</p>
   <button v-if="entries.length" class="primary" data-test="tcx-confirm" :disabled="!canConfirm" @click="confirmImport">{{t('tcxConfirm',{n:chosen.length})}}</button>
   <p v-if="notice&&entries.length" role="status">{{notice}}</p>
   <template v-if="!entries.length&&!tracks.length">
    <h3 v-if="targets.length">{{t('tcxPrimary')}}</h3>
    <article v-for="record in targets" :key="record.id" class="stack">
     <div v-for="source in sources(record)" :key="source.edit.operation" class="spread wrap">
      <span>{{label(source)}}</span>
      <b v-if="source.edit.operation===record.primary?.edit.operation" data-test="tcx-current">{{t('tcxPrimary')}}</b>
      <button v-else class="outline" data-test="tcx-select" :disabled="busy||saving" @click="change({action:'Select',target:record.id,operation:source.edit.operation})">{{t('tcxSelect')}}</button>
     </div>
    </article>
    <h3 v-if="batches.length">{{t('tcxBatches')}}</h3>
    <article v-for="{batch,items,conflicts} in batches" :key="batch" class="stack" data-test="tcx-batch">
     <strong>{{new Date(items[0].at).toLocaleString(locale)}} · {{batch.slice(0,8)}}</strong>
     <details v-for="source in items" :key="source.edit.operation">
      <summary>{{label(source)}} · {{t(source.edit.action)}}</summary>
      <p>{{source.tcx?.sport}} · ID {{source.tcx?.id||'—'}}</p>
      <p v-for="lap in source.tcx?.laps" :key="lap.start">{{lap.start}} · {{lap.seconds}} s · {{lap.metres?lap.metres+' m':'—'}} · {{t('sportSteps')}} {{lap.steps||'—'}}</p>
     </details>
     <template v-if="undo===batch">
      <div v-if="conflicts.length" role="alert">{{t(errorMessageKey('import.tcxUndoConflict'))}}
       <p v-for="e in conflicts" :key="e.edit.operation">{{items.find(r=>r.edit.id===e.edit.id)?.tcx?.file}} #{{items.find(r=>r.edit.id===e.edit.id)?.tcx?.index}} · {{t(e.edit.action)}} · {{new Date(e.at).toLocaleString(locale)}}</p>
      </div>
      <template v-else>
       <p>{{t('tcxUndoHint')}}</p>
       <button class="primary" data-test="tcx-undo-confirm" :disabled="busy||saving" @click="change({action:'Undo',batch})">{{t('tcxUndoConfirm')}}</button>
      </template>
      <button class="outline" @click="undo=''">{{t('cancel')}}</button>
     </template>
     <button v-else class="outline" data-test="tcx-undo" :disabled="busy||saving" @click="undo=batch">{{t('tcxUndo')}}</button>
    </article>
    <details v-if="audit.length" data-test="tcx-audit">
     <summary>{{t('revisionLog')}} · TCX ({{audit.length}})</summary>
     <p v-for="{event,source} in audit" :key="event.edit.operation">
      {{new Date(event.at).toLocaleString(locale)}} · {{t(event.edit.action)}} · {{event.edit.reason.slice(0,8)}}
      <span v-if="source"> · {{label(source)}}</span>
     </p>
    </details>
   </template>
   <button class="outline" :disabled="saving"  @click="close">{{t('tcxClear')}}</button>
  </div>
 </Dialog>
</template>
<style scoped>
.tcx{overflow-wrap:anywhere}
.tcx article{border:1px solid var(--edge);border-radius:12px;padding:14px;gap:8px}
.comparison{background:var(--sub);border-radius:8px;padding:10px;max-height:140px;overflow:auto}
summary{cursor:pointer;color:var(--main)}
select{max-width:100%;padding:6px;color:inherit;background:var(--sub);border:1px solid var(--edge);border-radius:6px}
</style>
