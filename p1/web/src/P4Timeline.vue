<script setup lang="ts">
import {computed,ref,watch,onMounted,onBeforeUnmount} from 'vue'
import {useI18n} from 'vue-i18n'
import {facts,type Category,type VisitRecords} from './visit'
import {periods,sourceOf,type Cycle,type Span,dimensions,daysInRange,review,startDate,type Question,type ReviewRange} from './p4-timeline'
import {timelineCopy} from './p4-timeline-copy'
import {kinds} from './model'
const props=defineProps<{records:VisitRecords,end:string}>()
const emit=defineEmits<{back:[],visit:[ReviewRange],source:[ReturnType<typeof sourceOf>]}>()
const {locale,t}=useI18n()
const w=computed(()=>timelineCopy[locale.value==='zh'?'zh':'en'])
const to=ref(props.end),period=ref(30),from=ref(startDate(to.value,30))
const selected=ref<Category[]>([...kinds,'labs'])
const question=ref<Question>('all'),limit=ref(30)
const questions:Question[]=['all','latest','together','gaps']
const label=(k:Category)=>t(k==='labs'?'visitLabs':k)
const range=computed(()=>({from:from.value,to:to.value,categories:[...selected.value]}))
const rows=computed(()=>daysInRange(from.value,to.value)?facts(props.records,t,from.value,to.value):[])
const data=computed(()=>review(rows.value,range.value,question.value))
const heading=ref<HTMLElement>()
function hide(){if(document.hidden)emit('back')}
onMounted(()=>{heading.value?.focus();document.addEventListener('visibilitychange',hide)})
onBeforeUnmount(()=>document.removeEventListener('visibilitychange',hide))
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
  const records=facts(props.records,t,span.from,span.to)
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
   <label v-for="k in dimensions" :key="k"><input type="checkbox" v-model="selected" :value="k" :data-test="'timeline-'+k">{{label(k)}} <small>{{data.counts.get(k)??(selected.includes(k)?0:'—')}}</small></label>
  </fieldset>
  <p v-if="!data.days||!selected.length" role="status">{{!data.days?w.invalid:w.pick}}</p>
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
    <article v-for="r in data.visible.slice(0,limit)" :key="r.category+r.id">
     <div>{{r.date}} {{r.time}}<small>{{r.zone}}</small></div>
     <div><b>{{r.metric}} · {{r.value}} {{r.unit}}</b><small>{{r.context}}</small></div>
     <div>{{w.source}} · {{r.source}}<button type="button" class="link" data-test="timeline-source" @click="emit('source',sourceOf(r))">{{r.category==='labs'?w.report:r.category==='routine'?w.sleepOrigin:w.origin}}</button></div>
    </article>
   </div>
   <button v-if="(question==='gaps'?data.gaps:data.visible).length>limit" class="outline" type="button" @click="limit+=30">{{w.more}}</button>
   <footer v-if="data.total"><p>{{w.scope}}</p><button class="outline" data-test="timeline-visit" type="button" @click="emit('visit',range)">{{w.visit}}</button></footer>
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
