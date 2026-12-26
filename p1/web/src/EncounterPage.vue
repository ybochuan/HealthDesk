<script setup lang="ts">
import {isLockedError,errorMessageKey,isErrorCode} from './errors.ts'
import RecordTimeline from "./RecordTimeline.vue"
import MedicationLinks from './MedicationLinks.vue'
import {computed,ref,nextTick,onBeforeUnmount} from 'vue'
import {useI18n} from 'vue-i18n'
import {invoke} from '@tauri-apps/api/core'
import {Plus,ChevronRight,Stethoscope,Link2} from 'lucide-vue-next'
import Dialog from './P2Dialog.vue'
import DatePicker from 'tdesign-vue-next/es/date-picker'
import {localDate} from './model'
import {encounters,relations,type Encounter,type EncounterChange,type EncounterEvent,type EncounterRecord,type Relation} from './encounter'
import type {EpisodeEvent} from './episode'
import type {Report} from './reports'
import type {FollowEvent} from './follow'
const props=defineProps<{events:EncounterEvent[],episodes:EpisodeEvent[],reports:Report[],follows:FollowEvent[],member:string,token:string,date:string,target?:string,fromCalendar:boolean,refresh:()=>Promise<boolean>}>()
const emit=defineEmits<{update:[EncounterEvent[]],inspect:[Relation],calendar:[],advance:[string],lock:[]}>()
const {t,locale}=useI18n()
const fmt=(d:string)=>new Date(d+'T12:00Z').toLocaleDateString(locale.value,{timeZone:'UTC'})
const kinds={episode:'episode',symptom:'epSymptom',report:'encReport',plan:'encPlan'}
const fields=['reason','diagnosis','advice','revisit','note'] as const
const archived=ref(false),chosen=ref(props.target??'')
const items=computed(()=>encounters(props.events).filter(c=>c.voided===archived.value&&c.row.date<=props.date))
const current=computed(()=>items.value.find(c=>c.id===chosen.value)??items.value[0])
const links=computed(()=>relations(props.episodes,props.reports,props.follows))
const search=ref('')
const label=(item:Relation)=>[item.date&&fmt(item.date),item.label].filter(Boolean).join(' · ')
const options=computed(()=>[...links.value.values()].filter(r=>r.active&&label(r).toLowerCase().includes(search.value.trim().toLowerCase())))
const lookup=(key:string)=>links.value.get(key)??{key,kind:key.split(':')[0] as Relation['kind'],active:false,label:t(errorMessageKey('record.linkLost'))}
const mode=ref<EncounterChange['action']|''>(''),busy=ref(false),error=ref(''),reason=ref('')
const draft=ref<Encounter>()
const editing=ref<EncounterRecord>()
const uuid=()=>crypto.randomUUID().replaceAll('-','')
const recordRoot=ref<HTMLElement>(),newButton=ref<HTMLButtonElement>()
let live=true,origin:HTMLElement|null=null
onBeforeUnmount(()=>live=false)
function show(action:EncounterChange['action'],record?:EncounterRecord){
 if(busy.value)return
 origin=document.activeElement as HTMLElement
 editing.value=record
 const today=localDate(new Date())
 draft.value=record?{...record.row,links:[...record.row.links]}:{date:props.date>today?today:props.date,hospital:'',department:'',doctor:'',reason:'',diagnosis:'',advice:'',revisit:'',note:'',links:[]}
 search.value='';reason.value='';error.value='';mode.value=action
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
  const selected=recordRoot.value?.querySelector<HTMLElement>('button[data-test=enc-item][aria-pressed=true]')
  ;(selected??newButton.value)?.focus()
 })
}
async function save(){
 const action=mode.value,old=editing.value
 if(!action||busy.value||!draft.value)return
 const row=action==='create'||action==='correct'?{...draft.value,links:[...draft.value.links].sort()}:null
 error.value=''
 if(row){
  if(!row.hospital.trim()||!row.reason.trim()){error.value='encRequired';return}
  if(row.date>localDate(new Date())){error.value='epDateHint';return}
  if(old&&JSON.stringify(row)===JSON.stringify(old.row)){error.value='epNoChange';return}
 }
 if(action!=='create'&&!reason.value.trim()){error.value='epReason';return}
 const change={id:old?.id??uuid(),operation:uuid(),action,expected:old?.history.length??0,row,reason:reason.value.trim()}
 busy.value=true
 try{
  const events=await invoke<EncounterEvent[]>('save_encounter',{token:props.token,change})
  if(!live)return
  chosen.value=change.id
  archived.value=action==='voidResult'
  if(row&&row.date>props.date)emit('advance',row.date)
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
<section ref="recordRoot" class="stack encounters">
 <div class="spread wrap"><small>{{t('recordFor')}} · {{member}}</small>
 <div class="row wrap"><button v-if="fromCalendar" class="outline" @click="emit('calendar')">{{t('calendar')}}</button>
 <button ref="newButton" class="primary" data-test="enc-new" @click="show('create')"><Plus/>{{t('encNew')}}</button></div></div>
 <RecordTimeline :rows="items.map(c=>({id:c.id,date:fmt(c.row.date),name:c.row.hospital,detail:c.row.department+' '+c.row.doctor}))" :current="current?.id" @select="chosen=$event"/>
 <div class="layout">
 <div class="card stack">
 <div class="segment"><button :class="{on:!archived}" @click="archived=false">{{t('activeRecords')}}</button><button data-test="enc-archived" :class="{on:archived}" @click="archived=true">{{t('voided')}}</button></div>
 <small v-if="!items.length">{{t('empty')}}</small>
 <button class="enc-row spread" v-for="c in items" :key="c.id" :aria-pressed="current?.id===c.id" data-test="enc-item" @click="chosen=c.id">
 <span><small>{{fmt(c.row.date)}}</small><b>{{c.row.hospital}}</b><small>{{c.row.department}} {{c.row.doctor}}</small></span><ChevronRight :size="16"/></button>
 </div>
 <article v-if="current" class="card stack" data-test="enc-detail">
 <div class="spread wrap"><h2 class="row"><Stethoscope :size="19"/>{{current.row.hospital}}</h2><strong>{{fmt(current.row.date)}}</strong></div>
 <div class="spread wrap"><span>{{[current.row.department,current.row.doctor].filter(Boolean).join(' · ')}}</span>
 <div class="row" v-if="!archived"><button class="link" data-test="enc-edit" @click="show('correct',current)">{{t('epEdit')}}</button><button class="link" data-test="enc-void" @click="show('voidResult',current)">{{t('voidResult')}}</button></div>
 <button v-else class="outline" data-test="enc-restore" @click="show('reinstate',current)">{{t('reinstate')}}</button></div>
 <div class="facts"><template v-for="k in fields" :key="k"><div v-if="current.row[k]"><small>{{t('enc_'+k)}}</small><p>{{current.row[k]}}</p></div></template></div>
 <MedicationLinks v-if="!archived" :relation="'encounter:'+current.id"/>
 <h3 class="row"><Link2 :size="17"/>{{t('encLinks')}} · {{current.row.links.length}}</h3>
 <small v-if="!current.row.links.length">{{t('encNoLinks')}}</small>
 <div class="linked"><button v-for="r in current.row.links.map(lookup)" :key="r.key" :data-test="'enc-open-'+r.kind" class="enc-row spread" :disabled="!r.active||archived" @click="emit('inspect',r)">
 <span><small>{{t(kinds[r.kind])}} {{r.active?'':t('encUnavailable')}}</small>{{label(r)}}</span><ChevronRight v-if="r.active&&!archived" :size="16"/></button></div>
 <details :key="current.id"><summary>{{t('revisionLog')}} · {{current.history.length}}</summary>
 <div v-for="{edit,at} in [...current.history].reverse()" :key="edit.operation" class="history">
 <small>{{new Date(at).toLocaleString(locale)}} · {{t(edit.action==='create'?'initialReading':edit.action==='correct'?'epEdit':edit.action)}} {{edit.reason}}</small>
 <template v-if="edit.row">
 <p>{{fmt(edit.row.date)}} · {{edit.row.hospital}} {{edit.row.department}} {{edit.row.doctor}}</p>
 <p v-for="k in fields" :key="k"><template v-if="edit.row[k]">{{t('enc_'+k)}} · {{edit.row[k]}}</template></p>
 <small>{{edit.row.links.map(k=>label(lookup(k))).join(' / ')}}</small>
 </template>
 </div></details>
 </article>
 <div v-else class="card"><small>{{t('encChoose')}}</small></div>
 </div>
 <Dialog :visible="!!mode" :header="t(mode==='create'?'encNew':mode==='correct'?'epEdit':mode||'encounter')" width="min(660px, 94vw)" :footer="false" destroy-on-close :close-on-overlay-click="false" @close="close">
 <form v-if="mode&&draft" class="stack" @submit.prevent="save">
 <template v-if="mode==='create'||mode==='correct'">
 <div class="pair">
 <label class="field">{{t('encDate')}}<DatePicker :key="locale" v-model="draft.date" :format="locale==='zh'?'YYYY年M月D日':'MM/DD/YYYY'" value-type="YYYY-MM-DD" :allow-input="false" :clearable="false"/></label>
 <label v-for="k in (['hospital','department','doctor'] as const)" :key="k" class="field">{{t('enc_'+k)}}<input :data-test="'enc-'+k" v-model="draft[k]" maxlength="120" :required="k==='hospital'"></label>
 </div>
 <label class="field">{{t('enc_reason')}}<textarea required data-test="enc-reason" maxlength="2000" rows="2" v-model="draft.reason"/></label>
 <div class="pair"><label v-for="k in fields.slice(1)" :key="k" class="field">{{t('enc_'+k)}}<textarea :data-test="'enc-'+k" rows="2" maxlength="2000" v-model="draft[k]"/></label></div>
 <small>{{t('encPrivate')}}</small>
 <h3>{{t('encLinks')}} · {{draft.links.length}}</h3><small>{{t('encRule')}}</small>
 <input v-if="links.size" type="search" :aria-label="t('encSearch')" :placeholder="t('encSearch')" v-model="search"/>
 <label class="row" v-for="k in draft.links.filter(k=>!lookup(k).active)" :key="k"><input type="checkbox" :value="k" v-model="draft.links"/>{{t('encUnavailable')}} · {{label(lookup(k))}}</label>
 <div v-for="(title,kind) in kinds" :key="kind" class="group">
 <small>{{t(title)}}</small>
 <label class="row" v-for="r in options.filter(o=>o.kind===kind)" :key="r.key"><input type="checkbox" :data-test="'enc-link-'+kind" v-model="draft.links" :value="r.key"/>{{label(r)}}</label>
 </div>
 </template>
 <template v-else><p>{{fmt(draft.date)}} · {{draft.hospital}}</p><small v-if="mode==='voidResult'">{{t('encVoid')}}</small></template>
 <label v-if="mode!=='create'" class="field">{{t('reason')}}<input data-test="enc-change" required maxlength="200" v-model="reason"/></label>
 <p v-if="error" role="alert">{{t(error)}}</p>
 <div class="row"><button class="primary" type="submit" :disabled="busy" data-test="enc-save">{{t(mode==='create'?'save':'commitChange')}}</button><button class="outline" type="button" :disabled="busy" @click="close">{{t('cancel')}}</button></div>
 </form>
 </Dialog>
</section>
</template>
<style scoped>
.layout{display:grid;grid-template-columns:minmax(225px,30%) minmax(0,1fr);gap:14px;align-items:start}
.card{padding:16px;min-width:0;overflow-wrap:anywhere}
.enc-row{padding:12px;border:1px solid var(--rule);border-radius:12px;text-align:left;width:100%;min-width:0;gap:5px}
.enc-row span{min-width:0;overflow-wrap:anywhere}
.enc-row b,.enc-row small{display:block;margin:3px 0}
.enc-row svg{flex-shrink:0}
.enc-row[aria-pressed=true],.enc-row:hover:enabled{border-color:var(--main);background:color-mix(in srgb,var(--main) 6%,transparent)}
.facts{border-radius:12px;background:color-mix(in srgb,var(--main) 5%,transparent);padding:14px;display:grid;gap:12px}
p{white-space:pre-wrap;overflow-wrap:anywhere}
.linked{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:10px}
.group:not(:has(label)){display:none}
.group label{padding:5px 0;overflow-wrap:anywhere}
.history{border-top:1px solid var(--rule);padding:10px 0}
[role=alert]{color:var(--amber)}
@media(max-width:700px){.layout,.linked{grid-template-columns:minmax(0,1fr)}}
</style>
