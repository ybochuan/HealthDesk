<script setup lang="ts">
import {computed,ref,onBeforeUnmount,watch} from 'vue'
import {useI18n} from 'vue-i18n'
import {invoke} from '@tauri-apps/api/core'
import {FolderOpen,RefreshCw,LockKeyhole,ArrowRight,UserPlus,LogOut,ChevronRight,ArrowLeft,UserRound} from 'lucide-vue-next'
import TInput from 'tdesign-vue-next/es/input'
import WelcomeArt from './WelcomeArt.vue'
import BrandMark from './BrandMark.vue'
import {isLockedError,presentError} from './errors.ts'
import type {Session,Family,Member} from './model'
const props=defineProps<{family:Family|null,programUpdates?:boolean,installingUpdate?:boolean,updateNotice?:string}>()
const emit=defineEmits<{'medical-reference':[event:MouseEvent],'program-update':[event:MouseEvent],authenticated:[family:Family],opened:[session:Session,member:Member],lock:[],signedout:[]}>()
const {t,locale}=useI18n()
const mode=ref<'login'|'register'|'family'|'addMember'|'manageCopies'>(props.family?'family':'login')
const username=ref(''),password=ref(''),again=ref(''),error=ref(''),busy=ref(false)
const role=ref('parent'),name=ref(''),source=ref('')
const sources=computed(()=>({restore:props.family?.backups??[],legacy:props.family?.legacy.profiles??[],oldBackup:props.family?.legacy.backups??[]}))
const kind=ref<keyof typeof sources.value>(sources.value.restore.length?'restore':sources.value.legacy.length?'legacy':sources.value.oldBackup.length?'oldBackup':'restore')
const files=computed(()=>sources.value[kind.value])
watch(files,f=>{source.value=f[0]??'';password.value='';error.value=''},{immediate:true})
let alive=true
function clear(){password.value='';again.value='';error.value='';name.value=''}
onBeforeUnmount(()=>{alive=false;clear()})
function change(next:typeof mode.value){if(!busy.value){clear();mode.value=next}}
async function run(action:()=>Promise<void>){
 if(busy.value)return
 busy.value=true;error.value=''
 try{await action()}catch(e){
  if(!alive)return
  if(isLockedError(e))emit('lock')
  else error.value=presentError(e).messageKey
 }finally{busy.value=false}
}
async function submit(){
 if(props.installingUpdate)return
 const f=props.family
 if(!f){
  if(!username.value.trim()){error.value=presentError('member.nameInvalid').messageKey;return}
  if(Array.from(password.value.trim()).length<10){error.value=presentError('auth.passwordInvalid').messageKey;return}
  if(mode.value==='register'&&password.value!==again.value){error.value='passDiff';return}
  await run(async()=>{
   const data=await invoke<Family>('authenticate',{username:username.value.trim(),pass:password.value,register:mode.value==='register'})
   if(alive)emit('authenticated',data)
  })
 }else if(mode.value==='addMember'||mode.value==='manageCopies'){
  const copy=mode.value==='manageCopies'
  if(!name.value.trim()){error.value=presentError('member.nameInvalid').messageKey;return}
  await run(async()=>{
   const updated=await invoke<Family>('add_member',{token:f.token,name:name.value.trim(),role:copy?kind.value:role.value,source:copy?source.value:'',pass:copy?password.value:''})
   if(alive){clear();mode.value='family';emit('authenticated',updated)}
  })
 }
}
function enter(member:Member){
 void run(async()=>{
  const s=await invoke<Session>('enter',{token:props.family!.token,member:member.id})
  if(alive)emit('opened',s,member)
 })
}
function refresh(){
 void run(async()=>{
  const f=await invoke<Family>('refresh_family',{token:props.family!.token})
  if(alive){emit('authenticated',f)}
 })
}
async function signOut(){
 await run(async()=>{await invoke('logout');if(alive)emit('signedout')})
}
</script>
<template>
<main class="gate">
 <section class="entry card">
  <div class="welcome">
   <div class="brand"><BrandMark/></div>
   <div class="identity"><LockKeyhole :size="16"/>{{t('offline')}}</div>
   <div class="tagline"><h2>{{t('authTitle')}}</h2><p>{{t('authSub')}}</p></div>
   <WelcomeArt/>
  </div>
  <form class="stack" @submit.prevent="submit" autocomplete="off">
   <div class="spread"><h1>{{t(mode==='login'?'welcomeBack':mode==='register'?'signUp':mode)}}</h1>
   <button type="button" class="link" @click="locale=locale==='en'?'zh':'en'">{{locale==='zh'?'English':'中文'}}</button></div>
   <template v-if="!family">
    <div class="segment"><button v-for="m in (['login','register'] as const)" :key="m" type="button" :class="{on:m===mode}" :aria-pressed="m===mode" :disabled="busy" @click="change(m)">{{t(m)}}</button></div>
    <label class="field" data-test="username">{{t('userName')}}<TInput v-model="username" size="large" placeholder="" :maxlength="32" autocomplete="off"/></label>
    <label class="field">{{t('accountPass')}}<TInput v-model="password" size="large" type="password" placeholder="" autocomplete="off"/></label>
    <label v-if="mode==='register'" class="field">{{t('confirmPass')}}<TInput v-model="again" size="large" type="password" placeholder="" autocomplete="off"/></label>
    <small>{{t(mode==='register'?'signHint':'authHint')}}</small>
   </template>
   <template v-else-if="mode==='family'">
    <div class="spread"><strong>{{family.username}}</strong><button type="button" class="link" data-test="signout" @click="signOut"><LogOut :size="16"/>{{t('signOut')}}</button></div>
    <small>{{t('memberHint')}}</small>
    <div class="people">
     <button type="button" class="person" v-for="m in family.members" :key="m.id" @click="enter(m)" :disabled="busy">
      <UserRound/><b>{{m.name}}</b><small>{{t(m.role==='restore'?'restoreCopy':m.role)}}</small><ChevronRight/>
     </button>
    </div>
    <button type="button" class="primary" data-test="add-member" :disabled="busy" @click="change('addMember')"><UserPlus/>{{t('addMember')}}</button>
    <button type="button" class="link" data-test="copies" :disabled="busy" @click="change('manageCopies')">{{t('manageCopies')}}</button>
   </template>
   <template v-else>
    <button type="button" class="link return" @click="change('family')"><ArrowLeft :size="16"/>{{t('familyBack')}}</button>
    <label class="field" data-test="member-name">{{t(mode==='addMember'?'memberName':'copyName')}}<TInput v-model="name" :maxlength="32" placeholder="" size="large"/></label>
    <template v-if="mode==='addMember'">
     <label class="field">{{t('relation')}}<select v-model="role"><option v-for="r in ['parent','partner','child','otherRole']" :key="r" :value="r">{{t(r)}}</option></select></label>
     <small>{{t('familyHelp')}}</small>
    </template>
    <template v-else>
     <label class="field">{{t('copyType')}}<select v-model="kind"><option v-for="(_,k) in sources" :key="k" :value="k">{{t(k==='restore'?'restoreCopy':k)}}</option></select></label>
     <label class="field">{{t(kind==='legacy'?'profile':'archive')}}<select v-model="source"><option v-for="id in files" :key="id" :value="id">{{id}}{{kind==='legacy'?'':'.hdb'}}</option></select></label>
     <div v-if="kind==='restore'" class="row wrap"><button type="button" class="link" @click="run(()=>invoke('backup_folder',{token:family!.token}))"><FolderOpen :size="16"/>{{t('folder')}}</button><button type="button" :disabled="busy" @click="refresh"><RefreshCw :size="16"/>{{t('reload')}}</button></div>
     <label class="field">{{t(kind==='legacy'?'pass':'passBackup')}}<TInput type="password" v-model="password" placeholder="" autocomplete="off"/></label>
     <small>{{t('copyHint')}}</small>
    </template>
   </template>
   <p v-if="error" role="alert">{{t(error)}}</p>
   <button v-if="mode!=='family'" class="primary" type="submit" :disabled="busy||installingUpdate||(mode==='manageCopies'&&!source)">{{t(busy?'waiting':mode==='manageCopies'?'copyAction':mode)}}<ArrowRight :size="17"/></button>
   <button type="button" class="link" data-test="public-medical-reference" :disabled="busy" @click="emit('medical-reference',$event)">{{locale==='zh'?'查阅医学参考':'Browse medical reference'}}</button>
   <button v-if="programUpdates&&!family" type="button" class="link" aria-haspopup="dialog" data-test="program-update-open" :disabled="busy||installingUpdate" @click="emit('program-update',$event)"><RefreshCw :size="16" aria-hidden="true"/>{{t('appUpdateTitle')}}</button>
   <small v-if="programUpdates&&updateNotice" class="update-notice" role="status" data-test="program-update-startup-notice">{{updateNotice}}</small>
  </form>
 </section>
</main>
</template>
<style scoped>
.tagline{margin-top:44px}
.tagline h2{font-size:23px;line-height:1.45;letter-spacing:-.5px}
.tagline p{color:var(--muted);line-height:1.65;margin-top:10px}
.welcome .hills{min-height:155px}.welcome .hills :deep(svg){height:100%;width:100%}
.people{display:grid;gap:8px;max-height:38vh;overflow:auto}
.person{border:1px solid var(--edge);padding:12px;display:flex;gap:12px}
.person:hover,.person:focus-visible{background:var(--tint);border-color:var(--main)}
.person b,.spread strong{overflow-wrap:anywhere;margin-right:auto}
.person svg{color:var(--main);flex:none}
.return{justify-self:start;padding:0}
.gate select{min-width:0;width:100%}
.gate .field{min-width:0}
.gate small{line-height:1.5}
.update-notice{color:var(--muted);overflow-wrap:anywhere}
@media(max-height:600px){.gate{padding:8px}.entry form{gap:9px;padding:16px 24px}.entry form h1{font-size:21px}.tagline{margin-top:22px}.welcome .hills{min-height:110px}}
@media(max-width:719px){.tagline{display:none}}
</style>
