<script setup lang="ts">
import P4WeatherContextLinks from './P4WeatherContextLinks.vue'
import {isLockedError,presentError} from './errors.ts'
import {computed,ref,onMounted,onBeforeUnmount,nextTick,watch} from 'vue'
import {useI18n} from 'vue-i18n'
import {invoke} from '@tauri-apps/api/core'
import {Moon,Plus,ChevronRight} from 'lucide-vue-next'
import DatePicker from 'tdesign-vue-next/es/date-picker'
import SleepImport from './SleepImport.vue'
import Dialog from './P2Dialog.vue'
import {init,use,type ECharts} from 'echarts/core'
import {BarChart} from 'echarts/charts'
import {GridComponent} from 'echarts/components'
import {SVGRenderer} from 'echarts/renderers'
import {shift} from './calendar'
import {sleeping,sleepWeek,duration,manualMomentChoices,manualSleepMoment,type Sleep,type SleepChange,type SleepEvent,type SleepRecord} from './sleep'
use([BarChart,GridComponent,SVGRenderer])
const props=defineProps<{newNight?:boolean,events:SleepEvent[],date:string,token:string,member:string,target?:string,fromCalendar:boolean,refresh:()=>Promise<boolean>}>()
const emit=defineEmits<{update:[SleepEvent[]],lock:[],routine:[],calendar:[]}>()
const {t,locale}=useI18n()
const fmt=(date:string)=>new Date(date+'T12:00Z').toLocaleDateString(locale.value,{month:'short',day:'numeric',timeZone:'UTC'})
const amount=(m:number)=>t('sleepDuration',{h:Math.floor(m/60),m:m%60})
const records=computed(()=>sleeping(props.events))
const week=computed(()=>sleepWeek(records.value,props.date))
const days=computed(()=>week.value.filter(day=>day.count).length)
const subtotal=computed(()=>week.value.reduce((sum,day)=>sum+day.night+day.nap,0))
const plot=ref<HTMLElement>()
let chart:ECharts|undefined,resize:ResizeObserver|undefined,theme:MutationObserver|undefined
function draw(){
 if(!chart)return
 const css=getComputedStyle(document.documentElement)
 chart.setOption({
  animation:false,
  grid:{left:0,right:0,top:4,bottom:0},
  xAxis:{type:'category',show:false,data:week.value.map(day=>day.date)},
  yAxis:{type:'value',show:false,min:0,max:Math.max(60,...week.value.map(day=>day.night+day.nap))},
  series:(['night','nap'] as const).map(kind=>({
   type:'bar',stack:'sleep',silent:true,barMaxWidth:28,
   itemStyle:{color:css.getPropertyValue(kind==='night'?'--main':'--blue').trim(),borderRadius:3},
   data:week.value.map(day=>day[kind]||null)
  }))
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
const items=computed(()=>records.value.filter(r=>r.voided===archived.value&&r.row.end.date<=props.date))
const mode=ref<'detail'|SleepChange['action']|''>('')
const chosen=ref('')
const current=computed(()=>records.value.find(item=>item.id===chosen.value))
const form=ref({kind:'night' as Sleep['kind'],startDate:'',startTime:'',endDate:'',endTime:'',note:'',reason:''})
const startOffset=ref<number|null>(null),endOffset=ref<number|null>(null)
const startChoices=computed(()=>manualMomentChoices(form.value.startDate,form.value.startTime,current.value?.row.start))
const endChoices=computed(()=>manualMomentChoices(form.value.endDate,form.value.endTime,current.value?.row.end))
watch([()=>form.value.startDate,()=>form.value.startTime],()=>{startOffset.value=null},{flush:'sync'})
watch([()=>form.value.endDate,()=>form.value.endTime],()=>{endOffset.value=null},{flush:'sync'})
const offsetLabel=(v:number)=>'UTC'+(v<0?'-':'+')+String(Math.floor(Math.abs(v)/60)).padStart(2,'0')+':'+String(Math.abs(v)%60).padStart(2,'0')
const error=ref(''),busy=ref(false)
const dateFormat=computed(()=>locale.value==='zh'?'YYYY年M月D日':'MM/DD/YYYY')
const newButton=ref<HTMLButtonElement>()
let origin:HTMLElement|null=null,live=true
onBeforeUnmount(()=>{live=false;resize?.disconnect();theme?.disconnect();chart?.dispose()})
function show(action:typeof mode.value,item?:SleepRecord){
 if(busy.value)return
 if(!mode.value)origin=document.activeElement as HTMLElement
 mode.value=action;chosen.value=item?.id??'';error.value=''
 const row=item?.row
 form.value={kind:row?.kind??'night',startDate:row?.start.date??shift(props.date,'day',-1),startTime:row?.start.time??'',endDate:row?.end.date??props.date,endTime:row?.end.time??'',note:row?.note??'',reason:''}
 startOffset.value=row&&startChoices.value.includes(row.start.offset)?row.start.offset:null
 endOffset.value=row&&endChoices.value.includes(row.end.offset)?row.end.offset:null
}
watch(()=>props.target, id=>{const item=records.value.find(r=>r.id===id);if(item)show('detail',item)},{immediate:true})
onMounted(()=>{if(props.newNight)show('create')})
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
 let row:Sleep|null=null
 if(action==='create'||action==='correct'){
  try{
   row={kind:f.kind,start:manualSleepMoment(f.startDate,f.startTime,current.value?.row.start,startOffset.value),end:manualSleepMoment(f.endDate,f.endTime,current.value?.row.end,endOffset.value),note:f.note}
   if(!Number.isFinite(duration(row))||duration(row)<=0)throw Error('sleepTime')
  }catch{error.value='sleepTime';return}
 }
 const edit={id:current.value?.id??uuid(),operation:uuid(),expected:current.value?.history.length??0,action,row,reason:f.reason.trim()}
 busy.value=true
 try{
  const events=await invoke<SleepEvent[]>('save_sleep',{token:props.token,change:edit})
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
<section class="stack sleep-page">
 <div class="spread wrap"><p class="small">{{t('recordFor')}} · {{member}}</p>
 <div class="row wrap"><button class="outline" data-test="sleep-routine" @click="emit('routine')">{{t('routine')}}</button><button v-if="fromCalendar" class="outline" data-test="sleep-calendar" @click="emit('calendar')">{{t('calendar')}}</button><SleepImport :records="records" :events="events" :token="token" :member="member" :refresh="refresh" @update="emit('update',$event)" @lock="emit('lock')"/><button ref="newButton" class="primary" data-test="sleep-new"  @click="show('create')"><Plus/>{{t('sleepNew')}}</button></div></div>
 <div class="card stack sleep-panel">
 <div class="spread wrap"><h2 class="row"><Moon :size="18"/>{{t('sleepWeek')}}</h2><strong>{{days?t(days===1?'sleepTotalOne':'sleepTotal',{time:amount(subtotal),n:days}):t('sleepEmpty')}}</strong></div>
 <div ref="plot" class="bars" aria-hidden="true"/>
 <div class="week" data-test="sleep-week">
 <div class="sleep-day" v-for="day in week" :key="day.date" :data-date="day.date">
  <b>{{fmt(day.date)}}</b><small :title="day.count?(t('sleepNight')+' '+amount(day.night)+' · '+t('sleepNap')+' '+amount(day.nap)):undefined">{{day.count?amount(day.night+day.nap):'—'}}</small>
 </div>
 </div>
 <div class="row wrap"><span class="row"><i class="swatch night"/>{{t('sleepNight')}}</span><span class="row"><i class="swatch nap"/>{{t('sleepNap')}}</span><small>{{t('sleepWakeRule')}}</small></div>
 </div>
 <div class="card stack sleep-panel">
 <div class="spread wrap"><h2>{{t('sleepLog')}}</h2><div class="segment"><button :class="{on:!archived}" @click="archived=false">{{t('activeRecords')}}</button><button data-test="sleep-archived" :class="{on:archived}" @click="archived=true">{{t('voided')}}</button></div></div>
 <p v-if="!items.length" class="small">{{t('empty')}}</p>
 <button class="sleep-row" v-for="item in items" :key="item.id" data-test="sleep-item" @click="show('detail',item)">
 <span class="row"><Moon :size="16"/><b>{{t(item.row.kind==='night'?'sleepNight':'sleepNap')}}</b></span><span>{{item.primary?.source?'CSV · ':''}}{{fmt(item.row.start.date)}} {{item.row.start.time}} → {{fmt(item.row.end.date)}} {{item.row.end.time}}</span><strong>{{amount(duration(item.row))}}</strong><ChevronRight :size="16"/>
 </button>
 </div>
 <Dialog :visible="!!mode" :header="t(mode==='create'?'sleepNew':'sleep')" :footer="false" :close-on-overlay-click="false" destroy-on-close @close="close">
 <div v-if="mode==='detail'&&current" class="stack part-sleep">
 <h3>{{t(current.row.kind==='night'?'sleepNight':'sleepNap')}} · {{amount(duration(current.row))}}</h3>
 <p>{{t('sleepStart')}} · {{current.row.start.date}} {{current.row.start.time}} · {{current.row.start.zone}} · {{offsetLabel(current.row.start.offset)}}</p>
 <p>{{t('sleepEnd')}} · {{current.row.end.date}} {{current.row.end.time}} · {{current.row.end.zone}} · {{offsetLabel(current.row.end.offset)}}</p>
 <p v-if="current.primary?.source">{{current.primary.source.device}} · {{current.primary.source.algorithm}} · {{current.primary.source.id}}</p>
 <P4WeatherContextLinks v-if="!current.voided" :disabled="busy" :record="{kind:'Sleep',id:current.id,day:current.row.end.date,revision:current.history.length}"/>
 <p v-if="current.row.note">{{current.row.note}}</p>
 <div v-if="error" role="alert">{{t(error)}}</div>
 <div class="row wrap"><button v-if="!current.voided" class="primary" data-test="sleep-correct" @click="show('correct',current)">{{t('correct')}}</button><button v-if="!current.voided" class="outline" data-test="sleep-void" @click="show('voidResult',current)">{{t('voidResult')}}</button><button v-else class="primary" data-test="sleep-restore" @click="show('reinstate',current)">{{t('reinstate')}}</button></div>
 <details><summary>{{t('revisionLog')}} · {{current.history.length}}</summary>
 <div class="log" v-for="{edit,at} in [...current.history].reverse()" :key="edit.operation">
 <small>{{new Date(at).toLocaleString(locale)}} · {{t(edit.action==='create'?'initialReading':edit.action)}}</small><div v-if="edit.row">{{edit.row.start.date}} {{edit.row.start.time}} ({{offsetLabel(edit.row.start.offset)}}) → {{edit.row.end.date}} {{edit.row.end.time}} ({{offsetLabel(edit.row.end.offset)}})</div><div v-if="edit.reason">{{edit.action.startsWith('sleep')?edit.reason.slice(0,8):edit.reason}}</div>
 </div></details>
 </div>
 <form v-else-if="mode&&mode!=='detail'" class="stack part-sleep" @submit.prevent="save">
 <template v-if="mode==='create'||mode==='correct'">
 <label class="field">{{t('calType')}}<select v-model="form.kind"><option value="night">{{t('sleepNight')}}</option><option value="nap">{{t('sleepNap')}}</option></select></label>
 <div class="pair"><label class="field">{{t('sleepStart')}}<DatePicker v-model="form.startDate" :format="dateFormat" :key="locale" value-type="YYYY-MM-DD" :allow-input="false" :clearable="false"/></label><label class="field">{{t('time')}}<input type="time" data-test="sleep-start" required v-model="form.startTime"></label></div>
 <label v-if="startChoices.length>1" class="field">{{t('sleepStart')}} · {{t('epOffset')}}<select v-model="startOffset" data-test="sleep-start-offset"><option disabled :value="null">—</option><option v-for="v in startChoices" :key="v" :value="v">{{v>0?'+':''}}{{v}} ({{offsetLabel(v)}})</option></select></label>
 <div class="pair"><label class="field">{{t('sleepEnd')}}<DatePicker v-model="form.endDate" :format="dateFormat" :key="locale" value-type="YYYY-MM-DD" :allow-input="false" :clearable="false"/></label><label class="field">{{t('time')}}<input type="time" data-test="sleep-end" required v-model="form.endTime"></label></div>
 <label v-if="endChoices.length>1" class="field">{{t('sleepEnd')}} · {{t('epOffset')}}<select v-model="endOffset" data-test="sleep-end-offset"><option disabled :value="null">—</option><option v-for="v in endChoices" :key="v" :value="v">{{v>0?'+':''}}{{v}} ({{offsetLabel(v)}})</option></select></label>
 <label class="field">{{t('note')}}<textarea v-model="form.note" maxlength="500" rows="2"/></label>
 </template>
 <label v-if="mode!=='create'" class="field">{{t('reason')}}<input data-test="sleep-reason" v-model="form.reason" required maxlength="200"></label>
 <div v-if="error" role="alert">{{t(error)}}</div>
 <div class="row wrap"><button class="primary" type="submit" data-test="sleep-save" :disabled="busy">{{t(mode==='create'?'save':'commitChange')}}</button><button class="outline" type="button" :disabled="busy" @click="current?show('detail',current):close()">{{t('cancel')}}</button></div>
 </form>
 </Dialog>
</section>
</template>
<style scoped>
.sleep-panel{padding:18px}
.week{display:grid;grid-template-columns:repeat(7,minmax(0,1fr))}
.sleep-day{padding:6px 2px;text-align:center;min-width:0;font-size:13px}
.sleep-day small{display:block;line-height:1.3}
.bars{height:98px;border-bottom:1px solid var(--rule)}
.night{background:var(--main)}.nap{background:var(--blue)}
.swatch{width:10px;height:10px;border-radius:3px}
.sleep-row{display:grid;grid-template-columns:minmax(90px,.65fr) minmax(0,1.6fr) minmax(70px,.5fr) auto;gap:8px;width:100%;padding:10px 0;border-top:1px solid var(--rule);text-align:left}
.sleep-row strong{text-align:right}
.log{padding:8px 0;border-top:1px solid var(--rule)}
.part-sleep{overflow-wrap:anywhere}
[role=alert]{color:var(--amber)}
</style>
