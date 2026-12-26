<script setup lang="ts">
import {isLockedError,isErrorCode,errorMessageKey} from './errors.ts'
import {computed,reactive,ref,watch,onMounted,onUnmounted,nextTick,defineAsyncComponent} from 'vue'
import {useI18n} from 'vue-i18n'
import {invoke} from '@tauri-apps/api/core'
import {activityTime,inputPublisher,menuTouchHandoff,idleExpired,activityEvents,canRenewFromInput} from './inactivity'
import type {GlobalConfigProvider} from 'tdesign-vue-next/es/config-provider/type'
import ConfigProvider from 'tdesign-vue-next/es/config-provider'
import en from 'tdesign-vue-next/es/locale/en_US'
import zh from 'tdesign-vue-next/es/locale/zh_CN'
import type {Session,Family,Member,PendingAlert} from './model'
const family=ref<Family|null>(null),member=ref<Member|null>(null)
const switching=ref(false)
import {ArrowLeft} from 'lucide-vue-next'
import Gate from './Gate.vue'
import type {FamilyGateEntry,FamilySettingsTarget} from './settings-destinations'
import {readDevicePreferences,writeDevicePreferences,type DevicePreferences} from './device-preferences'
import {localWindowMemory} from './window-memory'
import {readR3Capability} from './r3-capability'
import Desk from './Desk.vue'
import AuthWindowBar from './AuthWindowBar.vue'
import WindowChrome from './WindowChrome.vue'
import WindowResizeHandles from './WindowResizeHandles.vue'
import {resolveWindowSurface,type WindowSurface} from './window-surface'
import {useWindowController} from './useWindowController'
import Locked from './Locked.vue'
import P2Dialog from './P2Dialog.vue'
import ProgramUpdate from './ProgramUpdate.vue'
import {programUpdate} from './program-update'
const PublicReference=defineAsyncComponent(()=>import('./MedicalReference.vue'))
const HouseholdCabinet=defineAsyncComponent(()=>import('./HouseholdCabinet.vue'))
const FamilyBackup=defineAsyncComponent(()=>import('./FamilyBackup.vue'))
const FamilyStorage=defineAsyncComponent(()=>import('./FamilyStorage.vue'))
const OfflineFamilyImport=defineAsyncComponent(()=>import('./OfflineFamilyImport.vue'))
const R3FamilyPanel=defineAsyncComponent(()=>import('./R3FamilyPanel.vue'))
const r3Candidate=ref(false),p4SettingsCandidate=ref(false),p4KeyAvailable=ref(false)
type FamilyPanel='cabinet'|'backup'|'offlineImport'|'r3Family'|'storagePanel'
const familyPanel=ref<FamilyPanel|null>(null),familyPublishing=ref(false),familyBackupReview=ref(false)
const familyLanding=ref<FamilyGateEntry>('family')
const familyPanelSelectors={
 cabinet:['household-menu','household-back'], backup:['family-backup-menu','family-backup-back'],
 offlineImport:['offline-family-import-menu','offline-family-import-back'], r3Family:['r3-family-menu','r3-family-back'], storagePanel:['family-storage-menu','family-storage-back'],
} as const
function openFamilyBackup(){familyBackupReview.value=false;familyPanel.value='backup'}
async function refreshBackupScope(){
 const before=family.value,stamp=generation.value
 if(!before||familyPanel.value!=='backup'||locking.value)return
 const current=()=>generation.value===stamp&&familyPanel.value==='backup'&&family.value?.token===before.token&&family.value.accountId===before.accountId&&!locking.value
 const finish=beginMenuTransition()
 familyPublishing.value=true
 try{
  const fresh=await invoke<Family>('refresh_family',{token:before.token})
  if(!current())return
  if(fresh.accountId!==before.accountId||!fresh.token||fresh.token===before.token){await lock();return}
  familyBackupReview.value=true;family.value=fresh
 }catch{if(current())await lock()} // Unknown refresh acknowledgement cannot safely retain the old menu.
 finally{finish();if(generation.value===stamp&&familyPanel.value==='backup'&&family.value?.accountId===before.accountId)familyPublishing.value=false}
}
function closeFamilyPanel(){
 const panel=familyPanel.value
 if(!panel||familyPublishing.value)return
 familyPanel.value=null;familyBackupReview.value=false
 void nextTick(()=>document.querySelector<HTMLElement>('[data-test="'+familyPanelSelectors[panel][0]+'"]')?.focus())
}
const publicReference=ref(false)
const readerReturn=ref<{stamp:number;target:'opener'|'lockedPassword'}|null>(null)
function openPublicReference(){
 if(updateOpen.value||updater.busy()||session.value||switching.value||locking.value||familyPanel.value||shellPending.value)return
 // Permanently retire queued pre-reader activity; a late touch acknowledgement
 // must not resume its old publisher when the family menu becomes visible again.
 menuTouch.reset();publisher=undefined
 readerReturn.value=null
 publicReference.value=true
}
function closePublicReference(){
 if(!publicReference.value)return
 readerReturn.value={stamp:generation.value,target:'opener'}
 publicReference.value=false
}
function readerKey(event:KeyboardEvent){
 if(publicReference.value&&event.key==='Escape'&&!event.defaultPrevented&&!event.isComposing){
  event.preventDefault();closePublicReference()
 }
}
const {locale,t}=useI18n()
// TDesign ships readonly locale tables, while ConfigProvider accepts mutable arrays.
const dictionaries:Record<string,GlobalConfigProvider>={zh:JSON.parse(JSON.stringify(zh)),en:JSON.parse(JSON.stringify(en))}
const session=ref<Session|null>(null),theme=ref(localStorage.getItem('theme')||'system'),dark=ref(false)
watch(session,()=>{publicReference.value=false;readerReturn.value=null})
const locked=ref(false),lockedMemberId=ref<string|null>(null),pendingAlerts=ref<PendingAlert[]>([]),lockedAlerting=ref(false)
const pendingState=ref<'loading'|'ready'|'error'>('loading'),pendingLoaded=ref(false),pendingMutation=ref(false),pendingActionError=ref('')
let pendingReading=false
const generation=ref(0),locking=ref(false),lockFailed=ref(false)
const signedOut=computed(()=>!session.value&&!family.value&&!locked.value&&!switching.value&&!locking.value)
const updater=programUpdate(invoke,()=>signedOut.value,reactive)
const updateOpen=ref(false)
const updateNotice=computed(()=>{
 const info=updater.state.info
 const result=updater.lastResult()
 return signedOut.value&&info?.enabled&&result
  ?t(result,{target:info.lastAttempt?.targetVersion,current:info.currentVersion})
  :''
})
let updateOpener:HTMLElement|null=null
function openProgramUpdate(event:MouseEvent){
 if(!signedOut.value||!updater.state.info?.enabled||publicReference.value||shellPending.value)return
 updateOpener=event.currentTarget as HTMLElement|null
 updateOpen.value=true
}
function closeProgramUpdate(){
 if(updater.state.phase==='installing')return
 updateOpen.value=false
 const opener=updateOpener
 updateOpener=null
 void nextTick(()=>{if(opener?.isConnected)opener.focus({preventScroll:true})})
}
watch(signedOut,value=>{if(!value){updater.resetAccess();updateOpen.value=false;updateOpener=null}})

