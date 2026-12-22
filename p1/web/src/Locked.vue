<script setup lang="ts">
import {ref,onBeforeUnmount} from 'vue'
import {useI18n} from 'vue-i18n'
import {invoke} from '@tauri-apps/api/core'
import {errorMessageKey} from './errors.ts'
import {LockKeyhole,ArrowRight,LogOut} from 'lucide-vue-next'
import TInput from 'tdesign-vue-next/es/input'
import WelcomeArt from './WelcomeArt.vue'
import BrandMark from './BrandMark.vue'
import {sessionMember} from './family-members'
import type {Member,Session} from './model'
const props=defineProps<{alerting?:boolean,memberId:string,readGeneration:()=>number}>()
const emit=defineEmits<{'medical-reference':[event:MouseEvent],unlocked:[session:Session,member:Member],exit:[]}>()
const {t,locale}=useI18n()
const busy=ref(false),invalidContext=ref(false),error=ref(''),password=ref(''),passwordField=ref<HTMLElement|null>(null)
const focusPassword=()=>passwordField.value?.querySelector('input')?.focus()
const onAlertOpen=()=>focusPassword()
window.addEventListener('hd-alert-open',onAlertOpen)
let alive=true
onBeforeUnmount(()=>{alive=false;password.value='';window.removeEventListener('hd-alert-open',onAlertOpen)})
async function resume(){
 if(busy.value||invalidContext.value||!password.value)return
 busy.value=true;error.value=''
 const stamp=props.readGeneration(),current=()=>alive&&props.readGeneration()===stamp
 const pass=password.value;password.value=''
 try{
  const expected=props.memberId
  const session=await invoke<Session>('resume_locked',{pass})
  if(!current()||props.memberId!==expected)return
  const member=sessionMember(session,expected)
  if(!member){
   invalidContext.value=true
   await invoke('logout')
   if(current())emit('exit')
   return
  }
  emit('unlocked',session,member)
 }
 catch(e){if(current())error.value=errorMessageKey(e)}
 finally{busy.value=false;if(current())focusPassword()}
}
async function logout(){
 if(busy.value)return
 const stamp=props.readGeneration(),current=()=>alive&&props.readGeneration()===stamp
 busy.value=true;error.value=''
 try{await invoke('logout');if(current())emit('exit')}
 catch(e){if(current())error.value=errorMessageKey(e)}
 finally{busy.value=false}
}
</script>
<template>
<main class="gate" data-test="locked"><section class="entry card">
 <div class="welcome"><div class="brand"><BrandMark/></div>
 <div class="identity"><LockKeyhole :size="16"/>{{t('offline')}}</div>
 <div class="tagline"><h2>{{t('lockedTitle')}}</h2><p>{{t('lockedHint')}}</p></div>
 <WelcomeArt/></div>
 <form class="stack" @submit.prevent="resume" autocomplete="off">
  <div class="spread"><h1>{{t('lockedTitle')}}</h1><button type="button" class="link" @click="locale=locale==='en'?'zh':'en'">{{locale==='zh'?'English':'中文'}}</button></div>
  <label ref="passwordField" class="field" data-test="locked-password">{{t('accountPass')}}<TInput v-model="password" size="large" type="password" autocomplete="current-password" :maxlength="512"/></label>
  <p v-if="alerting" role="status">{{t('lockedAlert')}}</p>
  <p v-if="error" role="alert">{{t(error)}}</p>
  <button class="primary" data-test="resume-locked" type="submit" :disabled="busy||invalidContext||!password">{{t(busy?'waiting':'unlock')}}<ArrowRight :size="17"/></button>
  <button class="link" data-test="locked-logout" type="button" :disabled="busy" @click="logout"><LogOut :size="16"/>{{t('signOut')}}</button>
   <button type="button" class="link" data-test="public-medical-reference" :disabled="busy" @click="emit('medical-reference',$event)">{{locale==='zh'?'查阅医学参考':'Browse medical reference'}}</button>
 </form>
</section></main>
</template>
<style scoped>
.tagline{margin-top:44px}.tagline h2{font-size:23px;line-height:1.45;letter-spacing:-.5px}.tagline p{color:var(--muted);line-height:1.65;margin-top:10px}
.welcome .hills{min-height:155px}.welcome .hills :deep(svg){height:100%;width:100%}
@media(max-height:600px){.gate{padding:8px}.entry form{gap:9px;padding:16px 24px}.entry form h1{font-size:21px}.tagline{margin-top:22px}.welcome .hills{min-height:110px}}
@media(max-width:719px){.tagline{display:none}}
</style>
