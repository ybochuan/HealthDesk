<script setup lang="ts">
import {computed,ref,onMounted,onBeforeUnmount,nextTick} from 'vue'
import {useI18n} from 'vue-i18n'
import {invoke} from '@tauri-apps/api/core'
import {calendarRows,type Book,type LifeDay} from './lifestyle'
import {errorMessageKey,isLockedError} from './errors'
import type {OralDay} from './oral'
import type {MealDay} from './meals'
import {Utensils,Smile,Droplets,Bell,ChevronLeft,ChevronRight,CalendarDays,Clock3,ClipboardList,CalendarClock,ArrowUpRight,Pill,ClipboardPlus,Stethoscope,ListTree,AlarmClock,Dumbbell,Moon} from 'lucide-vue-next'
import {localDate,kinds,units,type Entry} from './model'
import {deadline,reminderTitles,type AgendaRow} from './agenda'
import {scheduledRow,isPlanned,calendarIndex,dates,shift,type Category,type Mode,type Source,type Item,type CalendarData} from './calendar'
import {status} from './episode'
import {duration} from './sleep'
const props=defineProps<CalendarData&{token:string,scheduleError?:boolean,date:string,restoreReminder?:string,restoreFocus?:{id:string,index:number}|null,filters:{mode:Mode,category:Category,source:Source}}>()
const emit=defineEmits<{meal:[id:string],oral:[id:string],life:[id:string],lock:[],locate:[row:AgendaRow],retryAgenda:[],select:[day:string],daily:[e:Entry],report:[p:{id:string,index:number}],plan:[id:string],medication:[id:string],encounter:[id:string],episode:[id:string],routine:[],activity:[id:string],sleep:[id:string],overview:[],reset:[]}>()
const {t,locale}=useI18n()
const modes={month:'calMonth',week:'calWeek',day:'calDay'} as const
const sources:Source[]=['all','manual','CSV','XLSX','TCX','PDF','plan','reminder']
const categories:Category[]=['all',...kinds,'labs','plans','sleep','activity','routine','episode','encounter','medication','reaction','lifestyle','oralHealth','meals']
const sourceName=(s:Source)=>s==='reminder'?t('calReminderSource'):s==='plan'?t('followTitle'):s==='manual'||s==='all'?t(s):s
const categoryName=(s:Category)=>t(s==='labs'?'visitLabs':s==='plans'?'followTitle':s==='medication'?'calMedication':s)
const mode=computed(()=>props.filters.mode)
const mealRows=ref<MealDay[]>([])
const oralRows=ref<OralDay[]>([])
const lifeRows=ref<LifeDay[]>([]),lifeError=ref('')
let alive=true
onBeforeUnmount(()=>{alive=false})
async function loadLife(){
 const token=props.token
 try{
  const [b,oral,meals]=await Promise.all([invoke<Book>('lifestyle',{token}),invoke<OralDay[]>('oral_calendar',{token}),invoke<MealDay[]>('meal_calendar',{token})])
  if(alive&&token===props.token){mealRows.value=meals;oralRows.value=oral;lifeRows.value=calendarRows(b);lifeError.value=''}
 }catch(e){
  if(!alive||token!==props.token)return
  if(isLockedError(e))emit('lock')
  else lifeError.value=errorMessageKey(e)
 }
}
onMounted(loadLife)
const index=computed(()=>calendarIndex({...props,meals:mealRows.value,oral:oralRows.value,life:lifeRows.value},props.filters.category,props.filters.source,days.value,current.value))
const days=computed(()=>dates(props.date,mode.value))
const current=ref(localDate(new Date()))
const tick=()=>current.value=localDate(new Date())
const timer=window.setInterval(tick,30000)
window.addEventListener('focus',tick)
onBeforeUnmount(()=>{clearInterval(timer);window.removeEventListener('focus',tick)})
function fmt(day:string,options:Intl.DateTimeFormatOptions){
 return new Date(day+'T12:00:00Z').toLocaleDateString(locale.value==='zh'?'zh-CN':'en-US',{...options,timeZone:'UTC'})
}
const full=(day:string)=>fmt(day,{weekday:'short',year:'numeric',month:'short',day:'numeric'})
const title=computed(()=>mode.value==='month'?fmt(props.date,{year:'numeric',month:'long'}):mode.value==='day'?full(props.date):full(days.value[0])+' – '+full(days.value[6]))
const agenda=computed(()=>mode.value==='week'?days.value.filter(d=>index.value.has(d)||d===props.date):[props.date])
const clock=(row:AgendaRow)=>new Date(deadline(row)).toLocaleTimeString(locale.value,{hour:'2-digit',minute:'2-digit'})
const hasReminder=(d:string)=>index.value.get(d)?.some(item=>scheduledRow(item))
const count=computed(()=>{
 const seen=new Set<string>()
 let total=0,scheduled=0
 for(const d of days.value){
  if(mode.value==='month'&&d.slice(0,7)!==props.date.slice(0,7))continue
  for(const item of index.value.get(d)??[]){
   if(item.type==='episode'){
    if(seen.has(item.key))continue
    seen.add(item.key)
   }
   if(scheduledRow(item))scheduled++
   total++
  }
 }
 return {total,scheduled}
})
const types=['meals','oralHealth','lifestyle','reminder','daily','lab','plan','sleep','activity','routine','episode','encounter','medication','reaction'] as const
const labels={meals:'meals',oralHealth:'oralHealth',lifestyle:'lifestyle',reminder:'calScheduled',daily:'calDaily',lab:'calLab',plan:'followTitle',medication:'medication',reaction:'reaction',encounter:'encounter',episode:'episode',routine:'routine',activity:'activity',sleep:'sleep'}
const icons={meals:Utensils,oralHealth:Smile,lifestyle:Droplets,reminder:Bell,daily:Clock3,lab:ClipboardList,plan:CalendarClock,medication:Pill,reaction:ClipboardPlus,encounter:Stethoscope,episode:ListTree,routine:AlarmClock,activity:Dumbbell,sleep:Moon}
const illustratedKinds=new Set<string>(['meals','oralHealth','lifestyle'])
function dayTypes(d:string){
 return types.filter(kind=>kind==='reminder'?hasReminder(d):index.value.get(d)?.some(r=>r.type===kind))
}
function dayLabel(d:string){
 return [full(d),t('calCount',{n:index.value.get(d)?.length||0}),...dayTypes(d).map(kind=>t(labels[kind]))].join(' · ')
}
const grid=ref<HTMLElement>(),agendaPanel=ref<HTMLElement>(),heading=ref<HTMLElement>()
onMounted(()=>{
 const target=props.restoreFocus
 if(target===undefined&&!props.restoreReminder)return
 const reminder=props.restoreReminder&&Array.from(agendaPanel.value?.querySelectorAll<HTMLButtonElement>('[data-reminder-key]')??[]).find(button=>button.dataset.reminderKey===props.restoreReminder)
 const event=target&&Array.from(agendaPanel.value?.querySelectorAll<HTMLButtonElement>('[data-report-id]')??[]).find(button=>button.dataset.reportId===target.id&&button.dataset.reportRow===String(target.index))
 ;(reminder||event||grid.value?.querySelector<HTMLButtonElement>('[tabindex="0"]')||heading.value)?.focus()
})
function move(step:number){emit('select',shift(props.date,mode.value,step))}
function keyboard(e:KeyboardEvent){
 const step:Record<string,number>={ArrowLeft:-1,ArrowRight:1,ArrowUp:-7,ArrowDown:7}
 if(!Object.hasOwn(step,e.key)&&!['PageUp','PageDown'].includes(e.key))return
 e.preventDefault()
 if(e.key.startsWith('Page'))move(e.key==='PageUp'?-1:1)
 else emit('select',shift(props.date,'day',step[e.key]))
 void nextTick(()=>grid.value?.querySelector<HTMLElement>('[tabindex="0"]')?.focus())
}
function open(item:Item){
 emit('select',item.date)
 if(item.type==='reminder')emit('locate',item.reminder)
 else if(item.type==='meals')emit('meal',item.meal.id)
 else if(item.type==='oralHealth')emit('oral',item.oral.id)
 else if(item.type==='lifestyle')emit('life',item.life.id)
 else if(item.type==='daily')emit('daily',item.entry)
 else if(item.type==='lab')emit('report',{id:item.id,index:item.index})
 else if(item.type==='sleep')emit('sleep',item.record.id)
 else if(item.type==='medication'||item.type==='reaction')emit('medication',item.record.id)
 else if(item.type==='encounter')emit('encounter',item.record.id)
 else if(item.type==='episode')emit('episode',item.course.id)
 else if(item.type==='routine')emit('routine')
 else if(item.type==='activity')emit('activity',item.record.id)
 else if(item.type==='plan')emit('plan',item.plan.id)
}
function state(item:Extract<Item,{type:'plan'}>){
 const p=item.plan
 if(p.state==='open'&&p.due<=current.value)return t(p.due===current.value?'followToday':'calPast')
 return t(({review:'followReview',open:'followOpen',finish:'followDone',dismiss:'followIgnored'})[p.state])
}
</script>
<template>
<section class="calendar-page stack" :class="mode">
 <div v-if="lifeError" role="alert">{{t(lifeError)}} <button class="link" @click="loadLife">{{t('reload')}}</button></div>
 <div class="cal-tools spread wrap">
 <div class="segment"><button v-for="(name,m) in modes" :key="m" :data-test="'cal-'+m" :aria-pressed="mode===m" :class="{on:mode===m}" @click="filters.mode=m">{{t(name)}}</button></div>
 <div class="row wrap">
 <label>{{t('calType')}}<select data-test="cal-kind" v-model="filters.category"><option v-for="k in categories" :value="k" :key="k">{{categoryName(k)}}</option></select></label>
 <label>{{t('visitSource')}}<select data-test="cal-source" v-model="filters.source"><option v-for="s in sources" :value="s" :key="s">{{sourceName(s)}}</option></select></label>
 <button v-if="filters.category!=='all'||filters.source!=='all'" class="link" data-test="cal-clear" @click="emit('reset')">{{t('calReset')}}</button>
 </div>
 </div>
 <div v-if="scheduleError" class="row wrap"><small role="alert">{{t('agendaError')}}</small><button class="link" type="button" @click="emit('retryAgenda')">{{t('routineSyncRetry')}}</button></div>
 <small v-else-if="filters.source==='reminder'" class="small">{{t('calHorizon')}}</small>
 <div class="layout">
 <div class="card board">
 <div class="spread wrap">
 <div class="row"><button class="ico" :aria-label="t('calPrev')" data-test="cal-prev" @click="move(-1)"><ChevronLeft/></button><h2 aria-live="polite">{{title}}</h2><button class="ico" data-test="cal-next" :aria-label="t('calNext')" @click="move(1)"><ChevronRight/></button></div>
 <small>{{t('calCount',{n:count.total})}}<template v-if="count.scheduled"> · {{t('calScheduledCount',{n:count.scheduled})}}</template></small>
 </div>
 <template v-if="mode!=='day'">
 <div class="grid headings"><span v-for="d in days.slice(0,7)" :key="d">{{fmt(d,{weekday:'short'})}}</span></div>
 <div ref="grid" class="grid" @keydown="keyboard">
 <button v-for="d in days" :key="d" :data-date="d" :tabindex="d===date?0:-1" :aria-pressed="date===d" :aria-current="d===current?'date':undefined" :aria-label="dayLabel(d)" :class="{chosen:date===d,muted:mode==='month'&&d.slice(0,7)!==date.slice(0,7)}" @click="emit('select',d)">
 <div class="spread"><b>{{Number(d.slice(-2))}}</b><small v-if="index.has(d)">{{index.get(d)?.length}}</small></div>
 <div class="marks" aria-hidden="true"><template v-for="kind in dayTypes(d)" :key="kind"><component v-if="illustratedKinds.has(kind)" :is="icons[kind]" :data-mark="kind" :size="12"/><i v-else :data-mark="kind"/></template></div>
 </button>
 </div>
 <div class="cal-key wrap"><span v-for="kind in types" :key="kind" class="row"><component v-if="illustratedKinds.has(kind)" :is="icons[kind]" :data-mark="kind" :size="12" aria-hidden="true"/><i v-else :data-mark="kind" aria-hidden="true"/>{{t(labels[kind])}}</span></div>
 </template>
 </div>
 <div ref="agendaPanel" class="card agenda">
 <div class="spread wrap"><h3 ref="heading" class="row" tabindex="-1"><CalendarDays :size="18"/>{{mode==='week'?t('calWeekList'):full(date)}}</h3>
 <button class="link" data-test="cal-overview" @click="emit('overview')">{{t('calOverview')}}<ArrowUpRight :size="15"/></button></div>
 <section v-for="d in agenda" :key="d" class="day-list">
 <button v-if="mode==='week'" class="link" :class="{marked:d===date}" @click="emit('select',d)">{{full(d)}}</button>
 <p v-if="!index.has(d)" class="small">{{t('calEmpty')}}</p>
 <template v-for="(item,i) in index.get(d)" :key="item.key">
 <h4 v-if="!i||isPlanned(item,current)!==isPlanned(index.get(d)![i-1],current)" class="section-name">{{t(isPlanned(item,current)?'calPlanned':'calRecords')}}</h4>
 <button class="cal-event" :class="{planned:isPlanned(item,current)}" :data-scheduled="scheduledRow(item)?.kind" :data-reminder-key="scheduledRow(item)?.key" :data-kind="item.type" :data-report-id="item.type==='lab'?item.id:undefined" :data-report-row="item.type==='lab'?item.index:undefined" @click="open(item)">
 <span class="symbol" :data-mark="item.type"><component :is="icons[item.type]" :size="18"/></span>
 <span v-if="item.type==='reminder'"><small><time>{{clock(item.reminder)}}</time> · {{t('calExpected')}}<template v-if="item.reminder.until"> · {{t('deferredAlerts')}}</template></small><b>{{t(reminderTitles[item.reminder.kind])}}</b>{{item.reminder.label}}<template v-if="item.reminder.kind==='bed'&&item.reminder.source!==d">{{t('wakeDate')}} · {{full(item.reminder.source)}}</template></span>
 <span v-else-if="item.type==='meals'"><small>{{item.meal.time}} · {{t('meals')}}</small><b>{{t('meal_'+item.meal.kind)}}</b></span>
 <span v-else-if="item.type==='oralHealth'"><small>{{item.oral.time}} · {{t('oralHealth')}}</small><b>{{t('oral_'+item.oral.kind)}}</b></span>
 <span v-else-if="item.type==='lifestyle'"><small>{{item.life.time}} · {{sourceName(item.source)}}</small><b>{{item.life.template.name}}</b>{{item.life.value===null?t('life_unknown'):item.life.value+' '+(item.life.template.kind==='duration'?t('life_min'):item.life.template.unit)}}</span>
 <span v-else-if="item.type==='daily'"><small>{{item.entry.time}} · {{sourceName(item.source)}}</small><b>{{t(item.entry.kind)}} {{item.entry.context?t(item.entry.context):''}}</b>{{item.entry.values.join(' / ')}} {{units[item.entry.kind]}}</span>
 <span v-else-if="item.type==='lab'"><small>{{t('calSample')}} · {{item.name}}</small><b>{{item.row.metric}} {{item.row.context}}</b>{{item.row.value}} {{item.row.unit}}</span>
 <span v-else-if="item.type==='sleep'"><small>{{t('sleep')}} · {{sourceName(item.source)}}</small><b>{{t(item.record.row.kind==='night'?'sleepNight':'sleepNap')}}</b>{{duration(item.record.row)}} {{t('sleepMinutes')}}</span>
 <span v-else-if="item.type==='medication'||item.type==='reaction'"><small>{{t(item.type)}} · {{item.record.row.time}}</small><b>{{item.record.row.name}}</b>{{item.record.row.dose}}</span>
 <span v-else-if="item.type==='encounter'"><small>{{t('encounter')}}</small><b>{{item.record.row.hospital}}</b>{{item.record.row.department}} · {{item.record.row.reason}}</span>
 <span v-else-if="item.type==='episode'"><small>{{t('episode')}} · {{t(status(item.course.row,d))}}</small><b>{{item.course.row.name}}</b><span v-for="p in item.course.points.filter(p=>!p.voided&&p.row.date===d)" :key="p.id">{{p.row.time}} {{p.row.name}} · {{t('ep_'+p.row.level)}} </span></span>
 <span v-else-if="item.type==='routine'"><small>{{t('routine')}} · {{t(item.day.group)}}</small><b>{{item.day.target?.bed}} → {{item.day.target?.wake}}</b>{{t(item.date>current?'rtUpcoming':item.day.status)}}</span>
 <span v-else-if="item.type==='activity'"><small>{{t('activity')}} · {{sourceName(item.source)}}</small><b>{{t('sport_'+item.record.row.kind)}}</b>{{item.minutes}} {{t('sleepMinutes')}}</span>
 <span v-else-if="item.type==='plan'"><small>{{t('followDate')}} · {{state(item)}}</small><b>{{item.plan.reason}}</b><small v-if="item.reminder"><time>{{clock(item.reminder)}}</time> · {{t('calExpected')}}<template v-if="item.reminder.until"> · {{t('deferredAlerts')}}</template></small></span>
 <ChevronRight :size="16"/>
 </button>
 </template>
 </section>
 </div>
 </div>
