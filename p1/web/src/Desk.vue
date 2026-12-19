<script setup lang="ts">
import {ref,reactive,computed,watch,onUnmounted,nextTick,defineAsyncComponent} from 'vue'
import {CalendarDays,ClipboardList,FileText,UsersRound} from 'lucide-vue-next'
import type {Member} from './model'
import {pending,type Report} from './reports'
import FollowUps from './FollowUps.vue'
import LabTrends from './LabTrends.vue'
const Reports=defineAsyncComponent(()=>import('./Reports.vue'))
import {useI18n} from 'vue-i18n'
import {invoke} from '@tauri-apps/api/core'
import {animate} from 'motion'
import {LayoutGrid,NotebookText,LockKeyhole,Settings2,PanelLeft,Plus,HeartPulse,Activity,Scale,Droplet,Thermometer,PersonStanding,ChartSpline,DatabaseBackup,ChevronRight,SlidersHorizontal,ArrowLeft,Check,FolderOpen,Menu} from 'lucide-vue-next'
import DatePicker from 'tdesign-vue-next/es/date-picker'
import Drawer from 'tdesign-vue-next/es/drawer'
import Dialog from 'tdesign-vue-next/es/dialog'
import TInput from 'tdesign-vue-next/es/input'
import {brand,landscape} from './art'
import {daily,latest,localDate,offsetFor,kinds,units,contexts,validNumber,type Session,type Entry,type Kind} from './model'
import Trend from './Trend.vue'
import BodyMap from './BodyMap.vue'
import Spark from './Spark.vue'
const props=defineProps<{session:Session,member:Member,dark:boolean}>()
const theme=defineModel<string>('theme',{required:true})
const emit=defineEmits<{lock:[],family:[]}>()
const {t,locale}=useI18n()
const regions=['head','chest','arm','finger','whole']
const icons={bp:HeartPulse,pulse:Activity,weight:Scale,glucose:Droplet,temp:Thermometer}
const tones={bp:'main',pulse:'blue',weight:'iris',glucose:'sea',temp:'main'}
import DailyEditor from './DailyEditor.vue'
import {dailyState,type DailyChange} from './model'
const originals=ref<Entry[]>([...props.session.entries]),changes=ref<DailyChange[]>(props.session.changes)
const state=computed(()=>dailyState(originals.value,changes.value))
const entries=computed(()=>state.value.active),removed=ref(false)
const revision=ref(0)
async function editDaily(edit:DailyChange['edit']){
 if(busy.value)return
 busy.value=true;error.value=''
 try{
 const updated=await invoke<DailyChange[]>('edit_daily',{token:props.session.token,edit})
 if(!alive)return
 changes.value=updated
 if(edit.action!=='voidResult'){
 scenes[edit.row.kind]=edit.row.context
 if(edit.row.date>end.value)end.value=edit.row.date
 removed.value=false
 }
 busy.value=false;close();notify()
 }catch(e){
  if(e==='revisionConflict'||e==='conflict'){
   if(await reload())error.value='revisionConflict'
  }else handleError(e)
 }finally{busy.value=false}
}
const screen=matchMedia('(max-width:959px)'),narrow=ref(screen.matches),fold=ref(innerWidth<1200)
const resized=()=>{narrow.value=screen.matches}
screen.addEventListener('change',resized)
const active=ref<Kind>(entries.value[0]?.kind||'bp'),period=ref(30)
const scenes=reactive<Record<Kind,string>>({bp:'unknown',glucose:'fasting',temp:'',weight:'',pulse:''})
for(const k of kinds)scenes[k]=entries.value.find(e=>e.kind===k)?.context??scenes[k]
const today=()=>localDate(new Date()),end=ref(today())
const rangeRows=computed(()=>Object.fromEntries(kinds.map(k=>[k,daily(entries.value,k,scenes[k],end.value,period.value)])) as Record<Kind,ReturnType<typeof daily>>)
const current=(k:Kind)=>latest(rangeRows.value[k])
const Visit=defineAsyncComponent(()=>import('./Visit.vue'))
import type {Category,Mode,Source} from './calendar'
const HealthCalendar=defineAsyncComponent(()=>import('./HealthCalendar.vue'))
const calendarFilters=reactive<{mode:Mode,category:Category,source:Source}>({mode:'month',category:'all',source:'all'})
const labSelection=ref('')
const calendarPlans=ref<InstanceType<typeof FollowUps>>()
const fromCalendar=ref(false)
const calendarRestore=ref<{id:string,index:number}|null>()
type Page='overview'|'history'|'reports'|'visit'|'calendar'
const page=ref<Page>('overview')
const follows=ref(props.session.follows)
const reports=ref<Report[]>(props.session.reports)
const pendingRows=computed(()=>reports.value.reduce((sum,r)=>sum+pending(r),0))
const target=ref<{id:string,index:number}>()
function updateReport(r:Report){
 const i=reports.value.findIndex(old=>old.id===r.id)
 if(i<0)reports.value.unshift(r)
 else reports.value[i]=r
}
const historyFilter=ref<Kind|'all'>('all')
const visibleEntries=computed(()=>(page.value==='history'&&removed.value?state.value.removed:entries.value).filter(e=>e.date<=end.value&&(page.value==='overview'||historyFilter.value==='all'||e.kind===historyFilter.value)))
const displayEntries=computed(()=>page.value==='overview'?visibleEntries.value.slice(0,5):visibleEntries.value)
const pref=(key:string,fallback:string)=>localStorage.getItem('ui.'+key)??fallback
const showMap=ref(pref('showMap','yes')==='yes')
const view=ref(pref('view','trend')==='body'&&showMap.value?'body':'trend')
const cards=ref<Kind[]>(['bp','pulse','weight','glucose']),region=ref(2)
const mapped=ref<Kind[][]>([['temp'],['pulse'],['bp'],['glucose'],['weight']])
try{
 const list=JSON.parse(pref('cards','[]')),links=JSON.parse(pref('links','[]'))
 const isList=(x:any)=>Array.isArray(x)&&x.length>0&&new Set(x).size===x.length&&x.every(k=>kinds.includes(k))
 if(isList(list)&&list.length>=4)cards.value=list
 if(Array.isArray(links)&&links.length===5&&links.every(isList))mapped.value=links
}catch{}
const readings=computed(()=>mapped.value.map((ks,i)=>current(i===region.value?active.value:ks[0])))
function align(){
 if(mapped.value[region.value].includes(active.value))return
 const n=mapped.value.findIndex(ks=>ks.includes(active.value))
 if(n>=0)region.value=n
 else setView('trend')
}
if(view.value==='body')align()
function setView(name:string){
 view.value=name
 if(name==='body')align()
 localStorage.setItem('ui.view',view.value)
}
watch(showMap,show=>{
 localStorage.setItem('ui.showMap',show?'yes':'no')
 if(!show)setView('trend')
})
function chooseRegion(i:number){
 region.value=i
 if(!mapped.value[i].includes(active.value))active.value=mapped.value[i][0]
}
function animateMain(){
 const el=document.querySelector<HTMLElement>('.hero')
 if(el&&!matchMedia('(prefers-reduced-motion: reduce)').matches)animate(el,{opacity:[.52,1]},{duration:.19})
}
watch([active,view],animateMain,{flush:'post'})
function pick(k:Kind){
 active.value=k
 if(!cards.value.includes(k))cards.value=[...cards.value.slice(0,-1),k]
 if(view.value==='body')align()
 window.scrollTo(0,0)
}
const SheetImport=defineAsyncComponent(()=>import('./SheetImport.vue'))
const importing=ref(false),sheetSaving=ref(false)
function imported(rows:Entry[]){
 originals.value.unshift(...[...rows].reverse())
 removed.value=false
 historyFilter.value='all'
 scenes[rows[0].kind]=rows[0].context
 end.value=rows.reduce((max,e)=>e.date>max?e.date:max,end.value)
 importing.value=false
 notify()
}
function go(p:Page,point?:{id:string,index:number}){if(sheetSaving.value)return;calendarRestore.value=p==='calendar'&&fromCalendar.value?(target.value??null):undefined;fromCalendar.value=p==='reports'&&page.value==='calendar';importing.value=false;target.value=point;page.value=p;historyFilter.value='all';panel.value='';window.scrollTo(0,0)}
const panel=ref(''),busy=ref(false),error=ref(''),toast=ref(''),selected=ref<Entry[]>([]),selection=ref<Kind[]>([])
const secret=ref(''),again=ref(''),file=ref('')
let origin:HTMLElement|null=null,alive=true,timeout=0
const draft=reactive({kind:'bp' as Kind,first:'',second:'',date:'',time:'',note:'',context:''})
function clearInput(){draft.first='';draft.second='';draft.note='';secret.value='';again.value=''}
function open(name:string){
 if(sheetSaving.value)return
 if(!panel.value)origin=document.activeElement as HTMLElement
 clearInput();error.value='';file.value=''
 if(name==='custom')selection.value=cards.value.slice()
 if(name==='edit')selection.value=mapped.value[region.value].slice()
 if(name==='quick'){
 draft.kind=active.value;draft.date=end.value;draft.time=new Date().toTimeString().slice(0,5)
 draft.context=scenes[active.value]
 }
 panel.value=name
}
function close(){
 if(busy.value)return
 panel.value='';error.value='';selected.value=[];clearInput()
 const button=origin
 void nextTick(()=>button?.focus({preventScroll:true}))
}
function handleError(e:unknown){
 if(!alive)return
 if(e==='locked')emit('lock')
 else error.value=typeof e==='string'?e:'storage'
}
// Reload the active member after a stale write so the dialog shows the latest version.
async function reload(){
 try{
  const fresh=await invoke<Session>('refresh_session',{token:props.session.token})
  if(!alive)return false
  originals.value=[...fresh.entries];changes.value=fresh.changes;reports.value=fresh.reports;follows.value=fresh.follows
  selected.value=selected.value.map(e=>state.value.active.find(x=>x.id===e.id)??state.value.removed.find(x=>x.id===e.id)??e)
  revision.value++
  return true
 }catch(e){handleError(e);return false}
}
async function refreshSession(){
 if(busy.value)return false
 busy.value=true
 try{return await reload()}finally{busy.value=false}
}
function notify(){
 toast.value=t('success');clearTimeout(timeout)
 timeout=window.setTimeout(()=>toast.value='',2200)
}
function detail(rows:Entry[]){selected.value=rows;open('detail')}
function customize(){
 if(panel.value==='custom'){
 cards.value=selection.value.slice()
 localStorage.setItem('ui.cards',JSON.stringify(cards.value))
 if(!cards.value.includes(active.value))active.value=cards.value[0]
 }else{
 mapped.value[region.value]=selection.value.slice()
 localStorage.setItem('ui.links',JSON.stringify(mapped.value))
 chooseRegion(region.value)
 }
 close()
}
async function save(){
 if(busy.value)return
 const values=draft.kind==='bp'?[draft.first.trim(),draft.second.trim()]:[draft.first.trim()]
 if(!values.every(validNumber)||!draft.date||!draft.time){error.value='input';return}
 busy.value=true;error.value=''
 try{
 const r:Entry={id:crypto.randomUUID().replaceAll('-',''),kind:draft.kind,date:draft.date,time:draft.time,values,context:draft.context,note:draft.note,offset:offsetFor(draft.date,draft.time),zone:Intl.DateTimeFormat().resolvedOptions().timeZone||'local'}
 await invoke('add',{token:props.session.token,entry:r})
 if(!alive)return
 originals.value.unshift(r);scenes[r.kind]=r.context;end.value=r.date;importing.value=false;page.value='overview';pick(r.kind)
 busy.value=false;close();notify()
 }catch(e){handleError(e instanceof Error?'input':e)}
 finally{busy.value=false}
}
async function backup(){
 if(busy.value)return
 if(secret.value!==again.value){error.value='mismatch';return}
 busy.value=true;error.value=''
 try{const id=await invoke<string>('backup',{token:props.session.token,pass:secret.value});if(alive)file.value=id+'.hdb'}
 catch(e){handleError(e)}finally{secret.value='';again.value='';busy.value=false}
}
const folder=()=>invoke('backup_folder',{token:props.session.token}).catch(handleError)
const dateFormat=computed(()=>locale.value==='zh'?'YYYY年M月D日':'MM/DD/YYYY')
const summary=(r?:Entry)=>r?[r.date,r.time,r.context?t(r.context):'',r.source?.split(' · ')[0]||t('manual')].filter(Boolean).join(' · '):t('empty')
onUnmounted(()=>{screen.removeEventListener('change',resized);alive=false;clearTimeout(timeout);clearInput();originals.value=[];changes.value=[];selected.value=[]})
</script>
<template>
<div id="app" :class="{fold}">
 <aside>
 <div class="brand"><span v-html="brand"/><span class="wide">HealthDesk</span></div>
 <nav class="nav">
 <button :class="{active:page==='overview'}" :title="t('overview')" @click="go('overview')"><LayoutGrid/><span class="wide">{{t('overview')}}</span></button>
 <button :class="{active:page==='history'}" :title="t('history')" @click="go('history')"><NotebookText/><span class="wide">{{t('history')}}</span></button>
 <button data-test="reports" :class="{active:page==='reports'}" :title="t('reports')" @click="go('reports')"><FileText/><span class="wide">{{t('reports')}}</span></button>
 <button data-test="calendar" :class="{active:page==='calendar'}" :title="t('calendar')" @click="go('calendar')"><CalendarDays/><span class="wide">{{t('calendar')}}</span></button>
 <button data-test="visit" :class="{active:page==='visit'}" :title="t('visit')" @click="go('visit')"><ClipboardList/><span class="wide">{{t('visit')}}</span></button>
 </nav>
 <div class="hills" v-html="landscape()"/>
 <button class="setting" :title="t('backup')" @click="open('backup')"><DatabaseBackup/><span class="wide">{{t('backup')}}</span></button>
 <button class="setting" :title="t('settings')" @click="open('settings')"><Settings2/><span class="wide">{{t('settings')}}</span></button>
 <div class="who"><div class="wide"><b>{{t('recordFor')}}</b><small class="member-text" :title="member.name">{{member.name}}</small></div><button class="ico" :title="t('lock')" @click="emit('lock')"><LockKeyhole/></button></div>
 </aside>
 <main>
 <header class="spread wrap">
 <div class="heading"><button class="ico" :title="t('switchNav')" @click="narrow?open('settings'):fold=!fold"><Menu v-if="narrow"/><PanelLeft v-else/></button>
 <h1>{{t(page)}}</h1>
 <div v-if="page!=='reports'&&page!=='visit'" class="date"><DatePicker :key="locale" v-model="end" value-type="YYYY-MM-DD" :format="dateFormat" :clearable="false" :allow-input="false"/><button v-if="end!==today()" class="link" @click="end=today()">{{t('today')}}</button></div></div>
 <div class="segment views" v-if="page==='overview'&&showMap"><button :class="{on:view==='trend'}" :aria-pressed="view==='trend'" @click="setView('trend')"><ChartSpline/>{{t('trend')}}</button><button :class="{on:view==='body'}" :aria-pressed="view==='body'" @click="setView('body')"><PersonStanding/>{{t('body')}}</button></div>
 <div class="tools"><button class="outline" v-if="fromCalendar" data-test="cal-return" @click="go('calendar')"><ArrowLeft/>{{t('calendar')}}</button><button class="outline" v-else-if="page!=='overview'" @click="go('overview')"><ArrowLeft/>{{t('back')}}</button>
 <button class="member-switch" data-test="family" :title="t('switchMember')+' · '+member.name" @click="emit('family')"><UsersRound/><span class="member-text">{{member.name}}</span></button>
 <button v-if="narrow" class="ico" :title="t('lock')" @click="emit('lock')"><LockKeyhole/></button>
 <button v-if="page!=='reports'&&page!=='visit'" class="primary" data-test="quick" @click="open('quick')"><Plus/>{{t('quick')}}</button></div>
 </header>

 <template v-if="page==='overview'">
 <section :class="{'map-grid':view==='body'}">
 <BodyMap v-if="view==='body'" :region="region" :readings="readings" @select="chooseRegion"/>
 <div :class="{'card map-side':view==='body'}">
 <template v-if="view==='body'">
 <div class="zones"><button v-for="(z,i) in regions" :key="z" :class="{on:region===i}" @click="chooseRegion(i)">{{t(z)}}</button></div>
 <div class="spread region-title"><h2>{{t(regions[region])}}</h2><button class="link" @click="open('edit')"><SlidersHorizontal/>{{t('edit')}}</button></div>
 <div class="map-metrics row wrap" v-if="mapped[region].length>1"><button v-for="k in mapped[region]" :key="k" :class="{on:active===k}" @click="pick(k)">{{t(k)}}</button></div>
 </template>
 <Trend :rows="rangeRows[active]" :kind="active" :period="period" :scene="scenes[active]" :dark="dark" @quick="open('quick')" @detail="detail" @scene="scenes[active]=$event" @period="period=$event"/>
 <div class="map-actions spread" v-if="view==='body'"><button class="outline" :disabled="!current(active)" @click="detail([current(active)!])">{{t('original')}}</button><button class="link" @click="setView('trend')">{{t('openTrend')}}<ChevronRight/></button></div>
 </div></section>
 <template v-if="view==='trend'">
 <div class="section-line spread"><h2>{{t('metrics')}}</h2><button @click="open('custom')"><SlidersHorizontal/>{{t('custom')}}</button></div>
 <section class="metrics" :class="{more:cards.length>4}" :style="{'--cols':cards.length}">
 <button class="card metric" v-for="k in cards" :key="k" :aria-pressed="active===k" :style="{'--accent':'var(--'+tones[k]+')'}" @click="pick(k)">
 <div class="metric-top"><span class="row"><span class="tile"><component :is="icons[k]"/></span>{{t(k)}}</span><Spark :rows="rangeRows[k]"/></div>
 <div class="num">{{current(k)?.values.join(' / ')||'—'}}<span class="unit" v-if="current(k)">{{units[k]}}</span></div>
 <small>{{summary(current(k))}}</small>
 </button></section></template>
 </template>
 <Reports v-if="page==='reports'" :reports="reports" :target="target" :token="session.token" :profile="member.name" :refresh="refreshSession" @update="updateReport" @lock="emit('lock')"/>
 <template v-if="page==='calendar'">
 <HealthCalendar :restore-focus="calendarRestore" :date="end" :filters="calendarFilters" :entries="originals" :changes="changes" :reports="reports" :events="follows" @select="end=$event" @reset="calendarFilters.category='all';calendarFilters.source='all'" @overview="go('overview')" @daily="detail([$event])" @report="go('reports',$event)" @plan="calendarPlans?.show($event)"/>
 <FollowUps ref="calendarPlans" drawer-only :events="follows" :entries="entries" :changes="changes" :reports="reports" :token="session.token" :member="member.name" :refresh="refreshSession" @update="follows=$event;notify()" @daily="detail([$event])" @report="go('reports',$event)" @lock="emit('lock')"/>
 </template>
 <Visit v-else-if="page==='visit'" :end="end" :token="session.token" :member="member.name" @lock="emit('lock')"/>
 <SheetImport v-else-if="page==='history'&&importing" :token="session.token" :member="member.name" :existing="[...originals,...state.active,...state.removed]" @saving="sheetSaving=$event" @done="imported" @cancel="importing=false" @lock="emit('lock')"/>
 <section v-else-if="page!=='reports'" class="card feed" :class="{recent:page==='overview'}">
 <div class="segment" v-if="page==='history'"><button :class="{on:!removed}" @click="removed=false">{{t('activeRecords')}}</button><button data-test="removed" :class="{on:removed}" @click="removed=true">{{t('voided')}} · {{state.removed.length}}</button></div>
 <div class="spread"><h3>{{t(page==='overview'?'recent':'history')}}</h3>
 <button v-if="page==='overview'" class="link" @click="go('history')">{{t('more')}}<ChevronRight/></button>
 <div class="row" v-else><button class="outline" data-test="sheet-open" @click="importing=true">{{t('batch')}}</button><select v-model="historyFilter" class="scene" :aria-label="t('metric')"><option value="all">{{t('all')}}</option><option v-for="k in kinds" :key="k" :value="k">{{t(k)}}</option></select></div></div>
 <button v-if="page==='overview'&&pendingRows" class="pending-review" @click="go('reports')"><span class="event-icon"><FileText/></span><span class="event-name">{{t('reports')}}</span><span class="count">{{pendingRows}} {{t('labPending')}}</span><ChevronRight/></button>
 <FollowUps v-if="page==='overview'" :events="follows" :entries="entries" :changes="changes" :reports="reports" :token="session.token" :member="member.name" :refresh="refreshSession" @update="follows=$event;notify()" @daily="detail([$event])" @report="go('reports',$event)" @lock="emit('lock')"/>
 <button class="event" v-for="e in displayEntries" :key="e.id" @click="detail([e])"><span class="event-icon" :style="{'--accent':'var(--'+tones[e.kind]+')'}"><component :is="icons[e.kind]"/></span>
 <span class="event-name">{{t(e.kind)}} {{e.context?t(e.context):''}}</span><strong>{{e.values.join(' / ')}} {{units[e.kind]}}</strong><time>{{e.date}} {{e.time}}</time><ChevronRight/></button>
 <div v-if="!displayEntries.length" class="spread"><p class="small">{{t('empty')}}</p><button class="link" @click="open('quick')">{{t('quick')}}</button></div>
 </section>
 <LabTrends v-model:selection="labSelection" :end="end" v-if="page==='overview'&&(reports.length||narrow)" :reports="reports" @open="go('reports',$event)"/>
 </main>
