<script setup lang="ts">
import P4WeatherContextLinks from './P4WeatherContextLinks.vue'
import {memberDisplayName} from './family-members'
import {isLockedError,isErrorCode,presentError,errorMessageKey} from './errors.ts'
import {provide,ref,reactive,computed,watch,onMounted,onUnmounted,nextTick,defineAsyncComponent} from 'vue'
import SettingsSupportPanel from './SettingsSupportPanel.vue'
import NotificationCenter from './NotificationCenter.vue'
import {Smartphone,FileDown,Search,Bell,Package,Utensils,Smile,Droplets,CalendarRange,CalendarDays,Pill,Stethoscope,ListTree,AlarmClock,Dumbbell,Moon,ClipboardList,FileText,UsersRound} from 'lucide-vue-next'
import type {Member} from './model'
import type {ReferenceReading} from './medical-reference-view'
import {pending,type LabPoint,type LabRow,type Report} from './reports'
import FollowUps from './FollowUps.vue'
import DoseReminders from './DoseReminders.vue'
const LabTrends=defineAsyncComponent(()=>import('./LabTrends.vue'))
import TodayAgenda from './TodayAgenda.vue'
import PrivateSpace from './PrivateSpace.vue'
import PrivateSpaceV15 from './PrivateSpaceV15.vue'
import P2Dialog from './P2Dialog.vue'
import SettingsCenter from './SettingsCenter.vue'
import P4DevicePanel from './P4ApplicationWeatherDevicePanel.vue'
import type {Target as WeatherTarget} from './p4-weather-history'
import {historyWords} from './p4-weather-history-messages'
import P4WeatherWorkbench from './P4ApplicationWeatherWorkbench.vue'
import {evidenceCopy} from './p4-analysis-copy'
const P4Timeline=defineAsyncComponent(()=>import('./P4Timeline.vue'))
const P4AnalysisWorkbench=defineAsyncComponent(()=>import('./P4AnalysisWorkbench.vue'))
import P4ServicesPanel from './P4ServicesPanel.vue'
import {deviceDefaults,workspaceDefaults,decodeWorkspacePreferences,motionReduced,type DevicePreferences,type WorkspacePreferences,type OverviewView} from './device-preferences'
import {defaultNavigation,visibleNavigation,moveNavPage,setNavVisible,decodeNavigation,type NavigationPage,type NavigationPreferences} from './navigation-preferences'
import MedicalReferenceUpdates from './MedicalReferenceUpdates.vue'
import {familySettingRoutes,familyDestination,type FamilySettingsTarget} from './settings-destinations'
import type {SettingSectionId} from './settings-registry'
import {referenceUpdate} from './medical-reference-update'
const MedicalReference=defineAsyncComponent(()=>import('./MedicalReference.vue'))
const Reports=defineAsyncComponent(()=>import('./Reports.vue'))
import {useI18n} from 'vue-i18n'
import {invoke} from '@tauri-apps/api/core'
import {animate} from 'motion'
import {LayoutGrid,NotebookText,Settings2,PanelLeft,Plus,HeartPulse,Activity,Scale,Droplet,Thermometer,PersonStanding,ChartSpline,DatabaseBackup,ChevronRight,SlidersHorizontal,ArrowLeft,Check,FolderOpen,Menu} from 'lucide-vue-next'
import DatePicker from 'tdesign-vue-next/es/date-picker'
import Drawer from 'tdesign-vue-next/es/drawer'
import {keepModalTab} from './modal-focus'
import TInput from 'tdesign-vue-next/es/input'
import ActivityOverview from './ActivityOverview.vue'
import {activityDrilldownDate,type ActivityDrilldown,type ActivityNavigation} from './activity-overview'
import {sidebarFold,manualFoldForResize} from './workspace-nav'
import {CARD_MIN,CARD_MAX,parseCardCache} from './cards'
import {daily,latest,localDate,kinds,units,contexts,validNumber,type Session,type Entry,type Kind,type PendingAlert,type AlertSettings} from './model'
const Trend=defineAsyncComponent(()=>import('./Trend.vue'))
import BodyMap from './BodyMap.vue'
import Spark from './Spark.vue'
const props=defineProps<{session:Session,member:Member,p4SettingsCandidate?:boolean,p4KeyAvailable?:boolean,r3Candidate?:boolean,readGeneration:()=>number,dark:boolean,pending?:PendingAlert[],pendingState:'loading'|'ready'|'error',pendingLoaded:boolean,pendingBusy:boolean,pendingActionError:string,mutatePending:(kind:'one'|'batch'|'snooze',keys:string[],minutes?:number)=>Promise<boolean>,programUpdates?:boolean,programVersion?:string,programLastAttempt?:{targetVersion:string;applied:boolean|null}|null,programLastCheck?:import('./program-update').CheckReceipt|null,devicePrefs:DevicePreferences,deviceSaveFailed:boolean,windowMemoryError:boolean,closePolicy:'automatic'|'alwaysTray'|null,closePolicyBusy:boolean,closePolicyError:boolean}>()
const theme=defineModel<string>('theme',{required:true})
const emit=defineEmits<{lock:[],family:[target?:FamilySettingsTarget],devicePreferences:[patch:Partial<DevicePreferences>],closePolicy:[mode:'automatic'|'alwaysTray'],reloadClosePolicy:[],reloadProgramInfo:[],refreshAlerts:[]}>()
const {t,locale}=useI18n()
const privatePreview=ref(false),privateV15=ref(false),safetyCandidateEnabled=ref(false)
const b2Enabled=ref(false)
const B2Candidate=defineAsyncComponent(()=>import('./B2Candidate.vue'))
onMounted(async()=>{
 const stamp=props.readGeneration()
 const enabled=await invoke<boolean>('b2_candidate_enabled').catch(()=>false)
 if(stamp===props.readGeneration())b2Enabled.value=enabled===true
})
const SafetyCandidate=defineAsyncComponent(()=>import('./SafetyCandidate.vue'))
onMounted(async()=>{
 const stamp=props.readGeneration()
 const available=await invoke<boolean>('safety_candidate_enabled').catch(()=>false)
 if(stamp===props.readGeneration())safetyCandidateEnabled.value=available===true
})
onMounted(async()=>{privatePreview.value=await invoke<boolean>('preview_enabled').catch(()=>false);privateV15.value=privatePreview.value&&await invoke<boolean>('preview_v15_enabled').catch(()=>false)})
const alertSettings=ref<AlertSettings|null>(null),alertSaving=ref(false),alertError=ref(''),alertSyncFailed=ref(false)
const alertLoadFailed=ref(false)
let alertReadRequest=0
async function loadAlerts(){
 const request=++alertReadRequest
 alertLoadFailed.value=false
 try{
  const settings=await invoke<AlertSettings>('read_alerts',{token:props.session.token})
  if(request!==alertReadRequest||settings.version<(alertSettings.value?.version??0))return
  alertSettings.value=settings
 }catch(e){
  if(request!==alertReadRequest)return
  alertLoadFailed.value=true;alertError.value=presentError(e).messageKey
 }
}
async function saveAlerts(patch:Partial<AlertSettings>){
 if(!alertSettings.value||alertSaving.value)return false
 ++alertReadRequest
 alertSaving.value=true;alertError.value=''
 try{
  const result=await invoke<{settings:AlertSettings,remindersSynced:boolean}>('save_alerts',{token:props.session.token,value:{...alertSettings.value,...patch}})
  // Reads launched before this commit must not overwrite it or revive an old error.
  ++alertReadRequest
  alertSettings.value=result.settings
  alertLoadFailed.value=false;alertError.value=''
  alertSyncFailed.value=!result.remindersSynced
  emit('refreshAlerts')
  return true
 }
 catch{await loadAlerts();alertError.value='alertSaveUnconfirmed';return false}
 finally{alertSaving.value=false}
}
async function retryAlertSync(){
 if(alertSaving.value)return
 alertSaving.value=true
 try{
  await invoke('sync_alerts',{token:props.session.token})
  alertSyncFailed.value=false
  emit('refreshAlerts')
  void loadAgenda()
 }catch(e){if(isLockedError(e))emit('lock')}
 finally{alertSaving.value=false}
}
async function setAlert(field:'inAppOnly'|'enabled'|'follow'|'routine',e:Event){
 const input=e.currentTarget as HTMLInputElement
 if(!await saveAlerts({[field]:input.checked}))input.checked=!!alertSettings.value?.[field]
}
async function setClock(e:Event){
 const input=e.currentTarget as HTMLInputElement
 const clock=input.value
 if(!/^\d{2}:\d{2}$/.test(clock)||!await saveAlerts({clock}))input.value=alertSettings.value?.clock??''
}
async function setRoutineMode(mode:AlertSettings['routineMode'],e:Event){
 const group=(e.currentTarget as HTMLInputElement).closest('[role="radiogroup"]')
 if(!await saveAlerts({routineMode:mode})){
  for(const radio of group?.querySelectorAll<HTMLInputElement>('input[name="routineMode"]')??[]){
   radio.checked=radio.value===alertSettings.value?.routineMode
  }
 }
}
async function previewAlert(){
 if(alertSaving.value)return
 alertSaving.value=true;alertError.value=''
 try{await invoke('preview_alert');toast.value=t('alertPreviewed');clearTimeout(timeout);timeout=window.setTimeout(()=>toast.value='',2200)}
 catch(e){alertError.value=presentError(e).messageKey}
 finally{alertSaving.value=false}
}
const centerOpen=ref(!!props.pending?.length),bannerOpen=ref(0)
const bell=ref<HTMLButtonElement>()
const readyCount=computed(()=>props.pending?.filter(p=>!p.until).length??0)
const visibleReadyCount=computed(()=>props.pendingState==='ready'?readyCount.value:0)
watch(readyCount,(count,old)=>{if(count>old)centerOpen.value=true})
function closeCenter(){centerOpen.value=false;snoozeKey.value='';bell.value?.focus()}
function showCenter(){
 centerOpen.value=true
 if(!settingsOpen.value)nextTick(()=>document.getElementById('notification-center')?.scrollIntoView({block:'nearest'}))
}
function showAlertSettings(){
 openSettings('notifications')
}
function openFromBanner(){
 bannerOpen.value++
 snoozeKey.value=''
 showCenter()
}
onMounted(()=>window.addEventListener('hd-alert-open',openFromBanner))
onUnmounted(()=>window.removeEventListener('hd-alert-open',openFromBanner))
const routineModes=['both','bed','wake'] as const
import {deadline,reminderTitles,todayAgenda,type AgendaRow,type ScheduleItem} from './agenda'
const snoozeKey=ref('')
const pendingBlocked=computed(()=>props.pendingBusy||props.pendingState!=='ready')
function snoozeOptions(p:PendingAlert){
 const now=Date.now(),end=p.at+(p.kind==='follow'?120:15)*60000
 return [1,5,10,30,60].filter(n=>now+n*60000<=end&&new Date(now+n*60000).toDateString()===new Date(p.at).toDateString())
}
function closeSnooze(e:KeyboardEvent){
 const target=e.currentTarget as HTMLElement
 const trigger=target.closest('.alert-entry')?.querySelector<HTMLButtonElement>('[data-test=snooze-open]')
 snoozeKey.value=''
 trigger?.focus()
}
function escapeSnoozeToggle(e:KeyboardEvent,key:string){
 if(snoozeKey.value!==key)return
 e.stopPropagation();e.preventDefault()
 closeSnooze(e)
}
function toggleSnooze(key:string){
 snoozeKey.value=snoozeKey.value===key?'':key
}
async function snooze(key:string,minutes:number){
 if(pendingBlocked.value)return
 const stamp=props.readGeneration()
 if(await props.mutatePending('snooze',[key],minutes)&&alive&&stamp===props.readGeneration()&&snoozeKey.value===key)snoozeKey.value=''
}
function alertTime(at:number){return new Date(at).toLocaleString(locale.value==='zh'?'zh-CN':'en-US',{month:'numeric',day:'numeric',hour:'2-digit',minute:'2-digit'})}
import BodySources from './BodySources.vue'
import {regions,defaults,sources,type State as AtlasState,type Edit as AtlasEdit} from './body-links'
const icons={bp:HeartPulse,pulse:Activity,weight:Scale,glucose:Droplet,temp:Thermometer}
const tones={bp:'main',pulse:'blue',weight:'iris',glucose:'sea',temp:'main'}
import DailyEditor from './DailyEditor.vue'
import DailyGroups from './DailyGroups.vue'
import {dailyGroups} from './dailyGroups'
import type {DailyGroup} from './model'
import {clock,localZone,utcLabel,zoneList} from './dailyTime'
import {dailyState,newestReading,type DailyChange} from './model'
const originals=ref<Entry[]>([...props.session.entries]),changes=ref<DailyChange[]>(props.session.changes)
const state=computed(()=>dailyState(originals.value,changes.value))
const entries=computed(()=>state.value.active),removed=ref(false)
const revision=ref(0)
const review=computed(()=>dailyGroups(originals.value,changes.value))
const reviewError=ref('')
async function groupDaily(group:DailyGroup){
 if(sheetSaving.value||busy.value)return
 sheetSaving.value=true;reviewError.value=''
 const token=props.session.token
 try{
  const result=await invoke<DailyChange[]>('group_daily',{token,group})
  if(!alive||token!==props.session.token)return
  changes.value=result
  revision.value++
  notify()
 }catch(e){
  if(!alive||token!==props.session.token)return
  if(isLockedError(e)){emit('lock');return}
  reviewError.value=presentError(e).messageKey
  await reload()
 }finally{sheetSaving.value=false}
}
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
  const p=presentError(e)
  if(p.ui==='reload'){
   if(await reload())error.value=p.messageKey
  }else handleError(e)
 }finally{busy.value=false}
}
const screen=matchMedia('(max-width:959px)'),rail=matchMedia('(width < 1200px)')
const narrow=ref(screen.matches),compactWidth=ref(rail.matches),manualFold=ref<boolean|null>(null)
const fold=computed(()=>sidebarFold(compactWidth.value,manualFold.value))
const navQuery=ref('')
const navMatch=(key:string)=>fold.value||t(key).toLowerCase().includes(navQuery.value.trim().toLowerCase())
const navIcons={overview:LayoutGrid,history:NotebookText,externalHistory:FileDown,r3Inbox:Smartphone,reports:FileText,calendar:CalendarDays,sleep:Moon,routine:AlarmClock,episode:ListTree,encounter:Stethoscope,medLog:Pill,familyCabinet:Package,womenHealth:CalendarRange,lifestyle:Droplets,oralHealth:Smile,meals:Utensils,activity:Dumbbell,visit:ClipboardList}
const navigation=computed(()=>workspacePrefs.value?.navigation??defaultNavigation())
const navShown=computed(()=>visibleNavigation(navigation.value,!!props.r3Candidate,!fold.value&&!!navQuery.value.trim()).filter(navMatch))
const showAllMobile=ref(false)
const compactNav=computed(()=>visibleNavigation(navigation.value,!!props.r3Candidate,showAllMobile.value))
const navEmpty=computed(()=>!!navQuery.value.trim()&&!navShown.value.length)
function navigateBusiness(page:NavigationPage){
 if(page==='sleep')openSleep();else if(page==='routine')openRoutine();else if(page==='episode')openEpisode();else if(page==='encounter')openEncounter();else if(page==='medLog')openMedication();else if(page==='familyCabinet')openCabinet();else if(page==='activity')openActivity();else go(page)
}
const pageTitle=ref<HTMLElement>(),navToggle=ref<HTMLButtonElement>()
function toggleSidebar(){manualFold.value=!fold.value}
const sidebar=ref<HTMLElement>(),navSearch=ref<HTMLInputElement>()
function resetNavSearch(){
 navQuery.value=''
 void nextTick(()=>navSearch.value?.focus())
}
// CSS may hide the sidebar before the media query listener runs. Vue can
// also remove the focused member button during its next render.
function restoreSidebarFocus(previous:EventTarget|null){
 if(!(previous instanceof HTMLElement)||!sidebar.value?.contains(previous))return
 void nextTick(()=>{
  if(!alive||panel.value||previous.getClientRects().length)return
  if(document.activeElement===document.body||document.activeElement===previous)
   navToggle.value?.focus({preventScroll:true})
 })
}
function resized(){
 const previous=document.activeElement
 // Focus before Vue removes the name button. Detached controls may never emit focusout.
 const autoFold=rail.matches&&!compactWidth.value
 if(!panel.value&&previous instanceof HTMLElement&&sidebar.value?.contains(previous)
    &&(screen.matches||(autoFold&&previous.closest('.wide,.nav-empty')))){
  navToggle.value?.focus({preventScroll:true})
 }
 narrow.value=screen.matches
 if(compactWidth.value!==rail.matches){
  manualFold.value=manualFoldForResize(compactWidth.value,rail.matches,manualFold.value)
  compactWidth.value=rail.matches
 }
 if(!narrow.value&&panel.value==='navigation')close()
 else restoreSidebarFocus(previous)
}
screen.addEventListener('change',resized)
rail.addEventListener('change',resized)
function navigateFromMenu(action:()=>void){
 if(cabinetPublishing.value)return
 action()
 if(!panel.value)void nextTick(()=>pageTitle.value?.focus({preventScroll:true}))
}
const active=ref<Kind>(entries.value[0]?.kind||'bp'),period=ref(30)
const scenes=reactive<Record<Kind,string>>({bp:'unknown',glucose:'fasting',temp:'',weight:'',pulse:''})
for(const k of kinds)scenes[k]=entries.value.find(e=>e.kind===k)?.context??scenes[k]
const today=()=>localDate(new Date()),end=ref(today())
const rangeRows=computed(()=>Object.fromEntries(kinds.map(k=>[k,daily(entries.value,k,scenes[k],end.value,period.value)])) as Record<Kind,ReturnType<typeof daily>>)
const current=(k:Kind)=>latest(rangeRows.value[k])
const bodyWeight=computed(()=>entries.value.filter(e=>e.kind==='weight'&&e.date<=end.value).sort(newestReading)[0])
const pulseSummary=computed(()=>{
 const all=rangeRows.value.pulse.flatMap(d=>d.records)
 return {count:all.length,value:all.length?Math.round(all.reduce((n,r)=>n+Number(r.values[0]),0)/all.length):'—'}
})
const Visit=defineAsyncComponent(()=>import('./Visit.vue'))
import type {Category,Mode,Source} from './calendar'
import {sleeping,sleepWeek} from './sleep'
const SleepPage=defineAsyncComponent(()=>import('./SleepPage.vue'))
const sleepTarget=ref<string>()
const sleepFromCalendar=ref(false)
const sleeps=ref(props.session.sleeps)
const sleepDays=computed(()=>sleepWeek(sleeping(sleeps.value),end.value).filter(day=>day.count).length)
function openSleep(id?:string){
 routineSleep.value=page.value==='routine'
 sleepTarget.value=id
 sleepFromCalendar.value=page.value==='calendar'
 go('sleep')
}
import {medications,medBacklinks,type MedLink} from './medication'
const R3MemberInbox=defineAsyncComponent(()=>import('./R3MemberInbox.vue'))
const MemberExternalHistory=defineAsyncComponent(()=>import('./MemberExternalHistory.vue'))
const HouseholdCabinet=defineAsyncComponent(()=>import('./HouseholdCabinet.vue'))
const MealPage=defineAsyncComponent(()=>import('./MealPage.vue'))
function openMealLink(key:string){
 const [kind,id]=key.split(':')
 if(kind==='oral')go('oralHealth',{id,index:0})
 if(kind==='dose')openCabinetDose(id)
 if(kind==='symptom'){
  const parent=cases(episodes.value).find(c=>!c.voided&&c.points.some(p=>p.id===id&&!p.voided))
  if(parent)openEpisode(parent.id,id)
 }
}
const OralPage=defineAsyncComponent(()=>import('./OralPage.vue'))
const oralPage=ref<InstanceType<typeof OralPage>>()
const LifePage=defineAsyncComponent(()=>import('./LifePage.vue'))
const MemberRecordsPage=defineAsyncComponent(()=>import('./MemberRecordsPage.vue'))
const MedicationPage=defineAsyncComponent(()=>import('./MedicationPage.vue'))
const medEvents=ref(props.session.medications)
const medRecords=computed(()=>medications(medEvents.value))
const medTarget=ref<string>(),cabinetTarget=ref<string>()
function openCabinet(id?:string){cabinetTarget.value=id;go('familyCabinet')}
function openCabinetDose(id:string){
 if(medRecords.value.some(r=>r.id===id&&!r.voided&&r.row.kind==='medication'))openMedication(id)
}
const medNavigation=ref(0)
const medCalendar=ref(false)
function openMedication(id?:string){
 medNavigation.value++
 medTarget.value=id
 const date=medRecords.value.find(c=>c.id===id)?.row.date
 if(date&&date>end.value)end.value=date
 medCalendar.value=page.value==='calendar'
 go('medLog')
}
provide('medLinks',{index:computed(()=>medBacklinks(medRecords.value)),open:openMedication})
function inspectMed(link:MedLink){
 if(!link.active)return
 const id=link.key.split(':')[1].split('@')[0]
 if(link.kind==='encounter'){openEncounter(id);return}
 if(link.kind==='medication'){openMedication(id);return}
 if(link.date&&link.date>end.value)end.value=link.date
 openEpisode(link.parent??id,link.kind==='symptom'?id:undefined)
}
import {encounters,reverseLinks,type Relation} from './encounter'
const EncounterPage=defineAsyncComponent(()=>import('./EncounterPage.vue'))
const encounterEvents=ref(props.session.encounters)
const encounterTarget=ref<string>()
const encounterPlans=ref<InstanceType<typeof FollowUps>>()
const encounterRecords=computed(()=>encounters(encounterEvents.value))
const encountersShown=computed(()=>encounterRecords.value.filter(c=>!c.voided&&c.row.date<=end.value))
const encounterFromCalendar=ref(false)
const symptomTarget=ref<string>()
function openEncounter(id?:string){
 encounterPlans.value?.close()
 sourcePlan.value?.close()
 calendarPlans.value?.close()
 encounterTarget.value=id
 const date=encounterRecords.value.find(c=>c.id===id)?.row.date
 if(date&&date>end.value)end.value=date
 encounterFromCalendar.value=page.value==='calendar'
 go('encounter')
}
provide('encounterLinks',{index:computed(()=>reverseLinks(encounterRecords.value)),open:openEncounter})
function inspectRelation(link:Relation){
 if(!link.active)return
 const id=link.key.split(':')[1]
 if(link.kind==='plan'){encounterPlans.value?.show(id);return}
 if(link.kind==='report'){go('reports',{id,index:0});return}
 if(link.date&&link.date>end.value)end.value=link.date
 openEpisode(link.parent??id,link.kind==='symptom'?id:undefined)
}
import {cases,summary as episodeSummary} from './episode'
const EpisodePage=defineAsyncComponent(()=>import('./EpisodePage.vue'))
const episodes=ref(props.session.episodes)
const episodeTarget=ref<string>()
const episodeStats=computed(()=>episodeSummary(cases(episodes.value),end.value))
function openEpisode(id?:string,point?:string){symptomTarget.value=point;episodeTarget.value=id;go('episode')}
import {schedule} from './routine'
const RoutinePage=defineAsyncComponent(()=>import('./RoutinePage.vue'))
const routines=ref(props.session.routines)
const routineWeek=computed(()=>schedule(routines.value,sleeps.value).review(end.value>today()?today():end.value))
const routineSleep=ref(false)
const routineCalendar=ref(false)
const sourcePlan=ref<InstanceType<typeof FollowUps>>()
const doseTarget=ref('')
function updateFollow(events:typeof follows.value,synced:boolean){
 follows.value=events;notify()
 if(!synced)alertSyncFailed.value=true
}

