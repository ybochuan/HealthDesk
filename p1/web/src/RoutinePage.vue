<script setup lang="ts">
import {isLockedError,errorMessageKey,isErrorCode} from './errors.ts'
import NextReminder from './NextReminder.vue'
import {computed,ref,watch,nextTick,onBeforeUnmount} from 'vue'
import {useI18n} from 'vue-i18n'
import {invoke} from '@tauri-apps/api/core'
import {AlarmClock,Moon,Sunrise,SlidersHorizontal} from 'lucide-vue-next'
import Dialog from './P2Dialog.vue'
import DatePicker from 'tdesign-vue-next/es/date-picker'
import {schedule,type RoutineEvent,type Target,type Rule} from './routine'
import type {SleepEvent} from './sleep'
import {localDate} from './model'
const props=defineProps<{alertKind?:string,events:RoutineEvent[],sleeps:SleepEvent[],date:string,member:string,token:string,refresh:()=>Promise<boolean>,fromCalendar:boolean}>()
const emit=defineEmits<{effective:[string],update:[RoutineEvent[]],sleep:[string,string?],lock:[],calendar:[]}>()
const {t,locale}=useI18n()
const groups=['weekday','weekend'] as const
const model=computed(()=>schedule(props.events,props.sleeps))
const cutoff=computed(()=>props.date>localDate(new Date())?localDate(new Date()):props.date)
const week=computed(()=>model.value.review(cutoff.value))
const selected=ref(props.date)
watch(()=>props.date,date=>selected.value=date)
const focusPlan=ref<HTMLElement>()
watch([()=>props.alertKind,()=>props.date],()=>{
 if(!props.alertKind)return
 nextTick(()=>{
  focusPlan.value?.focus({preventScroll:true})
  focusPlan.value?.scrollIntoView({block:'nearest'})
 })
},{immediate:true})
const current=computed(()=>model.value.day(selected.value))
const plan=computed(()=>model.value.day(props.date).plan)
const dateText=(date:string,full=false)=>new Date(date+'T12:00Z').toLocaleDateString(locale.value,{month:'short',day:'numeric',year:full?'numeric':undefined,timeZone:'UTC'})
const targetText=(v?:Target|null)=>v?v.bed+' → '+v.wake+'  ±'+v.window+' '+t('sleepMinutes'):t('rtNoPlan')
const delta=(m:number)=>m?t(m>0?'rtLate':'rtEarly',{m:Math.abs(m)}):t('rtOnTime')
const choice=(target?:Target|null)=>({enabled:!!target,bed:target?.bed??'',wake:target?.wake??'',window:target?.window??30})
const draft=ref({weekday:choice(),weekend:choice()})
const effective=ref(''),editing=ref(false),busy=ref(false),error=ref('')
const trigger=ref<HTMLButtonElement>(),reminderSyncFailed=ref(false),retrying=ref(false)
const sourcePick=ref<HTMLSelectElement>(),retryButton=ref<HTMLButtonElement>()
function restoreIfLost(origin:HTMLElement,target:()=>HTMLElement|undefined,valid:()=>boolean){
 void nextTick(()=>{
  const active=document.activeElement
  if(!live||!valid()||active&&active!==document.body&&active!==origin)return
  target()?.focus()
 })
}
async function retryReminders(){
 if(retrying.value)return
 const origin=retryButton.value,restore=document.activeElement===origin
 retrying.value=true
 try{await invoke('sync_alerts',{token:props.token});reminderSyncFailed.value=false;window.dispatchEvent(new Event('hd-agenda-refresh'))}
 catch(e){if(isLockedError(e))emit('lock')}
 finally{
  retrying.value=false
  if(origin&&restore)restoreIfLost(origin,()=>reminderSyncFailed.value?retryButton.value:focusPlan.value,()=>!retrying.value)
 }
}
let live=true
onBeforeUnmount(()=>{live=false})
function setup(){
 error.value=''
 const prior=current.value.plan?.rule
 draft.value={weekday:choice(prior?.weekday),weekend:choice(prior?.weekend)}
 if(!prior)draft.value.weekday.enabled=true
 effective.value=selected.value
 editing.value=true
}
function close(){
 if(busy.value)return
 editing.value=false
 error.value=''
 void nextTick(()=>trigger.value?.focus())
}
async function save(date:string,rule:Rule){
 if(busy.value)return
 error.value=''
 busy.value=true
 const change={date,rule,expected:props.events.length,operation:crypto.randomUUID().replaceAll('-','')}
 try{
  const saved=await invoke<{events:RoutineEvent[],remindersSynced:boolean}>('save_routine',{change,token:props.token})
  if(!live)return
  reminderSyncFailed.value=!saved.remindersSynced
  emit('update',saved.events)
  busy.value=false
  if(editing.value){emit('effective',date);close()}
 }catch(e){
  if(!live)return
  if(isLockedError(e))emit('lock')
  else{
   if(isErrorCode(e,'record.revisionConflict')||isErrorCode(e,'record.stateConflict'))await props.refresh()
   error.value=errorMessageKey(e)
  }
 }finally{busy.value=false}
}
function submit(){
 const rule:Rule={kind:'plan',weekday:null,weekend:null}
 for(const key of groups){
  const {enabled,bed,wake,window}=draft.value[key]
  if(!enabled)continue
  if(!bed||!wake||bed===wake||!Number.isInteger(window)||window<0||window>720){error.value='rtInvalid';return}
  rule[key]={bed,wake,window}
 }
 void save(effective.value,rule)
}
async function pick(event:Event){
 const origin=event.target as HTMLSelectElement,record=origin.value,date=selected.value
 if(!record||busy.value)return
 const restore=document.activeElement===origin
 await save(date,{kind:'select',record})
 if(restore)restoreIfLost(origin,()=>sourcePick.value??focusPlan.value,()=>selected.value===date&&!busy.value&&!editing.value)
}
</script>
<template>
<section class="stack routine-page">
 <div class="spread wrap"><small>{{t('recordFor')}} · {{member}}</small>
 <div class="row wrap"><button v-if="fromCalendar" class="outline" @click="emit('calendar')">{{t('calendar')}}</button>
 <button ref="trigger" class="primary" data-test="routine-edit" @click="setup" :disabled="busy"><SlidersHorizontal/>{{t('rtEdit')}}</button></div></div>
 <div v-if="reminderSyncFailed" class="card row wrap"><span role="status">{{t('routineSyncWarning')}}</span><button ref="retryButton" class="outline" :disabled="retrying" @click="retryReminders">{{t('routineSyncRetry')}}</button></div>
 <div ref="focusPlan" tabindex="-1" class="card stack" data-test="routine-plan">
 <div class="spread wrap"><h2 class="row"><AlarmClock :size="19"/>{{t('rtPlan')}}</h2><small v-if="plan">{{t('rtDate')}} · {{dateText(plan.date,true)}}</small></div>
 <div class="pair"><div v-for="key in groups" :key="key" class="target stack" :class="{located:alertKind&&selected===date&&key===current.group}"><small v-if="alertKind&&selected===date&&key===current.group" data-test="routine-located">{{t(alertKind==='bed'?'bedPending':'wakePending')}} · {{t('wakeDate')}} {{dateText(date,true)}}</small><small>{{t(key)}}</small><strong>{{targetText(plan?.rule[key])}}</strong></div></div>
 <template v-if="plan"><NextReminder kind="bed" :source="plan.date"/><NextReminder kind="wake" :source="plan.date"/></template>
 <details v-if="model.plans.length"><summary>{{t('rtVersions')}} · {{model.plans.length}}</summary>
 <p class="small" v-for="(p,i) in [...model.plans].reverse()" :key="i">{{dateText(p.date,true)}} · {{t('weekday')}} {{targetText(p.rule.weekday)}} · {{t('weekend')}} {{targetText(p.rule.weekend)}}</p>
 </details>
 </div>
 <div class="card stack">
 <div class="spread wrap"><h2>{{t('rtWeek')}}</h2><small>{{dateText(week.days[0].date)}} – {{dateText(cutoff,true)}}</small></div>
 <div class="spread wrap" data-test="routine-summary">
 <div><strong class="ratio">{{week.valid?week.inside+' / '+week.valid:'—'}}</strong> {{t('rtInside')}} / {{t('rtValid')}}</div>
 <div class="row wrap"><span>{{t('rtMissing')}} {{week.missing}}</span><span>{{t('rtNoPlan')}} {{week.unplanned}}</span><span v-if="week.choose">{{t('rtChoose')}} {{week.choose}}</span></div>
 </div>
 <small>{{t('rtRule')}}</small>
 <div class="strip">
 <button v-for="d in week.days" :key="d.date" :aria-pressed="selected===d.date" :data-state="d.status" @click="selected=d.date;error=''" :disabled="busy">
 <b>{{dateText(d.date)}}</b><i/><span>{{t(d.status)}}</span>
 </button>
 </div>
 <div class="spread wrap"><h3>{{dateText(selected,true)}} · {{t(current.group)}}</h3><small>{{t('rtTarget')}} · {{targetText(current.target)}}</small></div>
 <label v-if="current.options.length>1||(!current.source&&current.options.length)" class="field">{{t('rtSource')}}
 <select ref="sourcePick" data-test="routine-pick" :key="selected+events.length+error" :value="current.source?.id??''" @change="pick" :disabled="busy">
 <option disabled value="">{{t('rtChoose')}}</option>
 <option v-for="s in current.options" :key="s.id" :value="s.id">{{dateText(s.row.start.date)}} {{s.row.start.time}} → {{s.row.end.time}}</option>
 </select></label>
 <div v-if="current.source" class="pair" data-test="routine-actual">
 <div class="target stack"><small class="row"><Moon :size="15"/>{{t('rtBed')}} · {{dateText(current.source.row.start.date)}}</small><strong>{{current.source.row.start.time}} <span v-if="current.deviation">{{delta(current.deviation.bed)}}</span></strong></div>
 <div class="target stack"><small class="row"><Sunrise :size="15"/>{{t('rtWake')}} · {{dateText(current.source.row.end.date)}}</small><strong>{{current.source.row.end.time}} <span v-if="current.deviation">{{delta(current.deviation.wake)}}</span></strong></div>
 </div>
 <button v-if="current.source||!current.options.length" class="outline" data-test="routine-source" @click="emit('sleep',selected,current.source?.id)">{{t(current.source?'rtActual':'sleepNew')}}</button>
 <p v-if="error&&!editing" role="alert">{{t(error)}}</p>
 </div>
 <Dialog :visible="editing" :header="t('rtPlan')" :footer="false" :close-on-overlay-click="false" destroy-on-close @close="close">
 <form class="stack" @submit.prevent="submit">
 <label class="field">{{t('rtDate')}}<DatePicker :key="locale" v-model="effective" :format="locale==='zh'?'YYYY年M月D日':'MM/DD/YYYY'" value-type="YYYY-MM-DD" :allow-input="false" :clearable="false"/></label>
 <small>{{t('rtVersion')}}</small>
 <small v-if="model.plans.some(p=>p.date===effective)">{{t('rtSameDate')}}</small>
 <div v-for="key in groups" :key="key" class="stack">
 <label class="row"><input type="checkbox" v-model="draft[key].enabled" :data-test="key">{{t(key)}}</label>
 <div v-if="draft[key].enabled" class="times">
 <label class="field">{{t('rtBed')}}<input type="time" required v-model="draft[key].bed" :data-test="key+'-bed'"></label>
 <label class="field">{{t('rtWake')}}<input type="time" required v-model="draft[key].wake" :data-test="key+'-wake'"></label>
 <label class="field">{{t('rtWindow')}}<input type="number" required min="0" max="720" step="1" v-model.number="draft[key].window"></label>
 </div></div>
 <p v-if="error" role="alert">{{t(error)}}</p>
 <div class="row"><button type="submit" class="primary" :disabled="busy" data-test="routine-save">{{t('save')}}</button><button type="button" class="outline" :disabled="busy" @click="close">{{t('cancel')}}</button></div>
 </form>
 </Dialog>
