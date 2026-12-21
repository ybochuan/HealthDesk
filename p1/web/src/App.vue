<script setup lang="ts">
import {isLockedError} from './errors.ts'
import {ref,watch,onMounted,onUnmounted,nextTick,defineAsyncComponent,computed,reactive} from 'vue'
import {useI18n} from 'vue-i18n'
import {invoke} from '@tauri-apps/api/core'
import {activityTime,elapsedSince,idleExpired} from './inactivity'
import type {GlobalConfigProvider} from 'tdesign-vue-next/es/config-provider/type'
import ConfigProvider from 'tdesign-vue-next/es/config-provider'
import en from 'tdesign-vue-next/es/locale/en_US'
import zh from 'tdesign-vue-next/es/locale/zh_CN'
import type {Session,Family,Member,PendingAlert} from './model'
const family=ref<Family|null>(null),member=ref<Member|null>(null)
const switching=ref(false)
import Gate from './Gate.vue'
import Desk from './Desk.vue'
import Locked from './Locked.vue'
import P2Dialog from './P2Dialog.vue'
import ProgramUpdate from './ProgramUpdate.vue'
import {programUpdate} from './program-update'
const PublicReference=defineAsyncComponent(()=>import('./MedicalReference.vue'))
const publicReference=ref(false)
let publicReferenceOpener:HTMLElement|null=null
function openPublicReference(event:MouseEvent){
 if(updateOpen.value)return
 publicReferenceOpener=event.currentTarget as HTMLElement|null
 publicReference.value=true
}
function closePublicReference(){
 publicReference.value=false
 const opener=publicReferenceOpener
 publicReferenceOpener=null
 void nextTick(()=>{if(opener?.isConnected)opener.focus({preventScroll:true})})
}
const {locale,t}=useI18n()
// TDesign ships readonly locale tables, while ConfigProvider accepts mutable arrays.
const dictionaries:Record<string,GlobalConfigProvider>={zh:JSON.parse(JSON.stringify(zh)),en:JSON.parse(JSON.stringify(en))}
const session=ref<Session|null>(null),theme=ref(localStorage.getItem('theme')||'system'),dark=ref(false)
watch(session,()=>{publicReference.value=false;publicReferenceOpener=null})
const locked=ref(false),pendingAlerts=ref<PendingAlert[]>([]),lockedAlerting=ref(false)
const signedOut=computed(()=>!session.value&&!family.value&&!locked.value&&!switching.value)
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
 if(!signedOut.value||!updater.state.info?.enabled||publicReference.value)return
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
watch(signedOut,value=>{if(!value){updateOpen.value=false;updateOpener=null}})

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
let last=activityTime(),sync=last,timer=0
const events=['pointerdown','keydown','wheel','pointermove'] as const
async function lock(){
 if(!session.value&&!family.value&&!switching.value)return
 pendingAlerts.value=[];lockedAlerting.value=false
 const same=!!session.value
 session.value=null;family.value=null;if(!same)member.value=null;switching.value=false;locked.value=same
 try{await invoke('lock')}catch{location.reload()}
 void loadPending()
}
function authenticated(f:Family){last=sync=activityTime();locked.value=false;family.value=f}
function opened(s:Session,m:Member){last=sync=activityTime();member.value=m;session.value=s;family.value=null;locked.value=false;void loadPending()}
function unlocked(s:Session){last=sync=activityTime();session.value=s;locked.value=false;void loadPending()}
function exitedLocked(){locked.value=false;family.value=null;member.value=null;pendingAlerts.value=[];lockedAlerting.value=false}
async function switchMember(){
 if(!session.value)return
 const token=session.value.token
  switching.value=true;session.value=null;member.value=null;pendingAlerts.value=[]
 try{
  const f=await invoke<Family>('leave',{token})
  if(switching.value)authenticated(f)
 }catch{await lock()}finally{switching.value=false}
}
let pendingRequest=0
async function loadPending(){
 const request=++pendingRequest,owner=member.value,token=session.value?.token
 try{
   if(token){
    const rows=await invoke<PendingAlert[]>('pending_alerts',{token})
    if(request===pendingRequest&&owner===member.value&&token===session.value?.token)pendingAlerts.value=rows
   }else if(locked.value){
    const alerting=await invoke<boolean>('locked_alert_status')
    if(request===pendingRequest&&owner===member.value&&locked.value)lockedAlerting.value=alerting
   }
 }catch{}
}
async function acknowledge(key:string){
 const token=session.value?.token
 if(!token)return
 try{
  await invoke('acknowledge_alert',{token,key})
  if(session.value?.token===token){++pendingRequest;pendingAlerts.value=pendingAlerts.value.filter(p=>p.key!==key)}
 }catch{void loadPending()}
}
function alertOpened(){void loadPending()}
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
 else if(locked.value)void invoke('suspend_alerts').then(()=>{if(locked.value)void loadPending()}).catch(()=>{})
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
 if(lockIfIdle(sample)){event.stopImmediatePropagation();return}
 last=sample
 if(elapsedSince(sync,sample)>30_000){
 sync=last
 invoke('touch',{token}).catch(()=>{if((session.value?.token??family.value?.token)===token)void lock()})
 }
}
let pendingTimer=0,clockTimer=0
onMounted(()=>{
 void updater.loadInfo()
 media.addEventListener('change',apply)
 events.forEach(e=>window.addEventListener(e,activity,{capture:true,passive:true}))
 window.addEventListener('hd-alert-open',alertOpened)
 window.addEventListener('hd-session-lock',lock)
 window.addEventListener('hd-clock-changed',clockChanged)
 document.addEventListener('visibilitychange',checkResume)
 window.addEventListener('focus',checkResume)
 window.addEventListener('pageshow',checkResume)
 timer=window.setInterval(()=>lockIfIdle(),2000)
 pendingTimer=window.setInterval(()=>{if(session.value||locked.value)void loadPending()},2000)
 zone=zoneNow();clockTimer=window.setInterval(clockMoved,30000)
 void loadPending()
})
onUnmounted(()=>window.removeEventListener('hd-session-lock',lock))
onUnmounted(()=>{clearInterval(timer);clearInterval(pendingTimer);clearInterval(clockTimer);cancelClockRetry();media.removeEventListener('change',apply);events.forEach(e=>window.removeEventListener(e,activity,true));window.removeEventListener('hd-alert-open',alertOpened);window.removeEventListener('hd-clock-changed',clockChanged);document.removeEventListener('visibilitychange',checkResume);window.removeEventListener('focus',checkResume);window.removeEventListener('pageshow',checkResume)})
</script>
<template><ConfigProvider :global-config="dictionaries[locale]">
 <Desk v-if="session&&member" :key="session.token" :session="session" :member="member" v-model:theme="theme" :dark="dark" :pending="pendingAlerts" :program-updates="updater.state.info?.enabled===true" @ack="acknowledge" @refresh-alerts="loadPending" @lock="lock" @family="switchMember"/>
 <Locked v-else-if="locked&&member" :alerting="lockedAlerting" @unlocked="unlocked" @exit="exitedLocked" @medical-reference="openPublicReference"/>
 <Gate v-else-if="!switching" :key="family?.username" :family="family" :program-updates="signedOut&&updater.state.info?.enabled===true" :installing-update="updater.state.phase==='installing'" :update-notice="updateNotice" @program-update="openProgramUpdate" @authenticated="authenticated" @opened="opened" @lock="lock" @signedout="exitedLocked" @medical-reference="openPublicReference"/>
 <P2Dialog v-if="updateOpen&&signedOut" :visible="true" :header="t('appUpdateTitle')" :footer="false" width="min(540px,94vw)" destroy-on-close :close-on-overlay-click="false" :close-btn="updater.state.phase!=='installing'" :close-on-esc-keydown="updater.state.phase!=='installing'" @close="closeProgramUpdate">
  <ProgramUpdate :updater="updater"/>
 </P2Dialog>
 <P2Dialog v-if="publicReference&&!session" :visible="true" :header="locale==='zh'?'医学参考':'Medical reference'" :footer="false" width="min(920px,94vw)" destroy-on-close @close="closePublicReference">
  <PublicReference/>
 </P2Dialog>
</ConfigProvider></template>