const devicePrefs=ref(readDevicePreferences(localStorage)),deviceSaveFailed=ref(false)
function saveDevice(patch:Partial<DevicePreferences>){
 const next={...devicePrefs.value,...patch}
 deviceSaveFailed.value=!writeDevicePreferences(localStorage,next)
 if(!deviceSaveFailed.value)devicePrefs.value=next
}
watch(devicePrefs,value=>{
 const html=document.documentElement
 html.dataset.hdDensity=value.density
 html.dataset.hdMotion=value.motion
 html.style.setProperty('--hd-text-scale',String(value.textScale/100))
},{immediate:true})
const media=matchMedia('(prefers-color-scheme:dark)')
function apply(){
 dark.value=theme.value==='dark'||theme.value==='system'&&media.matches
 const el=document.documentElement
 el.lang=locale.value==='zh'?'zh-CN':'en-US'
 el.classList.toggle('dark',dark.value)
 el.setAttribute('theme-mode',dark.value?'dark':'light')
 localStorage.setItem('lang',locale.value);localStorage.setItem('theme',theme.value)
}
watch([locale,theme],apply,{immediate:true})
let last=activityTime(),timer=0
// Surface projects visible App branches only; it is never an authorization input.
const surface=computed<WindowSurface>((previous)=>resolveWindowSurface({
 publicReader:publicReference.value,locked:locked.value,locking:locking.value,memberOpen:!!(session.value&&member.value),
 familyPanelOpen:!!(family.value&&familyPanel.value),transitioning:switching.value
},previous??'auth'))
const windowController=useWindowController(surface,undefined,localWindowMemory(localStorage))
watch(()=>devicePrefs.value.restoreWindow,remember=>windowController.setRemembering(remember),{immediate:true})
const closePolicy=ref<'automatic'|'alwaysTray'|null>(null),closePolicyBusy=ref(false),closePolicyError=ref(false)
function validClosePolicy(value:unknown):value is 'automatic'|'alwaysTray'{return value==='automatic'||value==='alwaysTray'}
async function readClosePolicy(){
 if(closePolicyBusy.value)return
 closePolicyBusy.value=true;closePolicyError.value=false
 try{const fresh=await invoke('desktop_close_policy',{mode:null});closePolicy.value=validClosePolicy(fresh)?fresh:null}
 catch{closePolicy.value=null;closePolicyError.value=true}
 finally{closePolicyBusy.value=false}
}
async function saveClosePolicy(mode:'automatic'|'alwaysTray'){
 if(closePolicyBusy.value||!closePolicy.value||!validClosePolicy(mode))return
 closePolicyBusy.value=true;closePolicyError.value=false
 try{const fresh=await invoke('desktop_close_policy',{mode});if(!validClosePolicy(fresh)||fresh!==mode)throw Error('unconfirmed');closePolicy.value=fresh}
 catch{
  closePolicyError.value=true
  try{const actual=await invoke('desktop_close_policy',{mode:null});closePolicy.value=validClosePolicy(actual)?actual:null}catch{closePolicy.value=null}
 }finally{closePolicyBusy.value=false}
}
onMounted(()=>void readClosePolicy())
const {maximized,appliedSurface,appearanceMode,error:windowError}=windowController
const shellPending=computed(()=>windowController.available&&appliedSurface.value!==surface.value)
const deskRef=ref<InstanceType<typeof Desk>>(),stageBody=ref<HTMLElement>()
// Focus the remounted entry only once native auth geometry is ready. A newer
// lock/identity change invalidates both a manual return and notification focus.
watch([readerReturn,shellPending],async([request,pending])=>{
 if(request===null||pending)return
 await nextTick()
 if(readerReturn.value!==request||generation.value!==request.stamp||publicReference.value||shellPending.value||updateOpen.value||locking.value)return
 readerReturn.value=null
 const selector=request.target==='lockedPassword'?'[data-test=locked-password] input':'[data-test=public-medical-reference]'
 if(request.target==='opener'||locked.value&&lockedMemberId.value)stageBody.value?.querySelector<HTMLElement>(selector)?.focus()
},{flush:'post'})