const routineCalendarOrigin=ref<{date:string,mode:Mode,category:Category,source:Source,key:string}>(),calendarReminderFocus=ref<string>()
function returnFromRoutine(){
 const origin=routineCalendarOrigin.value
 go('calendar')
 if(origin){
  end.value=origin.date
  Object.assign(calendarFilters,{mode:origin.mode,category:origin.category,source:origin.source})
  calendarReminderFocus.value=origin.key
 }
}

const routineTarget=ref<{date:string,kind:string}>()
const headerDate=computed({
 get:()=>routineTarget.value?.date??end.value,
 set:(value:string)=>{routineTarget.value=undefined;end.value=value}
})
const locating=ref(false)
async function locateReminder(item:PendingAlert){
 if(locating.value||sheetSaving.value)return
 locating.value=true
 try{
  const target=await invoke<string>('reminder_target',{token:props.session.token,key:item.key})
  if(!alive||!(props.pending?.some(p=>p.key===item.key)||agenda.value.some(p=>p.key===item.key)))return
  if(item.kind==='follow'){
   sourcePlan.value?.show(target)
  }else if(item.kind==='medication'){
   if(openSettings('notifications'))doseTarget.value=target
  }else{
   routineTarget.value={date:target,kind:item.kind}
   centerOpen.value=false
   const origin=page.value==='calendar'?{date:end.value,...calendarFilters,key:item.key}:undefined
   openRoutine()
   routineCalendarOrigin.value=origin
  }
 }catch(e){
  if(!alive)return
  if(isLockedError(e)){emit('lock');return}
  emit('refreshAlerts')
  toast.value=t('reminderUnavailable')
  clearTimeout(timeout);timeout=window.setTimeout(()=>toast.value='',3500)
 }finally{locating.value=false}
}
function openRoutine(){
 routineCalendar.value=page.value==='calendar'
 go('routine')
}
import {activities,activityWeek} from './activity'
const ActivityPage=defineAsyncComponent(()=>import('./ActivityPage.vue'))
const activityTarget=ref<string>()
const activityFromCalendar=ref(false)
const activityEvents=ref(props.session.activities)
const sportWeek=computed(()=>activityWeek(activities(activityEvents.value),end.value))
function openActivity(id?:string){
 activityTarget.value=id
 activityFromCalendar.value=page.value==='calendar'
 go('activity')
}
const HealthCalendar=defineAsyncComponent(()=>import('./HealthCalendar.vue'))
const todayPanel=ref<InstanceType<typeof TodayAgenda>>()
let todayOrigin:{date:string,mode:Mode,category:Category,source:Source}|undefined
let activityOrigin:{cutoff:string,navigation:ActivityNavigation}|undefined
const activityResume=ref<ActivityNavigation>()
const calendarFilters=reactive<{mode:Mode,category:Category,source:Source}>({mode:'month',category:'all',source:'all'})
const labSelection=ref('')
const labRestore=ref<{id:string,index:number}>()
const calendarPlans=ref<InstanceType<typeof FollowUps>>()
const fromCalendar=ref(false)
const calendarRestore=ref<{id:string,index:number}|null>()
type Page='p4Analysis'|'p4Weather'|'overview'|'history'|'externalHistory'|'r3Inbox'|'reports'|'visit'|'calendar'|'sleep'|'activity'|'routine'|'episode'|'encounter'|'medLog'|'familyCabinet'|'womenHealth'|'lifestyle'|'oralHealth'|'meals'
const page=ref<Page>(props.devicePrefs.startPage),cabinetPublishing=ref(false)
const forecastSummary=import.meta.env.MODE==='forecast-smoke'
const weatherLauncher=ref<HTMLButtonElement>(),analysisLauncher=ref<HTMLButtonElement>(),analysisAvailable=ref(false)
const analysisTitle=computed(()=>evidenceCopy[locale.value==='zh'?'zh':'en'].title)
watch(()=>[props.p4SettingsCandidate,props.session.token,props.readGeneration()] as const,([candidate,token,stamp],_,onCleanup)=>{
 let live=true;onCleanup(()=>{live=false});analysisAvailable.value=false
 if(candidate!==true)return
 void invoke<unknown>('p4_analysis_available').then(v=>{if(live&&token===props.session.token&&stamp===props.readGeneration())analysisAvailable.value=v===true}).catch(()=>{})
},{immediate:true})
watch(analysisAvailable,allowed=>{if(!allowed&&page.value==='p4Analysis')go('overview')})
const weatherRoute=ref<{id:string,stamp:number,record?:WeatherTarget}>()
const weatherVisit=ref(0)
if(props.p4SettingsCandidate===true)provide('weatherContext',(record:WeatherTarget)=>{
 if(settingsOpen.value||busy.value||dailyDraftOpen.value)return
 weatherRoute.value={id:'',stamp:props.readGeneration(),record}
 weatherVisit.value++
 go('p4Weather')
})
function weatherHistory(id=''){
 if(props.p4SettingsCandidate!==true)return
 weatherRoute.value={id,stamp:props.readGeneration()}
 go('p4Weather')
}
function weatherRecord(record:WeatherTarget,snapshot:string){
 if(page.value!=='p4Weather'||settingsOpen.value)return
 const {id,kind,revision}=record
 if(kind==='Measurement'){
  const entry=entries.value.find(e=>e.id===id)
  if(entry&&changes.value.filter(c=>c.edit.row.id===id).length+1===revision)detail([entry])
  return
 }
 const events=kind==='Sleep'?sleeps.value:activityEvents.value
 if(events.filter(e=>e.edit.id===id).length!==revision)return
 weatherRoute.value={id:snapshot,stamp:props.readGeneration()}
 if(kind==='Sleep')openSleep(id)
 else openActivity(id)
}
watch(page,p=>{if(!['activity','sleep','p4Weather'].includes(p))weatherRoute.value=undefined})
function openWeatherWorkbench(){weatherRoute.value=undefined;if(props.p4SettingsCandidate===true)navigateFromMenu(()=>go('p4Weather'))}
watch(()=>props.p4SettingsCandidate,available=>{if(available!==true&&page.value==='p4Weather')go('overview')})
watch(page,p=>{if(p!=='routine')routineTarget.value=undefined})
const follows=ref(props.session.follows)
const reports=ref<Report[]>(props.session.reports)
const pendingRows=computed(()=>reports.value.reduce((sum,r)=>sum+pending(r),0))
const target=ref<{id:string,index:number}>()
// A report commit belongs to this member session, not to the page that initiated it.
const reportOwner={stamp:props.readGeneration(),token:props.session.token,member:props.member.id}
const reportWriting=ref(false),reportDetached=ref(false),reportWriteError=ref('')
watch(page,p=>{if(p!=='reports'&&reportWriting.value)reportDetached.value=true},{flush:'sync'})
async function writeReport(write:(token:string)=>Promise<Report>){
 const current=()=>alive&&reportOwner.stamp===props.readGeneration()&&reportOwner.token===props.session.token&&reportOwner.member===props.member.id
 if(!current()||reportWriting.value)return
 reportWriting.value=true;reportWriteError.value=''
 try{
  const result=await write(reportOwner.token)
  if(!current())return
  const i=reports.value.findIndex(old=>old.id===result.id)
  if(i<0)reports.value.unshift(result)
  else reports.value[i]=result
  return result
 }catch(e){
  if(!current())return
  if(!reportDetached.value)throw e
  if(isLockedError(e))emit('lock')
  else reportWriteError.value=presentError(e).messageKey
 }finally{
  if(current()){reportWriting.value=false;reportDetached.value=false}
 }
}
const historyFilter=ref<Kind|'all'>('all')
const visibleEntries=computed(()=>(page.value==='history'&&removed.value?state.value.removed:entries.value).filter(e=>e.date<=end.value&&(page.value==='overview'||historyFilter.value==='all'||e.kind===historyFilter.value)))
const displayEntries=computed(()=>page.value==='overview'?visibleEntries.value.slice(0,5):visibleEntries.value)
const showMap=ref(false)
const view=ref<OverviewView>('trend')
const workspacePrefs=ref<WorkspacePreferences|null>(null),prefBusy=ref(false),prefError=ref('')
let prefRevision=0,viewTouched=false
const cardLimit=Math.min(CARD_MAX,kinds.length)
const cards=ref<Kind[]>(['bp','pulse','weight','glucose']),region=ref(2)
const mapped=ref(defaults())
const atlas=ref<AtlasState>({revision:0,visible:null,mapped:{},links:{}})
const atlasBusy=ref(false),atlasError=ref('')
const atlasSources=computed(()=>sources(episodes.value,encounterRecords.value,reports.value,end.value))
function inspectAtlas(key:string){
 const [kind,id,index]=key.split(':')
 if(kind==='episode')openEpisode(id)
 if(kind==='symptom')openMealLink(key)
 if(kind==='encounter')openEncounter(id)
 if(kind==='report')openLabReport({id,index:Number(index)})
}
async function syncAtlas(edit?:AtlasEdit){
 if(atlasBusy.value)return false
 const token=props.session.token
 atlasBusy.value=true
 atlasError.value=''
 try{
  const change=edit?{operation:crypto.randomUUID().replaceAll('-',''),expected:atlas.value.revision,edit}:null
  const v=await invoke<AtlasState>('body_links',{token,change})
  if(!alive||token!==props.session.token)return false
  const firstLoad=!showMap.value&&!edit&&atlas.value.visible===null
  atlas.value=v
  showMap.value=v.visible??true
  mapped.value=defaults().map((a,i)=>v.mapped[i]??a)
  if(firstLoad&&showMap.value&&workspacePrefs.value?.view==='body'&&!viewTouched)view.value='body'
  else if(view.value==='body')chooseRegion(region.value)
  return true
 }catch(e){
  if(alive&&token===props.session.token){
   if(isLockedError(e))emit('lock')
   else atlasError.value=presentError(e).messageKey
  }
  return false
 }finally{atlasBusy.value=false}
}
onMounted(()=>syncAtlas())
watch(page,p=>{if(p==='overview'&&view.value==='body')void syncAtlas()})
async function loadWorkspacePreferences(initial=false){
 if(prefBusy.value)return false
 const stamp=props.readGeneration(),token=props.session.token
 const request=++prefRevision;prefBusy.value=true;prefError.value=''
 try{
  const fresh=decodeWorkspacePreferences(await invoke('workspace_preferences',{token,change:null}))
  if(!alive||request!==prefRevision||stamp!==props.readGeneration()||token!==props.session.token)return false
  if(!fresh){prefError.value='settingsCenterPrefUnavailable';return false}
  workspacePrefs.value=fresh
  cards.value=[...fresh.cards]
  if(!cards.value.includes(active.value))active.value=cards.value[0]
  if(initial&&!viewTouched){view.value=fresh.view==='body'&&!showMap.value?'trend':fresh.view;if(view.value==='body')align()}
  return true
 }catch(e){
  if(alive&&stamp===props.readGeneration()&&request===prefRevision){
   if(isLockedError(e))emit('lock');else prefError.value=presentError(e).messageKey
  }
  return false
 }finally{if(request===prefRevision)prefBusy.value=false}
}
async function saveWorkspacePreferences(patch:Partial<Pick<WorkspacePreferences,'view'|'cards'|'navigation'>>){
 const before=workspacePrefs.value
 if(!before||prefBusy.value)return false
 const stamp=props.readGeneration(),token=props.session.token,request=++prefRevision
 const current=()=>alive&&stamp===props.readGeneration()&&token===props.session.token&&prefRevision===request
 prefBusy.value=true;prefError.value=''
 try{
  const change={operation:crypto.randomUUID().replaceAll('-',''),expected:before.revision,view:patch.view??before.view,cards:[...(patch.cards??before.cards)],...(patch.navigation?{navigation:{order:[...patch.navigation.order],hidden:[...patch.navigation.hidden]}}:{})}
  const saved=decodeWorkspacePreferences(await invoke('workspace_preferences',{token,change}))
  if(!current())return false
  if(!saved||saved.revision!==before.revision+1||saved.view!==change.view||JSON.stringify(saved.cards)!==JSON.stringify(change.cards)||((patch.navigation||before.navigation)&&JSON.stringify(saved.navigation)!==JSON.stringify(patch.navigation??before.navigation)))throw new Error('unexpected response')
  workspacePrefs.value=saved;cards.value=[...saved.cards]
  if(!cards.value.includes(active.value))active.value=cards.value[0]
  if(patch.view){viewTouched=true;view.value=saved.view==='body'&&!showMap.value?'trend':saved.view;if(view.value==='body')align()}
  return true
 }catch(e){
  if(!current())return false
  if(isLockedError(e)){emit('lock');return false}
  try{
   const fresh=decodeWorkspacePreferences(await invoke('workspace_preferences',{token,change:null}))
   if(current()&&fresh){workspacePrefs.value=fresh;cards.value=[...fresh.cards];if(!cards.value.includes(active.value))active.value=cards.value[0]}
   else if(current())workspacePrefs.value=null
  }catch(readError){if(current()){workspacePrefs.value=null;if(isLockedError(readError))emit('lock')}}
  if(current())prefError.value='settingsCenterPrefUnconfirmed'
  return false
 }finally{if(request===prefRevision)prefBusy.value=false}
}
onMounted(()=>loadWorkspacePreferences(true))
const readings=computed(()=>mapped.value.map((ks,i)=>ks.length?current(i===region.value?active.value:ks[0]):undefined))
function align(){
 if(mapped.value[region.value].includes(active.value))return
 const n=mapped.value.findIndex(ks=>ks.includes(active.value))
 if(n>=0)region.value=n
 else chooseRegion(region.value)
}
if(view.value==='body')align()
function setView(name:OverviewView){
 viewTouched=true;view.value=name
 if(name==='body')align()
}
watch(showMap,show=>{
 if(!show&&view.value==='body'){view.value='trend'}
})
function chooseRegion(i:number){
 region.value=i
 if(mapped.value[i].length&&!mapped.value[i].includes(active.value))active.value=mapped.value[i][0]
}
function animateMain(){
 const el=document.querySelector<HTMLElement>('.hero')
 if(el&&!motionReduced())animate(el,{opacity:[.52,1]},{duration:.19})
}
watch([active,view],animateMain,{flush:'post'})
function pick(k:Kind){
 active.value=k
 if(!cards.value.includes(k))cards.value=[...cards.value.slice(0,-1),k]
 if(view.value==='body'){
  if(mapped.value.some(ks=>ks.includes(k)))align()
  else setView('trend')
 }
 scrollWorkspaceTop()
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
const externalCollection=ref<'records'|'receipts'>('records')
const timelineOpen=ref(false)
const visitRange=ref<import('./p4-timeline').ReviewRange>()
function timelineSource(source:ReturnType<typeof import('./p4-timeline').sourceOf>){
 const {id,type}=source
 if(!id||page.value!=='p4Analysis'||!timelineOpen.value||!analysisAvailable.value)return
 switch(type){
  case 'labs':if('index' in source&&source.index!==undefined)go('reports',{id,index:source.index});break
  case 'meals':case 'lifestyle':case 'oralHealth':go(type,{id,index:0});break
  case 'sleep':openSleep(id);break
  case 'activity':openActivity(id);break
  case 'medication':case 'reaction':openMedication(id);break
  case 'encounter':openEncounter(id);break
  case 'episode':openEpisode(id);break
  case 'symptom':openMealLink('symptom:'+id);break
  default:{
   const entry=entries.value.find(e=>e.id===id&&e.kind===type)
   if(entry)detail([entry])
  }
 }
}
function timelineVisit(range:import('./p4-timeline').ReviewRange){
 go('visit')
 if(page.value==='visit')visitRange.value=range
}
function go(p:Page,point?:{id:string,index:number}){
 if(cabinetPublishing.value||p==='r3Inbox'&&!props.r3Candidate||p==='p4Weather'&&props.p4SettingsCandidate!==true||p==='p4Analysis'&&!analysisAvailable.value)return
 navQuery.value='';if(sheetSaving.value)return;visitRange.value=undefined;externalCollection.value='records';todayOrigin=undefined;calendarReminderFocus.value=undefined;if(p!=='routine')routineCalendarOrigin.value=undefined;calendarRestore.value=p==='calendar'&&fromCalendar.value?(target.value??null):undefined;fromCalendar.value=p==='reports'&&page.value==='calendar';importing.value=false;target.value=point;page.value=p;historyFilter.value='all';panel.value='';scrollWorkspaceTop()
 if(p==='overview'&&activityOrigin){
  end.value=activityOrigin.cutoff
  activityResume.value=activityOrigin.navigation
  activityOrigin=undefined
  void nextTick(()=>{activityResume.value=undefined})
 }
 if(p==='overview'&&labRestore.value)restoreLabFocus()
 else if(p!=='reports')labRestore.value=undefined
}
function restoreLabFocus(){
 const point=labRestore.value
 if(!point)return
 labRestore.value=undefined
 void nextTick(()=>{
  const row=[...document.querySelectorAll<HTMLButtonElement>('.lab-point')].find(el=>el.dataset.labId===point.id&&el.dataset.labIndex===String(point.index))
  row?.scrollIntoView({block:'nearest',inline:'nearest'})
  row?.focus({preventScroll:true})
 })
}
function scrollWorkspaceTop(){
 const stage=document.querySelector<HTMLElement>('.window-stage__body')
 if(stage)stage.scrollTo(0,0)
 else window.scrollTo(0,0)
}
function openLabReport(point?:{id:string,index:number}){
 labRestore.value=point?{id:point.id,index:point.index}:undefined
 go('reports',point)
}
const panel=ref(''),busy=ref(false),error=ref(''),toast=ref(''),selected=ref<Entry[]>([]),selection=ref<Kind[]>([])
const referenceReading=ref<ReferenceReading>()
const editingDailyIds=reactive(new Set<string>())
const dailyDraftOpen=computed(()=>editingDailyIds.size>0)
function setDailyEditing(id:string,active:boolean){if(active)editingDailyIds.add(id);else editingDailyIds.delete(id)}
function activeDaily(id:string){return state.value.active.some(e=>e.id===id)}
type ReferenceSourcePoint={id:string,index:number,open?:()=>void}
const referenceSource=ref<ReferenceSourcePoint>()
const referenceTitle=computed(()=>locale.value==='zh'?'医学参考':'Medical reference')
const referenceAction=computed(()=>locale.value==='zh'?'说明与比对':'Explain and compare')
function showReference(){
 if(sheetSaving.value||busy.value)return
 referenceReading.value=undefined;referenceSource.value=undefined;open('medicalReference')
}
function compareLab(row:LabRow,source?:ReferenceSourcePoint){
 if(sheetSaving.value||busy.value)return
 referenceReading.value={metric:row.metric,value:row.value,unit:row.unit,range:row.range,flag:row.flag,date:row.date,sourceLabel:[source&&reports.value.find(r=>r.id===source.id)?.name,'PDF · P'+row.page,row.context].filter(Boolean).join(' · '),context:{aggregation:'single'}}
 referenceSource.value=source;open('medicalReference')
}
function compareTrendLab(point:LabPoint){compareLab(point,{id:point.id,index:point.index})}
function compareDaily(e:Entry){
 if(sheetSaving.value||busy.value||dailyDraftOpen.value||!activeDaily(e.id))return
 referenceReading.value={indicatorId:e.kind,metric:t(e.kind),value:e.values.join(' / '),unit:units[e.kind],date:e.date+' '+e.time,sourceLabel:[e.source||t('manual'),e.context?t(e.context):''].filter(Boolean).join(' · '),context:{aggregation:'single',...(e.kind==='glucose'&&e.context==='fasting'?{timing:'fasting'}:{})}}
 referenceSource.value=undefined;open('medicalReference')
}
function openReferenceSource(){
 const point=referenceSource.value
 if(!point)return
 if(point.open){close();point.open();return}
 referenceReading.value=undefined;referenceSource.value=undefined;openLabReport(point)
}
const quickMetric=ref<HTMLSelectElement>()
watch(quickMetric,(select,_,cleanup)=>{
 const drawer=select?.closest('.t-drawer')
 if(!select||!drawer||panel.value!=='quick')return
 // TDesign mounts the form before it marks the drawer open.
 const observer=new MutationObserver(focusWhenOpen)
 function focusWhenOpen(){
  if(!drawer?.classList.contains('t-drawer--open'))return
  observer.disconnect()
  if(panel.value==='quick')select?.focus({preventScroll:true})
 }
 observer.observe(drawer,{attributes:true,attributeFilter:['class']})
 cleanup(()=>observer.disconnect())
 focusWhenOpen()
},{flush:'post'})
function keepQuickFocus(event:KeyboardEvent){
 if(panel.value==='quick'&&event.currentTarget instanceof HTMLElement)keepModalTab(event.currentTarget,event)
}
const settingsOpen=ref(false),settingsSection=ref<SettingSectionId>('general')
const settingsCenter=ref<InstanceType<typeof SettingsCenter>>()
const doseEditing=ref(false)
let settingsOrigin:HTMLElement|null=null,settingsScroll=0,settingsEpoch=0
const resetTarget=ref<'device'|'member'|''>('')
const navDraft=ref<NavigationPreferences|null>(null)
const navDraftRows=computed(()=>navDraft.value?visibleNavigation(navDraft.value,!!props.r3Candidate,true):[])
const closePolicySelect=ref<HTMLSelectElement>()
watch([()=>props.closePolicy,()=>props.closePolicyBusy],()=>{void nextTick(()=>{if(closePolicySelect.value&&props.closePolicy)closePolicySelect.value.value=props.closePolicy})})
function editNavigation(){
 const saved=workspacePrefs.value?.navigation
 if(saved){navDraft.value=decodeNavigation(saved);void nextTick(()=>document.querySelector<HTMLElement>('[data-test=sc-nav-editor] input:not(:disabled)')?.focus({preventScroll:true}))}
}
function moveNavigation(id:NavigationPage,delta:-1|1,event:MouseEvent){
 if(!navDraft.value)return
 const opener=event.currentTarget as HTMLButtonElement
 navDraft.value=moveNavPage(navDraft.value,id,delta,!!props.r3Candidate)
 void nextTick(()=>{if(opener.isConnected&&!opener.disabled)opener.focus({preventScroll:true});else opener.parentElement?.querySelector<HTMLElement>('button:not(:disabled),input:not(:disabled)')?.focus({preventScroll:true})})
}
function cancelNavigation(){navDraft.value=null;void nextTick(()=>document.querySelector<HTMLElement>('[data-test=sc-edit-navigation]')?.focus({preventScroll:true}))}

async function saveNavigation(){
 if(!navDraft.value)return
 const draft=decodeNavigation(navDraft.value)
 if(draft&&await saveWorkspacePreferences({navigation:draft}))cancelNavigation()
}

const supportPublishing=ref(false),lastBackupAt=ref<number|null>(null),sessionBackupAt=ref<number|null>(null),backupReceiptError=ref(false)
let backupReceiptRequest=0
async function loadBackupReceipt(){
 const n=++backupReceiptRequest,stamp=props.readGeneration()
 try{
  const time=await invoke<unknown>('settings_last_backup',{token:props.session.token})
  if(!alive||stamp!==props.readGeneration()||n!==backupReceiptRequest)return
  if(time!==null&&(typeof time!=='number'||!Number.isSafeInteger(time)||time<0||time>8640000000000000))throw 'app.unexpected'
  lastBackupAt.value=time as number|null
  backupReceiptError.value=false
 }catch(e){if(alive&&stamp===props.readGeneration()&&n===backupReceiptRequest){if(isLockedError(e))emit('lock');else backupReceiptError.value=true}}
}
const p4Publishing=ref(false)
const settingsBlocked=computed(()=>p4Publishing.value||alertSaving.value||doseEditing.value||atlasBusy.value||prefBusy.value||!!resetTarget.value||!!navDraft.value||props.closePolicyBusy||supportPublishing.value)
const settingsCapabilities=computed(()=>({signedIn:true,familyReady:false,p4SettingsCandidate:props.p4SettingsCandidate===true,privateEntry:privatePreview.value||safetyCandidateEnabled.value||b2Enabled.value,r3Candidate:!!props.r3Candidate,programUpdates:!!props.programUpdates,referenceConfigured:referenceUpdate.status.value?.configured===true,referenceRollbackAvailable:referenceUpdate.status.value?.rollbackVersion!=null}))
const memberSettingRoutes=['data.memberBackup','data.memberExport','devices.receipts','reference.browse']
const controlledSettings=['weather.preferences','ai.services','privacy.p4Pause',...Object.keys(familySettingRoutes),...memberSettingRoutes,'privacy.privateCredentials','privacy.autoLock','privacy.osLock','privacy.privatePolicy','privacy.networkOverview','reference.status','reference.check','reference.install','reference.rollback','update.version','update.channel','update.lastAttempt','about.identity','data.lastBackup','data.clearCache','devices.ocrStatus','devices.ocrAccel','devices.ocrTest','about.project','about.privacy','about.terms','about.medical','about.notices','about.selfTest','about.errors','about.diagnostics','general.startPage','general.restoreWindow','general.closeBehavior','general.autoStart','appearance.navOrder','appearance.density','appearance.textScale','appearance.reducedMotion','appearance.memberView','appearance.memberCards','general.language','appearance.theme','appearance.bodyVisible','notifications.master','notifications.inAppOnly','notifications.follow','notifications.followTime','notifications.routine','notifications.routineMode','notifications.doseRules','notifications.preview','notifications.retry']
const alertControlFields={ 'notifications.master':'enabled','notifications.inAppOnly':'inAppOnly','notifications.follow':'follow','notifications.routine':'routine' } as const
const alertControlTests={ 'notifications.master':'alert-enabled','notifications.inAppOnly':'alert-private','notifications.follow':'alert-follow','notifications.routine':'alert-routine' } as const
function isAlertToggle(id:string):id is keyof typeof alertControlFields{return Object.hasOwn(alertControlFields,id)}
function saveSettingsDose(patch:Partial<AlertSettings>){return alertLoadFailed.value?Promise.resolve(false):saveAlerts(patch)}
function setLanguage(e:Event){const value=(e.target as HTMLSelectElement).value;if(value==='zh'||value==='en')locale.value=value}
function openSettings(section:SettingSectionId='general'){
 if(settingsOpen.value||panel.value||busy.value||sheetSaving.value||cabinetPublishing.value||dailyDraftOpen.value)return false
 const active=document.activeElement
 settingsOrigin=active instanceof HTMLElement?active:null
 settingsScroll=document.querySelector<HTMLElement>('.window-stage__body')?.scrollTop??0
 settingsEpoch=props.readGeneration()
 settingsSection.value=section;settingsOpen.value=true;alertError.value=''
 void loadAlerts()
 void nextTick(()=>{if(alive&&settingsOpen.value&&settingsEpoch===props.readGeneration())settingsCenter.value?.focusTitle()})
 return true
}
function closeSettings(after?:()=>void){
 if(!settingsOpen.value||settingsBlocked.value)return
 const stamp=settingsEpoch,opener=settingsOrigin,scroll=settingsScroll
 settingsOpen.value=false;settingsOrigin=null;doseTarget.value='';doseEditing.value=false;resetTarget.value=''
 void nextTick(()=>{
  if(!alive||stamp!==props.readGeneration()||settingsOpen.value)return
  const stage=document.querySelector<HTMLElement>('.window-stage__body')
  if(stage)stage.scrollTop=scroll
  if(opener?.isConnected&&opener.getClientRects().length)opener.focus({preventScroll:true})
  else document.querySelector<HTMLElement>('[data-test=chrome-more]')?.focus({preventScroll:true})
  if(!opener||document.activeElement!==opener&&document.activeElement?.getAttribute('data-test')!=='chrome-more')navToggle.value?.focus({preventScroll:true})
  after?.()
 })
}
function focusSupport(id:string){
 const panel=id.startsWith('devices.')?'sc-ocr-panel':id==='about.errors'?'sc-errors-panel':id==='about.selfTest'||id==='about.diagnostics'?'sc-diagnostics-panel':'sc-notices-panel'
 const focusIds:Record<string,string>={'devices.ocrTest':'sc-ocr-test','about.project':'sc-project-page','about.errors':'sc-error-search','about.privacy':'sc-notice-privacy','about.terms':'sc-notice-terms','about.medical':'sc-notice-medical','about.notices':'sc-notice-licenses'}
 const target=document.querySelector<HTMLElement>('[data-test="'+panel+'"]')
 const preview=id==='about.diagnostics'?target?.querySelector<HTMLElement>('[data-test=sc-diag-preview]'):null
 if(preview){preview.scrollIntoView({block:'start'});preview.focus({preventScroll:true});return}
 const focus=focusIds[id]?target?.querySelector<HTMLElement>('[data-test="'+focusIds[id]+'"]'):target?.querySelector<HTMLElement>('button,input,summary')
 if(target){target.scrollIntoView({block:'start'});focus?.focus({preventScroll:true})}
}
function settingSectionChanged(section:SettingSectionId){
 if(section==='data')void loadBackupReceipt()
 if((section==='reference'||section==='privacy')&&!referenceUpdate.busy.value)void referenceUpdate.read()
}
function setRestoreWindow(event:Event){const input=event.target as HTMLInputElement;emit('devicePreferences',{restoreWindow:input.checked});void nextTick(()=>{input.checked=props.devicePrefs.restoreWindow})}
function setDeviceSelection(field:'density'|'textScale'|'motion'|'startPage',event:Event){
 const input=event.target as HTMLSelectElement
 const value=field==='textScale'?Number(input.value):input.value
 emit('devicePreferences',{[field]:value} as Partial<DevicePreferences>)
 void nextTick(()=>{input.value=String(props.devicePrefs[field])})
}
async function chooseWorkspaceView(event:Event){
 const input=event.target as HTMLSelectElement,value=input.value
 if(['trend','body','activity'].includes(value))await saveWorkspacePreferences({view:value as OverviewView})
 if(workspacePrefs.value)input.value=workspacePrefs.value.view
}
async function confirmPreferenceReset(){
 const target=resetTarget.value;resetTarget.value=''
 if(target==='device')emit('devicePreferences',{...deviceDefaults,restoreWindow:props.devicePrefs.restoreWindow})
 if(target==='member')await saveWorkspacePreferences({view:workspaceDefaults.view,cards:[...workspaceDefaults.cards]})
}
function routeSetting(id:string){
 if(settingsBlocked.value||!settingsOpen.value)return
 const destination=familyDestination(id,!!props.r3Candidate)
 if(destination){closeSettings(()=>emit('family',destination));return}
 if(id==='data.memberBackup')closeSettings(()=>open('backup'))
 else if(id==='data.memberExport')closeSettings(()=>go('visit'))
 else if(id==='devices.receipts')closeSettings(()=>{go('externalHistory');externalCollection.value='receipts'})
 else if(id==='reference.browse')closeSettings(showReference)
 else if(id==='appearance.memberCards'&&workspacePrefs.value)closeSettings(()=>open('custom'))
}
function openPrivateFromSettings(target:'privateSpace'|'safetyCandidate'|'b2Candidate'){
 if(settingsBlocked.value||!settingsOpen.value)return
 const allowed=target==='privateSpace'?privatePreview.value:target==='safetyCandidate'?safetyCandidateEnabled.value:b2Enabled.value
 if(allowed)closeSettings(()=>open(target))
}
function settingsEscape(e:KeyboardEvent){
 if(e.defaultPrevented)return
 if(navDraft.value&&!prefBusy.value){cancelNavigation();e.preventDefault();e.stopPropagation();return}
 if(resetTarget.value){resetTarget.value='';e.preventDefault();e.stopPropagation();return}
 e.preventDefault();e.stopPropagation();closeSettings()
}

const secret=ref(''),again=ref(''),file=ref('')
let origin:HTMLElement|null=null,alive=true,timeout=0
const draft=reactive({zone:localZone(),offset:undefined as number|undefined,kind:'bp' as Kind,first:'',second:'',date:'',time:'',note:'',context:''})
function clearInput(){draft.first='';draft.second='';draft.note='';secret.value='';again.value=''}
function open(name:string){
 if(settingsOpen.value||sheetSaving.value||cabinetPublishing.value)return
 if(!panel.value)origin=document.activeElement as HTMLElement
 clearInput();error.value='';file.value=''
 if(name==='navigation')showAllMobile.value=false
 if(name==='custom')selection.value=(workspacePrefs.value?.cards??cards.value).slice()
 if(name==='edit')selection.value=mapped.value[region.value].slice()
 if(name==='quick'){
 draft.zone=localZone();draft.offset=undefined;draft.kind=active.value;draft.date=end.value;draft.time=new Date().toTimeString().slice(0,5)
 draft.context=scenes[active.value]
 }
 panel.value=name
}
function openWindowAction(action:'reference'|'backup'|'preferences'){
 if(settingsOpen.value||panel.value||busy.value||sheetSaving.value||cabinetPublishing.value||dailyDraftOpen.value)return
 if(action==='reference')showReference()
 else if(action==='backup')open('backup')
 else openSettings()
}
defineExpose({openWindowAction})
function close(){
 if(busy.value||prefBusy.value)return
 doseTarget.value=''
 panel.value='';error.value='';selected.value=[];editingDailyIds.clear();referenceReading.value=undefined;referenceSource.value=undefined;clearInput()
 const button=origin
 void nextTick(()=>{
  if(panel.value)return
  if(button?.isConnected&&button.getClientRects().length)button.focus({preventScroll:true})
  if(!button||document.activeElement!==button)navToggle.value?.focus({preventScroll:true})
 })
}
function handleError(e:unknown){
 if(!alive)return
 if(isLockedError(e))emit('lock')
 else error.value=presentError(e).messageKey
}
// Reload the active member after a stale write so the dialog shows the latest version.
async function reload(){
 try{
  const fresh=await invoke<Session>('refresh_session',{token:props.session.token})
  if(!alive)return false
  originals.value=[...fresh.entries];changes.value=fresh.changes;reports.value=fresh.reports;follows.value=fresh.follows;sleeps.value=fresh.sleeps;activityEvents.value=fresh.activities;routines.value=fresh.routines;episodes.value=fresh.episodes;encounterEvents.value=fresh.encounters;medEvents.value=fresh.medications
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
async function customize(){
 if(panel.value==='custom'){
 if(selection.value.length<CARD_MIN||selection.value.length>CARD_MAX)return
 const checked=parseCardCache(selection.value,kinds)
 if(!checked)return
 if(!await saveWorkspacePreferences({cards:checked.slice() as Kind[]})||panel.value!=='custom')return
 }else{
 if(!await syncAtlas({action:'map',region:region.value,metrics:selection.value.slice()})||panel.value!=='edit')return
 }
 close()
}
const quickOffsets=computed(()=>clock(draft.zone)(draft.date,draft.time))
watch(()=>[draft.date,draft.time,draft.zone],()=>{draft.offset=undefined})
async function save(){
 if(busy.value)return
 const values=draft.kind==='bp'?[draft.first.trim(),draft.second.trim()]:[draft.first.trim()]
 if(!values.every(validNumber)||!draft.date||!draft.time){error.value=presentError('input.invalid').messageKey;return}
 busy.value=true;error.value=''
 try{
 const offsets=quickOffsets.value
 const offset=offsets.length===1?offsets[0]:draft.offset
 if(offset===undefined||!offsets.includes(offset)){
  error.value=offsets.length?'d3Offset':'badDate';return
 }
 const r:Entry={id:crypto.randomUUID().replaceAll('-',''),kind:draft.kind,date:draft.date,time:draft.time,values,context:draft.context,note:draft.note,offset,zone:draft.zone}
 await invoke('add',{token:props.session.token,entry:r})
 if(!alive)return
 originals.value.unshift(r);scenes[r.kind]=r.context;activityOrigin=undefined;end.value=r.date;importing.value=false;page.value='overview';pick(r.kind)
 busy.value=false;close();notify()
 }catch(e){handleError(e instanceof Error?'input.invalid':e)}
 finally{busy.value=false}
}
async function backup(){
 if(busy.value)return
 if(secret.value!==again.value){error.value='mismatch';return}
 busy.value=true;error.value=''
 try{const id=await invoke<string>('backup',{token:props.session.token,pass:secret.value});if(alive){file.value=id+'.hdb';sessionBackupAt.value=Date.now();void loadBackupReceipt()}}
 catch(e){handleError(e)}finally{secret.value='';again.value='';busy.value=false}
}
const folder=()=>invoke('backup_folder',{token:props.session.token}).catch(handleError)
const dateFormat=computed(()=>locale.value==='zh'?'YYYY年M月D日':'MM/DD/YYYY')
const summary=(r?:Entry)=>r?[r.date,r.time,r.context?t(r.context):'',r.source?.split(' · ')[0]||t('manual')].filter(Boolean).join(' · '):t('empty')
const doseLabels=ref<Record<string,string>>({})
const pendingDoses=computed(()=>props.pending?.filter(p=>p.kind==='medication').map(p=>p.key).join(',')??'')
watch([pendingDoses,()=>alertSettings.value?.version],async ([keys],_,cleanup)=>{
 let active=true
 cleanup(()=>active=false)
 doseLabels.value={}
 if(!keys||!alertSettings.value?.medication)return
 try{
  const labels=await invoke<Record<string,string>>('dose_labels',{token:props.session.token})
  if(active)doseLabels.value=labels
 }catch{ /* Never fall back to a name from another session. */ }
},{immediate:true})
const agenda=ref<AgendaRow[]>([])
const agendaError=ref(false),agendaPaused=ref(false),agendaLoaded=ref(false)
const hasAlertCategory=computed(()=>!!alertSettings.value?.enabled&&!!(alertSettings.value.follow||alertSettings.value.medication||alertSettings.value.routine))
const todayRows=computed(()=>todayAgenda(agenda.value,Date.now()))
function openActivityDrilldown(destination:ActivityDrilldown,navigation:ActivityNavigation){
 if(sheetSaving.value)return
 const cutoff=end.value
 activityOrigin={cutoff,navigation}
 end.value=activityDrilldownDate(destination,navigation,cutoff)
 if(destination==='activity')openActivity()
 else if(destination==='sleep')openSleep()
 else go('calendar')
}
function calendarOverview(){
 // Unlike Back, this action makes the calendar day the overview cutoff.
 if(sheetSaving.value)return
 activityOrigin=undefined
 go('overview')
}
const todayAgendaState=computed(()=>{
 if(agendaError.value||agendaPaused.value||alertSyncFailed.value||alertLoadFailed.value)return 'unavailable'
 if(!alertSettings.value)return 'loading'
 if(!hasAlertCategory.value)return 'disabled'
 return agendaLoaded.value?'ready':'loading'
})
function backToOverview(){
 if(cabinetPublishing.value)return
 const fromWeather=page.value==='p4Weather',fromAnalysis=page.value==='p4Analysis',origin=page.value==='calendar'?todayOrigin:undefined
 go('overview')
 if(fromAnalysis)void nextTick(()=>analysisLauncher.value?.focus({preventScroll:true}))
 if(fromWeather)void nextTick(()=>weatherLauncher.value?.focus({preventScroll:true}))
 if(!origin)return
 const {date,...filters}=origin
 end.value=date
 Object.assign(calendarFilters,filters)
 void nextTick(()=>todayPanel.value?.focusCalendar())
}
function todayCalendar(){
 const origin={date:end.value,...calendarFilters}
 const next=todayAgendaState.value==='ready'?todayRows.value[0]:undefined
 end.value=today()
 calendarFilters.mode='day';calendarFilters.category='all'
 calendarFilters.source=todayAgendaState.value==='ready'?'reminder':'all'
 go('calendar')
 todayOrigin=origin
 calendarRestore.value=null
 if(next)calendarReminderFocus.value=next.key
}
function retryTodayAgenda(){
 if(alertSyncFailed.value||agendaPaused.value)void retryAlertSync()
 else if(alertLoadFailed.value)void loadAlerts()
 else void loadAgenda()
}
provide('agenda',agenda)
let agendaRequest=0,agendaTimer=0,agendaFailures=0
async function loadAgenda(){
 const request=++agendaRequest
 clearTimeout(agendaTimer)
 agendaError.value=false
 if(!hasAlertCategory.value){agenda.value=[];agendaLoaded.value=false;agendaPaused.value=false;return}
 try{
  const rows=await invoke<ScheduleItem[]>('reminder_agenda',{token:props.session.token})
  if(!alive||request!==agendaRequest)return
   agendaFailures=0;agendaLoaded.value=true;agendaPaused.value=false
  const meds=new Map((alertSettings.value?.rules??[]).map(r=>[r.id,r.name]))
  const reasons=new Map(follows.value.filter(e=>e.edit.action==='create').map(e=>[e.edit.plan,e.edit.reason]))
  const routine=schedule(routines.value,[])
  const now=Date.now()
  agenda.value=rows.filter(r=>deadline(r)>now).map(row=>({
   ...row,label:(row.kind==='follow'?reasons.get(row.source):row.kind==='medication'?meds.get(row.source):'')??'',
   planDate:row.kind==='bed'||row.kind==='wake'?routine.day(row.source).plan?.date:undefined
  }))
  alertSyncFailed.value=false
  const midnight=new Date(now)
  midnight.setHours(24,0,0,0)
  const next=agenda.value[0]
  const refresh=next?Math.min(midnight.getTime(),deadline(next)):midnight.getTime()
  agendaTimer=window.setTimeout(loadAgenda,Math.max(100,refresh-now+50))
 }catch(e){
   if(alive&&request===agendaRequest){
    agenda.value=[];agendaPaused.value=isErrorCode(e,'alert.paused');agendaError.value=!agendaPaused.value
    if(!agendaPaused.value)agendaTimer=window.setTimeout(loadAgenda,Math.min(60000,5000*2**Math.min(agendaFailures++,4)))
   }
 }
}
watch([()=>alertSettings.value?.version,follows,routines,()=>props.pending?.map(p=>p.key+':'+p.until).join(',')],loadAgenda)
watch(centerOpen,visible=>{if(visible)void loadAgenda()})
onMounted(()=>window.addEventListener('hd-agenda-refresh',loadAgenda))
onUnmounted(()=>{
 clearTimeout(agendaTimer)
 window.removeEventListener('hd-agenda-refresh',loadAgenda)
})
let refreshDay=localDate(new Date())
const reminderRefresh=window.setInterval(async()=>{
 const day=localDate(new Date())
 if(day===refreshDay||!alertSettings.value?.enabled||(!alertSettings.value.medication&&!alertSettings.value.routine))return
 try{await invoke('sync_alerts',{token:props.session.token});refreshDay=day;void loadAgenda()}catch{ /* Retry on next tick. */ }
},60000)
onUnmounted(()=>clearInterval(reminderRefresh))
onMounted(()=>{void loadAlerts()})
onUnmounted(()=>{++alertReadRequest;++prefRevision;screen.removeEventListener('change',resized);rail.removeEventListener('change',resized);alive=false;clearTimeout(timeout);clearInput();originals.value=[];changes.value=[];selected.value=[]})
watch([page,settingsOpen,panel],()=>{if(page.value!=='p4Analysis'||settingsOpen.value||(panel.value&&panel.value!=='detail'))timelineOpen.value=false},{flush:'sync'})
</script>
<template>
<div id="app" v-show="!settingsOpen" :inert="settingsOpen" :class="{fold}">
 <aside ref="sidebar" @focusout="restoreSidebarFocus($event.target)">
 <button v-if="!narrow&&!fold" data-test="family" :disabled="cabinetPublishing" class="side-name wide" :title="t('switchMember')+' · '+memberDisplayName(member)" @click="emit('family')"><span class="member-text">{{memberDisplayName(member)}}</span><ChevronRight/></button>
 <label class="wide nav-search"><Search/><input ref="navSearch" v-model="navQuery" type="search" :aria-label="t('v2Search')" :placeholder="t('v2Search')" @keydown.esc="navQuery=''"></label>
 <nav class="nav" :aria-label="t('navigation')">
 <button v-for="key in navShown" :key="key" :disabled="cabinetPublishing" :data-test="key" :class="{active:page===key}" :title="t(key)" :aria-label="t(key)" :aria-current="page===key?'page':undefined" @click="navigateBusiness(key)"><component :is="navIcons[key]"/><span class="wide">{{t(key)}}</span></button>
 <div v-if="navEmpty" class="nav-empty"><p class="small" role="status">{{locale==='zh'?'没有匹配功能':'No matching pages'}}</p><button :disabled="cabinetPublishing" type="button" class="link" @click="resetNavSearch">{{locale==='zh'?'清除搜索':'Clear search'}}</button></div>
 </nav>
 <div class="nav-space"/>
 <div class="who"><div class="wide"><b>{{t('recordFor')}}</b><small class="member-text" :title="memberDisplayName(member)">{{memberDisplayName(member)}}</small></div></div>
 </aside>
 <main>
 <header class="spread wrap">
 <div class="heading"><button ref="navToggle" class="ico" data-test="workspace-nav-toggle" :disabled="cabinetPublishing" :title="t('switchNav')" :aria-label="t('switchNav')" :aria-haspopup="narrow?'dialog':undefined" :aria-expanded="narrow?panel==='navigation':!fold" @click="narrow?open('navigation'):toggleSidebar()"><Menu v-if="narrow"/><PanelLeft v-else/></button>
 <h1 ref="pageTitle" tabindex="-1">{{page==='p4Analysis'?analysisTitle:t(page==='p4Weather'?'settingsCenterSection_weather':page)}}</h1>
 <div v-if="page!=='reports'&&page!=='externalHistory'&&page!=='r3Inbox'&&page!=='visit'&&page!=='familyCabinet'&&page!=='p4Weather'&&page!=='p4Analysis'" class="date"><DatePicker :key="locale" v-model="headerDate" value-type="YYYY-MM-DD" :format="dateFormat" :clearable="false" :allow-input="false"/><button v-if="headerDate!==today()" class="link" @click="headerDate=today()">{{t('today')}}</button></div></div>
 <div class="segment views" v-if="page==='overview'"><button :class="{on:view==='trend'}" :aria-pressed="view==='trend'" @click="setView('trend')"><ChartSpline/>{{t('trend')}}</button><button v-if="showMap" data-test="body-view" :class="{on:view==='body'}" :aria-pressed="view==='body'" @click="setView('body')"><PersonStanding/>{{t('body')}}</button><button data-test="activity-view" :class="{on:view==='activity'}" :aria-pressed="view==='activity'" @click="setView('activity')"><Activity/>{{t('activityOverview')}}</button></div>
 <div class="tools"><button class="outline" v-if="fromCalendar" data-test="cal-return" :disabled="cabinetPublishing" @click="go('calendar')"><ArrowLeft/>{{t('calendar')}}</button><button class="outline" v-else-if="page!=='overview'" data-test="back-overview" :disabled="cabinetPublishing" @click="backToOverview"><ArrowLeft/>{{t('back')}}</button>
 <button ref="bell" class="ico inbox-bell" data-test="center-toggle" :aria-expanded="centerOpen" :title="t('notificationCenter')" :aria-label="t('notificationCenter')+(pendingState==='ready'?' · '+readyCount:'')" @click="centerOpen?closeCenter():showCenter()"><Bell/><span v-if="visibleReadyCount">{{visibleReadyCount}}</span></button>
 <button v-if="narrow||fold" :disabled="cabinetPublishing" class="member-switch" data-test="family" :title="t('switchMember')+' · '+memberDisplayName(member)" @click="emit('family')"><UsersRound/><span class="member-text">{{memberDisplayName(member)}}</span></button>
 <button v-if="page!=='reports'&&page!=='externalHistory'&&page!=='r3Inbox'&&page!=='visit'&&page!=='sleep'&&page!=='activity'&&page!=='routine'&&page!=='episode'&&page!=='encounter'&&page!=='medLog'&&page!=='familyCabinet'&&page!=='womenHealth'&&page!=='lifestyle'&&page!=='oralHealth'&&page!=='meals'&&page!=='p4Weather'&&page!=='p4Analysis'" class="primary" data-test="quick" @click="open('quick')"><Plus/>{{t('quick')}}</button></div>
 </header>
  <button v-if="weatherRoute?.id&&weatherRoute.stamp===readGeneration()&&(page==='sleep'||page==='activity')" type="button" class="outline" @click="weatherHistory(weatherRoute.id)">{{historyWords[locale==='zh'?'zh':'en'].history}}</button>
 <div v-if="page==='overview'&&p4SettingsCandidate===true" class="p4-launch" data-test="p4-workbench-config"><small v-if="!forecastSummary">{{locale==='zh'?'联网扩展':'Connected extensions'}}</small>
  <button ref="weatherLauncher" class="outline" :class="{'forecast-launch':forecastSummary}" type="button" data-test="p4-weather-launch" @click="openWeatherWorkbench">
   <span>{{t('settingsCenterSection_weather')}}</span>
   <P4WeatherWorkbench v-if="forecastSummary&&!settingsOpen" compact :key="session.token" :visible="true" :token="session.token" :read-generation="readGeneration" @lock="emit('lock')"/>
  </button><button v-if="analysisAvailable" ref="analysisLauncher" type="button" class="outline" data-test="p4-analysis-launch" @click="navigateFromMenu(()=>go('p4Analysis'))">{{analysisTitle}}</button><button class="outline" type="button" data-test="p4-open-weather" @click="openSettings('weather')">{{t('p4HomeWeather')}}</button><button class="outline" type="button" data-test="p4-open-services" @click="openSettings('ai')">{{t('p4HomeAi')}}</button></div>
 <FollowUps ref="sourcePlan" @created="oralPage?.attachPlan($event)" drawer-only :events="follows" :entries="entries" :changes="changes" :reports="reports" :token="session.token" :member="memberDisplayName(member)" :refresh="refreshSession" @update="updateFollow" @daily="detail([$event])" @report="go('reports',$event)" @lock="emit('lock')"/>
 <NotificationCenter v-if="centerOpen" :banner-open="bannerOpen" :agenda="agenda" :agenda-error="agendaError||agendaPaused" @retry-agenda="retryTodayAgenda" @locate="locateReminder" :items="props.pending??[]" :private-mode="!!alertSettings?.inAppOnly" :pending-state="pendingState" :pending-loaded="pendingLoaded" :action-blocked="pendingBlocked" :action-error="pendingActionError" :acknowledge-batch="keys=>mutatePending('batch',keys)" @refresh="emit('refreshAlerts')" @settings="showAlertSettings" @close="closeCenter" v-slot="{item:p}">
 <button :id="'item-'+p.key" class="pending-review" data-test="alert-source" :data-kind="p.kind" :aria-busy="locating" @click="locateReminder(p)"><span class="event-icon"><Pill v-if="p.kind==='medication'"/><AlarmClock v-else/></span><span class="event-name">{{t(reminderTitles[p.kind])}}<template v-if="doseLabels[p.key]"> · {{doseLabels[p.key]}}</template></span><span class="count">{{p.until?t('snoozeUntil',{time:alertTime(p.until)}):alertTime(p.at)}}</span><span class="ack">{{t('openReminder')}}</span><ChevronRight/></button>
 <button class="link" :data-test="p.until?'snoozed-alert':'pending-alert'" :data-kind="p.kind" :disabled="pendingBlocked" @click="mutatePending('one',[p.key])">{{t(p.until?'dismissSnooze':'pendingAck')}}</button>
 <button v-if="!p.until&&!p.snoozeBlocked" class="link" data-test="snooze-open" :aria-expanded="snoozeKey===p.key" :disabled="pendingBlocked" @click="toggleSnooze(p.key)" @keydown.esc="escapeSnoozeToggle($event,p.key)">{{t('snooze')}}</button>
 <div v-if="!p.until&&!p.snoozeBlocked&&snoozeKey===p.key" class="snooze-options" @keydown.esc.stop.prevent="closeSnooze">
 <p class="small">{{t('snoozeHint')}}</p>
 <button v-for="n in snoozeOptions(p)" :key="n" class="link" :disabled="pendingBlocked" :data-test="'snooze-'+n" @click="snooze(p.key,n)">{{t('snoozeFor',{n})}}</button>
 <span v-if="!snoozeOptions(p).length" role="status">{{t(errorMessageKey('alert.snoozeOutsideWindow'))}}</span>
 </div>
 </NotificationCenter>

<template v-if="page==='overview'">
 <ActivityOverview v-if="view==='activity'" :date="end" :resume="activityResume" :events="activityEvents" :sleeps="sleeps" :name="memberDisplayName(member)" :role="member.role" :weight="bodyWeight?.values[0]" @family="emit('family')" @drilldown="openActivityDrilldown">
  <TodayAgenda ref="todayPanel" :rows="todayRows" :pending-count="visibleReadyCount" :state="todayAgendaState" @calendar="todayCalendar" @inbox="openFromBanner" @locate="locateReminder" @retry="retryTodayAgenda"/>
 </ActivityOverview>
 <section v-else :class="{'map-grid':view==='body','trend-grid':view==='trend'}">
 <BodyMap v-if="view==='body'" :region="region" :readings="readings" :dark="dark" :weight="bodyWeight" :token="session.token" @lock="emit('lock')" @weight="pick('weight')" @select="chooseRegion"/>
 <div :class="{'card map-side':view==='body'}">
 <template v-if="view==='body'">
 <div class="body-stats">
 <button @click="pick('weight')">{{t('weight')}}<strong>{{bodyWeight?.values[0]??'—'}} kg</strong><small>{{bodyWeight?.date}}</small></button>
 <button @click="pick('pulse')">{{t('bodyMean')}}<strong>{{pulseSummary.value}} bpm</strong><small>{{t('bodySample',{n:period,count:pulseSummary.count})}}</small></button>
 <button @click="pick('temp')">{{t('temp')}}<strong>{{current('temp')?.values[0]??'—'}} °C</strong><small>{{current('temp')?.date}}</small></button>
 </div>
 <div class="zones" style="display:flex;flex-wrap:wrap"><button :data-test="'atlas-zone-'+i" v-for="(z,i) in regions" :key="z" :class="{on:region===i}" :aria-pressed="region===i" @click="chooseRegion(i)">{{t(z)}}</button></div>
 <div class="spread region-title"><h2>{{t(regions[region])}}</h2><button class="link" @click="open('edit')"><SlidersHorizontal/>{{t('edit')}}</button></div>
 <div class="map-metrics row wrap" v-if="mapped[region].length>1"><button v-for="k in mapped[region]" :key="k" :class="{on:active===k}" :aria-pressed="active===k" @click="pick(k)">{{t(k)}}</button></div>
 </template>
 <div class="stack" v-if="view==='body'&&!mapped[region].length">
  <p>{{t('atlasNoMetrics')}}</p>
  <div class="segment"><button v-for="n in [7,30,90]" :key="n" :class="{on:period===n}" :aria-pressed="period===n" @click="period=n">{{n}} {{t('days')}}</button></div>
 </div>
 <Trend v-else :rows="rangeRows[active]" :kind="active" :period="period" :scene="scenes[active]" :dark="dark" @quick="open('quick')" @detail="detail" @scene="scenes[active]=$event" @period="period=$event"/>
 <div class="map-actions spread" v-if="view==='body'&&mapped[region].length"><button class="outline" :disabled="!current(active)" @click="detail([current(active)!])">{{t('original')}}</button><button class="link" @click="setView('trend')">{{t('openTrend')}}<ChevronRight/></button></div>
 </div>
 <div v-if="view==='trend'" class="card today-card"> <TodayAgenda ref="todayPanel" :rows="todayRows" :pending-count="visibleReadyCount" :state="todayAgendaState" @calendar="todayCalendar" @inbox="openFromBanner" @locate="locateReminder" @retry="retryTodayAgenda"/>
 <button class="pending-review" @click="openSleep()"><Moon/>{{t('sleepWeek')}}<span class="count neutral-count">{{sleepDays}} / 7</span><ChevronRight/></button>
 <button class="pending-review" :data-test="sportWeek.total?'activity-overview':undefined" @click="openActivity()"><Dumbbell/>{{t('activityWeek')}}<span class="count neutral-count">{{t('sportSummary',{n:sportWeek.count,m:sportWeek.total})}}</span><ChevronRight/></button>
 <button class="pending-review" @click="go('reports')"><FileText/>{{t('reports')}}<span class="count" :class="{'neutral-count':!pendingRows}">{{pendingRows}} {{t('labPending')}}</span><ChevronRight/></button>
 </div></section>
 <button v-if="atlasError" @click="syncAtlas()">{{t(atlasError)}} · {{t('atlasReload')}}</button>
 <BodySources v-if="view==='body'" :key="region" :title="t(regions[region])" :region="region" :items="atlasSources" :links="atlas.links[region]??{}" :busy="atlasBusy" :end="end" :period="period" @edit="syncAtlas" @open="inspectAtlas"/>
 <div v-if="view==='trend'" class="card metric-panel">
 <div class="section-line spread"><h2>{{t('metrics')}}</h2><button @click="open('custom')"><SlidersHorizontal/>{{t('custom')}}</button></div>
 <section class="metrics" :class="{more:cards.length>4}" :style="{'--cols':cards.length}">
 <button class="card metric" v-for="k in cards" :key="k" :aria-pressed="active===k" :style="{'--accent':'var(--'+tones[k]+')'}" @click="pick(k)">
 <div class="metric-top"><span class="row"><span class="tile"><component :is="icons[k]"/></span>{{t(k)}}</span><Spark :rows="rangeRows[k]"/></div>
 <div class="num">{{current(k)?.values.join(' / ')||'—'}}<span class="unit" v-if="current(k)">{{units[k]}}</span></div>
 <small>{{summary(current(k))}}</small>
 </button></section></div>
 <div class="card today-card" v-if="view==='body'"> <TodayAgenda ref="todayPanel" :rows="todayRows" :pending-count="visibleReadyCount" :state="todayAgendaState" @calendar="todayCalendar" @inbox="openFromBanner" @locate="locateReminder" @retry="retryTodayAgenda"/></div>
 </template>
 <p v-if="page==='reports'&&reportWriteError" role="alert">{{t(reportWriteError)}}</p>
 <Reports v-if="page==='reports'&&!reportDetached" :reports="reports" :target="target" :token="session.token" :profile="memberDisplayName(member)" :refresh="refreshSession" :write="writeReport" @reference="compareLab" @lock="emit('lock')"/>
 <p v-else-if="page==='reports'" role="status">{{t('waiting')}}</p>
 <template v-if="page==='calendar'">
 <HealthCalendar @meal="go('meals',{id:$event,index:0})" @oral="go('oralHealth',{id:$event,index:0})" :token="session.token" @life="go('lifestyle',{id:$event,index:0})" @lock="emit('lock')" :restore-reminder="calendarReminderFocus" :scheduled="agenda" :schedule-error="agendaError||agendaPaused" @retry-agenda="retryTodayAgenda" @locate="locateReminder" :restore-focus="calendarRestore" :date="end" :filters="calendarFilters" :entries="originals" :changes="changes" :reports="reports" :events="follows" :medications="medEvents" @medication="openMedication($event)" :encounters="encounterEvents" @encounter="openEncounter($event)" :episodes="episodes" @episode="openEpisode($event)" :routines="routines" @routine="openRoutine()" :activities="activityEvents" @activity="openActivity($event)" :sleeps="sleeps" @sleep="openSleep($event)" @select="end=$event" @reset="calendarFilters.category='all';calendarFilters.source='all'" @overview="calendarOverview" @daily="detail([$event])" @report="go('reports',$event)" @plan="calendarPlans?.show($event)"/>
 <FollowUps ref="calendarPlans" drawer-only :events="follows" :entries="entries" :changes="changes" :reports="reports" :token="session.token" :member="memberDisplayName(member)" :refresh="refreshSession" @update="updateFollow" @daily="detail([$event])" @report="go('reports',$event)" @lock="emit('lock')"/>
 </template>
 <MemberExternalHistory :r3-candidate="r3Candidate" v-else-if="page==='externalHistory'" :key="session.token+':'+externalCollection" :initial-collection="externalCollection" :token="session.token" :member="memberDisplayName(member)" :read-generation="props.readGeneration" @lock="emit('lock')"/>
 <R3MemberInbox v-else-if="page==='r3Inbox'&&r3Candidate" :key="session.token" :token="session.token" :member="memberDisplayName(member)" :read-generation="props.readGeneration" @lock="emit('lock')"/>
 <HouseholdCabinet v-else-if="page==='familyCabinet'" @publishing="cabinetPublishing=$event" :member-scope="true" :target-lot="cabinetTarget" @open-dose="openCabinetDose" :key="session.token" :token="session.token" :read-generation="props.readGeneration" @lock="emit('lock')"/>
 <MealPage v-else-if="page==='meals'" :key="session.token" :member="memberDisplayName(member)" :token="session.token" :target="target?.id" @lock="emit('lock')" @inspect="openMealLink"/>
 <OralPage v-else-if="page==='oralHealth'" ref="oralPage" :key="session.token" :member="memberDisplayName(member)" :token="session.token" :target="target?.id" :follows="follows" @lock="emit('lock')" @visit="openEncounter" @plan="id=>sourcePlan?.show(id,id?'':'create')"/>
 <LifePage v-else-if="page==='lifestyle'" :key="session.token" :member="memberDisplayName(member)" :token="session.token" :target="target?.id" @lock="emit('lock')"/>
 <MemberRecordsPage v-else-if="page==='womenHealth'" :key="session.token" :member="memberDisplayName(member)" :token="session.token" @lock="emit('lock')"/>
 <MedicationPage v-else-if="page==='medLog'" :read-generation="props.readGeneration" @cabinet="openCabinet" :key="medNavigation" :events="medEvents" :date="end" :member="memberDisplayName(member)" :token="session.token" :refresh="refreshSession" :target="medTarget" :episodes="episodes" :visits="encounterEvents" :from-calendar="medCalendar" @calendar="go('calendar')" @advance="end=$event" @update="medEvents=$event;notify()" @inspect="inspectMed" @lock="emit('lock')"/>
 <template v-else-if="page==='encounter'">
 <EncounterPage :key="encounterTarget" :events="encounterEvents" :date="end" :member="memberDisplayName(member)" :token="session.token" :refresh="refreshSession" :target="encounterTarget" :episodes="episodes" :reports="reports" :follows="follows" :from-calendar="encounterFromCalendar" @calendar="go('calendar')" @advance="end=$event" @update="encounterEvents=$event;notify()" @inspect="inspectRelation" @lock="emit('lock')"/>
 <FollowUps ref="encounterPlans" drawer-only :events="follows" :entries="entries" :changes="changes" :reports="reports" :token="session.token" :member="memberDisplayName(member)" :refresh="refreshSession" @update="updateFollow" @daily="detail([$event])" @report="go('reports',$event)" @lock="emit('lock')"/>
 </template>
 <EpisodePage :point="symptomTarget" v-else-if="page==='episode'" :events="episodes" :date="end" :member="memberDisplayName(member)" :token="session.token" :refresh="refreshSession" :target="episodeTarget" @calendar="go('calendar')" @advance="end=$event" @update="episodes=$event;notify()" @lock="emit('lock')"/>
 <RoutinePage v-else-if="page==='routine'" :events="routines" :sleeps="sleeps" :date="headerDate" :alert-kind="routineTarget?.kind" :member="memberDisplayName(member)" :token="session.token" :refresh="refreshSession" :from-calendar="routineCalendar" @calendar="returnFromRoutine" @sleep="(date,id)=>{end=date;openSleep(id)}" @effective="headerDate=$event" @update="routines=$event;notify()" @lock="emit('lock')"/>
 <SleepPage :new-night="routineSleep&&!sleepTarget" @routine="openRoutine()" v-else-if="page==='sleep'" :events="sleeps" :date="end" :token="session.token" :member="memberDisplayName(member)" :target="sleepTarget" :from-calendar="sleepFromCalendar" :refresh="refreshSession" @calendar="go('calendar')" @update="sleeps=$event;notify()" @lock="emit('lock')"/>
 <ActivityPage v-else-if="page==='activity'" :events="activityEvents" :date="end" :token="session.token" :member="memberDisplayName(member)" :target="activityTarget" :from-calendar="activityFromCalendar" :refresh="refreshSession" @calendar="go('calendar')" @day="end=$event;calendarFilters.category='activity';calendarFilters.source='all';calendarFilters.mode='day';go('calendar')" @update="activityEvents=$event;notify()" @lock="emit('lock')"/>
 <P4Timeline v-else-if="page==='p4Analysis'&&analysisAvailable&&!settingsOpen&&(!panel||panel==='detail')&&timelineOpen" :key="session.token" :end="end"
  :token="session.token" :read-generation="readGeneration" @lock="emit('lock')"
  :records="{entries:originals,changes,reports,activities:activityEvents,sleeps,routines,episodes,encounters:encounterEvents,medications:medEvents,follows:[]}"
  @back="timelineOpen=false" @visit="timelineVisit" @source="timelineSource"/>
 <P4AnalysisWorkbench @timeline="timelineOpen=true" v-else-if="page==='p4Analysis'&&analysisAvailable&&!settingsOpen&&!panel" :key="session.token" :token="session.token" :member-id="member.id" :reports="reports" :read-generation="readGeneration" @configure="openSettings('ai')" @lock="emit('lock')"/>
 <P4WeatherWorkbench v-else-if="page==='p4Weather'&&p4SettingsCandidate===true" :key="session.token+weatherVisit" :history-route="weatherRoute" @record="weatherRecord" :visible="!settingsOpen" :token="session.token" :read-generation="readGeneration" @configure="openSettings('weather')" @lock="emit('lock')"/>
 <Visit :initial="visitRange" v-else-if="page==='visit'" :end="end" :token="session.token" :member="member.name" @lock="emit('lock')"/>
 <SheetImport v-else-if="page==='history'&&importing" :token="session.token" :member="memberDisplayName(member)" :existing="[...originals,...state.active,...state.removed]" @saving="sheetSaving=$event" @done="imported" @cancel="importing=false" @lock="emit('lock')"/>
 <section v-else-if="page!=='reports'" class="card feed" :class="{recent:page==='overview'}">
 <DailyGroups v-if="page==='history'&&(review.batches.size||review.duplicates.length||review.history.length)" :book="review" :busy="sheetSaving||busy" :error="reviewError" @reset="reviewError=''" @save="groupDaily"/>
 <div class="segment" v-if="page==='history'"><button :class="{on:!removed}" @click="removed=false">{{t('activeRecords')}}</button><button data-test="removed" :class="{on:removed}" @click="removed=true">{{t('voided')}} · {{state.removed.length}}</button></div>
 <div class="spread"><h3>{{t(page==='overview'?'recent':'history')}}</h3>
 <button v-if="page==='overview'" class="link" @click="go('history')">{{t('more')}}<ChevronRight/></button>
 <div class="row" v-else><button class="outline" data-test="sheet-open" :disabled="sheetSaving" @click="importing=true">{{t('batch')}}</button><select v-model="historyFilter" class="scene" :aria-label="t('metric')"><option value="all">{{t('all')}}</option><option v-for="k in kinds" :key="k" :value="k">{{t(k)}}</option></select></div></div>

 <button v-if="page==='overview'&&view!=='trend'&&pendingRows" class="pending-review" @click="go('reports')"><span class="event-icon"><FileText/></span><span class="event-name">{{t('reports')}}</span><span class="count">{{pendingRows}} {{t('labPending')}}</span><ChevronRight/></button>
 <button v-if="page==='overview'&&view!=='trend'&&sleepDays" class="pending-review" @click="openSleep()"><span class="event-icon"><Moon/></span><span class="event-name">{{t('sleepWeek')}}</span><span class="count">{{sleepDays}} / 7</span><ChevronRight/></button>
 <button v-if="page==='overview'&&routineWeek.unplanned<7" data-test="routine-overview" class="pending-review" @click="openRoutine()"><span class="event-icon"><AlarmClock/></span><span class="event-name">{{t('rtWeek')}}</span><span class="count">{{routineWeek.valid?routineWeek.inside+' / '+routineWeek.valid:t('rtNoData')}}</span><ChevronRight/></button>
 <button v-if="page==='overview'&&episodeStats.total" data-test="episode-overview" class="pending-review" @click="openEpisode()"><span class="event-icon"><ListTree/></span><span class="event-name">{{t('episode')}}</span><span class="count">{{t('epCounts',episodeStats)}}</span><ChevronRight/></button>
 <button v-if="page==='overview'&&encountersShown.length" data-test="enc-overview" class="pending-review" @click="openEncounter(encountersShown[0].id)"><span class="event-icon"><Stethoscope/></span><span class="event-name">{{t('encounter')}} · {{encountersShown[0].row.hospital}}</span><span class="count">{{encountersShown[0].row.date}}</span><ChevronRight/></button>
 <button v-if="page==='overview'&&view!=='trend'&&sportWeek.total" data-test="activity-overview" class="pending-review" @click="openActivity()"><span class="event-icon"><Dumbbell/></span><span class="event-name">{{t('activityWeek')}}</span><span class="count">{{t('sportSummary',{n:sportWeek.count,m:sportWeek.total})}}</span><ChevronRight/></button>
 <FollowUps v-if="page==='overview'" :events="follows" :entries="entries" :changes="changes" :reports="reports" :token="session.token" :member="memberDisplayName(member)" :refresh="refreshSession" @update="updateFollow" @daily="detail([$event])" @report="go('reports',$event)" @lock="emit('lock')"/>
 <button class="event" v-for="e in displayEntries" :key="e.id" @click="detail([e])"><span class="event-icon" :style="{'--accent':'var(--'+tones[e.kind]+')'}"><component :is="icons[e.kind]"/></span>
 <span class="event-name">{{t(e.kind)}} {{e.context?t(e.context):''}}</span><strong>{{e.values.join(' / ')}} {{units[e.kind]}}</strong><time :title="e.zone+' · '+utcLabel(e.offset)">{{e.date}} {{e.time}}<small v-if="page==='history'" class="daily-offset">{{utcLabel(e.offset)}}</small></time><ChevronRight/></button>
 <div v-if="!displayEntries.length&&(page!=='overview'||(!encountersShown.length&&!episodeStats.total&&routineWeek.unplanned===7&&!sportWeek.total&&!sleepDays&&!pendingRows))" class="spread"><p class="small">{{t('empty')}}</p><button class="link" @click="open('quick')">{{t('quick')}}</button></div>
 </section>
  <LabTrends v-model:selection="labSelection" :end="end" v-if="page==='overview'&&(reports.length||narrow)" :reports="reports" @open="openLabReport" @reference="compareTrendLab"/>
 </main>
</div>
<div v-if="settingsOpen" class="settings-workspace" data-test="settings-workspace" @keydown.esc="settingsEscape">
 <SettingsCenter ref="settingsCenter" :initial-section="settingsSection" :context-epoch="settingsEpoch" :capabilities="settingsCapabilities"
  :theme="theme==='dark'||theme==='light'?theme:'system'" :compact="devicePrefs.density==='compact'" interactive-theme :current-version="programVersion" :program-last-check="programLastCheck" :controlled-rows="controlledSettings" :navigation-blocked="settingsBlocked" @back="closeSettings()" @section-change="settingSectionChanged" @update:theme="theme=$event">
  <template #section-intro="{section}">
   <p v-if="settingsBlocked&&!resetTarget" class="sc-live-advice" role="status">{{t('settingsCenterFinishEdit')}}</p>
   <p v-if="section==='general'&&windowMemoryError" class="sc-live-advice" role="alert">{{t('settingsCenterMemoryError')}}</p>
   <div v-if="section==='general'&&closePolicyError" class="sc-live-advice"><p role="alert">{{t('settingsCenterCloseError')}}</p><button v-if="!closePolicy" class="sc-action" :disabled="closePolicyBusy" @click="emit('reloadClosePolicy')">{{t('reload')}}</button></div>
   <p v-if="deviceSaveFailed&&(section==='general'||section==='appearance')" class="sc-live-advice" role="alert">{{t('settingsCenterDeviceSaveError')}}</p>
   <div v-if="section==='appearance'&&prefError" class="sc-live-advice"><p role="alert">{{t(prefError)}}</p><button v-if="!workspacePrefs" type="button" class="sc-action" :disabled="prefBusy" @click="loadWorkspacePreferences()">{{t('reload')}}</button></div>
   <div v-if="section==='notifications'" class="sc-live-advice" :data-test="alertSettings?'alert-settings':undefined">
    <p v-if="alertError" role="alert">{{t(alertError)}}</p>
    <button v-if="alertLoadFailed" class="sc-action" type="button" :disabled="alertSaving" @click="loadAlerts()">{{t('atlasReload')}}</button>
    <p v-else-if="!alertSettings" role="status">{{t('settingsCenterLoading')}}</p>
    <p v-if="alertSyncFailed" role="status">{{t('alertSyncWarning')}}</p>
   </div>
  </template>
  <template #row-control="{row}">
   <button v-if="familyDestination(row.id,!!r3Candidate)" class="sc-action" type="button" :disabled="settingsBlocked" :data-test="'sc-route-'+row.id" :aria-label="t(row.labelKey)+' · '+t('settingsCenterOpen')" @click="routeSetting(row.id)">{{t('settingsCenterGoFamily')}}</button>
   <button v-else-if="memberSettingRoutes.includes(row.id)" class="sc-action" type="button" :disabled="settingsBlocked" :data-test="'sc-route-'+row.id" :aria-label="t(row.labelKey)+' · '+t('settingsCenterOpen')" @click="routeSetting(row.id)">{{t(row.id==='data.memberExport'?'settingsCenterOpenExport':'settingsCenterOpen')}}</button>
   <span v-else-if="row.gate==='p4-config'" class="sc-state">{{t('p4LocalConfig')}}</span>
   <span v-else-if="row.id==='privacy.privateCredentials'" class="sc-state">{{t('settingsCenterSeparateAuth')}}</span>
   <span v-else-if="row.id==='privacy.autoLock'" class="sc-state">{{t('settingsCenterLockFixed')}}</span>
   <span v-else-if="row.id==='privacy.osLock'" class="sc-state">{{t('settingsCenterOsLockFixed')}}</span>
   <span v-else-if="row.id==='privacy.privatePolicy'" class="sc-state">{{t('settingsCenterPrivateFixed')}}</span>
   <span v-else-if="row.id==='privacy.networkOverview'" class="sc-state" data-test="sc-network-status">{{t('settingsCenterNetworkManual')}}</span>
   <span v-else-if="row.id==='devices.ocrAccel'" class="sc-state" data-test="sc-ocr-cpu">{{t('settingsCenterOcrCpuFixed')}}</span>
   <span v-else-if="row.id==='reference.status'" class="sc-state" data-test="sc-reference-version">{{referenceUpdate.status.value?t('settingsCenterReferenceVersion',{version:referenceUpdate.status.value.activeVersion}):t('settingsCenterVersionUnavailable')}}</span>
   <span v-else-if="row.id.startsWith('reference.')" class="sc-state">{{t('settingsCenterReferenceBelow')}}</span>
   <span v-else-if="row.id==='update.version'" class="sc-state">{{programVersion||t('settingsCenterVersionUnavailable')}}</span>
   <span v-else-if="row.id==='update.channel'" class="sc-state" data-test="sc-program-channel">{{t(!programVersion?'settingsCenterVersionUnavailable':programUpdates?'appUpdateCandidateChannel':'settingsCenterUpdateDisabled')}}</span>
   <span v-else-if="row.id==='update.lastAttempt'" class="sc-state" data-test="sc-program-last">{{!programVersion?t('settingsCenterVersionUnavailable'):programLastAttempt?t(programLastAttempt.applied===null?'appUpdatePreviousUnknown':programLastAttempt.applied?'appUpdatePreviousApplied':'appUpdatePreviousNotApplied',{target:programLastAttempt.targetVersion,current:programVersion||t('settingsCenterVersionUnavailable')}):t('settingsCenterNoAttempt')}}</span>
   <span v-else-if="row.id==='about.identity'" class="sc-state" data-test="sc-about-version">HealthDesk · {{programVersion||t('settingsCenterVersionUnavailable')}}</span>
   <span v-else-if="row.id==='data.lastBackup'" data-test="sc-last-backup" class="sc-state">{{(sessionBackupAt??lastBackupAt)===null?t(backupReceiptError?'settingsCenterBackupReadFailed':'settingsCenterBackupUnknown'):new Date((sessionBackupAt??lastBackupAt) as number).toLocaleString(locale==='zh'?'zh-CN':'en-US')}}</span>
   <span v-else-if="row.id==='data.clearCache'" class="sc-state" data-test="sc-cache-pending">{{t('settingsCenterCachePending')}}</span>
   <button v-else-if="row.id.startsWith('devices.ocr')||row.id.startsWith('about.')" type="button" class="sc-action" :aria-label="t(row.labelKey)+' · '+t('settingsCenterOpen')" @click="focusSupport(row.id)">{{t('settingsCenterOpen')}}</button>
   <input v-else-if="row.id==='general.restoreWindow'" type="checkbox" class="sc-live-check" data-test="sc-restore-window" :aria-label="t(row.labelKey)" :checked="devicePrefs.restoreWindow" :disabled="settingsBlocked" @change="setRestoreWindow($event)"/>
   <select v-else-if="row.id==='general.closeBehavior'&&closePolicy" ref="closePolicySelect" class="sc-live-select" data-test="sc-close-policy" :value="closePolicy" :disabled="closePolicyBusy||settingsBlocked" :aria-label="t(row.labelKey)" @change="emit('closePolicy',($event.target as HTMLSelectElement).value as 'automatic'|'alwaysTray')"><option value="automatic">{{t('settingsCenterCloseAuto')}}</option><option value="alwaysTray">{{t('settingsCenterCloseTray')}}</option></select>
   <span v-else-if="row.id==='general.closeBehavior'" class="sc-state">{{t('settingsCenterPrefUnavailable')}}</span>
   <span v-else-if="row.id==='general.autoStart'" class="sc-state" data-test="sc-autostart-status">{{t('settingsCenterAutostartPending')}}</span>
   <button v-else-if="row.id==='appearance.navOrder'&&workspacePrefs?.navigation" data-test="sc-edit-navigation" :aria-label="t(row.labelKey)+' · '+t('settingsCenterOpen')" type="button" class="sc-action" :disabled="settingsBlocked" @click="editNavigation">{{t('settingsCenterOpen')}}</button>
   <span v-else-if="row.id==='appearance.navOrder'" class="sc-state">{{t('settingsCenterPrefUnavailable')}}</span>
   <select v-else-if="row.id==='general.startPage'" data-test="sc-start-page" class="sc-live-select" :aria-label="t(row.labelKey)" :value="devicePrefs.startPage" :disabled="!!resetTarget" @change="setDeviceSelection('startPage',$event)"><option value="overview">{{t('overview')}}</option><option value="history">{{t('history')}}</option><option value="calendar">{{t('calendar')}}</option></select>
   <select v-else-if="row.id==='appearance.density'" data-test="sc-density" class="sc-live-select" :aria-label="t(row.labelKey)" :value="devicePrefs.density" :disabled="!!resetTarget" @change="setDeviceSelection('density',$event)"><option value="standard">{{t('settingsCenterStandard')}}</option><option value="compact">{{t('settingsCenterCompact')}}</option></select>
   <select v-else-if="row.id==='appearance.textScale'" data-test="sc-text-scale" class="sc-live-select" :aria-label="t(row.labelKey)" :value="devicePrefs.textScale" :disabled="!!resetTarget" @change="setDeviceSelection('textScale',$event)"><option v-for="n in [90,100,110,125]" :key="n" :value="n">{{n}}%</option></select>
   <select v-else-if="row.id==='appearance.reducedMotion'" data-test="sc-motion" class="sc-live-select" :aria-label="t(row.labelKey)" :value="devicePrefs.motion" :disabled="!!resetTarget" @change="setDeviceSelection('motion',$event)"><option value="system">{{t('settingsCenterTheme_system')}}</option><option value="reduce">{{t('settingsCenterReduce')}}</option></select>
   <select v-else-if="row.id==='appearance.memberView'&&workspacePrefs" data-test="sc-member-view" class="sc-live-select" :aria-label="t(row.labelKey)" :value="workspacePrefs.view" :disabled="prefBusy||!!resetTarget" @change="chooseWorkspaceView"><option value="trend">{{t('trend')}}</option><option value="body" :disabled="!showMap">{{t('body')}}</option><option value="activity">{{t('activityOverview')}}</option></select>
   <button v-else-if="row.id==='appearance.memberCards'&&workspacePrefs" class="sc-action" data-test="sc-member-cards" :aria-label="t(row.labelKey)+' · '+t('settingsCenterOpen')" :disabled="prefBusy||!!resetTarget" type="button" @click="routeSetting('appearance.memberCards')">{{workspacePrefs.cards.length}} · {{t('settingsCenterOpen')}}</button>
   <span v-else-if="row.id==='appearance.memberCards'||row.id==='appearance.memberView'" class="sc-state">{{t(prefBusy?'settingsCenterLoading':'settingsCenterPrefUnavailable')}}</span>
   <select v-else-if="row.id==='general.language'" class="sc-live-select" data-test="sc-language" :aria-label="t(row.labelKey)" :value="locale" @change="setLanguage"><option value="zh">简体中文</option><option value="en">English</option></select>
   <span v-else-if="row.id==='appearance.theme'" class="sc-state">{{t('settingsCenterTheme_'+(theme==='light'||theme==='dark'?theme:'system'))}}</span>
   <input v-else-if="row.id==='appearance.bodyVisible'" type="checkbox" class="sc-live-check" data-test="atlas-visible" :aria-label="t(row.labelKey)" :checked="showMap" :disabled="atlasBusy||!!atlasError" @click.prevent="syncAtlas({action:'show',visible:!showMap})"/>
   <span v-else-if="!alertSettings||alertLoadFailed" class="sc-state">{{t('settingsCenterLoading')}}</span>
   <input v-else-if="isAlertToggle(row.id)" type="checkbox" class="sc-live-check" :data-test="alertControlTests[row.id]" :aria-label="t(row.labelKey)" :checked="alertSettings[alertControlFields[row.id]]" :disabled="alertSaving||doseEditing" @change="setAlert(alertControlFields[row.id],$event)"/>
   <template v-else-if="row.id==='notifications.followTime'"><input type="time" class="sc-live-select" data-test="alert-clock" :aria-label="t(row.labelKey)" :value="alertSettings.clock" :disabled="alertSaving||doseEditing" @change="setClock"/></template>
   <div v-else-if="row.id==='notifications.routineMode'&&alertSettings.routine" class="sc-routine" role="radiogroup" :aria-label="t('routineAlerts')">
    <label v-for="mode in routineModes" :key="mode"><input type="radio" name="routineMode" :data-test="'alert-routine-'+mode" :value="mode" :checked="alertSettings.routineMode===mode" :disabled="alertSaving||doseEditing" @change="setRoutineMode(mode,$event)"/>{{t(mode==='both'?'routineBoth':mode==='bed'?'routineBed':'routineWake')}}</label>
   </div>
   <span v-else-if="row.id==='notifications.doseRules'" class="sc-state">{{alertSettings.rules.length}}</span>
   <button v-else-if="row.id==='notifications.preview'" class="sc-action" data-test="alert-preview" :disabled="alertSaving||doseEditing||alertSettings.inAppOnly" type="button" @click="previewAlert">{{t('alertPreview')}}</button>
   <button v-else-if="row.id==='notifications.retry'&&alertSyncFailed" class="sc-action" :disabled="alertSaving||doseEditing" type="button" @click="retryAlertSync">{{t('routineSyncRetry')}}</button>
   <span v-else class="sc-state">{{t('settingsCenterNotRequired')}}</span>
  </template>
  <template #row-extra="{row}">
   <P4DevicePanel @history="closeSettings(()=>weatherHistory())" v-if="props.p4SettingsCandidate===true&&(row.id==='weather.preferences'||row.id==='privacy.p4Pause')" :key="session.token+row.id" :mode="row.id==='weather.preferences'?'weather':'privacy'" :token="session.token" :read-generation="readGeneration" @lock="emit('lock')" @publishing="p4Publishing=$event"/>
   <P4ServicesPanel v-if="props.p4SettingsCandidate===true&&row.id==='ai.services'" :key="session.token+row.id" :token="session.token" :key-available="props.p4KeyAvailable===true" :read-generation="readGeneration" @lock="emit('lock')" @publishing="p4Publishing=$event"/>
   <div v-if="row.id==='privacy.networkOverview'" class="sc-live-advice sc-network-summary" data-test="sc-network-summary">
    <dl>
     <div><dt>{{t('settingsCenterNetworkProgram')}}</dt><dd>{{t(!programVersion?'settingsCenterNetworkUnknown':programUpdates?'settingsCenterUpdateEnabled':'settingsCenterUpdateDisabled')}}</dd></div>
     <div><dt>{{t('settingsCenterNetworkReference')}}</dt><dd>{{t(!referenceUpdate.status.value?'settingsCenterNetworkUnknown':referenceUpdate.status.value.configured?'settingsCenterNetworkConfigured':'settingsCenterNetworkUnconfigured')}}</dd></div>
     <div><dt>{{t('settingsCenterNetworkMobile')}}</dt><dd>{{t(r3Candidate?'settingsCenterNetworkCandidate':'settingsCenterNetworkUnavailable')}}</dd></div>
     <div><dt>{{t('settingsCenterNetworkOcr')}}</dt><dd>{{t('settingsCenterNetworkOffline')}}</dd></div>
    </dl>
    <p>{{t('settingsCenterNetworkHint')}}</p>
   </div>
   <p v-if="row.id==='privacy.osLock'" class="sc-live-advice">{{t('settingsCenterOsLockHint')}}</p>
   <p v-if="row.id==='data.lastBackup'&&backupReceiptError" class="sc-live-advice" role="alert" data-test="sc-last-backup-error">{{t('settingsCenterBackupReceiptWarning')}}</p>
   <p v-if="row.id==='data.lastBackup'" class="sc-live-advice">{{t('settingsCenterBackupScopeHint')}}</p>
   <p v-if="row.id==='data.clearCache'" class="sc-live-advice">{{t('settingsCenterCacheHint')}}</p>
   <p v-if="row.id==='general.restoreWindow'" class="sc-live-advice">{{t('settingsCenterMemoryHint')}}</p>
   <p v-if="row.id==='general.closeBehavior'" class="sc-live-advice">{{t('settingsCenterCloseHint')}}</p>
   <div v-if="row.id==='appearance.navOrder'&&navDraft" class="sc-nav-editor sc-live-advice" data-test="sc-nav-editor">
    <p>{{t('settingsCenterNavHint')}}</p>
    <div v-for="(id,index) in navDraftRows" :key="id" class="sc-nav-edit-row" :data-test="'sc-nav-edit-'+id">
     <label><input type="checkbox" :aria-label="t(id)" :checked="!navDraft.hidden.includes(id)" :disabled="id==='overview'||prefBusy" @change="navDraft=setNavVisible(navDraft!,id,($event.target as HTMLInputElement).checked)"/>{{t(id)}}</label>
     <button type="button" class="sc-action" :aria-label="t('settingsCenterNavUp',{name:t(id)})" :disabled="index===0||prefBusy" :data-test="'sc-nav-up-'+id" @click="moveNavigation(id,-1,$event)">↑</button>
     <button type="button" class="sc-action" :aria-label="t('settingsCenterNavDown',{name:t(id)})" :disabled="index===navDraftRows.length-1||prefBusy" :data-test="'sc-nav-down-'+id" @click="moveNavigation(id,1,$event)">↓</button>
    </div>
    <div class="sc-action-set">
     <button class="sc-action" type="button" data-test="sc-nav-restore" :disabled="prefBusy" @click="navDraft=defaultNavigation()">{{t('settingsCenterNavReset')}}</button>
     <button class="sc-action" type="button" data-test="sc-nav-save" :disabled="prefBusy||!workspacePrefs?.navigation" @click="saveNavigation">{{t('save')}}</button>
     <button class="sc-action" type="button" data-test="sc-nav-cancel" :disabled="prefBusy" @click="cancelNavigation">{{t('cancel')}}</button>
    </div>
   </div>
   <div v-if="row.id==='privacy.privateCredentials'" class="sc-live-advice sc-action-set">
    <button v-if="b2Enabled" data-test="b2-open" type="button" class="sc-action" :disabled="settingsBlocked" @click="openPrivateFromSettings('b2Candidate')">{{t('b2Candidate')}}</button>
    <button v-if="safetyCandidateEnabled" data-test="safety-candidate-open" type="button" class="sc-action" :disabled="settingsBlocked" @click="openPrivateFromSettings('safetyCandidate')">{{t('safetyCandidate')}}</button>
    <button v-if="privatePreview" data-test="private-open" type="button" class="sc-action" :disabled="settingsBlocked" @click="openPrivateFromSettings('privateSpace')">{{t('privateSpace')}}</button>
   </div>
   <div v-if="row.id==='appearance.bodyVisible'&&atlasError" class="sc-live-advice"><button class="sc-action" @click="syncAtlas()">{{t(atlasError)}} · {{t('atlasReload')}}</button></div>
   <template v-if="alertSettings">
    <p v-if="row.id==='notifications.inAppOnly'" class="sc-live-advice">{{t(alertSettings.inAppOnly?'inAppHint':'alertLocked')}}</p>
    <p v-else-if="row.id==='notifications.followTime'" class="sc-live-advice">{{t('alertDaily')}} {{t('alertWindow')}}</p>
    <div v-else-if="row.id==='notifications.routineMode'&&alertSettings.routine" class="sc-live-advice"><p v-if="!routines.some(e=>e.edit.rule.kind==='plan'&&(e.edit.rule.weekday||e.edit.rule.weekend))" data-test="routine-no-plan">{{t('routineNoSchedule')}}</p><p>{{t('routineNotice')}} {{t('routineWindow')}}</p></div>
    <div v-else-if="row.id==='notifications.doseRules'" class="sc-dose"><DoseReminders :target="doseTarget" :settings="alertSettings" :busy="alertSaving" :save="saveSettingsDose" @editing="doseEditing=$event"/></div>
   </template>
  </template>
  <template #section-footer="{section}">
   <div v-if="section==='general'||section==='appearance'" class="sc-live-advice sc-action-set">
    <template v-if="resetTarget">
     <p role="status">{{t(resetTarget==='device'?'settingsCenterResetDeviceHint':'settingsCenterResetMemberHint')}}</p>
     <button class="sc-action" type="button" data-test="sc-reset-confirm" @click="confirmPreferenceReset">{{t('settingsCenterConfirmReset')}}</button>
     <button class="sc-action" type="button" @click="resetTarget=''">{{t('cancel')}}</button>
    </template>
    <template v-else>
     <button class="sc-action" type="button" data-test="sc-reset-device" @click="resetTarget='device'">{{t('settingsCenterResetDevice')}}</button>
     <button v-if="section==='appearance'&&workspacePrefs" class="sc-action" data-test="sc-reset-member" type="button" :disabled="prefBusy" @click="resetTarget='member'">{{t('settingsCenterResetMember')}}</button>
    </template>
   </div>
   <SettingsSupportPanel v-if="section==='devices'||section==='about'" :key="section" :section="section" :token="session.token" :read-generation="readGeneration" @lock="emit('lock')" @publishing="supportPublishing=$event"/>
   <div v-if="section==='reference'" class="sc-live-advice" data-test="sc-reference-updates">
    <MedicalReferenceUpdates expanded/>
   </div>
   <div v-if="section==='update'" class="sc-live-advice"><button type="button" class="sc-action" data-test="sc-program-reload" :disabled="settingsBlocked" @click="emit('reloadProgramInfo')">{{t('settingsCenterReloadLocalVersion')}}</button><p>{{t('settingsCenterLocalVersionHint')}}</p></div>
   <div v-if="section==='update'&&programUpdates" class="sc-live-advice">
    <p>{{t('appUpdateSignOutHint')}}</p><button class="sc-action" type="button" data-test="sc-update-family" :disabled="settingsBlocked" @click="closeSettings(()=>emit('family','family'))">{{t('settingsCenterGoFamily')}}</button>
   </div>
  </template>
 </SettingsCenter>
</div>
<Drawer v-if="panel==='quick'" :visible="true" role="dialog" aria-modal="true" aria-labelledby="quick-entry-title" :tabindex="-1" size="min(430px, 100vw)" :footer="false" :close-on-overlay-click="false" destroy-on-close @keydown.tab="keepQuickFocus" @close="close">
 <template #header><span id="quick-entry-title">{{t('quick')}}</span></template>
 <form class="stack" @submit.prevent="save">
 <strong style="overflow-wrap:anywhere">{{t('recordFor')}} · {{memberDisplayName(member)}}</strong>
 <label class="field">{{t('metric')}}<select ref="quickMetric" v-model="draft.kind" @change="draft.context=scenes[draft.kind];draft.first='';draft.second=''"><option v-for="k in kinds" :key="k" :value="k">{{t(k)}}</option></select></label>
 <div :class="{pair:draft.kind==='bp'}">
 <label class="field">{{t(draft.kind==='bp'?'sys':draft.kind)}} ({{units[draft.kind]}})<TInput size="large" v-model="draft.first" inputmode="decimal" placeholder="" autocomplete="off"/></label>
 <label v-if="draft.kind==='bp'" class="field">{{t('dia')}} (mmHg)<TInput size="large" v-model="draft.second" inputmode="decimal" placeholder="" autocomplete="off"/></label>
 </div>
 <label v-if="contexts(draft.kind).length>1" class="field">{{t('context')}}<select v-model="draft.context"><option v-for="s in contexts(draft.kind)" :key="s" :value="s">{{t(s)}}</option></select></label>
 <div class="pair"><label class="field">{{t('date')}}<DatePicker :key="locale" v-model="draft.date" size="large" value-type="YYYY-MM-DD" :format="dateFormat" :clearable="false"/></label>
 <label class="field">{{t('time')}}<input type="time" v-model="draft.time" required/></label></div>
 <details :open="quickOffsets.length!==1"><summary>{{t('d3Zone')}} · {{draft.zone}} {{quickOffsets.length===1?utcLabel(quickOffsets[0]):''}}</summary>
 <label class="field">{{t('d3Zone')}}<select data-test="quick-zone" v-model="draft.zone"><option v-for="z in zoneList()" :key="z">{{z}}</option></select></label>
 <label v-if="quickOffsets.length>1" class="field">{{t('d3Offset')}}<select v-model="draft.offset" data-test="quick-offset"><option disabled :value="undefined">—</option><option v-for="o in quickOffsets" :key="o" :value="o">{{utcLabel(o)}}</option></select></label>
 <small v-if="!quickOffsets.length">{{t('badDate')}}</small>
 </details>
 <label class="field">{{t('note')}}<textarea v-model="draft.note" maxlength="500" rows="3" autocomplete="off"/></label>
 <p role="alert" v-if="error">{{t(error)}}</p>
 <div class="flex"><button type="button" class="outline" :disabled="busy" @click="close">{{t('cancel')}}</button><button data-test="save" type="submit" class="primary" :disabled="busy"><Check/>{{t(busy?'waiting':'save')}}</button></div>
 </form>
</Drawer>
<P2Dialog v-if="panel==='b2Candidate'&&b2Enabled" :visible="true" :header="t('b2Candidate')" :footer="false" width="min(660px,94vw)" destroy-on-close @close="close">
 <B2Candidate :visits="encounterRecords" :token="session.token" :member="memberDisplayName(member)" :read-generation="props.readGeneration" @close="close" @lock="emit('lock')"/>
</P2Dialog>
<P2Dialog v-if="panel==='safetyCandidate' &&safetyCandidateEnabled" :visible="true" :header="t('safetyCandidate')" :footer="false" width="min(660px,94vw)" destroy-on-close @close="close">
 <SafetyCandidate :token="session.token" :member="memberDisplayName(member)" :read-generation="props.readGeneration" @close="close" @lock="emit('lock')"/>
</P2Dialog>
<P2Dialog :visible="panel==='privateSpace'" :header="t('privateSpace')" :footer="false" width="min(480px,94vw)" destroy-on-close @close="close">
 <PrivateSpaceV15 v-if="panel==='privateSpace'&&privatePreview&&privateV15" :token="session.token" :member="memberDisplayName(member)" @close="close" @lock="emit('lock')"/>
 <PrivateSpace v-else-if="panel==='privateSpace'&&privatePreview" :token="session.token" :member="memberDisplayName(member)" @close="close" @lock="emit('lock')"/>
</P2Dialog>
<P2Dialog v-if="panel==='medicalReference'" :visible="true" :header="referenceTitle" :footer="false" width="min(1100px,94vw)" destroy-on-close @close="close">
 <MedicalReference :reading="referenceReading" :can-open-original="!!referenceSource" @open-original="openReferenceSource"/>
</P2Dialog>
<P2Dialog v-if="panel&&panel!=='quick'&&panel!=='privateSpace'&&panel!=='b2Candidate'&&panel!=='safetyCandidate'&&panel!=='medicalReference'" :key="panel" :visible="true" :header="panel?t(panel):''" :footer="false" width="min(480px,94vw)" destroy-on-close @close="close">
 <div class="stack">
 <template v-if="panel==='navigation'">
 <nav class="nav compact-nav" :aria-label="t('navigation')">
 <button v-for="key in compactNav" :key="key" :disabled="cabinetPublishing" :data-test="key+'-menu'" :class="{active:page===key}" :title="t(key)" :aria-label="t(key)" :aria-current="page===key?'page':undefined" @click="navigateFromMenu(()=>navigateBusiness(key))"><component :is="navIcons[key]"/><span class="compact-label">{{t(key)}}</span></button>
 <button v-if="navigation.hidden.some(id=>id!=='r3Inbox'||r3Candidate)" class="link" type="button" data-test="show-all-nav" :aria-pressed="showAllMobile" @click="showAllMobile=!showAllMobile">{{t(showAllMobile?'settingsCenterNavConfigured':'settingsCenterNavAll')}}</button>
 </nav>
 </template>
 <template v-else-if="panel==='edit'||panel==='custom'">
 <div v-if="panel==='custom'" class="spread wrap card-range" role="status" data-test="card-range">
  <span>{{t('choose',{min:CARD_MIN,max:cardLimit})}}</span>
  <strong :class="{short:selection.length<CARD_MIN}">{{t('cardsSelected',{n:selection.length})}}</strong>
 </div>
 <div><label v-for="k in kinds" :key="k" class="item row"><input type="checkbox" :value="k" v-model="selection" :disabled="panel==='custom'&&selection.length>=cardLimit&&!selection.includes(k)"/>{{t(k)}}</label></div>
 <p v-if="atlasError&&panel==='edit'" role="alert">{{t(atlasError)}}</p>
 <p v-if="prefError&&panel==='custom'" role="alert">{{t(prefError)}}</p>
 <button v-if="panel==='custom'&&!workspacePrefs" type="button" :disabled="prefBusy" @click="loadWorkspacePreferences()">{{t('reload')}}</button>
 <button class="primary" :disabled="(panel==='edit'&&atlasBusy)||(panel==='custom'&&(!workspacePrefs||prefBusy))||selection.length<(panel==='edit'?0:CARD_MIN)||selection.length>(panel==='edit'?kinds.length:CARD_MAX)" @click="customize">{{t('apply')}}</button>
 </template>
 <template v-else-if="panel==='backup'"><strong style="overflow-wrap:anywhere">{{t('recordFor')}} · {{memberDisplayName(member)}}</strong>
 <p class="small">{{t('backupHint')}}</p>
 <template v-if="!file">
 <label class="field" data-dialog-initial-field>{{t('passBackup')}}<TInput type="password" autocomplete="off" placeholder="" v-model="secret"/></label>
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
 <P4WeatherContextLinks v-if="activeDaily(e.id)" :disabled="busy||dailyDraftOpen" :record="{kind:'Measurement',id:e.id,day:e.date,revision:changes.filter(c=>c.edit.row.id===e.id).length+1}"/>
 <button v-if="activeDaily(e.id)" type="button" class="outline" data-test="daily-reference" :disabled="busy||dailyDraftOpen" @click="compareDaily(e)">{{referenceAction}}</button>
 <p v-if="dailyDraftOpen&&activeDaily(e.id)" class="small">{{locale==='zh'?'请先保存或取消修订，再打开比对。':'Save or cancel the edit before opening comparison.'}}</p>
 <DailyEditor :linked="review.linked.has(e.id)" :key="e.id+':'+revision" :entry="e" :original="originals.find(x=>x.id===e.id)!" :history="changes.filter(c=>c.edit.row.id===e.id)" :busy="busy" @save="editDaily" @editing="setDailyEditing"/></article>
 </template>
 <p v-if="error" role="alert">{{t(error)}}</p>
 </div>
</P2Dialog>
<div id="notice" role="status" v-if="toast"><Check/>{{toast}}</div>
</template>
<style scoped>
.settings-workspace{height:100%;min-height:0;overflow:hidden}
.inbox-bell{position:relative}
.inbox-bell span{position:absolute;top:-3px;right:-5px;min-width:16px;padding:1px 4px;border-radius:10px;background:var(--main);color:var(--card);font-size:11px}
.alert-inbox .pending-review{flex:1 1 320px;min-width:0}
.snooze-options{flex-basis:100%;padding:6px 12px}
.snooze-options button{min-height:34px;margin-right:16px}
.alert-inbox{padding:12px 20px;margin-bottom:14px}
.alert-inbox .small{color:var(--muted)}
.alert-inbox .pending-review{margin-top:4px;grid-template-columns:24px minmax(0,1fr) auto max-content}
.alert-inbox .pending-review>svg{display:none}
.alert-inbox .ack{white-space:nowrap;color:var(--main)}
@media(max-width:720px){
 .alert-inbox .pending-review{grid-template-columns:21px minmax(0,1fr) max-content}
 .alert-inbox .count{grid-column:2;grid-row:2;justify-self:start}
 .alert-inbox .ack{grid-column:3;grid-row:1/3}
}
</style>