</div>
<Drawer :visible="panel==='quick'" :header="t('quick')" size="430px" :footer="false" :close-on-overlay-click="false" destroy-on-close @close="close">
 <form class="stack" @submit.prevent="save">
 <strong style="overflow-wrap:anywhere">{{t('recordFor')}} · {{member.name}}</strong>
 <label class="field">{{t('metric')}}<select v-model="draft.kind" @change="draft.context=scenes[draft.kind];draft.first='';draft.second=''"><option v-for="k in kinds" :key="k" :value="k">{{t(k)}}</option></select></label>
 <div :class="{pair:draft.kind==='bp'}">
 <label class="field">{{t(draft.kind==='bp'?'sys':draft.kind)}} ({{units[draft.kind]}})<TInput size="large" v-model="draft.first" inputmode="decimal" placeholder="" autocomplete="off"/></label>
 <label v-if="draft.kind==='bp'" class="field">{{t('dia')}} (mmHg)<TInput size="large" v-model="draft.second" inputmode="decimal" placeholder="" autocomplete="off"/></label>
 </div>
 <label v-if="contexts(draft.kind).length>1" class="field">{{t('context')}}<select v-model="draft.context"><option v-for="s in contexts(draft.kind)" :key="s" :value="s">{{t(s)}}</option></select></label>
 <div class="pair"><label class="field">{{t('date')}}<DatePicker :key="locale" v-model="draft.date" size="large" value-type="YYYY-MM-DD" :format="dateFormat" :clearable="false"/></label>
 <label class="field">{{t('time')}}<input type="time" v-model="draft.time" required/></label></div>
 <label class="field">{{t('note')}}<textarea v-model="draft.note" maxlength="500" rows="3" autocomplete="off"/></label>
 <p role="alert" v-if="error">{{t(error)}}</p>
 <div class="flex"><button type="button" class="outline" :disabled="busy" @click="close">{{t('cancel')}}</button><button data-test="save" type="submit" class="primary" :disabled="busy"><Check/>{{t(busy?'waiting':'save')}}</button></div>
 </form>
