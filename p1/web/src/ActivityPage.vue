<script setup lang="ts">
import P4WeatherContextLinks from './P4WeatherContextLinks.vue'
import {isLockedError,presentError} from './errors.ts'
import {computed,ref,onMounted,onBeforeUnmount,nextTick,watch} from 'vue'
import {useI18n} from 'vue-i18n'
import {invoke} from '@tauri-apps/api/core'
import {Dumbbell,Plus,ChevronRight} from 'lucide-vue-next'
import DatePicker from 'tdesign-vue-next/es/date-picker'
import TcxPreview from './TcxPreview.vue'
import Dialog from './P2Dialog.vue'
import {init,use,type ECharts} from 'echarts/core'
import {BarChart} from 'echarts/charts'
import {GridComponent} from 'echarts/components'
import {SVGRenderer} from 'echarts/renderers'
import {offsetFor} from './model'
import {duration} from './sleep'
import {utcLabel} from './dailyTime'
import {activityRange,activityMomentChoices,chooseActivityMoment} from './activity-time'
import {activities,activityWeek,sports,levels,boundaries,type Activity,type ActivityChange,type ActivityEvent,type ActivityRecord} from './activity'
use([BarChart,GridComponent,SVGRenderer])
const props=defineProps<{events:ActivityEvent[],date:string,token:string,member:string,target?:string,fromCalendar:boolean,refresh:()=>Promise<boolean>}>()
const emit=defineEmits<{update:[ActivityEvent[]],lock:[],calendar:[],day:[string]}>()
const {t,locale}=useI18n()
const fmt=(date:string)=>new Date(date+'T12:00Z').toLocaleDateString(locale.value,{month:'short',day:'numeric',timeZone:'UTC'})
const amount=(m:number)=>m<60?m+' '+t('sleepMinutes'):t('sleepDuration',{h:Math.floor(m/60),m:m%60})
const records=computed(()=>activities(props.events))
const week=computed(()=>activityWeek(records.value,props.date))
const details=(row:Activity)=>[t('level_'+row.intensity),row.distance&&row.distance+' km',row.steps&&row.steps+' '+t('sportSteps')].filter(Boolean).join(' · ')
const plot=ref<HTMLElement>()
let chart:ECharts|undefined,resize:ResizeObserver|undefined,theme:MutationObserver|undefined
function draw(){
 if(!chart)return
 const css=getComputedStyle(document.documentElement)
 chart.setOption({
  animation:false,
  grid:{left:0,right:0,top:4,bottom:0},
  xAxis:{type:'category',show:false,data:week.value.days.map(day=>day.date)},
  yAxis:{type:'value',show:false,min:0,max:Math.max(60,...week.value.days.map(day=>day.minutes))},
  series:[{type:'bar',silent:true,barMaxWidth:28,
   itemStyle:{color:css.getPropertyValue('--main').trim(),borderRadius:4},
   data:week.value.days.map(day=>day.minutes||null)
  }]
 })
}
onMounted(()=>{
 if(!plot.value)return
 chart=init(plot.value,undefined,{renderer:'svg'})
 draw()
 resize=new ResizeObserver(()=>chart?.resize())
 resize.observe(plot.value)
 theme=new MutationObserver(draw)
 theme.observe(document.documentElement,{attributes:true,attributeFilter:['theme-mode']})
})
watch(week,draw,{flush:'post'})
const archived=ref(false)
const items=computed(()=>records.value.filter(r=>r.voided===archived.value&&r.row.start.date<=props.date))
const mode=ref<'detail'|ActivityChange['action']|''>('')
const chosen=ref('')
const current=computed(()=>records.value.find(item=>item.id===chosen.value))
const form=ref({kind:'walk' as Activity['kind'],intensity:'unknown' as Activity['intensity'],distance:'',steps:'',startDate:'',startTime:'',endDate:'',endTime:'',note:'',reason:''})
const error=ref(''),busy=ref(false)
const startOffset=ref<number>(),endOffset=ref<number>()
const startChoices=computed(()=>activityMomentChoices(form.value.startDate,form.value.startTime,current.value?.row.start))
const endChoices=computed(()=>activityMomentChoices(form.value.endDate,form.value.endTime,current.value?.row.end))
const startSelection=computed({get:()=>startOffset.value??startChoices.value.find(m=>m===current.value?.row.start)?.offset,set:value=>{startOffset.value=value}})
const endSelection=computed({get:()=>endOffset.value??endChoices.value.find(m=>m===current.value?.row.end)?.offset,set:value=>{endOffset.value=value}})
watch([()=>form.value.startDate,()=>form.value.startTime],()=>{startOffset.value=undefined},{flush:'sync'})
watch([()=>form.value.endDate,()=>form.value.endTime],()=>{endOffset.value=undefined},{flush:'sync'})
const dateFormat=computed(()=>locale.value==='zh'?'YYYY年M月D日':'MM/DD/YYYY')
const newButton=ref<HTMLButtonElement>()
let origin:HTMLElement|null=null,live=true
onBeforeUnmount(()=>{live=false;resize?.disconnect();theme?.disconnect();chart?.dispose()})
function show(action:typeof mode.value,item?:ActivityRecord){
 if(busy.value)return
 if(!mode.value)origin=document.activeElement as HTMLElement
 mode.value=action;chosen.value=item?.id??'';error.value='';startOffset.value=undefined;endOffset.value=undefined
 const row=item?.row
 form.value={kind:row?.kind??'walk',intensity:row?.intensity??'unknown',distance:row?.distance??'',steps:row?.steps??'',startDate:row?.start.date??props.date,startTime:row?.start.time??'',endDate:row?.end.date??props.date,endTime:row?.end.time??'',note:row?.note??'',reason:''}
}
watch(()=>props.target, id=>{const item=records.value.find(r=>r.id===id);if(item)show('detail',item)},{immediate:true})
const close=()=>{
 if(busy.value)return
 mode.value=''
 void nextTick(()=>{
  if(!live||mode.value)return
  if(origin&&origin!==document.body&&origin.isConnected&&origin.getClientRects().length&&!origin.matches(':disabled'))origin.focus({preventScroll:true})
  if(!origin||origin===document.body||document.activeElement!==origin)newButton.value?.focus({preventScroll:true})
 })
}
const uuid=()=>crypto.randomUUID().replaceAll('-','')
async function save(){
 const action=mode.value
 if(!action||action==='detail'||busy.value)return
 const f=form.value
 error.value=''
 let row:Activity|null=null
 if(action==='create'||action==='correct'){
  try{
   const prior=current.value?.row
   const midnights=prior&&prior.start.date===f.startDate&&prior.end.date===f.endDate?prior.midnights:boundaries(f.startDate,f.endDate,offsetFor)
   row={kind:f.kind,intensity:f.intensity,steps:f.steps,distance:f.distance,midnights,start:chooseActivityMoment(startChoices.value,startOffset.value,prior?.start),end:chooseActivityMoment(endChoices.value,endOffset.value,prior?.end),note:f.note}
   if(!Number.isFinite(duration(row))||duration(row)<=0)throw Error('activityTime')
  }catch(e){error.value=e instanceof Error&&e.message==='d3Offset'?'d3Offset':'activityTime';return}
 }
 const edit={id:current.value?.id??uuid(),operation:uuid(),expected:current.value?.history.length??0,action,row,reason:f.reason.trim()}
 busy.value=true
 try{
  const events=await invoke<ActivityEvent[]>('save_activity',{token:props.token,change:edit})
  if(live){emit('update',events);busy.value=false;close()}
 }catch(e){
  if(!live)return
  if(isLockedError(e))emit('lock')
  else{
   const presented=presentError(e)
   if(presented.ui==='reload'){await props.refresh();mode.value='detail'}
   error.value=presented.messageKey
  }
 }finally{busy.value=false}
}
</script>
<template>
<section class="stack activity-page">
 <div class="spread wrap"><p class="small">{{t('recordFor')}} · {{member}}</p>
 <div class="row wrap"><button v-if="fromCalendar" class="outline" data-test="activity-calendar" @click="emit('calendar')">{{t('calendar')}}</button><TcxPreview :events="events" :refresh="refresh" @update="emit('update',$event)" @lock="emit('lock')" :token="token"  :member="member" :records="records"/><button ref="newButton" class="primary" data-test="activity-new" @click="show('create')"><Plus/>{{t('activityNew')}}</button></div></div>
 <div class="card stack activity-panel">
 <div class="spread wrap"><h2 class="row"><Dumbbell :size="18"/>{{t('activityWeek')}}</h2><strong>{{week.total?t('sportSummary',{n:week.count,m:week.total}):t('activityEmpty')}}</strong></div>
 <div ref="plot" class="bars" aria-hidden="true"/>
 <div class="week" data-test="activity-week">
 <button class="activity-day" :disabled="!day.minutes" @click="emit('day',day.date)" v-for="day in week.days" :key="day.date" :data-date="day.date">
  <b>{{fmt(day.date)}}</b><small>{{day.minutes?amount(day.minutes):'—'}}</small>
 </button>
 </div>
 <div class="row wrap"><b v-if="week.km!==null">{{week.km.toLocaleString(locale)}} km</b><b v-if="week.steps!==null">{{week.steps.toLocaleString(locale)}} {{t('sportSteps')}}</b><small>{{t('sportRule')}}</small></div>
 </div>
 <div class="card stack activity-panel">
 <div class="spread wrap"><h2>{{t('activityLog')}}</h2><div class="segment"><button :class="{on:!archived}" @click="archived=false">{{t('activeRecords')}}</button><button data-test="activity-archived" :class="{on:archived}" @click="archived=true">{{t('voided')}}</button></div></div>
 <p v-if="!items.length" class="small">{{t('empty')}}</p>
 <button class="activity-row" v-for="item in items" :key="item.id" data-test="activity-item" @click="show('detail',item)">
 <span class="row"><Dumbbell :size="16"/><b>{{t('sport_'+item.row.kind)}}</b></span><span>{{activityRange(item.row)}}<small class="meta">{{item.primary?.tcx?'TCX · ':''}}{{details(item.row)}}</small></span><strong>{{amount(duration(item.row))}}</strong><ChevronRight :size="16"/>
 </button>
 </div>
 <Dialog :visible="!!mode" :header="t(mode==='create'?'activityNew':'activity')" :footer="false" :close-on-overlay-click="false" destroy-on-close @close="close">
 <div v-if="mode==='detail'&&current" class="stack part-activity">
 <h3>{{t('sport_'+current.row.kind)}} · {{amount(duration(current.row))}}</h3>
 <p>{{t('level_'+current.row.intensity)}}</p>
 <p>{{t('sportDistance')}} · {{current.row.distance||'—'}} · {{t('sportSteps')}} · {{current.row.steps||'—'}}</p>
 <details v-if="current.primary?.tcx" data-test="activity-source">
  <summary>TCX · {{current.primary.tcx.file}} #{{current.primary.tcx.index}} · {{t('tcxLaps',{n:current.primary.tcx.laps.length})}}</summary>
  <p>{{current.primary.tcx.device||'—'}} · {{current.primary.tcx.sport}} · ID {{current.primary.tcx.id||'—'}}</p>
  <p v-for="(lap,j) in current.primary.tcx.laps" :key="j">#{{j+1}} · {{lap.start}} · {{lap.seconds}} s · {{lap.metres?lap.metres+' m':'—'}} · {{t('sportSteps')}} {{lap.steps||'—'}}</p>
 </details>
 <small v-else>{{t('manual')}}</small>
 <small>{{t('curveNotSaved')}}</small>
 <p>{{t('activityStart')}} · {{current.row.start.date}} {{current.row.start.time}} · {{current.row.start.zone}} · {{utcLabel(current.row.start.offset)}}</p>
 <p>{{t('activityEnd')}} · {{current.row.end.date}} {{current.row.end.time}} · {{current.row.end.zone}} · {{utcLabel(current.row.end.offset)}}</p>
 <P4WeatherContextLinks v-if="!current.voided" :disabled="busy" :record="{kind:'Activity',id:current.id,day:current.row.start.date,revision:current.history.length}"/>
 <p v-if="current.row.note">{{current.row.note}}</p>
 <div v-if="error" role="alert">{{t(error)}}</div>
 <div class="row wrap"><button v-if="!current.voided" class="primary" data-test="activity-correct" @click="show('correct',current)">{{t('correct')}}</button><button v-if="!current.voided" class="outline" data-test="activity-void" @click="show('voidResult',current)">{{t('voidResult')}}</button><button v-else class="primary" data-test="activity-restore" @click="show('reinstate',current)">{{t('reinstate')}}</button></div>
 <details><summary>{{t('revisionLog')}} · {{current.history.length}}</summary>
 <div class="log" v-for="{edit,at} in [...current.history].reverse()" :key="edit.operation">
 <small>{{new Date(at).toLocaleString(locale)}} · {{t(edit.action==='create'?'initialReading':edit.action)}}</small><div v-if="edit.row">{{t('sport_'+edit.row.kind)}} · {{details(edit.row)}} · {{edit.row.note}} · {{activityRange(edit.row)}}</div><div v-if="edit.reason&&!edit.action.startsWith('tcx')">{{edit.reason}}</div><small v-else-if="edit.reason">{{edit.reason.slice(0,8)}}</small>
 </div></details>
 </div>
 <form v-else-if="mode&&mode!=='detail'" class="stack part-activity" @submit.prevent="save">
 <template v-if="mode==='create'||mode==='correct'">
 <div class="pair"><label class="field">{{t('calType')}}<select v-model="form.kind"><option v-for="k in sports" :key="k" :value="k">{{t('sport_'+k)}}</option></select></label>
 <label class="field">{{t('sportIntensity')}}<select v-model="form.intensity"><option v-for="k in levels" :key="k" :value="k">{{t('level_'+k)}}</option></select></label></div>
 <div class="pair"><label class="field">{{t('sportDistance')}}<input data-test="distance" inputmode="decimal" pattern="[0-9]{1,6}([.][0-9]{1,3})?" placeholder="—" v-model="form.distance"></label>
 <label class="field">{{t('sportSteps')}}<input data-test="steps" inputmode="numeric" pattern="[0-9]{1,8}" placeholder="—" v-model="form.steps"></label></div>
 <div class="pair"><label class="field">{{t('activityStart')}}<DatePicker v-model="form.startDate" :format="dateFormat" :key="locale" value-type="YYYY-MM-DD" :allow-input="false" :clearable="false"/></label><label class="field">{{t('time')}}<input type="time" data-test="activity-start" required v-model="form.startTime"></label></div>
 <label v-if="startChoices.length>1" class="field">{{t('activityStart')}} · {{t('d3Offset')}}<select v-model="startSelection" data-test="activity-start-offset" required><option disabled :value="undefined">—</option><option v-for="m in startChoices" :key="m.offset" :value="m.offset">{{utcLabel(m.offset)}}</option></select></label>
 <small v-else-if="form.startTime&&!startChoices.length">{{t('badDate')}}</small>
 <div class="pair"><label class="field">{{t('activityEnd')}}<DatePicker v-model="form.endDate" :format="dateFormat" :key="locale" value-type="YYYY-MM-DD" :allow-input="false" :clearable="false"/></label><label class="field">{{t('time')}}<input type="time" data-test="activity-end" required v-model="form.endTime"></label></div>
 <label v-if="endChoices.length>1" class="field">{{t('activityEnd')}} · {{t('d3Offset')}}<select v-model="endSelection" data-test="activity-end-offset" required><option disabled :value="undefined">—</option><option v-for="m in endChoices" :key="m.offset" :value="m.offset">{{utcLabel(m.offset)}}</option></select></label>
 <small v-else-if="form.endTime&&!endChoices.length">{{t('badDate')}}</small>
 <label class="field">{{t('note')}}<textarea v-model="form.note" maxlength="500" rows="2"/></label>
 </template>
 <label v-if="mode!=='create'" class="field">{{t('reason')}}<input data-test="activity-reason" v-model="form.reason" required maxlength="200"></label>
 <div v-if="error" role="alert">{{t(error)}}</div>
 <div class="row wrap"><button class="primary" type="submit" data-test="activity-save" :disabled="busy">{{t(mode==='create'?'save':'commitChange')}}</button><button class="outline" type="button" :disabled="busy" @click="current?show('detail',current):close()">{{t('cancel')}}</button></div>
 </form>
 </Dialog>
</section>
</template>
<style scoped>
.activity-panel{padding:18px}
.week{display:grid;grid-template-columns:repeat(7,minmax(0,1fr))}
.activity-day{padding:6px 2px;text-align:center;min-width:0;font-size:13px}
.activity-day:disabled{opacity:1;cursor:default}
.activity-day:enabled{color:var(--main);border-bottom:2px solid currentColor}
.activity-day:enabled:hover{background:var(--rule)}
.activity-day small{display:block;line-height:1.3}
.bars{height:98px;border-bottom:1px solid var(--rule)}
.activity-row{display:grid;grid-template-columns:minmax(90px,.65fr) minmax(0,1.6fr) minmax(70px,.5fr) auto;gap:8px;width:100%;padding:10px 0;border-top:1px solid var(--rule);text-align:left}
.activity-row span,.log{overflow-wrap:anywhere}
.activity-row strong{text-align:right}
.meta{display:block;color:var(--muted);overflow-wrap:anywhere}
.log{padding:8px 0;border-top:1px solid var(--rule)}
.part-activity{overflow-wrap:anywhere}
[role=alert]{color:var(--amber)}
</style>