</section>
</template>
<style scoped>
.calendar-page{grid-template-columns:minmax(0,1fr)}
.cal-tools label{display:flex;align-items:center;gap:8px;font-size:13px;color:var(--muted)}
.cal-tools select{width:auto;color:var(--ink);padding:8px 10px}
.layout{display:grid;grid-template-columns:minmax(0,1fr);align-items:start;gap:var(--gap)}
.month .layout{grid-template-columns:minmax(0,1.9fr) minmax(310px,1fr)}
.board,.agenda{padding:20px}
.board h2{font-size:19px}
.grid{display:grid;grid-template-columns:repeat(7,minmax(0,1fr));gap:5px}
.headings{padding:18px 0 10px;text-align:center;font-size:13px;color:var(--muted)}
.grid button{display:flex;flex-direction:column;align-items:stretch;justify-content:space-between;background:var(--sub);padding:10px;min-height:clamp(68px,9vh,102px);border:1px solid transparent;border-radius:12px;gap:8px}
.grid button.muted{color:var(--muted);background:transparent}
.grid button:hover,.grid button.chosen{background:var(--tint);color:var(--main);border-color:var(--main)}
.grid button.chosen{box-shadow:inset 0 0 0 1px var(--main)}
.grid button:focus-visible{outline:2px solid var(--blue);outline-offset:1px}
.grid button[aria-current=date] b{background:var(--main);color:var(--selected-ink);border-radius:50%}
.grid b{text-align:center;width:26px;line-height:26px}
.grid .spread{gap:2px}
.marks,.cal-key{display:flex;align-items:center;gap:5px}
.marks{height:9px;padding-left:5px}
.cal-key{margin-top:16px;color:var(--muted);font-size:13px;gap:16px}
[data-mark=activity]{color:var(--main)}i[data-mark=activity]{border-radius:1px;transform:rotate(45deg);width:7px;height:7px}
[data-mark=medication]{color:var(--blue)}[data-mark=reaction]{color:var(--iris)}i[data-mark=reaction]{background:transparent;border:2px solid currentColor}
[data-mark=encounter]{color:var(--main)}i[data-mark=encounter]{background:transparent;border:2px solid currentColor}
[data-mark=episode]{color:var(--iris)}i[data-mark=episode]{border-radius:1px}
[data-mark=routine]{color:var(--blue)}i[data-mark=routine]{background:transparent;border:2px solid currentColor;border-radius:1px}
[data-mark=daily]{color:var(--main)}[data-mark=lab]{color:var(--blue)}[data-mark=plan]{color:var(--iris)}[data-mark=sleep]{color:var(--muted)}i[data-mark=sleep]{background:transparent;border:2px solid currentColor}
i{display:inline-block;width:8px;height:8px;background:currentColor;border-radius:50%}
i[data-mark=lab]{border-radius:2px}i[data-mark=plan]{border-radius:1px;transform:rotate(45deg);width:7px;height:7px}
.month .agenda{max-height:max(320px,calc(100dvh - 184px));overflow:auto}
.month .agenda>.spread{position:sticky;top:-20px;background:var(--card);padding-block:6px;z-index:1}
.agenda h3 svg,.marked{color:var(--main)}
.day-list{margin-top:12px}
.day-list p{padding:20px 0}
.cal-event{display:grid;grid-template-columns:36px minmax(0,1fr) 16px;gap:12px;width:100%;text-align:left;padding:12px 4px;border-top:1px solid var(--rule);overflow-wrap:anywhere;border-radius:0}
.cal-event time{white-space:nowrap;font-variant-numeric:tabular-nums}
.section-name{font-size:13px;margin:14px 0 6px;color:var(--muted)}
.cal-event.planned{border-top:1px dashed var(--edge);background:color-mix(in srgb,var(--blue) 5%,transparent);border-radius:8px;margin-bottom:4px;padding-inline:8px}
.cal-event.planned:hover{background:var(--tint)}
.cal-event.planned small,[data-mark=reminder]{color:var(--blue)}
i[data-mark=reminder]{background:transparent;border:2px solid currentColor;transform:rotate(45deg);border-radius:1px}
.marks{flex-wrap:wrap;height:auto;min-height:9px}
.cal-event small,.cal-event b{display:block}
.symbol{display:grid;place-items:center;background:var(--sub);border-radius:10px;height:36px}
.cal-event>svg{color:var(--muted)}
@media(max-width:1120px){.month .layout{grid-template-columns:minmax(0,1fr) minmax(268px, .6fr)}.grid button{padding:5px;min-height:54px}.board,.agenda{padding:12px}.month .agenda>.spread{top:-12px}.grid{gap:3px}.grid small{font-size:11px}.grid b{width:21px;line-height:21px}.marks{padding-left:2px}.headings{padding:9px 0}.cal-tools{gap:6px}.cal-key{margin-top:10px}.grid button{min-height:48px;gap:5px}}
@media(max-width:1120px) and (max-height:560px){
 .headings{padding-block:5px}.grid button{min-height:40px;gap:2px;padding:3px 5px}.grid b{line-height:20px}.marks{height:7px}.cal-key{margin-top:8px;gap:10px}
 .month .agenda{max-height:none;overflow:visible}.month .agenda>.spread{position:static}
}
@media(max-width:760px){.month .layout{grid-template-columns:minmax(0,1fr)}}
</style>