function windowBusiness(action:'reference'|'backup'|'preferences'|'lock'){
 if(locking.value||!session.value||!member.value||shellPending.value)return
 if(action==='lock'){void lock();return}
 deskRef.value?.openWindowAction(action)
}
// Measure only form children, not the stretched grid or viewport. Tall auth
// forms still scroll in the stage when constrained by the physical work area.
let authMeasure:ResizeObserver|undefined,authMeasureGeneration=0
function measureAuth(){
 const form=stageBody.value?.querySelector<HTMLFormElement>('.gate .entry form')
 if(surface.value!=='auth'||shellPending.value||!form){void windowController.setAuthContentHeight(null);return}
 const visible=Array.from(form.children).filter(e=>e.getClientRects().length>0)
 if(!visible.length)return
 const top=visible[0].getBoundingClientRect().top,bottom=visible[visible.length-1].getBoundingClientRect().bottom
 const css=getComputedStyle(form)
 const padding=parseFloat(css.paddingTop)+parseFloat(css.paddingBottom)
 void windowController.setAuthContentHeight(Math.ceil(bottom-top+padding+32+32))
}
watch([surface,shellPending,locked,family,locking,stageBody],()=>{
 const id=++authMeasureGeneration
 authMeasure?.disconnect();authMeasure=undefined
 if(!windowController.available||surface.value!=='auth'||shellPending.value)return
 void nextTick(()=>{
  if(id!==authMeasureGeneration)return
  const form=stageBody.value?.querySelector('.gate .entry form')
  if(!form)return
  authMeasure=new ResizeObserver(measureAuth);authMeasure.observe(form);measureAuth()
 })
},{flush:'post'})
onUnmounted(()=>{++authMeasureGeneration;authMeasure?.disconnect()})
const menuTouch=menuTouchHandoff()
const beginMenuTransition=()=>menuTouch.begin()
let publisher:{stamp:number;revision:number;token:string;input:(at:number)=>void}|undefined
let pendingRequest=0,lockInFlight=false
const readGeneration=()=>generation.value
function invalidate(){
 menuTouch.reset();publisher=undefined
 familyPublishing.value=false;familyPanel.value=null;familyLanding.value='family';++generation.value;++pendingRequest;cancelClockRetry()
 pendingAlerts.value=[];lockedAlerting.value=false;pendingState.value='loading';pendingLoaded.value=false;pendingMutation.value=false;pendingActionError.value='';pendingReading=false
 publicReference.value=false;readerReturn.value=null
 return generation.value
}
function clearToLock(){
 const expected=session.value&&member.value?member.value.id:locked.value?lockedMemberId.value:null
 invalidate()
 session.value=null;family.value=null;member.value=null;switching.value=false
 lockedMemberId.value=expected;locked.value=expected!==null
}
async function lock(){
 clearToLock()
 if(lockInFlight)return
 lockInFlight=true;locking.value=true;lockFailed.value=false
 try{await invoke('lock');locking.value=false}
 catch{lockFailed.value=true} // Do not offer a new authenticated view before the lock completes.
 finally{lockInFlight=false}
 if(!locking.value)void loadPending()
}
function onSessionLock(event:Event){
 // Native has already revoked its capabilities. A plain Event remains the explicit
 // lock request used by the existing desktop harness (and goes through the native IPC).
 if(!(event instanceof CustomEvent)||event.detail?.nativeLocked!==true){void lock();return}
 clearToLock();lockFailed.value=false
 if(!lockInFlight){locking.value=false;void loadPending()}
}
function authenticated(f:Family){
 if(locking.value)return
 if(!family.value||family.value.accountId!==f.accountId){invalidate();last=activityTime()}
 locked.value=false;lockedMemberId.value=null;family.value=f
}
function opened(s:Session,m:Member){
 if(locking.value)return
 invalidate();last=activityTime();member.value=m;session.value=s;family.value=null;locked.value=false;lockedMemberId.value=null;void loadPending()
}
function unlocked(s:Session,m:Member){if(locked.value&&lockedMemberId.value===m.id)opened(s,m)}
function exitedLocked(){invalidate();locked.value=false;lockedMemberId.value=null;family.value=null;member.value=null}
async function switchMember(target:FamilySettingsTarget='family'){
 if(!session.value||locking.value||target==='r3Family'&&!r3Candidate.value)return
 const token=session.value.token,stamp=invalidate()
 switching.value=true;session.value=null;member.value=null
 try{
  const f=await invoke<Family>('leave',{token})
  if(stamp===generation.value&&switching.value){
   switching.value=false;authenticated(f)
   if(!family.value||locking.value)return
   if(target==='storagePanel'||target==='cabinet'||target==='offlineImport'||target==='r3Family'&&r3Candidate.value)familyPanel.value=target
   else if(target==='backup')openFamilyBackup()
   else if(target==='accountSecurity'||target==='manageMembers'||target==='manageCopies')familyLanding.value=target
  }
 }catch{if(stamp===generation.value)await lock()}
}
async function loadPending(){
 if(locking.value||switching.value||pendingMutation.value||pendingReading)return
 const request=++pendingRequest,stamp=generation.value,token=session.value?.token
 const current=()=>request===pendingRequest&&stamp===generation.value&&token===session.value?.token
 if(token)pendingReading=true
 try{
   if(token){
    const rows=await invoke<PendingAlert[]>('pending_alerts',{token})
    if(current()){pendingAlerts.value=rows;pendingLoaded.value=true;pendingState.value='ready'}
   }else if(locked.value){
    const alerting=await invoke<boolean>('locked_alert_status')
    if(current()&&locked.value)lockedAlerting.value=alerting===true
   }
 }catch(e){
  if(current()&&token){if(isLockedError(e))void lock();else pendingState.value='error'}
 }finally{if(current()&&token)pendingReading=false}
}
// One in-flight reminder operation, shared by row/batch confirmation and snooze.
// Poll results started before a mutation may never reintroduce an acknowledged row.
async function mutatePending(kind:'one'|'batch'|'snooze',keys:string[],minutes?:number):Promise<boolean>{
 const token=session.value?.token,stamp=generation.value
 if(!token||pendingMutation.value||pendingState.value!=='ready'||!keys.length||!keys.every(key=>pendingAlerts.value.some(p=>p.key===key)))return false
 const current=()=>stamp===generation.value&&token===session.value?.token
 pendingMutation.value=true;pendingActionError.value='';++pendingRequest;pendingReading=false
 try{
  if(kind==='snooze'){
   const until=await invoke<number>('snooze_alert',{token,key:keys[0],minutes})
   if(!current())return false
   pendingAlerts.value=pendingAlerts.value.map(p=>p.key===keys[0]?{...p,until}:p)
  }else{
   if(kind==='one')await invoke('acknowledge_alert',{token,key:keys[0]})
   else await invoke('acknowledge_batch',{token,keys})
   if(!current())return false
   const acknowledged=new Set(keys)
   pendingAlerts.value=pendingAlerts.value.filter(p=>!acknowledged.has(p.key))
  }
  return true
 }catch(e){
  if(current()){
   if(isLockedError(e))void lock()
   else pendingActionError.value=kind==='snooze'?(isErrorCode(e,'alert.snoozeOutsideWindow')?errorMessageKey('alert.snoozeOutsideWindow'):'snoozeFailed'):'batchFailed'
  }
  return false
 }finally{if(current()){pendingMutation.value=false;void loadPending()}}
}
function alertOpened(){
 // Keep notification activation under App's session and window generation,
 // including when the locked form is detached in the public reader.
 if(locked.value&&lockedMemberId.value&&!locking.value){
  readerReturn.value={stamp:generation.value,target:'lockedPassword'}
  publicReference.value=false
 }
 void loadPending()
}
let zone=''
// Normal DST changes the current offset, not the named time zone. Future
// deadlines already used the applicable local offset for each calendar day.
const zoneNow=()=>Intl.DateTimeFormat().resolvedOptions().timeZone
let clockRetry=0,clockGeneration=0
const clockRetryDelays=[2000,10000,30000]
function cancelClockRetry(){
 clearTimeout(clockRetry)
 return ++clockGeneration
}
function clockChanged(){
 zone=zoneNow()
 const generation=cancelClockRetry()
 if(session.value){
  const token=session.value.token
  const active=()=>generation===clockGeneration&&token===session.value?.token
  async function rebuild(attempt=0){
   if(!active())return
   let retry=false
   try{
    // The first call invalidates old deadlines. Retrying the ordinary sync
    // avoids clearing a schedule or snooze already restored by a manual action.
    if(attempt===0)await invoke('retime_alerts',{token})
    else await invoke('sync_alerts',{token,onlyPending:true})
   }catch(e){retry=!isLockedError(e)}
   if(!active())return
   void loadPending()
   window.dispatchEvent(new Event('hd-agenda-refresh'))
   const delay=clockRetryDelays[attempt]
   if(retry&&delay!==undefined)clockRetry=window.setTimeout(()=>void rebuild(attempt+1),delay)
  }
  void rebuild()
 }
 else if(locked.value)void invoke('suspend_alerts').then(()=>{if(locked.value&&generation===clockGeneration)void loadPending()}).catch(()=>{})
}
function clockMoved(){
 const z=zoneNow();if(z===zone)return
 zone=z
 clockChanged()
}
watch(locale,v=>{void invoke('alert_language',{english:v==='en'}).catch(()=>{})},{immediate:true})
function lockIfIdle(sample=activityTime()){
 if(!(session.value||family.value)||!idleExpired(last,sample))return false
 void lock()
 return true
}
function checkResume(){if(document.visibilityState==='visible')lockIfIdle()}
function activity(event:Event){
 const token=session.value?.token??family.value?.token
 if(!token)return
 const sample=activityTime()
 // Window management alone is not authenticated user activity. OS close still runs.
 const chromeControl=event.target instanceof Element&&event.target.closest('[data-test=auth-drag],[data-test=chrome-drag],[data-test=auth-minimize],[data-test=auth-close],[data-test=chrome-minimize],[data-test=chrome-maximize],[data-test=chrome-close],[data-resize]')
 if(chromeControl){lockIfIdle(sample);return}
 if(lockIfIdle(sample)){event.preventDefault();event.stopImmediatePropagation();return}
 if(publicReference.value||event.target instanceof Element&&event.target.closest('[data-test=public-medical-reference]'))return
 if(menuTouch.held||!canRenewFromInput(event,document.visibilityState==='visible',document.hasFocus()))return
 last=sample
 const stamp=generation.value,revision=menuTouch.revision
 if(publisher?.stamp!==stamp||publisher.revision!==revision||publisher.token!==token){
  const current=()=>!publicReference.value&&!menuTouch.held&&menuTouch.revision===revision&&generation.value===stamp&&(session.value?.token??family.value?.token)===token
  publisher={stamp,revision,token,input:inputPublisher(()=>performance.now(),ageMs=>invoke('touch',{token,ageMs}),current,()=>void lock())}
 }
 publisher.input(sample.monotonic)
}
let pendingTimer=0,clockTimer=0
onMounted(()=>{
 void invoke('p4_settings_available').then(v=>{if(v===true){p4SettingsCandidate.value=true;void invoke('p4_ai_key_available').then(k=>{p4KeyAvailable.value=k===true}).catch(()=>{})}}).catch(()=>{})
 void readR3Capability(name=>invoke(name)).then(available=>{r3Candidate.value=available})
 void updater.loadInfo()
 media.addEventListener('change',apply)
 activityEvents.forEach(e=>window.addEventListener(e,activity,{capture:true,passive:false}))
 window.addEventListener('hd-alert-open',alertOpened)
 window.addEventListener('hd-session-lock',onSessionLock)
 window.addEventListener('keydown',readerKey)
 window.addEventListener('hd-clock-changed',clockChanged)
 document.addEventListener('visibilitychange',checkResume)
 window.addEventListener('focus',checkResume)
 window.addEventListener('pageshow',checkResume)
 timer=window.setInterval(()=>lockIfIdle(),2000)
 pendingTimer=window.setInterval(()=>{if(session.value||locked.value)void loadPending()},2000)
 zone=zoneNow();clockTimer=window.setInterval(clockMoved,30000)
 void loadPending()
})
onUnmounted(()=>{window.removeEventListener('hd-session-lock',onSessionLock);window.removeEventListener('keydown',readerKey)})
onUnmounted(()=>{clearInterval(timer);clearInterval(pendingTimer);clearInterval(clockTimer);cancelClockRetry();media.removeEventListener('change',apply);activityEvents.forEach(e=>window.removeEventListener(e,activity,true));window.removeEventListener('hd-alert-open',alertOpened);window.removeEventListener('hd-clock-changed',clockChanged);document.removeEventListener('visibilitychange',checkResume);window.removeEventListener('focus',checkResume);window.removeEventListener('pageshow',checkResume)})
</script>
<template><ConfigProvider :global-config="dictionaries[locale]">
 <div class="window-stage" :class="'surface-'+surface" :data-surface="surface" :data-appearance="appearanceMode??undefined">
  <AuthWindowBar v-if="surface==='auth'" @drag="windowController.startDragging" @minimize="windowController.minimize" @close="windowController.close"/>
  <WindowChrome v-else :member-actions="!!(session&&member&&!locking&&!shellPending)" :maximized="maximized" :busy="shellPending"
   @drag="windowController.startDragging" @toggle-maximize="windowController.toggleMaximize" @minimize="windowController.minimize" @close="windowController.close"
   @reference="windowBusiness('reference')" @backup="windowBusiness('backup')" @preferences="windowBusiness('preferences')" @lock="windowBusiness('lock')"/>
  <WindowResizeHandles :enabled="windowController.available&&surface!=='auth'&&!shellPending" :maximized="maximized" @resize="windowController.startResizeDragging"/>
  <div v-if="windowError&&!shellPending" class="chrome-status" role="status"><small>{{locale==='zh'?'窗口操作未完成。':'Window operation did not complete.'}}</small><button class="link" @click="windowController.retry">{{locale==='zh'?'重试':'Retry'}}</button></div>
  <div ref="stageBody" class="window-stage__body">
 <main v-if="locking" class="gate" aria-live="polite"><div class="stack"><span>{{locale==='zh'?(lockFailed?'锁定尚未确认，档案已隐藏。':'正在锁定…'):(lockFailed?'Lock not confirmed. Profile hidden.':'Locking…')}}</span><button v-if="lockFailed" type="button" @click="lock">{{locale==='zh'?'重试锁定':'Retry lock'}}</button></div></main>
 <div v-else-if="shellPending" class="chrome-transition" role="status"><p>{{windowError?(locale==='zh'?'窗口调整未完成，暂不展示档案。':'Window adjustment did not complete; profile hidden.'):(locale==='zh'?'正在调整窗口…':'Adjusting the window…')}}</p><button v-if="windowError" class="outline" @click="windowController.retry">{{locale==='zh'?'重试':'Retry'}}</button><button v-if="windowError&&publicReference" class="link" @click="closePublicReference">{{locale==='zh'?'返回':'Back'}}</button></div>
 <main v-else-if="publicReference&&!session" class="public-reader" data-test="public-reader" aria-labelledby="public-reader-title">
  <header class="public-reader-heading"><button type="button" class="outline" data-test="public-reference-back" @click="closePublicReference"><ArrowLeft :size="16" aria-hidden="true"/>{{locale==='zh'?'返回':'Back'}}</button><h1 id="public-reader-title">{{locale==='zh'?'医学参考':'Medical reference'}}</h1></header>
  <PublicReference :autofocus-search="true"/>
 </main>
 <Desk :p4-settings-candidate="p4SettingsCandidate" :p4-key-available="p4KeyAvailable" ref="deskRef" v-else-if="session&&member" :r3-candidate="r3Candidate" :key="session.token" :session="session" :read-generation="readGeneration" :member="member" v-model:theme="theme" :dark="dark" :pending="pendingAlerts" :pending-state="pendingState" :pending-loaded="pendingLoaded" :pending-busy="pendingMutation" :pending-action-error="pendingActionError" :mutate-pending="mutatePending" :program-updates="updater.state.info?.enabled===true" :program-version="updater.state.info?.currentVersion" :program-last-attempt="updater.state.info?.lastAttempt" :program-last-check="updater.state.lastCheck" @reload-program-info="updater.loadInfo" :device-prefs="devicePrefs" :device-save-failed="deviceSaveFailed" :window-memory-error="windowController.memoryError.value" :close-policy="closePolicy" :close-policy-busy="closePolicyBusy" :close-policy-error="closePolicyError" @close-policy="saveClosePolicy" @reload-close-policy="readClosePolicy" @device-preferences="saveDevice" @refresh-alerts="loadPending" @lock="lock" @family="switchMember"/>

 <main v-else-if="family&&familyPanel" class="household-shell"><div class="household-main">
  <button type="button" class="link" :data-test="familyPanelSelectors[familyPanel][1]" :disabled="familyPublishing" @click="closeFamilyPanel">{{locale==='zh'?'返回家庭成员':'Back to family'}}</button>
  <FamilyStorage v-if="familyPanel==='storagePanel'" :key="family.token" :token="family.token" :read-generation="readGeneration" @lock="lock"/>
  <FamilyBackup v-else-if="familyPanel==='backup'" :review-scope="familyBackupReview" :refresh-scope="refreshBackupScope" @publishing="familyPublishing=$event" :key="family.token" :family="family" :read-generation="readGeneration" @lock="lock"/>
  <OfflineFamilyImport v-else-if="familyPanel==='offlineImport'" @publishing="familyPublishing=$event" :key="family.token" :family="family" :read-generation="readGeneration" @lock="lock"/>
  <R3FamilyPanel v-else-if="familyPanel==='r3Family'&&r3Candidate" @publishing="familyPublishing=$event" :key="family.token" :family="family" :read-generation="readGeneration" @lock="lock"/>
  <HouseholdCabinet v-else-if="familyPanel==='cabinet'" @publishing="familyPublishing=$event" :key="family.token" :token="family.token" :read-generation="readGeneration" @lock="lock"/>
 </div></main>
 <!-- Preserve the originating form/mode off-DOM during public browsing; a generation change destroys the cache. -->
 <KeepAlive v-if="!locking&&!switching&&!session&&!familyPanel" :key="generation" :max="1">
 <Locked v-if="!shellPending&&!publicReference&&locked&&lockedMemberId" :key="generation" :read-generation="readGeneration" :member-id="lockedMemberId" :alerting="lockedAlerting" @unlocked="unlocked" @exit="exitedLocked" @medical-reference="openPublicReference"/>
 <Gate v-else-if="!shellPending&&!publicReference&&!locked" :initial-mode="familyLanding" @landing-used="familyLanding='family'" :begin-menu-transition="beginMenuTransition" :r3-candidate="r3Candidate" @r3-family="r3Candidate&&(familyPanel='r3Family')" :key="generation" :read-generation="readGeneration" :family="family" :program-updates="signedOut&&updater.state.info?.enabled===true" :installing-update="updater.state.phase==='installing'" :update-busy="updater.busy()" :update-notice="updateNotice" @program-update="openProgramUpdate" @family-storage="familyPanel='storagePanel'" @family-backup="openFamilyBackup" @household-cabinet="familyPanel='cabinet'" @offline-family-import="familyPanel='offlineImport'" @authenticated="authenticated" @opened="opened" @lock="lock" @signedout="exitedLocked" @medical-reference="openPublicReference"/>
 </KeepAlive>
 </div></div>
 <P2Dialog v-if="updateOpen&&signedOut&&!shellPending" :visible="true" :header="t('appUpdateTitle')" :footer="false" width="min(540px,94vw)" destroy-on-close :close-on-overlay-click="false" :close-btn="updater.state.phase!=='installing'" :close-on-esc-keydown="updater.state.phase!=='installing'" @close="closeProgramUpdate">
  <ProgramUpdate :updater="updater"/>
 </P2Dialog>

</ConfigProvider></template>

<style scoped>
.public-reader{height:100%;min-height:0;box-sizing:border-box;display:flex;flex-direction:column;gap:8px;padding:8px clamp(10px,2vw,28px) 8px;background:var(--card);overflow:auto}
.public-reader-heading{display:flex;min-height:0;align-items:center;justify-content:flex-start;gap:12px;padding:0;flex:none}
.public-reader-heading h1{margin:0;font-size:clamp(17px,2vw,22px);line-height:1.3}
.public-reader-heading button{display:inline-flex;align-items:center;gap:5px}
.public-reader>.medref{flex:1 1 0;height:auto;min-height:0}

.household-shell{height:100%;overflow:auto;padding:clamp(12px,3vw,36px);background:var(--bg)}.household-main{margin:auto;max-width:960px;display:grid;gap:14px}.household-main>.link{justify-self:start}
</style>
<style src="./window-stage.css"></style>
