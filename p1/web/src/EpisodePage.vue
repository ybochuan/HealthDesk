<script setup lang="ts">
import {isLockedError,errorMessageKey,isErrorCode} from './errors.ts'
import RecordTimeline from "./RecordTimeline.vue"
import MedicationLinks from './MedicationLinks.vue'
import EncounterLinks from './EncounterLinks.vue'
import {computed,ref,onBeforeUnmount,nextTick,watch} from 'vue'
import {useI18n} from 'vue-i18n'
import {invoke} from '@tauri-apps/api/core'
import {ListTree,Plus,Check,ChevronRight} from 'lucide-vue-next'
import Dialog from './P2Dialog.vue'
import DatePicker from 'tdesign-vue-next/es/date-picker'
import {localDate} from './model'
import {utcLabel} from './dailyTime'
import {offsets,cases,summary,completedDays,levels,type Case,type Point,type EpisodeEvent,type EpisodeChange,type Course,type Symptom} from './episode'
const props=defineProps<{point?:string,events:EpisodeEvent[],date:string,member:string,token:string,target?:string,refresh:()=>Promise<boolean>}>()
const emit=defineEmits<{advance:[string],update:[EpisodeEvent[]],calendar:[],lock:[]}>()
const {t,locale}=useI18n()
const fmt=(d:string)=>new Date(d+'T12:00Z').toLocaleDateString(locale.value,{timeZone:'UTC'})
const format=computed(()=>locale.value==='zh'?'YYYY年M月D日':'MM/DD/YYYY')
const all=computed(()=>cases(props.events))
const stats=computed(()=>summary(all.value,props.date))
const archived=ref(false),chosen=ref(props.target??'')
const items=computed(()=>all.value.filter(c=>c.voided===archived.value&&c.row.start<=props.date))
const current=computed(()=>items.value.find(c=>c.id===chosen.value)??items.value[0])
const points=computed(()=>current.value?.points.filter(p=>p.row.date<=props.date)??[])
watch(()=>props.target,id=>{chosen.value=id??''})
const days=(c:Case)=>completedDays(c.row,props.date)
const uuid=()=>crypto.randomUUID().replaceAll('-','')
const busy=ref(false),error=ref(''),mode=ref<EpisodeChange['action']|''>('')
const draft=ref<Course|Symptom>(),reason=ref(''),editing=ref<Case|Point>()
const selectedOffset=ref<number|null>(null)
const unchanged=computed(()=>{
 const r=draft.value,old=editing.value?.row
 return old?.kind==='symptom'&&r?.kind==='symptom'&&r.date===old.date&&r.time===old.time
})
const choices=computed(()=>draft.value?.kind==='symptom'&&!unchanged.value?offsets(draft.value.date,draft.value.time):[])
watch(choices,()=>{selectedOffset.value=null})
const recordRoot=ref<HTMLElement>(),newButton=ref<HTMLButtonElement>()
let live=true,origin:HTMLElement|null=null
onBeforeUnmount(()=>live=false)
function open(action:EpisodeChange['action'],item?:Case|Point,kind:'course'|'symptom'|'finish'='course'){
 if(busy.value)return
 origin=document.activeElement as HTMLElement
 editing.value=item
 reason.value='';error.value=''
 const today=localDate(new Date())
 const d=props.date>today?today:props.date
 const parent=current.value
 if(item){
  draft.value={...item.row}
  if(kind==='finish'&&draft.value.kind==='course')draft.value.end=d
 }else if(kind==='symptom'&&parent){
  draft.value={kind:'symptom',parent:parent.id,name:'',date:parent.row.end&&parent.row.end<d?parent.row.end:d,time:'',offset:0,zone:'',utc:'',level:'unknown',note:''}
 }else draft.value={kind:'course',name:'',start:d,end:null,source:'self',note:''}
 mode.value=action
}
function close(){
 if(busy.value||!mode.value)return
 const opener=origin
 origin=null
 mode.value=''
 void nextTick(()=>{
  if(!live||mode.value)return
  if(opener&&opener!==document.body&&opener.isConnected&&opener.getClientRects().length&&!opener.matches(':disabled')){
   opener.focus({preventScroll:true})
   if(document.activeElement===opener)return
  }
  const selected=recordRoot.value?.querySelector<HTMLElement>('button[data-test=ep-item][aria-pressed=true]')
  ;(selected??newButton.value)?.focus()
 })
}
function locate(el:unknown,id:string){
 if(el instanceof HTMLElement&&props.point===id&&!el.hasAttribute('data-located')){
  el.setAttribute('data-located','')
  void nextTick(()=>el.scrollIntoView({block:'center'}))
 }
}
function describe(r:Course|Symptom){
 return r.kind==='course'?[r.name,t('ep_'+r.source),fmt(r.start),r.end?fmt(r.end):t('epOngoing'),r.note].filter(Boolean).join(' · '):[r.name,fmt(r.date),r.time,t('ep_'+r.level),r.note].filter(Boolean).join(' · ')
}
async function save(){
 const action=mode.value,old=editing.value
 if(!action||busy.value||!draft.value)return
 const row=action==='create'||action==='correct'?{...draft.value}:null
 error.value=''
 if(row){
  if(row.kind==='symptom'&&!unchanged.value){
   const offset=choices.value.length===1?choices.value[0]:selectedOffset.value
   if(offset===null||!choices.value.includes(offset)){error.value='epClock';return}
   row.offset=offset
   row.zone=Intl.DateTimeFormat().resolvedOptions().timeZone||'local'
   row.utc=new Date(Date.parse(row.date+'T'+row.time+':00Z')-offset*60000).toISOString()
  }
  row.name=row.name.trim()
  if(!row.name){error.value='epBlank';return}
  if((row.kind==='course'?(row.end??row.start):row.date)>localDate(new Date())){error.value='epDateHint';return}
  if(old&&Object.entries(row).every(([key,value])=>Reflect.get(old.row,key)===value)){error.value='epNoChange';return}
 }
 if(action!=='create'&&!reason.value.trim()){error.value='epReason';return}
 const change={id:old?.id??uuid(),operation:uuid(),action,expected:old?.history.length??0,row,reason:reason.value.trim()}
 busy.value=true
 try{
  const events=await invoke<EpisodeEvent[]>('save_episode',{token:props.token,change})
  if(!live)return
  if(draft.value.kind==='course'){
   chosen.value=change.id
   archived.value=action==='voidResult'
  }
  if(row){
   const latest=row.kind==='course'?row.end??row.start:row.date
   if(latest>props.date)emit('advance',latest)
  }
  emit('update',events)
  busy.value=false;close()
 }catch(e){
  if(!live)return
  if(isLockedError(e))emit('lock')
  else if(isErrorCode(e,'record.revisionConflict')||isErrorCode(e,'record.stateConflict')){await props.refresh();error.value=errorMessageKey(e)}
  else error.value=errorMessageKey(e)
 }finally{busy.value=false}
}
</script>
<template>
<section ref="recordRoot" class="stack episodes">
 <div class="spread wrap"><small>{{t('recordFor')}} · {{member}}</small><div class="row wrap">
 <button v-if="target" class="outline" data-test="ep-calendar" @click="emit('calendar')">{{t('calendar')}}</button>
 <button ref="newButton" class="primary" data-test="ep-new" @click="open('create')"><Plus/>{{t('epNew')}}</button></div></div>
 <RecordTimeline :rows="items.map(c=>({id:c.id,date:fmt(c.row.start),name:c.row.name,detail:days(c)?t('epEnd'):t('epOngoing')}))" :current="current?.id" @select="chosen=$event"/>
 <div class="layout">
 <div class="card stack">
 <h3>{{t('epCounts',stats)}}</h3><small>{{t('epSamples',{n:stats.closed})}}</small>
 <div class="segment"><button :class="{on:!archived}" @click="archived=false">{{t('activeRecords')}}</button><button data-test="ep-archived" :class="{on:archived}" @click="archived=true">{{t('voided')}}</button></div>
 <p v-if="!items.length" class="small">{{t('empty')}}</p>
 <button v-for="c in items" :key="c.id" class="case spread" data-test="ep-item" :aria-pressed="c.id===current?.id" @click="chosen=c.id">
 <span><b>{{c.row.name}}</b><small>{{fmt(c.row.start)}} · {{days(c)?t('epEnd'):t('epOngoing')}}</small></span><ChevronRight :size="16"/></button>
 </div>
 <div class="card stack" v-if="current" data-test="ep-timeline">
 <div class="spread wrap"><h2 class="row"><ListTree :size="19"/>{{t('epTimeline')}}</h2>
 <button v-if="!archived" class="primary" data-test="ep-add" @click="open('create',undefined,'symptom')"><Plus/>{{t('epAdd')}}</button></div>
 <div class="headline stack"><h3>{{current.row.name}} · {{t(archived?'voided':days(current)?'epEnd':'epOngoing')}}</h3>
 <small>{{t('ep_'+current.row.source)}} · {{fmt(current.row.start)}} <template v-if="days(current)&&current.row.end">→ {{fmt(current.row.end)}} · {{t('epDays',{n:days(current)})}}</template></small>
 <p v-if="current.row.note">{{current.row.note}}</p>
 <div class="row wrap">
 <template v-if="!archived">
 <button v-if="!current.row.end" class="outline" data-test="ep-finish" @click="open('correct',current,'finish')"><Check/>{{t('epFinish')}}</button>
 <button class="link" data-test="ep-correct" @click="open('correct',current)">{{t('epEdit')}}</button>
 <button class="link" data-test="ep-void" @click="open('voidResult',current)">{{t('voidResult')}}</button>
 </template>
 <button v-else class="outline" data-test="ep-restore" @click="open('reinstate',current)">{{t('reinstate')}}</button>
 </div></div>
 <button v-if="(current.row.end&&current.row.end>date)||current.points.some(p=>p.row.date>date)" class="link" @click="emit('advance',current.row.end??localDate(new Date()))">{{t('epFull')}}</button>
 <EncounterLinks v-if="!archived" :relation="'episode:'+current.id"/>
 <MedicationLinks v-if="!archived" :relation="'episode:'+current.id"/>
 <div class="track">
 <div class="node"><small>{{fmt(current.row.start)}}</small><b>{{t('epStart')}}</b></div>
 <div class="node point" v-for="p in points.filter(x=>!x.voided)" :key="p.id" data-test="ep-point" :class="{highlight:point===p.id}" :ref="el=>locate(el,p.id)">
 <small>{{fmt(p.row.date)}} · {{p.row.time}} · {{p.row.zone}} · {{utcLabel(p.row.offset)}}</small>
 <div class="spread wrap"><b>{{p.row.name}} · {{t('ep_'+p.row.level)}}</b>
 <div v-if="!archived" class="row"><button class="link" data-test="ep-point-edit" @click="open('correct',p)">{{t('epEdit')}}</button>
 <button class="link" data-test="ep-point-void" @click="open('voidResult',p)">{{t('voidResult')}}</button></div></div>
 <p v-if="p.row.note">{{p.row.note}}</p>
 <EncounterLinks v-if="!archived" :relation="'symptom:'+p.id"/>
 <MedicationLinks v-if="!archived" :relation="'symptom:'+p.id"/>
 </div>
 <div class="node" v-if="days(current)&&current.row.end"><small>{{fmt(current.row.end)}}</small><b>{{t('epEnd')}}</b></div>
 </div>
 <div class="spread wrap" v-for="p in points.filter(x=>x.voided)" :key="p.id">
 <small>{{t('voided')}} · {{describe(p.row)}}</small>
 <button v-if="!archived" class="link" data-test="ep-point-restore" @click="open('reinstate',p)">{{t('reinstate')}}</button></div>
 <details :key="current.id"><summary>{{t('revisionLog')}}</summary>
 <div v-for="item in [current,...points]" :key="item.id" class="history">
 <strong>{{item.row.name}}</strong>
 <p class="small" v-for="{at,edit} in [...item.history].reverse()" :key="edit.operation">{{new Date(at).toLocaleString(locale)}} · {{t(edit.action==='create'?'initialReading':edit.action)}} {{edit.row?describe(edit.row):''}} {{edit.reason}}</p></div>
 </details>
 </div>
 <div v-else class="card"><small>{{t('epSelect')}}</small></div>
 </div>
 <Dialog :visible="!!mode" :header="t(mode==='create'?(draft?.kind==='course'?'epNew':'epAdd'):mode==='correct'?'epEdit':mode||'episode')" destroy-on-close :footer="false" :close-on-overlay-click="false" @close="close">
 <form v-if="draft&&mode" class="stack" @submit.prevent="save">
 <template v-if="mode==='create'||mode==='correct'">
 <label class="field">{{t(draft.kind==='course'?'epName':'epSymptom')}}<input required maxlength="80" data-test="ep-name" v-model="draft.name"></label>
 <template v-if="draft.kind==='course'">
 <label class="field">{{t('epSource')}}<select v-model="draft.source"><option value="self">{{t('ep_self')}}</option><option value="visit">{{t('ep_visit')}}</option></select></label>
 <label class="field">{{t('epOnsetDate')}}<DatePicker :key="locale" v-model="draft.start" :format="format" value-type="YYYY-MM-DD" :allow-input="false" :clearable="false"/></label>
 <label class="row"><input type="checkbox" :checked="!!draft.end" @change="draft.end=draft.end?null:date">{{t('epConfirm')}}</label>
 <label v-if="draft.end" class="field">{{t('epEndedDate')}}<DatePicker :key="locale" v-model="draft.end" :format="format" value-type="YYYY-MM-DD" :allow-input="false" :clearable="false"/></label>
 </template>
 <template v-else>
 <div class="pair"><label class="field">{{t('epWhen')}}<DatePicker :key="locale" v-model="draft.date" :format="format" value-type="YYYY-MM-DD" :allow-input="false" :clearable="false"/></label>
 <label class="field">{{t('time')}}<input type="time" required data-test="ep-time" v-model="draft.time"></label></div>
 <label v-if="choices.length>1" class="field">{{t('epOffset')}}<select v-model="selectedOffset"><option disabled :value="null">—</option><option v-for="v in choices" :key="v" :value="v">{{v>0?'+':''}}{{v}}</option></select></label>
 <label class="field">{{t('epLevel')}}<select data-test="ep-level" v-model="draft.level"><option v-for="level in levels" :key="level" :value="level">{{t('ep_'+level)}}</option></select></label>
 </template>
 <label class="field">{{t('note')}}<textarea v-model="draft.note" rows="2" maxlength="500" data-test="ep-note"/></label>
 </template>
 <template v-else><p>{{describe(draft)}}</p><small v-if="draft.kind==='course'&&mode==='voidResult'">{{t('epVoidHint')}}</small></template>
 <label v-if="mode!=='create'" class="field">{{t('reason')}}<input required maxlength="200" data-test="ep-reason" v-model="reason"></label>
 <p role="alert" v-if="error">{{t(error)}}</p>
 <div class="row"><button class="primary" data-test="ep-save" type="submit" :disabled="busy">{{t(mode==='create'?'save':'commitChange')}}</button><button type="button" class="outline" @click="close" :disabled="busy">{{t('cancel')}}</button></div>
 </form></Dialog>
