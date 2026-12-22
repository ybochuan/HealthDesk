<script setup lang="ts">
import {computed,ref,shallowRef,onMounted,onBeforeUnmount} from 'vue'
import {invoke} from '@tauri-apps/api/core'
import {useI18n} from 'vue-i18n'
import {CalendarPlus,Plus} from 'lucide-vue-next'
import ToothChart from './ToothChart.vue'
import {care,clinical,supplies,isCare,isSupply,project,stats,type Book,type Row,type Kind,type RecordItem,type Action,type Change} from './oral'
import {localDate} from './model'
import {errorMessageKey,isLockedError} from './errors'
import type {FollowEvent} from './follow'
const props=defineProps<{member:string,token:string,target?:string,follows:FollowEvent[]}>()
const emit=defineEmits<{lock:[],visit:[id:string],plan:[id:string]}>()
const {t}=useI18n()
const label=(k:string)=>t('oral_'+k)
const token=props.token
const now=()=>{const d=new Date();return localDate(d)+'T'+d.toTimeString().slice(0,5)}
const uuid=()=>crypto.randomUUID().replaceAll('-','')
const blank=(kind:Kind):Row=>({kind,date:now().slice(0,10),time:now().slice(11),seconds:null,teeth:[],product:'',detail:'',note:'',lot:null,visit:null,plan:null})
const book=shallowRef<Book>({events:[],lots:{},visits:{}})
const lots=shallowRef<Record<string,string>>({})
const ready=ref(false),busy=ref(false),error=ref(''),saved=ref(false)
const groups={care,supplies,clinical}
const group=ref<keyof typeof groups|'all'>('all')
const selected=ref<number[]>([]),focus=ref(props.target||''),day=ref(''),query=ref(''),archive=ref(false)
const end=ref(localDate(new Date())),days=ref(7)
const action=ref<Action|''>(''),form=ref(blank('brush')),reason=ref(''),id=ref(''),operation=ref(''),seconds=ref(''),newPlan=ref(false)
const items=computed(()=>project(book.value.events))
const marked=computed(()=>new Set(items.value.flatMap(e=>e.voided?[]:e.row.teeth)))
const record=computed(()=>items.value.find(e=>e.id===id.value))
const isEntry=computed(()=>action.value==='create'||action.value==='edit')
const chart=computed(()=>stats(items.value,/^[0-9]{4}-[0-9]{2}-[0-9]{2}$/.test(end.value)?end.value:now().slice(0,10),days.value))
const peak=computed(()=>Math.max(1,...chart.value.days.map(d=>d.count??0)))
const planLabels=computed(()=>{
 const map=new Map<string,{due:string,reason:string}>()
 for(const {edit:e} of props.follows){
  if(e.action==='create')map.set(e.plan,{due:e.due,reason:e.reason})
  const plan=map.get(e.plan)
  if(plan&&e.action==='postpone')plan.due=e.due
 }
 return Object.fromEntries([...map].map(([key,v])=>[key,v.due+' · '+v.reason]))
})
const activeProducts=computed(()=>Array.from(new Set(items.value.flatMap(e=>!e.voided&&e.row.product?[e.row.product]:[]))))
const visible=computed(()=>items.value.filter(e=>{
 const r=e.row
 if(focus.value)return focus.value===e.id
 return (archive.value||!e.voided)&&(!day.value||day.value===r.date)
  &&(!selected.value.length||r.teeth.includes(selected.value[0]))
  &&(group.value==='all'||groups[group.value].some(k=>k===r.kind))
  &&[r.detail,r.product,r.note,label(r.kind)].some(s=>s.toLowerCase().includes(query.value.trim().toLowerCase()))
}))
function resetFilters(){
 focus.value=day.value=query.value=''
 group.value='all';selected.value=[];archive.value=false
}
function filterTooth(teeth:number[]){resetFilters();selected.value=teeth}
function reset(){
 action.value='';reason.value=id.value=operation.value=seconds.value=error.value=''
 form.value=blank('brush');newPlan.value=saved.value=false
}
function start(a:Action,e?:RecordItem,kind?:Kind){
 reset();action.value=a;id.value=e?.id??uuid();operation.value=uuid()
 if(e){
  form.value={...e.row,teeth:[...e.row.teeth]}
  seconds.value=e.row.seconds===null?'':String(e.row.seconds)
 }else{
  const k=kind??(group.value==='all'?(selected.value.length?'profile':'brush'):groups[group.value][0])
  form.value={...blank(k),teeth:[...selected.value]}
 }
 if(isEntry.value)void refreshLots()
}
function switchKind(){
 if(!isCare(form.value.kind))seconds.value=''
 if(!isCare(form.value.kind)&&!isSupply(form.value.kind)){
  form.value.product='';form.value.lot=null
 }
}
function attachPlan(plan:string){
 if(isEntry.value){form.value.plan=plan;newPlan.value=true}
}
defineExpose({attachPlan})
let alive=true,sequence=0,timer:number|undefined
function fail(e:unknown){
 if(isLockedError(e)){emit('lock');return}
 error.value=errorMessageKey(e)
}
function clearLots(){sequence++;lots.value={}}
async function refreshLots(){
 if(!alive||document.hidden||!document.hasFocus()||!ready.value||busy.value||!isEntry.value&&!book.value.events.some(e=>e.change.row?.lot))return
 const seq=++sequence
 try{
  const choices=await invoke<Record<string,string>>('oral_lots',{token})
  if(!alive||token!==props.token||seq!==sequence)return
  lots.value=choices
 }catch(e){if(alive&&seq===sequence){clearLots();fail(e)}}
}
async function run(change?:Change){
 if(busy.value)return
 busy.value=true;error.value='';sequence++
 try{
  const b=await invoke<Book>('oral_records',{token,change:change??null})
  if(!alive||token!==props.token)return
  lots.value=document.hidden||!document.hasFocus()?{}:b.lots
  book.value={...b,lots:{}}
  ready.value=true
  if(change){
   reset();resetFilters();saved.value=true;archive.value=change.action==='void'
   if(change.row)end.value=change.row.date
  }
 }catch(e){if(alive)fail(e)}finally{busy.value=false}
}
function save(){
 if(!action.value||busy.value)return
 const r=form.value
 const duration=String(seconds.value)
 if(isEntry.value&&(r.date+'T'+r.time>now()||r.kind==='profile'&&!r.teeth.length||
  isSupply(r.kind)&&!r.product.trim()||!isSupply(r.kind)&&!isCare(r.kind)&&!r.detail.trim()||
  (duration!==''&&(!/^[0-9]+$/.test(duration)||Number(duration)>86400)))){
  error.value='oral_bad';return
 }
 if(isEntry.value&&r.lot&&!lots.value[r.lot]){error.value='oral_lotChanged';return}
 const row=isEntry.value?{...r,seconds:duration===''?null:Number(duration)}:null
 void run({action:action.value,id:id.value,operation:operation.value,expected:record.value?.history.length??0,row,reason:reason.value.trim()})
}
onMounted(()=>{
 void run()
 window.addEventListener('focus',refreshLots)
 window.addEventListener('blur',clearLots)
 timer=window.setInterval(refreshLots,5000)
})
onBeforeUnmount(()=>{
 alive=false;clearLots();window.clearInterval(timer)
 window.removeEventListener('focus',refreshLots)
 window.removeEventListener('blur',clearLots)
})
</script>
<template>
<section class="stack oral" data-test="oral-page">
 <div class="spread wrap">
  <strong>{{member}} · {{t('oralHealth')}}</strong>
  <button v-if="action" class="outline" :disabled="busy" @click="reset">{{t('cancel')}}</button>
  <button v-else-if="ready" class="primary" data-test="oral-add" @click="start('create')"><Plus :size="16"/>{{label('create')}}</button>
 </div>
 <div v-if="error" role="alert">{{t(error)}} <button v-if="!action" class="link" @click="run()">{{t('reload')}}</button></div>
 <small v-if="saved" role="status">{{t('success')}}</small>
 <form v-if="action" class="panel stack" autocomplete="off" @submit.prevent="save">
  <fieldset :disabled="busy" class="stack">
   <strong>{{label(action)}}</strong>
   <template v-if="isEntry">
    <div class="fields">
     <label class="field">{{label('kind')}}<select v-model="form.kind" data-test="oral-kind" @change="switchKind">
      <optgroup v-for="(ks,g) in groups" :key="g" :label="label(g)"><option v-for="k in ks" :key="k" :value="k">{{label(k)}}</option></optgroup>
     </select></label>
     <label class="field">{{t('date')}}<input type="date" v-model="form.date" :max="now().slice(0,10)" data-test="oral-date" required/></label>
     <label class="field">{{t('time')}}<input type="time" v-model="form.time" required data-test="oral-time"/></label>
     <label v-if="isCare(form.kind)" class="field">{{label('seconds')}}<input v-model="seconds" inputmode="numeric" maxlength="5" pattern="[0-9]*" data-test="oral-seconds"/></label>
    </div>
    <template v-if="isCare(form.kind)||isSupply(form.kind)">
     <div class="fields">
      <label class="field">{{label('product')}}<input v-model="form.product" data-test="oral-product" list="oral-products" :required="isSupply(form.kind)" maxlength="120"/></label>
      <datalist id="oral-products"><option v-for="p in activeProducts" :key="p">{{p}}</option></datalist>
      <label class="field">{{label('lot')}}<select v-model="form.lot" data-test="oral-lot"><option v-if="form.lot&&!lots[form.lot]" :value="form.lot" disabled>{{label('lotChanged')}}</option><option :value="null">—</option><option v-for="(name,key) in lots" :key="key" :value="key">{{name}}</option></select></label>
     </div>
     <small>{{label('lotHint')}}</small>
    </template>
    <ToothChart multiple :selected="form.teeth" :marked="marked" @change="form.teeth=$event"/>
    <small v-if="form.kind==='profile'">{{label('profileHint')}}</small>
    <label class="field">{{label('detail')}} {{isCare(form.kind)||isSupply(form.kind)?'· '+label('optional'):''}}<input v-model="form.detail" :required="!isCare(form.kind)&&!isSupply(form.kind)" maxlength="200" data-test="oral-detail"/></label>
    <label class="field">{{t('note')}}<input v-model="form.note" maxlength="1000" data-test="oral-note"/></label>
    <div class="fields">
     <label class="field">{{label('visit')}}<select v-model="form.visit" data-test="oral-visit"><option :value="null">—</option><option v-for="(name,key) in book.visits" :key="key" :value="key">{{name}}</option></select></label>
     <label class="field">{{label('plan')}}<select v-model="form.plan" data-test="oral-plan"><option :value="null">—</option><option v-for="(name,key) in planLabels" :key="key" :value="key">{{name}}</option></select></label>
    </div>
    <div class="row wrap"><button type="button" class="outline" data-test="oral-new-plan" @click="emit('plan','')"><CalendarPlus :size="16"/>{{label('newPlan')}}</button><small>{{label(newPlan?'planSaved':'planHint')}}</small></div>
   </template>
   <p v-else>{{form.date}} {{form.time}} · {{label(form.kind)}} {{form.teeth.join(' · ')}} {{form.detail}} {{form.product}}</p>
   <label v-if="action!=='create'" class="field">{{t('reason')}}<input v-model="reason" required maxlength="200" data-test="oral-reason"/></label>
   <div><button class="primary" data-test="oral-save">{{t(action==='create'?'save':'commitChange')}}</button></div>
  </fieldset>
 </form>
 <template v-else-if="ready">
  <div class="panel"><ToothChart :selected="selected" :marked="marked" @change="filterTooth"/></div>
  <div v-if="!selected.length&&!focus" class="stack panel">
   <div class="spread wrap">
    <strong>{{label('frequency')}}</strong>
    <div class="row wrap">
     <button v-for="n in [7,30,90]" :key="n" :class="days===n?'primary':'outline'" @click="days=n;day=''">{{n}} {{t('days')}}</button>
     <input type="date" :aria-label="label('through')" v-model="end" :max="now().slice(0,10)" @change="day=''"/>
    </div>
   </div>
   <div class="fields stats">
    <div>{{label('brush')}}<b data-test="oral-count">{{chart.brushes}}</b></div>
    <div>{{label('floss')}}<b>{{chart.floss}}</b></div>
    <div>{{label('timed')}}<b>{{chart.timed?chart.seconds:'—'}}</b></div>
   </div>
   <div class="points" :key="days+end">
    <button v-for="d in [...chart.days].reverse()" :key="d.date" :aria-pressed="day===d.date" :title="d.date" @click="resetFilters();day=d.date">
     {{d.count??'—'}}<i><em v-if="d.count" :style="{height:100*d.count/peak+'%'}"/></i><small>{{d.date.slice(5)}}</small>
    </button>
   </div>
   <small>— {{label('noData')}}</small>
  </div>
  <div class="spread wrap">
   <strong>{{selected.length?label('profileTab')+' · '+selected[0]:day||t('more')}} · {{visible.length}}</strong>
   <button v-if="focus||selected.length||day||group!=='all'||query" data-test="oral-clear" class="link" @click="resetFilters">{{label('showAll')}}</button>
  </div>
  <div v-if="!focus" class="row wrap">
   <button v-for="g in (['all','care','supplies','clinical'] as const)" :key="g" :data-test="'oral-'+g" :class="group===g?'primary':'outline'" @click="group=g">{{g==='all'?t('all'):label(g)}}</button>
   <input type="search" v-model="query" :aria-label="label('search')" :placeholder="label('search')"/>
   <label class="row"><input type="checkbox" v-model="archive" data-test="oral-archive"/>{{label('archive')}}</label>
  </div>
  <p v-if="!visible.length">{{t('empty')}}</p>
  <article v-for="e in visible" :key="e.id" class="panel stack" data-test="oral-row">
   <div class="spread wrap">
    <strong>{{label(e.row.kind)}} · {{e.row.date}} {{e.row.time}} {{e.voided?t('voided'):''}}</strong>
    <div class="row wrap">
     <button v-if="!e.voided" class="outline" data-test="oral-edit" @click="start('edit',e)">{{label('edit')}}</button>
     <button class="link" data-test="oral-toggle" @click="start(e.voided?'restore':'void',e)">{{label(e.voided?'restore':'void')}}</button>
    </div>
   </div>
   <div class="row wrap">
    <span v-if="!e.row.teeth.length">{{label('whole')}}</span>
    <button v-for="n in e.row.teeth" :key="n" class="outline" @click="filterTooth([n])">{{label('tooth')}} {{n}}</button>
    <span>{{e.row.product}} {{e.row.detail}}</span>
    <span v-if="e.row.seconds!==null">{{e.row.seconds}} s</span>
   </div>
   <p v-if="e.row.note">{{e.row.note}}</p>
   <small v-if="e.row.lot&&lots[e.row.lot]">{{t('familyCabinet')}} · {{lots[e.row.lot]}}</small>
   <div v-if="!e.voided" class="row wrap">
    <button v-if="e.row.visit&&book.visits[e.row.visit]" class="link" @click="emit('visit',e.row.visit)">{{label('viewVisit')}} · {{book.visits[e.row.visit]}}</button>
    <button v-if="e.row.plan&&planLabels[e.row.plan]" class="link" data-test="oral-view-plan" @click="emit('plan',e.row.plan)">{{label('viewPlan')}} · {{planLabels[e.row.plan]}}</button>
   </div>
   <details><summary>{{t('revisionLog')}} · {{e.history.length}}</summary>
    <p v-for="{change:c,at} in e.history" :key="c.operation">{{at}} · {{label(c.action)}} {{c.reason}}
     <template v-if="c.row">{{c.row.date}} {{c.row.time}} · {{label(c.row.kind)}} {{c.row.teeth.join(' · ')}} {{c.row.product}} {{c.row.seconds===null?'':c.row.seconds+' s'}} {{c.row.detail}} {{c.row.note}} {{c.row.lot?lots[c.row.lot]:''}} {{c.row.visit?book.visits[c.row.visit]:''}} {{c.row.plan?planLabels[c.row.plan]:''}}</template>
    </p>
   </details>
  </article>
 </template>
</section>
</template>
<style scoped>
.oral{overflow-wrap:anywhere;min-width:0}
fieldset{padding:0;border:none;margin:0;min-width:0}
.panel,.field,.field>*,input,.points,.stats div{min-width:0;max-width:100%}
input[type=checkbox]{width:17px;height:17px}
input[type=search]{flex:1 1 190px}
button{white-space:normal;min-height:36px;height:auto;max-width:100%}
.fields{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(180px,100%),1fr));gap:16px}
.stats div{background:var(--sub);padding:12px;border-radius:10px}
.stats b{display:block;font-size:22px;margin-top:6px}
.points{display:flex;overflow:auto;direction:rtl;gap:6px;padding:4px}
.points button{direction:ltr;flex:1 0 52px;display:grid;justify-items:center;gap:4px;color:inherit;background:var(--sub);border-radius:10px;padding:6px}
.points button[aria-pressed=true]{outline:2px solid var(--blue)}
.points i{display:flex;align-items:end;height:52px;background:var(--rule);border-radius:8px;width:12px}
.points em{width:100%;background:linear-gradient(#1766da,#155dfc);border-radius:8px}
summary{cursor:pointer;padding:6px 0}
p{margin:0}
</style>
