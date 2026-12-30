<script setup lang="ts">
import {ref,computed,watch} from 'vue'
import {useI18n} from 'vue-i18n'
import {ChevronLeft,ChevronRight,ChevronsUpDown} from 'lucide-vue-next'
import {activities,type ActivityEvent} from './activity'
import {sleeping,type SleepEvent} from './sleep'
import {activityDailyNumbers,activityNavigation,activityOverviewWeek,canAdvanceActivityMonth,chooseActivityDay,formatActivityOverviewValue,monthDays,shiftActivityMonth,shiftActivityWeek,shiftDate,weekdayColumn,type ActivityDrilldown,type ActivityNavigation} from './activity-overview'
const props=defineProps<{date:string,name:string,events:ActivityEvent[],sleeps:SleepEvent[],weight?:string,role:string,resume?:ActivityNavigation}>()
const emit=defineEmits<{family:[],drilldown:[ActivityDrilldown,ActivityNavigation]}>()
const {t,locale}=useI18n()
const hover=ref(''),navigation=ref(props.resume??activityNavigation(props.date))
watch(()=>props.date,date=>{navigation.value=activityNavigation(date);hover.value=''})
const selected=computed(()=>navigation.value.day)
const records=computed(()=>activities(props.events))
const sleepRecords=computed(()=>sleeping(props.sleeps))
const view=computed(()=>activityOverviewWeek(records.value,sleepRecords.value,selected.value,props.date))
const week=computed(()=>view.value.activity)
const sums=computed(()=>activityDailyNumbers(records.value,props.date))
const bars=computed(()=>view.value.period.days.map(date=>({date,steps:sums.value.get(date)?.steps??null})))
const max=computed(()=>Math.max(1,...bars.value.map(d=>d.steps??0)))
const weekdays=computed(()=>new Intl.DateTimeFormat(locale.value,{weekday:'short',timeZone:'UTC'}))
const month=computed(()=>monthDays(navigation.value.month))
const weekRange=computed(()=>{
 const {monday,sunday}=view.value.period
 return monday.slice(0,4)===props.date.slice(0,4)&&sunday.slice(0,4)===props.date.slice(0,4)
  ? monday.slice(5)+' – '+sunday.slice(5)
  : monday+' – '+sunday
})
// A day's three arcs use the same denominators as the detail ring for its week.
const monthRings=computed(()=>{
 const totals=new Map<string,number[]>()
 const values=month.value.map(date=>{
  const monday=shiftDate(date,1-weekdayColumn(date))
  if(!totals.has(monday)){
   const sum=[0,0,0]
   for(let i=0;i<7;i++){
    const d=sums.value.get(shiftDate(monday,i))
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
const stats=computed(()=>[
 {key:'dayMinutes',n:day.value?.minutes,total:week.value.total,unit:t('v2Minutes'),color:'#fb64b6'},
 {key:'sportSteps',n:day.value?.steps,total:week.value.steps,unit:t('sportStepUnit'),color:'#9ade00'},
 {key:'v2Distance',n:day.value?.metres==null?null:day.value.metres/1000,total:week.value.km,unit:'km',color:'#00bcff'}
])
const fmt=(n:number|null|undefined,unit='')=>formatActivityOverviewValue(n,locale.value,unit)
function choose(day:string){
 navigation.value=chooseActivityDay(navigation.value,day,props.date)
 hover.value=''
}
function moveWeek(step:-1|1){
 navigation.value=shiftActivityWeek(navigation.value,step,props.date)
 hover.value=''
}
function moveMonth(step:-1|1){
 navigation.value=shiftActivityMonth(navigation.value,step,props.date)
}
</script>
<template>
 <div class="activity-overview">
 <div class="activity-grid">
  <section class="card person-card">
   <button class="spread" @click="emit('family')"><h2>{{name}}</h2><ChevronsUpDown/></button>
   <div class="strip"><span>{{t('relation')}}</span>{{t(role)}}</div>
   <div class="strip"><span>{{t('weight')}}</span>{{weight?weight+' kg':'—'}}</div>
   <small class="period-label">{{t('weekTotal')}} · {{weekRange}}</small>
   <div class="strip"><span>{{t('v2Records')}}</span>{{week.count}}</div>
   <div class="strip"><span>{{t('v2Distance')}}</span>{{fmt(week.km,'km')}}</div>
   <small class="period-label">{{t('sportOverviewRule')}}</small>
  </section>
  <section class="card">
   <div class="spread wrap"><h3>{{hover?hover+' · '+t('sportSteps'):t('weekExerciseSteps')}}</h3>
    <div class="row period"><button class="ico" :aria-label="t('v2Prev')" @click="moveWeek(-1)"><ChevronLeft/></button>{{weekRange}}<button class="ico" :disabled="!view.period.hasNext" :aria-label="t('v2Next')" @click="moveWeek(1)"><ChevronRight/></button></div></div>
   <strong>{{fmt(hover?sums.get(hover)?.steps:week.steps,t('sportStepUnit'))}}</strong>
   <div class="bars">
    <button v-for="d in bars" :key="d.date" :disabled="d.date>date" :aria-label="d.date+' · '+t('sportSteps')+' '+fmt(d.steps)" :aria-pressed="selected===d.date" :data-day="d.date" @mouseenter="hover=d.date" @mouseleave="hover=''" @focus="hover=d.date" @blur="hover=''" @click="choose(d.date)">
     <span class="track"><i class="fill" :style="{height:(d.steps??0)/max*100+'%'}"/><small v-if="!d.steps">{{fmt(d.steps)}}</small></span>
     <small>{{weekdays.format(new Date(d.date))}}</small>
    </button>
   </div>
  </section>
  <section class="card">
   <div class="spread wrap"><h3>{{t('sleep')}} · {{weekRange}}</h3><button class="link" @click="emit('drilldown','sleep',navigation)">{{t('more')}}<ChevronRight/></button></div>
   <strong>{{fmt(view.sleepTotal)}} <small>{{t('v2Minutes')}}</small></strong>
   <div class="sleep-ring">
    <svg viewBox="0 0 120 120"><circle v-for="(d,i) in view.nights" :key="d.date" cx="60" cy="60" r="49" pathLength="100" stroke-dasharray="10 90" :transform="'rotate('+(i*360/7-90)+' 60 60)'" :stroke="d.count?'#bd76fa':'var(--track)'"/></svg>
    <b>{{view.nights.filter(d=>d.count).length}} / 7</b>
   </div>
   <div class="strip"><span>{{selected}}</span>{{fmt(view.night?.count?view.night.night+view.night.nap:null)}} {{t('v2Minutes')}}</div>
  </section>
  <section class="card">
   <div class="spread wrap"><h3>{{t('calendar')}}</h3><button class="link" :aria-label="t('calendar')+' · '+selected" @click="emit('drilldown','calendar',navigation)">{{t('more')}}<ChevronRight/></button></div>
   <div class="row period month-period"><button class="ico" :aria-label="t('v2PrevMonth')" @click="moveMonth(-1)"><ChevronLeft/></button>{{navigation.month}}<button class="ico" :disabled="!canAdvanceActivityMonth(navigation,date)" :aria-label="t('v2NextMonth')" @click="moveMonth(1)"><ChevronRight/></button></div>
   <div class="activity-month">
    <button v-for="(d,i) in month" :key="d" :disabled="d>date" :aria-pressed="selected===d" :aria-label="d" :data-day="d" :style="{gridColumn:i===0?String(weekdayColumn(d)):undefined}" @click="choose(d)">{{i+1}}<svg viewBox="0 0 200 200" aria-hidden="true"><g v-for="(stat,j) in stats" :key="stat.key" :stroke="stat.color">
      <circle cx="100" cy="100" :r="89-j*26" opacity=".18"/>
      <circle v-if="monthRings[i][j]" cx="100" cy="100" :r="89-j*26" pathLength="100" stroke-dasharray="100 100" :stroke-dashoffset="100-monthRings[i][j]" transform="rotate(-90 100 100)"/>
     </g></svg></button>
   </div>
  </section>
  <section class="card">
   <div class="spread"><h3>{{selected}}</h3><button class="link" @click="emit('drilldown','activity',navigation)">{{t('activity')}}<ChevronRight/></button></div>
   <div class="stats"><div v-for="stat in stats" :key="stat.key"><small><i :style="{background:stat.color}"/>{{t(stat.key)}}</small><br>{{fmt(stat.n,stat.unit)}}</div></div>
   <svg class="rings" viewBox="0 0 200 200" aria-hidden="true"><g v-for="(stat,i) in stats" :key="stat.key" :stroke="stat.color">
    <circle cx="100" cy="100" :r="89-i*26" opacity=".16"/>
    <circle v-if="stat.n&&stat.total" cx="100" cy="100" :r="89-i*26" pathLength="100" stroke-dasharray="100 100" :stroke-dashoffset="100-100*stat.n/stat.total" transform="rotate(-90 100 100)"/>
   </g></svg><small>{{t('v2Share')}}</small>
  </section>
  <div class="card"><slot/></div>
 </div>
 </div>
</template>
<style scoped>
.activity-overview{container:activity-overview / inline-size;min-width:0}
.activity-grid{display:grid;grid-template-columns:minmax(0,1fr);gap:16px}
@container activity-overview (min-width:570px){.activity-grid{grid-template-columns:repeat(2,minmax(0,1fr))}}
@container activity-overview (min-width:900px){.activity-grid{grid-template-columns:repeat(3,minmax(0,1fr))}}
.activity-grid>.card{min-width:0;display:flex;flex-direction:column;padding:10px;gap:10px;min-height:330px}
.card>.spread{padding:0 6px;min-height:36px}
.card h3{font-size:14px;color:var(--muted);font-weight:500}
.card strong{font-size:24px;padding:0 6px;font-weight:500}
.person-card h2{font-size:26px;overflow-wrap:anywhere;text-transform:uppercase}
.person-card button{padding:10px!important}
.strip,.period,.stats>div,.activity-month{background:var(--card);padding:10px;border-radius:10px}
.strip{display:flex;align-items:center;justify-content:space-between;gap:6px}.strip span{color:var(--muted)}.person-card .strip{flex:1}
.period{padding:0;font-size:13px;gap:2px}.period button{min-width:28px;width:28px;min-height:30px;flex:none}
.period-label{color:var(--muted);padding-inline:6px}.month-period{justify-content:space-between}
.bars{display:flex;flex:1;gap:8px}.bars button{display:flex;flex-direction:column;flex:1;min-width:0;padding:0;background:none}
.track{width:100%;background:var(--track);border-radius:10px;display:flex;align-items:end;justify-content:center;flex:1;position:relative}
.track small{position:absolute;bottom:6px}
.fill{width:100%;border-radius:inherit;background:#00cdb6;transition:height .32s var(--ease)}
.bars button:is(:hover,:focus-visible,[aria-pressed=true]) .track{outline:2px solid var(--edge);outline-offset:2px}
.bars button:is(:hover,:focus-visible) .fill{background:#00ad9b}
.rings,.sleep-ring{width:160px;display:grid;place-items:center;margin:auto}.sleep-ring svg,.sleep-ring b{grid-area:1/1}.sleep-ring svg{width:130px}
circle{stroke-width:18;fill:none;stroke-linecap:round;transition:stroke-dashoffset .42s var(--ease)}.sleep-ring circle{stroke-width:10}
.stats,.activity-month{display:grid;gap:5px;grid-template-columns:repeat(3,1fr);overflow-wrap:anywhere}.stats>div{padding:7px}
.stats i{display:inline-block;width:9px;height:9px;border-radius:50%;margin-right:4px}
.activity-month{grid-template-columns:repeat(7,minmax(0,1fr));flex:1}.activity-month button{min-width:0;padding:0;flex-direction:column;gap:3px}
.activity-month svg{width:22px;max-width:100%;height:22px}.activity-month{max-height:265px;overflow:auto;scrollbar-width:thin}.activity-month [aria-pressed=true]{box-shadow:inset 0 0 0 1.5px var(--main)}
</style>
