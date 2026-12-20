<script setup lang="ts">
import {ref,computed,watch,nextTick} from 'vue'
import {useI18n} from 'vue-i18n'
import {ChevronLeft,ChevronRight,ChevronsUpDown} from 'lucide-vue-next'
import {activities,activityWeek,parts,type ActivityEvent} from './activity'
import {sleeping,sleepWeek,type SleepEvent} from './sleep'
import {localDate} from './model'
const props=defineProps<{date:string,name:string,events:ActivityEvent[],sleeps:SleepEvent[],weight?:string,role:string}>()
const emit=defineEmits<{family:[],sport:[],sleep:[],calendar:[string],date:[string]}>()
const {t,locale}=useI18n()
const shift=(date:string,n:number)=>new Date(Date.parse(date+'T00:00:00Z')+n*86400000).toISOString().slice(0,10)
const hover=ref(''),selected=ref(props.date)
watch(()=>props.date,date=>{selected.value=date;hover.value=''})
const records=computed(()=>activities(props.events).filter(r=>!r.voided))
const week=computed(()=>activityWeek(records.value,props.date))
const nights=computed(()=>sleepWeek(sleeping(props.sleeps),props.date))
const sums=computed(()=>{
 const days=new Map<string,{minutes:number,steps:number|null,metres:number|null}>()
 const ensure=(date:string)=>{
  if(!days.has(date))days.set(date,{minutes:0,steps:null,metres:null})
  return days.get(date)!
 }
 for(const {row} of records.value){
  if(row.start.date>props.date)continue
  const start=ensure(row.start.date)
  if(row.steps!=='')start.steps=(start.steps??0)+Number(row.steps)
  if(row.distance!=='')start.metres=(start.metres??0)+Math.round(+row.distance*1000)
  for(const part of parts(row))if(part.date<=props.date)ensure(part.date).minutes+=part.minutes
 }
 return days
})
const bars=computed(()=>week.value.days.map(d=>({date:d.date,steps:sums.value.get(d.date)?.steps??null})))
const max=computed(()=>Math.max(1,...bars.value.map(d=>d.steps??0)))
const weekdays=computed(()=>new Intl.DateTimeFormat(locale.value,{weekday:'short',timeZone:'UTC'}))
const month=computed(()=>{
 const first=props.date.slice(0,8)+'01'
 const n=new Date(Date.UTC(+first.slice(0,4),+first.slice(5,7),0)).getUTCDate()
 return Array.from({length:n},(_,i)=>shift(first,i))
})
// A day's three arcs use the same denominators as the detail ring for its week.
const monthRings=computed(()=>{
 const totals=new Map<string,number[]>()
 const values=month.value.map(date=>{
  const monday=shift(date,-((new Date(date).getUTCDay()+6)%7))
  if(!totals.has(monday)){
   const sum=[0,0,0]
   for(let i=0;i<7;i++){
    const d=sums.value.get(shift(monday,i))
    if(d){sum[0]+=d.minutes;sum[1]+=d.steps??0;sum[2]+=d.metres??0}
   }
   totals.set(monday,sum)
  }
  const d=sums.value.get(date)
  return [d?.minutes,d?.steps,d?.metres].map((n,j)=>n?100*n/totals.get(monday)![j]:0)
 })
 return values
})
const day=computed(()=>sums.value.get(selected.value))
const night=computed(()=>nights.value.find(n=>n.date===selected.value))
const sleepTotal=computed(()=>nights.value.reduce((sum,n)=>sum+n.night+n.nap,0))
const stats=computed(()=>[
 {key:'dayMinutes',n:day.value?.minutes,total:week.value.total,unit:t('v2Minutes'),color:'#fb64b6'},
 {key:'sportSteps',n:day.value?.steps,total:week.value.steps,unit:'',color:'#9ade00'},
 {key:'v2Distance',n:day.value?.metres==null?null:day.value.metres/1000,total:week.value.km,unit:'km',color:'#00bcff'}
])
const fmt=(n:number|null|undefined)=>n==null?'—':n.toLocaleString(locale.value,{maximumFractionDigits:3})
const nextWeek=computed(()=>shift(props.date,7)>localDate(new Date())?localDate(new Date()):shift(props.date,7))
function choose(date:string){
 if(!week.value.days.some(d=>d.date===date)){
  const sunday=shift(date,(7-new Date(date).getUTCDay())%7)
  const until=[sunday,month.value.at(-1)!,props.date].sort()[0]
  emit('date',until)
  nextTick(()=>{selected.value=date})
 }
 selected.value=date
}
</script>
<template>
 <div class="activity-grid">
  <section class="card person-card">
   <button class="spread" @click="emit('family')"><h2>{{name}}</h2><ChevronsUpDown/></button>
   <div class="strip"><span>{{t('relation')}}</span>{{t(role==='restore'?'restoreCopy':role)}}</div>
   <div class="strip"><span>{{t('weight')}}</span>{{weight?weight+' kg':'—'}}</div>
   <div class="strip"><span>{{t('v2Records')}}</span>{{week.count}}</div>
   <div class="strip"><span>{{t('v2Distance')}}</span>{{fmt(week.km)}} km</div>
  </section>
  <section class="card">
   <div class="spread wrap"><h3>{{hover||t('weekSteps')}}</h3>
    <div class="row period"><button class="ico" :aria-label="t('v2Prev')" @click="emit('date',shift(date,-7))"><ChevronLeft/></button>{{bars[0].date.slice(5)}} – {{bars[6].date.slice(5)}}<button class="ico" :disabled="date>=localDate(new Date())" :aria-label="t('v2Next')" @click="emit('date',nextWeek)"><ChevronRight/></button></div></div>
   <strong>{{fmt(hover?sums.get(hover)?.steps:week.steps)}} <small>{{t('sportSteps')}}</small></strong>
   <div class="bars">
    <button v-for="d in bars" :key="d.date" :disabled="d.date>date" :aria-label="d.date+' · '+fmt(d.steps)" @mouseenter="hover=d.date" @mouseleave="hover=''" @focus="hover=d.date" @blur="hover=''" @click="choose(d.date)">
     <span class="track"><i class="fill" :style="{height:(d.steps??0)/max*100+'%'}"/><small v-if="!d.steps">{{fmt(d.steps)}}</small></span>
     <small>{{weekdays.format(new Date(d.date))}}</small>
    </button>
   </div>
  </section>
  <section class="card">
   <div class="spread"><h3>{{t('sleepWeek')}}</h3><button class="link" @click="emit('sleep')">{{t('more')}}<ChevronRight/></button></div>
   <strong>{{sleepTotal||'—'}} <small>{{t('v2Minutes')}}</small></strong>
   <div class="sleep-ring">
    <svg viewBox="0 0 120 120"><circle v-for="(d,i) in nights" :key="d.date" cx="60" cy="60" r="49" pathLength="100" stroke-dasharray="10 90" :transform="'rotate('+(i*360/7-90)+' 60 60)'" :stroke="d.count?'#bd76fa':'var(--track)'"/></svg>
    <b>{{nights.filter(d=>d.count).length}} / 7</b>
   </div>
   <div class="strip"><span>{{selected}}</span>{{night?.count?night.night+night.nap:'—'}} {{t('v2Minutes')}}</div>
  </section>
  <section class="card">
   <div class="spread"><h3>{{t('calendar')}}</h3><button class="link" @click="emit('calendar',selected)">{{date.slice(0,7)}}<ChevronRight/></button></div>
   <div class="activity-month">
    <button v-for="(d,i) in month" :key="d" :disabled="d>date" :aria-pressed="selected===d" :style="{gridColumn:i===0?String((new Date(d).getUTCDay()+6)%7+1):undefined}" @click="choose(d)">{{i+1}}<svg viewBox="0 0 200 200" aria-hidden="true"><g v-for="(stat,j) in stats" :key="stat.key" :stroke="stat.color">
      <circle cx="100" cy="100" :r="89-j*26" opacity=".18"/>
      <circle v-if="monthRings[i][j]" cx="100" cy="100" :r="89-j*26" pathLength="100" stroke-dasharray="100 100" :stroke-dashoffset="100-monthRings[i][j]" transform="rotate(-90 100 100)"/>
     </g></svg></button>
   </div>
  </section>
  <section class="card">
   <div class="spread"><h3>{{selected}}</h3><button class="link" @click="emit('sport')">{{t('activity')}}<ChevronRight/></button></div>
   <div class="stats"><div v-for="stat in stats" :key="stat.key"><small><i :style="{background:stat.color}"/>{{t(stat.key)}}</small><br>{{fmt(stat.n)}} {{stat.unit}}</div></div>
   <svg class="rings" viewBox="0 0 200 200" aria-hidden="true"><g v-for="(stat,i) in stats" :key="stat.key" :stroke="stat.color">
    <circle cx="100" cy="100" :r="89-i*26" opacity=".16"/>
    <circle v-if="stat.n&&stat.total" cx="100" cy="100" :r="89-i*26" pathLength="100" stroke-dasharray="100 100" :stroke-dashoffset="100-100*stat.n/stat.total" transform="rotate(-90 100 100)"/>
   </g></svg><small>{{t('v2Share')}}</small>
  </section>
  <div class="card"><slot/></div>
 </div>