</section>
</template>
<style scoped>
.layout{display:grid;grid-template-columns:minmax(240px,30%) minmax(0,1fr);gap:16px;align-items:start}
.card{padding:18px;overflow-wrap:anywhere;min-width:0}
.case{text-align:left;padding:12px;width:100%;border:1px solid var(--rule);border-radius:12px}
.case small,.node small{display:block;margin:4px 0}
.case[aria-pressed=true]{border-color:var(--main)}
.case[aria-pressed=true],.headline{background:color-mix(in srgb,var(--main) 6%,transparent)}
.headline{padding:15px;border-radius:12px}
.track{margin:6px 0 0 7px}
.node{position:relative;padding:0 0 16px 22px;border-left:2px solid var(--rule)}
.node:last-child{border-color:transparent;padding-bottom:0}
.node:before{content:'';position:absolute;left:-7px;top:4px;width:12px;height:12px;border-radius:50%;background:var(--main)}
.highlight{background:color-mix(in srgb,var(--blue) 10%,transparent)}
.point:before{background:var(--blue);border-radius:3px}
.node small{margin:0 0 5px}
.history{padding:10px 0;border-top:1px solid var(--rule)}
[role=alert]{color:var(--amber)}
@media(max-width:940px){.layout{gap:10px;grid-template-columns:minmax(210px,31%) minmax(0,1fr)}.card{padding:12px}}
@media(max-width:690px){.layout{display:flex;flex-direction:column}.card{width:100%}}
</style>
