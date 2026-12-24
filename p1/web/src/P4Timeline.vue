<script setup lang="ts">
import {computed,ref,shallowRef,watch,onMounted,onBeforeUnmount} from 'vue'
import {useI18n} from 'vue-i18n'
import {facts,type VisitRecords} from './visit'
import {localOnly,visitCategories,type Dimension,type LocalCategory,periods,sourceOf,type Cycle,type Span,dimensions,daysInRange,review,startDate,type Question,type ReviewRange} from './p4-timeline'
import {timelineCopy} from './p4-timeline-copy'
import {kinds,newestReading} from './model'
import {invoke} from '@tauri-apps/api/core'
import {presentError} from './errors'
import type {Book} from './lifestyle'
import {localRows,lifestyleRows,type LocalRows} from './p4-local-rows'
const props=defineProps<{records:VisitRecords,end:string,token:string,readGeneration:()=>number}>()
const emit=defineEmits<{lock:[],back:[],visit:[ReviewRange],source:[ReturnType<typeof sourceOf>]}>()
const {locale,t}=useI18n()
const w=computed(()=>timelineCopy[locale.value==='zh'?'zh':'en'])
const to=ref(props.end),period=ref(30),from=ref(startDate(to.value,30))
const selected=ref<Dimension[]>([...kinds,'labs'])
const question=ref<Question>('all'),limit=ref(30)
const questions:Question[]=['all','latest','together','gaps']
const label=(k:Dimension)=>t(k==='labs'?'visitLabs':k)
const range=computed(()=>({from:from.value,to:to.value,categories:[...selected.value]}))
const extras=shallowRef<Partial<LocalRows>>({})
const requested=computed(()=>selected.value.filter(localOnly))
const visitRange=computed(()=>({...range.value,categories:visitCategories(selected.value)}))
const pending=ref(false),error=ref('')
let seq=0
async function load(){
 const n=++seq,token=props.token,generation=props.readGeneration()
 const current=()=>seq===n&&token===props.token&&generation===props.readGeneration()&&!document.hidden
 const wanted=requested.value
 extras.value={};error.value='';pending.value=!!wanted.length
 if(!wanted.length)return
 const next:Partial<LocalRows>={}
 async function read(k:LocalCategory){
  if(k==='lifestyle')next.lifestyle=lifestyleRows(await invoke<Book>('lifestyle',{token}))
  else if(k==='meals')next.meals=await invoke<LocalRows['meals']>('meal_calendar',{token})
  else next.oralHealth=await invoke<LocalRows['oralHealth']>('oral_calendar',{token})
 }
 try{
  await Promise.all(wanted.map(read))
  if(current())extras.value=next
 }catch(e){
  if(!current())return
  const failure=presentError(e)
  if(failure.ui==='lock')emit('lock')
  else error.value=failure.messageKey
 }finally{if(current())pending.value=false}
}
watch(()=>requested.value.join(','),load,{flush:'sync'})
const extraRows=computed(()=>localRows(extras.value,t))
function recordsFor(span:Span){
 const base=facts(props.records,t,span.from,span.to)
 return extraRows.value.length?[...base,...extraRows.value].sort(newestReading):base
}
const rows=computed(()=>daysInRange(from.value,to.value)?recordsFor(range.value):[])
const canVisit=computed(()=>rows.value.some(r=>r.date>=from.value&&r.date<=to.value&&!localOnly(r.category)&&visitRange.value.categories.includes(r.category)))
const data=computed(()=>review(rows.value,range.value,question.value))
const heading=ref<HTMLElement>()
function hide(){if(document.hidden){++seq;extras.value={};emit('back')}}
onMounted(()=>{heading.value?.focus();document.addEventListener('visibilitychange',hide)})
onBeforeUnmount(()=>{++seq;document.removeEventListener('visibilitychange',hide)})
watch([to,period],()=>{if(period.value)from.value=startDate(to.value,period.value)})
watch([range,question],()=>limit.value=30)
const comparing=ref(false),cycle=ref<Cycle>('range')
const modes:Cycle[]=['range','month','quarter','year']
const comparison=computed(()=>{
 if(!comparing.value)return null
 const pair=periods(range.value,cycle.value)
 if(!pair)return null
 return (['previous','current'] as const).map(key=>{
  const span=pair[key]
  // Rebuild each span separately so ongoing episodes are clipped to its own start.
  const records=recordsFor(span)
  const {covered,days,counts,total}=review(records,{...span,categories:selected.value},'all')
  return {key,span,covered,days,counts,total}
 })
})
function inspect(span:Span){
 period.value=0;from.value=span.from;to.value=span.to
 comparing.value=false;question.value='all';limit.value=30
 heading.value?.focus()
}
</script>
<template>
 <section class="card timeline" data-test="timeline">
  <header><h2 ref="heading" tabindex="-1">{{w.open}}</h2><button type="button" class="outline" data-test="timeline-back" @click="emit('back')">{{w.back}}</button></header>
  <p>{{w.hint}}</p>
  <div class="controls">
   <label>{{w.from}}<input type="date" data-test="timeline-from" v-model="from" @input="period=0"></label>
   <label>{{w.to}}<input type="date" data-test="timeline-to" v-model="to"></label>
   <div class="choices"><button v-for="n in [7,30,90,365,0]" :key="n" class="outline" type="button" :aria-pressed="period===n" @click="period=n">{{n?n+' '+w.days:w.custom}}</button></div>
  </div>
  <fieldset><legend>{{w.types}}</legend>
   <label v-for="k in dimensions" :key="k"><input type="checkbox" v-model="selected" :value="k" :data-test="'timeline-'+k">{{label(k)}} <small>{{localOnly(k)&&(error||pending)?'—':data.counts.get(k)??(selected.includes(k)?0:'—')}}</small></label>
  </fieldset>
  <template v-if="requested.length"><p>{{w.local}}</p><p data-test="local-exclusions">{{w.excluded}}</p></template>
  <p v-if="pending" role="status">{{w.pending}}</p>
  <p v-else-if="error" role="alert">{{t(error)}} <button type="button" class="link" @click="load">{{t('reload')}}</button></p>
  <p v-else-if="!data.days||!selected.length" role="status">{{!data.days?w.invalid:w.pick}}</p>
  <template v-else>
   <div class="summary" role="status">
    <div>{{w.coverage}}<strong>{{data.covered}} / {{data.days}}</strong></div>
    <div>{{w.count}}<strong data-test="timeline-count">{{data.total}}</strong></div>
    <div>{{w.overlap}}<strong>{{data.together}}</strong></div>
   </div>
   <button type="button" class="outline" :aria-expanded="comparing" data-test="compare-toggle" @click="comparing=!comparing">{{w.compare}}</button>
   <section v-if="comparing" class="comparison" data-test="comparison">
    <select v-model="cycle" :aria-label="w.compare" data-test="compare-mode">
     <option v-for="mode in modes" :key="mode" :value="mode">{{w[mode]}}</option>
    </select>
    <p>{{w.basis}}</p>
    <p v-if="!comparison" role="status">{{w.outside}}</p>
    <div v-else class="periods">
     <div v-for="c in comparison" :key="c.key" class="period" :data-test="'period-'+c.key">
      <b>{{w[c.key]}} · {{c.span.from}} – {{c.span.to}}</b>
      <p>{{w.coverage}} · {{c.covered}} / {{c.days}}</p>
      <p>{{w.count}} · {{c.total}}</p>
      <dl><div v-for="k in selected" :key="k"><dt>{{label(k)}}</dt><dd>{{c.counts.get(k)??0}}</dd></div></dl>
      <button type="button" class="outline" @click="inspect(c.span)">{{w.inspect}}</button>
     </div>
    </div>
   </section>
   <div class="choices" role="group" :aria-label="w.query">
    <button v-for="q in questions" :key="q" type="button" class="outline" :data-test="'query-'+q" :aria-pressed="question===q" @click="question=q">{{w[q]}}</button>
   </div>
   <div v-if="question==='gaps'" data-test="timeline-gaps">
    <p>{{data.gaps.length?w.missing:w.complete}}</p>
    <p v-for="g in data.gaps.slice(0,limit)" :key="g.start">{{g.start}}{{g.end!==g.start?' – '+g.end:''}}</p>
   </div>
   <div v-else>
    <p role="status">{{data.visible.length?w.shown+' · '+data.visible.length:w.none}}</p>
    <article v-for="r in data.visible.slice(0,limit)" :key="r.category+r.id+r.date">
     <div>{{r.date}} {{r.time}}<small>{{r.zone}}</small></div>
     <div><b>{{r.metric}}<template v-if="r.value"> · {{r.value}} {{r.unit}}</template></b><small>{{r.context}}</small></div>
     <div>{{w.source}} · {{r.source}}<button type="button" class="link" data-test="timeline-source" @click="emit('source',sourceOf(r))">{{r.category==='labs'?w.report:r.category==='routine'?w.sleepOrigin:w.origin}}</button></div>
    </article>
   </div>
   <button v-if="(question==='gaps'?data.gaps:data.visible).length>limit" class="outline" type="button" @click="limit+=30">{{w.more}}</button>
   <footer v-if="canVisit"><p>{{w.scope}}<br><b data-test="visit-categories">{{visitRange.categories.map(label).join(' · ')}}</b></p><button class="outline" data-test="timeline-visit" type="button" @click="emit('visit',visitRange)">{{w.visit}}</button></footer>
  </template>
 </section>