</template>
<style scoped>
.activity-grid{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:16px}
.activity-grid>.card{display:flex;flex-direction:column;padding:10px;gap:10px;min-height:330px}
.card>.spread{padding:0 6px;min-height:36px}
.card h3{font-size:14px;color:var(--muted);font-weight:500}
.card strong{font-size:24px;padding:0 6px;font-weight:500}
.person-card h2{font-size:26px;overflow-wrap:anywhere;text-transform:uppercase}
.person-card button{padding:10px!important}
.strip,.period,.stats>div,.activity-month{background:var(--card);padding:10px;border-radius:10px}
.strip{display:flex;align-items:center;justify-content:space-between;gap:6px}.strip span{color:var(--muted)}.person-card .strip{flex:1}
.period{padding:0;font-size:13px;gap:2px}.period button{min-width:28px;width:28px;min-height:30px}
.bars{display:flex;flex:1;gap:8px}.bars button{display:flex;flex-direction:column;flex:1;min-width:0;padding:0;background:none}
.track{width:100%;background:var(--track);border-radius:10px;display:flex;align-items:end;justify-content:center;flex:1;position:relative}
.track small{position:absolute;bottom:6px}
.fill{width:100%;border-radius:inherit;background:#00cdb6;transition:height .32s var(--ease)}
.bars button:is(:hover,:focus-visible) .track{outline:2px solid var(--edge);outline-offset:2px}
.bars button:is(:hover,:focus-visible) .fill{background:#00ad9b}
.rings,.sleep-ring{width:160px;display:grid;place-items:center;margin:auto}.sleep-ring svg,.sleep-ring b{grid-area:1/1}.sleep-ring svg{width:130px}
circle{stroke-width:18;fill:none;stroke-linecap:round;transition:stroke-dashoffset .42s var(--ease)}.sleep-ring circle{stroke-width:10}
.stats,.activity-month{display:grid;gap:5px;grid-template-columns:repeat(3,1fr);overflow-wrap:anywhere}.stats>div{padding:7px}
.stats i{display:inline-block;width:9px;height:9px;border-radius:50%;margin-right:4px}
.activity-month{grid-template-columns:repeat(7,1fr);flex:1}.activity-month button{padding:0;flex-direction:column;gap:3px}
.activity-month svg{width:22px;height:22px}.activity-month{max-height:265px;overflow:auto;scrollbar-width:thin}.activity-month [aria-pressed=true]{box-shadow:inset 0 0 0 1.5px var(--main)}
@media(max-width:1340px){.activity-grid{grid-template-columns:repeat(2,minmax(0,1fr))}}
@media(max-width:720px){.activity-grid{grid-template-columns:1fr}}
</style>
