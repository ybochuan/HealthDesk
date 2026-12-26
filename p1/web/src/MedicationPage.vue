<script setup lang="ts">
import {isLockedError,errorMessageKey,isErrorCode} from './errors.ts'
import RecordTimeline from "./RecordTimeline.vue"
import {computed,ref,watch,nextTick,onBeforeUnmount} from 'vue'
import {useI18n} from 'vue-i18n'
import {invoke} from '@tauri-apps/api/core'
import {Pill,ClipboardPlus,ChevronRight,Link2} from 'lucide-vue-next'
import Dialog from './P2Dialog.vue'
import DatePicker from 'tdesign-vue-next/es/date-picker'
import MedicationLinks from './MedicationLinks.vue'
import DoseCabinetLinks from './DoseCabinetLinks.vue'
import {localDate} from './model'
import {offsets,type EpisodeEvent} from './episode'
import type {EncounterEvent} from './encounter'
import {medications,medLinks,type Medication,type MedicationRecord,type MedicationEvent,type MedicationChange,type MedLink,type Kind} from './medication'
const props=defineProps<{events:MedicationEvent[],episodes:EpisodeEvent[],visits:EncounterEvent[],token:string,member:string,readGeneration:()=>number,date:string,target?:string,fromCalendar:boolean,refresh:()=>Promise<boolean>}>()
const emit=defineEmits<{update:[MedicationEvent[]],inspect:[MedLink],lock:[],cabinet:[lotId:string],advance:[string],calendar:[]}>()
const {t,locale}=useI18n()
const fmt=(date:string)=>new Date(date+'T12:00Z').toLocaleDateString(locale.value,{timeZone:'UTC'})
const format=computed(()=>locale.value==='zh'?'YYYY年M月D日':'MM/DD/YYYY')
const all=computed(()=>medications(props.events))
const links=computed(()=>medLinks(props.episodes,props.visits,all.value))
const chosen=ref(props.target??''),archived=ref(false)
const filter=ref<Kind|'all'>('all')
const items=computed(()=>all.value.filter(c=>c.voided===archived.value&&c.row.date<=props.date&&(filter.value==='all'||filter.value===c.row.kind)))
const current=computed(()=>items.value.find(c=>c.id===chosen.value)??items.value[0])
const groups={medication:'medication',encounter:'medAdvice',episode:'episode',symptom:'epSymptom'}
const label=(r:MedLink)=>[r.date&&fmt(r.date),r.label].filter(Boolean).join(' · ')
const lookup=(key:string)=>links.value.get(key)??{key,kind:key.split(':')[0] as MedLink['kind'],active:false,label:t(errorMessageKey('record.linkLost'))}
const mode=ref<MedicationChange['action']|''>('')
const editing=ref<MedicationRecord>(),draft=ref<Medication>()
const busy=ref(false),error=ref(''),reason=ref(''),query=ref('')
const choices=computed(()=>[...links.value.values()].filter(r=>r.active&&(draft.value?.kind==='reaction'||r.kind!=='medication')&&label(r).toLowerCase().includes(query.value.trim().toLowerCase())))
const sameTime=computed(()=>!!editing.value&&draft.value?.date===editing.value.row.date&&draft.value?.time===editing.value.row.time)
const zones=computed(()=>draft.value&&!sameTime.value?offsets(draft.value.date,draft.value.time):[])
const selectedOffset=ref<number|null>(null)
watch(zones,()=>{selectedOffset.value=null})
const uuid=()=>crypto.randomUUID().replaceAll('-','')
const fields=['dose','frequency','adherence','start','end','stop','note'] as const
function details(r:Medication){
 return fields.filter(k=>r[k]).map(k=>({key:k,text:k==='adherence'?t('med_'+r[k]):k==='start'||k==='end'?fmt(r[k]):r[k]}))
}
const recordRoot=ref<HTMLElement>(),newButton=ref<HTMLButtonElement>()
let live=true,origin:HTMLElement|null=null
onBeforeUnmount(()=>live=false)
function show(action:MedicationChange['action'],item?:MedicationRecord,kind:Kind='medication',dose?:string){
 if(busy.value)return
 origin=document.activeElement as HTMLElement
 editing.value=item
 const today=localDate(new Date())
 draft.value=item?{...item.row,links:[...item.row.links]}:{kind,name:'',date:props.date>today?today:props.date,time:'',zone:'',offset:0,utc:'',dose:'',frequency:'',adherence:kind==='medication'?'unknown':'',start:'',end:'',stop:'',note:'',links:dose?['medication:'+dose]:[]}
 query.value='';error.value='';reason.value='';mode.value=action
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
  const selected=recordRoot.value?.querySelector<HTMLElement>('button.record[aria-pressed=true]')
  ;(selected??newButton.value)?.focus()
 })
}
async function save(){
 const action=mode.value,old=editing.value
 if(!action||busy.value||!draft.value)return
 const row=action==='create'||action==='correct'?{...draft.value,links:[...draft.value.links].sort()}:null
 error.value=''
 if(row){
  if(!row.name.trim()){error.value='epBlank';return}
  if(!sameTime.value){
   const offset=zones.value.length===1?zones.value[0]:selectedOffset.value
   if(offset===null||!zones.value.includes(offset)){error.value='epClock';return}
   row.offset=offset
   row.zone=Intl.DateTimeFormat().resolvedOptions().timeZone||'local'
   row.utc=new Date(Date.parse(row.date+'T'+row.time+':00Z')-offset*60000).toISOString()
  }
  if(Date.parse(row.utc)>Date.now()||row.end>localDate(new Date())){error.value='medFuture';return}
   if(row.start>row.date||(row.end&&row.end<row.date)){error.value=errorMessageKey('medication.rangeInvalid');return}
  if(!row.end)row.stop=''
  if(old&&JSON.stringify(row)===JSON.stringify(old.row)){error.value='epNoChange';return}
 }
 if(action!=='create'&&!reason.value.trim()){error.value='epReason';return}
 const change={id:old?.id??uuid(),operation:uuid(),action,expected:old?.history.length??0,row,reason:reason.value.trim()}
 busy.value=true
 try{
  const events=await invoke<MedicationEvent[]>('save_medication',{token:props.token,change})
  if(!live)return
  chosen.value=change.id
  archived.value=action==='voidResult'
  if(row&&row.date>props.date)emit('advance',row.date)
  if(row&&filter.value!=='all')filter.value=row.kind
  emit('update',events)
  busy.value=false;close()
 }catch(e){
  if(!live)return
  if(isLockedError(e))emit('lock')
  else{
   if(isErrorCode(e,'record.revisionConflict')||isErrorCode(e,'record.stateConflict')||isErrorCode(e,'record.linkLost'))await props.refresh()
   error.value=errorMessageKey(e)
  }
 }finally{busy.value=false}
}
</script>
<template>
<section ref="recordRoot" class="stack med-page">
 <div class="spread wrap"><small>{{t('recordFor')}} · {{member}}</small>
 <div class="row wrap"><button v-if="fromCalendar" class="outline" @click="emit('calendar')">{{t('calendar')}}</button>
 <button class="outline" data-test="reaction-new" @click="show('create',undefined,'reaction')"><ClipboardPlus/>{{t('medReaction')}}</button>
 <button ref="newButton" class="primary" data-test="med-new" @click="show('create')"><Pill/>{{t('medNew')}}</button></div></div>
 <RecordTimeline :rows="items.map(c=>({id:c.id,date:fmt(c.row.date)+' · '+c.row.time,name:c.row.name,detail:t(c.row.kind)+' '+c.row.dose}))" :current="current?.id" @select="chosen=$event"/>
 <div class="layout">
 <div class="card stack">
 <select v-model="filter" data-test="med-filter" :aria-label="t('calType')"><option v-for="k in ['all','medication','reaction']" :key="k" :value="k">{{t(k)}}</option></select>
 <div class="segment"><button :class="{on:!archived}" @click="archived=false">{{t('activeRecords')}}</button><button data-test="med-archived" :class="{on:archived}" @click="archived=true">{{t('voided')}}</button></div>
 <small v-if="!items.length">{{t('empty')}}</small>
 <button v-for="c in items" :key="c.id" class="record spread" :data-test="'item-'+c.row.kind" :aria-pressed="current?.id===c.id" @click="chosen=c.id">
 <span><small>{{fmt(c.row.date)}} · {{c.row.time}}</small><b>{{c.row.name}}</b><small>{{t(c.row.kind)}} {{c.row.dose}}</small></span><ChevronRight :size="16"/></button>
 </div>
 <article v-if="current" class="card stack" data-test="med-detail">
 <div class="spread wrap"><h2 class="row"><Pill v-if="current.row.kind==='medication'"/><ClipboardPlus v-else/>{{t(current.row.kind)}}</h2>
 <div class="row" v-if="!archived"><button class="link" data-test="med-edit" @click="show('correct',current)">{{t('epEdit')}}</button><button class="link" data-test="med-void" @click="show('voidResult',current)">{{t('voidResult')}}</button></div>
 <button v-else class="outline" data-test="med-restore" @click="show('reinstate',current)">{{t('reinstate')}}</button></div>
 <div class="summary stack">
 <small>{{fmt(current.row.date)}} · {{current.row.time}} · {{current.row.zone}}</small>
 <h3>{{current.row.name}}</h3>
 <div class="facts"><div v-for="field in details(current.row)" :key="field.key"><small>{{t('med_'+field.key)}}</small><p>{{field.text}}</p></div></div>
 <small v-if="current.row.kind==='reaction'">{{t('medNeutral')}}</small>
 </div>
 <template v-if="!archived&&current.row.kind==='medication'">
 <DoseCabinetLinks :key="current.id" :token="token" :dose-id="current.id" :read-generation="readGeneration" @lock="emit('lock')" @lot="emit('cabinet',$event)"/>
 <MedicationLinks :relation="'medication:'+current.id"/>
 <button class="outline" data-test="med-react" @click="show('create',undefined,'reaction',current.id)">{{t('medRelated')}}</button>
 </template>
 <h3 class="row"><Link2 :size="17"/>{{t('encLinks')}} · {{current.row.links.length}}</h3>
 <small v-if="!current.row.links.length">{{t('encNoLinks')}}</small>
 <button v-for="r in current.row.links.map(lookup)" :key="r.key" class="record spread" :data-test="'med-open-'+r.kind" :disabled="!r.active||archived" @click="emit('inspect',r)">
 <span><small>{{t(groups[r.kind])}} {{r.active?'':t('medDetached')}}</small>{{label(r)}}</span><ChevronRight v-if="r.active&&!archived" :size="16"/></button>
 <details :key="current.id"><summary>{{t('revisionLog')}} · {{current.history.length}}</summary>
 <div v-for="{edit,at} in [...current.history].reverse()" :key="edit.operation" class="history">
 <small>{{new Date(at).toLocaleString(locale)}} · {{t(edit.action==='create'?'initialReading':edit.action==='correct'?'epEdit':edit.action)}} {{edit.reason}}</small>
 <template v-if="edit.row">
 <p>{{fmt(edit.row.date)}} · {{edit.row.time}} {{edit.row.zone}} · {{edit.row.name}}</p>
 <p v-for="f in details(edit.row)" :key="f.key">{{t('med_'+f.key)}} · {{f.text}}</p>
 <small>{{edit.row.links.map(k=>label(lookup(k))).join(' / ')}}</small>
 </template>
 </div></details>
 </article>
 <div v-else class="card"><small>{{t('medEmpty')}}</small></div>
 </div>
 <Dialog :visible="!!mode" :header="t(mode==='create'?(draft?.kind==='reaction'?'medReaction':'medNew'):mode==='correct'?'epEdit':mode||'medLog')" width="min(650px, 94vw)" :footer="false" destroy-on-close :close-on-overlay-click="false" @close="close">
 <form v-if="mode&&draft" class="stack" @submit.prevent="save">
 <template v-if="mode==='create'||mode==='correct'">
 <small>{{t(draft.kind==='medication'?'medRule':'medNeutral')}}</small>
 <label class="field">{{t(draft.kind==='medication'?'medName':'medDescribe')}}<input required maxlength="160" data-test="med-name" v-model="draft.name"></label>
 <div class="pair"><label class="field">{{t(draft.kind==='medication'?'medDate':'medObserved')}}<DatePicker :key="locale" v-model="draft.date" :format="format" value-type="YYYY-MM-DD" :allow-input="false" :clearable="false"/></label>
 <label class="field">{{t('time')}}<input type="time" required data-test="med-time" v-model="draft.time"></label></div>
 <label v-if="zones.length>1" class="field">{{t('epOffset')}}<select v-model="selectedOffset"><option disabled :value="null">—</option><option v-for="v in zones" :key="v" :value="v">{{v>0?'+':''}}{{v}}</option></select></label>
 <template v-if="draft.kind==='medication'">
 <small>{{t('medOptional')}}</small>
 <div class="pair"><label class="field" v-for="k in (['dose','frequency'] as const)" :key="k">{{t('med_'+k)}}<input :data-test="'med-'+k" v-model="draft[k]" maxlength="160"></label></div>
 <label class="field">{{t('med_adherence')}}<select v-model="draft.adherence"><option v-for="v in ['unknown','yes','no']" :value="v" :key="v">{{t('med_'+v)}}</option></select></label>
 <div class="pair"><label class="field" v-for="k in (['start','end'] as const)" :key="k">{{t('med_'+k)}}<DatePicker :key="locale" :value="draft[k]" @change="draft[k]=String($event||'')" :format="format" value-type="YYYY-MM-DD" :allow-input="false" clearable/></label></div>
 <label v-if="draft.end" class="field">{{t('med_stop')}}<textarea v-model="draft.stop" rows="2" maxlength="1000"/></label>
 </template>
 <label class="field">{{t('note')}}<textarea v-model="draft.note" data-test="med-note" rows="2" maxlength="1000"/></label>
 <h3>{{t('encLinks')}} · {{draft.links.length}}</h3>
 <input v-if="links.size" type="search" :aria-label="t('encSearch')" :placeholder="t('encSearch')" v-model="query"/>
 <small v-if="!choices.length&&!query">{{t('medEmptyLinks')}}</small>
 <label class="row" v-for="k in draft.links.filter(k=>!lookup(k).active)" :key="k"><input type="checkbox" :value="k" v-model="draft.links"/>{{t('medDetached')}} · {{label(lookup(k))}}</label>
 <div v-for="(title,kind) in groups" :key="kind" class="group">
 <small>{{t(title)}}</small>
 <label class="row" v-for="r in choices.filter(o=>o.kind===kind)" :key="r.key"><input type="checkbox" :data-test="'med-link-'+kind" v-model="draft.links" :value="r.key"/>{{label(r)}}</label>
 </div>
 </template>
 <template v-else><p>{{fmt(draft.date)}} · {{draft.time}} · {{draft.name}}</p><small v-if="mode==='voidResult'">{{t('medVoid')}}</small></template>
 <label v-if="mode!=='create'" class="field">{{t('reason')}}<input data-test="med-change" required maxlength="200" v-model="reason"/></label>
 <p v-if="error" role="alert">{{t(error)}}</p>
 <div class="row"><button class="primary" type="submit" :disabled="busy" data-test="med-save">{{t(mode==='create'?'save':'commitChange')}}</button><button class="outline" type="button" :disabled="busy" @click="close">{{t('cancel')}}</button></div>
 </form>
 </Dialog>
</section>
</template>
<style scoped>
.layout{display:grid;grid-template-columns:minmax(225px,31%) minmax(0,1fr);gap:14px;align-items:start}
.card{padding:16px;min-width:0;overflow-wrap:anywhere}
.record{padding:12px;border:1px solid var(--rule);border-radius:12px;text-align:left;width:100%;min-width:0;gap:5px}
.record span{min-width:0;overflow-wrap:anywhere}
.record b,.record small{display:block;margin:3px 0}
.record svg{flex-shrink:0}
.record[aria-pressed=true],.record:hover:enabled,.summary{background:color-mix(in srgb,var(--main) 6%,transparent)}
.record[aria-pressed=true],.record:hover:enabled{border-color:var(--main)}
.summary{padding:15px;border-radius:12px}
.facts{display:grid;grid-template-columns:repeat(auto-fit,minmax(165px,1fr));gap:10px}
p,h3{white-space:pre-wrap;overflow-wrap:anywhere}
.group:not(:has(label)){display:none}
.group label{padding:5px 0;overflow-wrap:anywhere}
.history{border-top:1px solid var(--rule);padding:10px 0}
[role=alert]{color:var(--amber)}
@media(max-width:700px){.layout{grid-template-columns:minmax(0,1fr)}}
</style>