</template>
<style scoped>
.timeline{display:grid;min-width:0;gap:16px;margin:16px 0;padding:clamp(10px,2vw,24px);overflow-wrap:anywhere}
.comparison,.periods{display:grid;gap:10px;min-width:0}
.periods{grid-template-columns:repeat(auto-fit,minmax(min(100%,230px),1fr))}
.period{padding:12px;background:var(--card);border-radius:10px}
.period dl div{display:flex;justify-content:space-between;border-bottom:1px solid var(--rule);padding:5px 0}
.comparison select{min-width:0;max-width:100%;min-height:36px;background:var(--card);color:inherit;border:1px solid var(--edge);border-radius:10px}
header,.controls,.choices,fieldset,footer{display:flex;flex-wrap:wrap;gap:10px;align-items:center;min-width:0}
header,footer{justify-content:space-between}
h2,p{margin:0}
fieldset{border:0;padding:0}
fieldset label{display:flex;gap:6px;align-items:center;min-height:36px}
.controls label,small,.summary strong,.link{display:block}
input[type=date]{display:block;min-height:36px;color:inherit;background:transparent;border:1px solid var(--rule);border-radius:10px;padding:0 8px}
button{white-space:normal;height:auto;min-height:36px;max-width:100%}
button[aria-pressed=true]{background:var(--action);color:var(--selected-ink)}
.summary{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,140px),1fr));gap:10px}
.summary div{background:var(--card);border-radius:10px;padding:10px}
.summary strong{font-size:1.4em}
article{display:grid;gap:10px;grid-template-columns:1fr 2fr 1fr;border-bottom:1px solid var(--rule);padding:12px 0}
@media(max-width:900px){article{grid-template-columns:1fr}}
</style>