</Drawer>
<Dialog :visible="!!panel&&panel!=='quick'" :header="panel?t(panel):''" :footer="false" width="min(480px,94vw)" destroy-on-close @close="close">
 <div class="stack">
 <template v-if="panel==='settings'">
 <label class="field">{{t('lang')}}<select v-model="locale"><option value="zh">简体中文</option><option value="en">English</option></select></label>
 <label class="field">{{t('theme')}}<select v-model="theme"><option v-for="opt in ['system','light','dark']" :key="opt" :value="opt">{{t(opt)}}</option></select></label>
 <label class="row"><input type="checkbox" v-model="showMap"/>{{t('body')}}</label>
 <div class="row wrap"><button class="outline" @click="go('history')">{{t('history')}}</button><button v-if="page!=='reports'" class="outline" @click="go('reports')">{{t('reports')}}</button><button class="outline" data-test="calendar-menu" @click="go('calendar')">{{t('calendar')}}</button><button class="outline" data-test="visit-menu" @click="go('visit')">{{t('visit')}}</button><button class="outline" @click="open('backup')">{{t('backup')}}</button><button class="primary" @click="close">{{t('close')}}</button></div>
 <small>{{t('local')}}</small>
 </template>
 <template v-else-if="panel==='edit'||panel==='custom'">
 <small v-if="panel==='custom'">{{t('choose')}}</small>
 <div><label v-for="k in kinds" :key="k" class="item row"><input type="checkbox" :value="k" v-model="selection"/>{{t(k)}}</label></div>
 <button class="primary" :disabled="selection.length<(panel==='edit'?1:4)" @click="customize">{{t('apply')}}</button>
 </template>
 <template v-else-if="panel==='backup'"><strong style="overflow-wrap:anywhere">{{t('recordFor')}} · {{member.name}}</strong>
 <p class="small">{{t('backupHint')}}</p>
 <template v-if="!file">
 <label class="field">{{t('passBackup')}}<TInput type="password" autocomplete="off" placeholder="" v-model="secret"/></label>
 <label class="field">{{t('again')}}<TInput type="password" autocomplete="off" placeholder="" v-model="again"/></label>
 <small>{{t('warning')}}</small>
 <button class="primary" :disabled="busy" @click="backup">{{t(busy?'waiting':'backup')}}</button>
 </template>
 <template v-else><b>{{t('backupDone')}}</b><small>{{file}}</small></template>
 <button class="outline" @click="folder"><FolderOpen/>{{t('folder')}}</button>
 </template>
 <template v-else-if="panel==='detail'">
 <article v-for="e in selected" :key="e.id" class="record">
 <h3>{{t(e.kind)}} {{e.context?t(e.context):''}}</h3>
 <div class="num">{{e.values.join(' / ')}} <span class="unit">{{units[e.kind]}}</span></div>
 <small>{{e.date}} {{e.time}} · {{e.zone}} · <span style="overflow-wrap:anywhere">{{e.source||t('manual')}}</span></small>
 <p>{{e.note}}</p>
 <DailyEditor :key="e.id+':'+revision" :entry="e" :original="originals.find(x=>x.id===e.id)!" :history="changes.filter(c=>c.edit.row.id===e.id)" :busy="busy" @save="editDaily"/></article>
 </template>
 <p v-if="error" role="alert">{{t(error)}}</p>
 </div>
</Dialog>
<div id="notice" role="status" v-if="toast"><Check/>{{toast}}</div>
</template>
