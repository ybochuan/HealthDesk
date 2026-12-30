<script setup lang="ts">
import {computed,ref} from 'vue'
import {useI18n} from 'vue-i18n'
import {plotMetric,readMetric,type Metric,type Sample} from './activity-files'
const props=defineProps<{points:Sample[]}>()
const {t,locale}=useI18n()
const units={hr:'bpm',speed:'m/s',pace:'min/km',cadence:'rpm',power:'W'}
const keys=Object.keys(units) as Metric[]
const metric=ref<Metric>(keys.find(k=>props.points.some(p=>readMetric(p,k)!==undefined))??'hr')
const index=ref(0)
const plot=computed(()=>plotMetric(props.points,metric.value))
const selected=computed(()=>props.points[index.value])
function label(value?:number){
 if(value===undefined)return '—'
 if(metric.value==='pace'){
  const seconds=Math.round(value*60)
  return Math.floor(seconds/60)+':'+String(seconds%60).padStart(2,'0')+' min/km'
 }
 return value.toLocaleString(locale.value,{maximumFractionDigits:6})+' '+units[metric.value]
}
function position(x:number,value:number){
 const {max,min}=plot.value
 return (6+588*x)+','+(max===min?60:110-100*(value-min)/(max-min))
}
const path=computed(()=>plot.value.runs.map(run=>
 'M'+run.map(p=>position(p.x,p.value)).join('L')+(run.length===1?'h0.01':'')
).join(''))
const focus=computed(()=>{
 const time=Date.parse(selected.value.time),value=readMetric(selected.value,metric.value)
 if(value===undefined||!Number.isFinite(time))return
 const {first,last}=plot.value
 return position(last===first?0.5:(time-first)/(last-first),value)
})
</script>
<template>
 <section v-if="points.length" class="curve stack" data-test="curve">
  <div class="spread wrap">
   <label>{{t('curveMetric')}} <select v-model="metric">
    <option v-for="key in keys" :key="key" :value="key">{{t('curve_'+key)}}</option>
   </select></label>
   <small v-if="path">{{label(plot.min)}} – {{label(plot.max)}}</small>
   <small v-else>{{t('curveEmpty')}}</small>
  </div>
  <svg v-if="path" viewBox="0 0 600 120" aria-hidden="true">
   <path d="M6 10H594 M6 60H594 M6 110H594" stroke="var(--edge)"/>
   <path :d="path" fill="none" stroke="var(--main)" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>
   <circle v-if="focus" :transform="'translate('+focus+')'" r="5" fill="var(--main)" stroke="var(--card)" stroke-width="2"/>
  </svg>
  <output>#{{index+1}} · {{selected.time||'—'}} · <b>{{label(readMetric(selected,metric))}}</b>
   <span v-if="selected.metres!==undefined"> · {{t('curveDistance')}} {{selected.metres}} m</span>
  </output>
  <input v-if="points.length>1" v-model.number="index" type="range" min="0" :max="points.length-1" :aria-label="t('curveSample')" :aria-valuetext="(index+1)+' · '+(selected.time||'—')+' · '+label(readMetric(selected,metric))">
  <small>{{t('curveHint')}}</small>
 </section>
</template>
<style scoped>
.curve{min-width:0;padding:12px;background:var(--sub);border-radius:10px;gap:6px;font-variant-numeric:tabular-nums}
svg,input{width:100%;accent-color:var(--main);margin:0}
select{background:var(--card);color:var(--ink);border:1px solid var(--edge);border-radius:8px;padding:6px}
small{color:var(--muted)}
</style>