</section>
</template>
<style scoped>
.target.located{outline:2px solid var(--main);outline-offset:1px}
.card{padding:18px}
.target{padding:12px 15px;gap:5px;background:color-mix(in srgb,var(--main) 6%,transparent);border-radius:12px}
.target strong{font-size:17px;font-variant-numeric:tabular-nums}
.target span{font-size:14px;color:var(--main)}
.ratio{color:var(--main);font-size:28px;margin-right:8px}
.strip{display:grid;grid-template-columns:repeat(7,minmax(0,1fr));gap:6px}
.strip button{display:grid;justify-items:center;gap:8px;padding:10px 3px;border:1px solid transparent;border-radius:10px;font-size:13px}
.strip button:hover{background:color-mix(in srgb,var(--main) 4%,transparent)}
.strip button[aria-pressed=true]{border-color:var(--main);background:color-mix(in srgb,var(--main) 6%,transparent)}
.strip i{width:80%;height:5px;border-radius:6px;border:1px dashed var(--muted)}
[data-state=rtInside] i{background:var(--main);border:none}
[data-state=rtOutside] i{border:2px solid var(--blue)}
[data-state=rtNoPlan] i{border:none;background:var(--rule)}
.times{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:10px;align-items:end}
.times input{min-width:0;width:100%}
[role=alert]{color:var(--amber)}
@media(max-width:700px){.strip{grid-template-columns:repeat(auto-fit,minmax(88px,1fr))}.times{grid-template-columns:repeat(2,minmax(0,1fr))}}
</style>
