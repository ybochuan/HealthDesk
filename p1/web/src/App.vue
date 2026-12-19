<script setup lang="ts">
import {ref,watch,onMounted,onUnmounted} from 'vue'
import {useI18n} from 'vue-i18n'
import {invoke} from '@tauri-apps/api/core'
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
const {locale}=useI18n()
// TDesign ships readonly locale tables, while ConfigProvider accepts mutable arrays.
const dictionaries:Record<string,GlobalConfigProvider>={zh:JSON.parse(JSON.stringify(zh)),en:JSON.parse(JSON.stringify(en))}
const session=ref<Session|null>(null),theme=ref(localStorage.getItem('theme')||'system'),dark=ref(false)
const locked=ref(false),pendingAlerts=ref<PendingAlert[]>([])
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
let last=0,sync=0,timer=0
const events=['pointerdown','keydown','wheel','pointermove'] as const
async function lock(){
 if(!session.value&&!family.value&&!switching.value)return
 const same=!!session.value
 session.value=null;family.value=null;if(!same)member.value=null;switching.value=false;locked.value=same
 try{await invoke('lock')}catch{location.reload()}
 void loadPending()
}
function authenticated(f:Family){last=sync=Date.now();locked.value=false;family.value=f}
function opened(s:Session,m:Member){last=sync=Date.now();member.value=m;session.value=s;family.value=null;locked.value=false;void loadPending()}
function unlocked(s:Session){last=sync=Date.now();session.value=s;locked.value=false;void loadPending()}
function exitedLocked(){locked.value=false;family.value=null;member.value=null;pendingAlerts.value=[]}
async function switchMember(){
 if(!session.value)return
 const token=session.value.token
  switching.value=true;session.value=null;member.value=null;pendingAlerts.value=[]
 try{
  const f=await invoke<Family>('leave',{token})
  if(switching.value)authenticated(f)
 }catch{await lock()}finally{switching.value=false}
}
async function loadPending(){
 try{pendingAlerts.value=await invoke<PendingAlert[]>('pending_alerts')}catch{}
}
async function acknowledge(key:string){
 try{await invoke('acknowledge_alert',{key});pendingAlerts.value=pendingAlerts.value.filter(p=>p.key!==key)}catch{}
}
function alertOpened(){void loadPending()}
let zone=''
const zoneNow=()=>Intl.DateTimeFormat().resolvedOptions().timeZone+'|'+new Date().getTimezoneOffset()
function clockChanged(){
 if(session.value)void invoke('retime_alerts',{token:session.value.token}).catch(()=>{})
 else if(locked.value)void invoke('suspend_alerts').catch(()=>{})
}
function clockMoved(){
 const z=zoneNow();if(z===zone)return
 zone=z
 clockChanged()
}
watch(locale,v=>{void invoke('alert_language',{english:v==='en'}).catch(()=>{})},{immediate:true})
function activity(){
 const token=session.value?.token??family.value?.token
 if(!token)return
 if(Date.now()-last>=900000){void lock();return}
 last=Date.now()
 if(last-sync>30000){
 sync=last
 invoke('touch',{token}).catch(()=>{if((session.value?.token??family.value?.token)===token)void lock()})
 }
}
let pendingTimer=0,clockTimer=0
onMounted(()=>{
 media.addEventListener('change',apply)
 events.forEach(e=>window.addEventListener(e,activity,{capture:true,passive:true}))
 window.addEventListener('hd-alert-open',alertOpened)
 window.addEventListener('hd-clock-changed',clockChanged)
 timer=window.setInterval(()=>{if((session.value||family.value)&&Date.now()-last>=900000)void lock()},2000)
 pendingTimer=window.setInterval(()=>{if(session.value||locked.value)void loadPending()},2000)
 zone=zoneNow();clockTimer=window.setInterval(clockMoved,30000)
 void loadPending()
})
onUnmounted(()=>{clearInterval(timer);clearInterval(pendingTimer);clearInterval(clockTimer);media.removeEventListener('change',apply);events.forEach(e=>window.removeEventListener(e,activity,true));window.removeEventListener('hd-alert-open',alertOpened);window.removeEventListener('hd-clock-changed',clockChanged)})
</script>
<template><ConfigProvider :global-config="dictionaries[locale]">
 <Desk v-if="session&&member" :key="session.token" :session="session" :member="member" v-model:theme="theme" :dark="dark" :pending="pendingAlerts" @ack="acknowledge" @lock="lock" @family="switchMember"/>
 <Locked v-else-if="locked&&member" :alerting="pendingAlerts.length>0" @unlocked="unlocked" @exit="exitedLocked"/>
 <Gate v-else-if="!switching" :key="family?.username" :family="family" @authenticated="authenticated" @opened="opened" @lock="lock" @signedout="exitedLocked"/>
</ConfigProvider></template>
