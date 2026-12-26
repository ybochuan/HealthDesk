<script setup lang="ts">
import {computed,watch,nextTick,onBeforeUnmount,onMounted,ref,shallowRef} from 'vue'
import {invoke} from '@tauri-apps/api/core'
import {useI18n} from 'vue-i18n'
import {errorMessageKey,isLockedError,normalizeError} from './errors'
import type {Family,Member} from './model'
const props=defineProps<{family:Family;readGeneration:()=>number;reviewScope?:boolean;refreshScope:()=>Promise<void>}>()
const emit=defineEmits<{lock:[],publishing:[value:boolean]}>()
const {t}=useI18n()
type Scope={digest:string;selfSourceMemberId:string;includesHouseholdCabinet:boolean;members:Array<Pick<Member,'name'|'label'|'role'|'state'>&{sourceMemberId:string}>}
const token=props.family.token,account=props.family.accountId,epoch=props.readGeneration()
let alive=true
const current=()=>alive&&props.readGeneration()===epoch&&props.family.token===token&&props.family.accountId===account
const mode=ref<''|'create'|'restore'>(props.reviewScope?'create':''),busy=ref(false),error=ref(props.reviewScope?'fbUnavailableReview':''),saved=ref(''),restored=ref('')
const files=ref<string[]>([]),id=ref(''),scope=shallowRef<Scope>()
const listState=ref<'idle'|'loading'|'ready'|'failed'>('idle'),listError=ref('')
const memberIds=ref<string[]>([]),pass=ref(''),repeat=ref(''),username=ref(''),newPass=ref(''),confirmed=ref(false)
const unavailable=computed(()=>props.family.members.filter(m=>!m.profileAvailable))
const missingSelf=computed(()=>unavailable.value.some(m=>m.id===props.family.selfMemberId))
const partial=ref(false)
watch(()=>unavailable.value.map(m=>m.id).sort().join(','),()=>{partial.value=false},{flush:'sync'})
const heading=ref<HTMLElement>(), opener=shallowRef<HTMLElement>()
const validId=(value:string)=>/^[0-9a-f]{32}$/.test(value)
function resetConfirmation(){scope.value=undefined;username.value=newPass.value=repeat.value='';confirmed.value=false}
function clear(){partial.value=false;resetConfirmation();memberIds.value=[];pass.value='';id.value='';files.value=[];listState.value='idle';listError.value=''}
onBeforeUnmount(()=>{alive=false;clear();saved.value=restored.value='';opener.value=undefined})
function focusHeading(){void nextTick(()=>heading.value?.focus())}
onMounted(()=>{if(props.reviewScope)focusHeading()})
async function run(fn:()=>Promise<void>){
 if(!current()||busy.value)return
 busy.value=true;error.value=''
 try{await fn()}catch(e){if(current()){if(isLockedError(e))emit('lock');else error.value=mode.value==='create'&&normalizeError(e).code==='restore.conflict'?'fbUnavailableReview':errorMessageKey(e)}}finally{if(current())busy.value=false}
}
// A confirmed native publication may finish even if its Vue view is dismissed.
// Keep its receipt visible; this never prevents system/session lock.
async function publish(fn:()=>Promise<void>){
 if(!current()||busy.value)return
 emit('publishing',true)
 try{await run(fn)}finally{if(current())emit('publishing',false)}
}
async function list(){
 listState.value='loading';listError.value=''
 try{
  const ids=await invoke<string[]>('list_family_backups',{token})
  if(current()){
   files.value=ids.filter(validId)
   if(!files.value.includes(id.value)){id.value=files.value[0]??'';pass.value=''}
   listState.value='ready'
  }
 }catch(e){
  if(!current()||isLockedError(e))throw e
  files.value=[];id.value='';pass.value=''
  listState.value='failed';listError.value=errorMessageKey(e)
 }
}
function open(next:'create'|'restore',event:MouseEvent){
 if(busy.value)return
 clear();opener.value=event.currentTarget as HTMLElement;mode.value=next;error.value=saved.value=restored.value='';focusHeading()
 if(next==='restore')void run(list)
}
function close(){
 clear();mode.value='';error.value=''
 void nextTick(()=>{if(opener.value?.isConnected)opener.value.focus();else heading.value?.focus()})
}
const validPass=(v:string)=>[...v.trim()].length>=10&&new TextEncoder().encode(v).length<=512&&!v.includes('\0')
function create(){
 if(missingSelf.value||unavailable.value.length&&!partial.value){error.value='fbUnavailableReview';return}
 if(!validPass(pass.value)||pass.value!==repeat.value){error.value='fbInvalidPass';return}
 void publish(async()=>{
  const ids=[props.family.selfMemberId,...memberIds.value.filter(x=>x!==props.family.selfMemberId)]
  const secret=pass.value
  pass.value=repeat.value=''
  try{
   const result=await invoke<string>('backup_family',{token,memberIds:ids,omittedUnavailable:partial.value?unavailable.value.map(m=>m.id):[],pass:secret})
   if(current()){close();if(validId(result))saved.value=result;else error.value='errAppUnexpected'}
  }catch(e){
   if(!current())return
   if(normalizeError(e).code!=='restore.conflict')throw e
   // The reviewed scope is stale. Discard selections and secrets, acquire a new
   // authoritative menu ticket and require a fresh explicit review, not an automatic retry.
   clear();await props.refreshScope()
  }
 })
}
function preview(){
 if(listState.value!=='ready'||!validId(id.value)||!pass.value)return
 resetConfirmation()
 void run(async()=>{
  try {
   const result=await invoke<Scope>('preview_family_backup',{token,id:id.value,pass:pass.value})
   if(current()){scope.value=result;focusHeading()}
  }catch(e){pass.value='';throw e}
 })
}
function restore(){
 const expectedDigest=scope.value?.digest,newUsername=username.value.trim()
 if(!expectedDigest||!confirmed.value)return
 if(!newUsername||newUsername.toLowerCase()===props.family.username.trim().toLowerCase()){error.value='fbDifferentName';return}
 if(!validPass(newPass.value)||newPass.value!==repeat.value){error.value='fbInvalidPass';return}
 if(newPass.value===pass.value){error.value='fbSeparatePass';return}
 void publish(async()=>{
  const credentials={pass:pass.value,newPass:newPass.value}
  pass.value=newPass.value=repeat.value=''
  try{
   const result=await invoke<{newUsername:string}>('restore_family',{token,id:id.value,...credentials,newUsername,expectedDigest})
   if(current()){close();restored.value=result.newUsername}
  }catch(e){
   if(!current())return
   resetConfirmation();focusHeading()
   if(isLockedError(e))throw e
   error.value=normalizeError(e).code==='restore.conflict'?'fbChanged':errorMessageKey(e)
  }
 })
}
function verifyAgain(){resetConfirmation();pass.value='';error.value='';focusHeading()}
</script>
<template>
 <section class="stack family-backup" data-test="family-backup">
  <header><h2 ref="heading" tabindex="-1">{{t(mode==='create'?'fbCreate':scope?'fbScope':mode==='restore'?'fbRestore':'fbTitle')}}</h2><p>{{t('fbIntro')}}</p></header>
  <p v-if="error" role="alert">{{t(error)}}</p>
  <p v-if="saved" role="status">{{t('fbBackedUp',{name:saved})}}</p>
  <p v-if="restored" role="status" data-test="fb-restored">{{t('fbRestored',{name:restored})}}</p>
  <div v-if="!mode" class="row wrap">
   <button type="button" class="primary" data-test="fb-create" @click="open('create',$event)">{{t('fbCreate')}}</button>
   <button type="button" data-test="fb-restore" @click="open('restore',$event)">{{t('fbRestore')}}</button>
   <button type="button" class="link" :disabled="busy" @click="run(()=>invoke('open_family_backup_folder',{token}))">{{t('fbFolder')}}</button>
  </div>
  <form v-else-if="mode==='create'" class="card stack" @submit.prevent="create" autocomplete="off">
   <fieldset :disabled="busy" class="stack"><legend>{{t('fbMembers')}}</legend>
    <label v-for="m in family.members" :key="m.id" class="member">
     <input v-if="m.id===family.selfMemberId" type="checkbox" :data-test="'fb-member-'+m.id" checked disabled />
     <input v-else type="checkbox" :data-test="'fb-member-'+m.id" :disabled="!m.profileAvailable" v-model="memberIds" :value="m.id"/>
     <span>{{m.name}}{{m.label?' · '+m.label:''}} · {{t(m.role)}}<small v-if="!m.profileAvailable"> · {{t('memberFileUnavailable')}}</small><small v-if="m.state==='archived'"> · {{t('memberArchived')}}</small><small v-if="m.id===family.selfMemberId"> · {{t('fbSelf')}}</small></span>
    </label>
   </fieldset>
   <p v-if="missingSelf" role="alert">{{t('fbMissingSelf')}}</p>
   <label v-else-if="unavailable.length"><input type="checkbox" v-model="partial" data-test="fb-confirm-partial"/>
    {{t('fbPartialConsent')}}: {{unavailable.map(m=>[m.name,m.label].filter(Boolean).join(' · ')).join(', ')}}</label>
   <p>{{t('fbCabinet')}}</p><small>{{t('fbPassHint')}}</small>
   <label class="field">{{t('passBackup')}}<input v-model="pass" type="password" required maxlength="512" autocomplete="new-password" data-test="fb-pass" :disabled="busy"/></label>
   <label class="field">{{t('confirmPass')}}<input v-model="repeat" type="password" required maxlength="512" autocomplete="new-password" data-test="fb-pass-again" :disabled="busy"/></label>
   <div class="row wrap"><button class="primary" :disabled="busy||missingSelf||!!unavailable.length&&!partial" data-test="fb-create-submit">{{t('fbCreate')}}</button><button type="button" :disabled="busy" @click="close">{{t('cancel')}}</button></div>
  </form>
  <form v-else-if="!scope" class="stack card" @submit.prevent="preview" autocomplete="off">
   <p>{{t('fbTransfer')}}</p>
   <div class="row wrap"><button type="button" :disabled="busy" @click="run(()=>invoke('open_family_backup_folder',{token}))">{{t('fbFolder')}}</button><button type="button" :disabled="busy" @click="run(list)">{{t('reload')}}</button></div>
   <p v-if="listState==='loading'" role="status">{{t('waiting')}}</p>
   <p v-else-if="listState==='failed'" role="alert">{{t('fbListFailed')}} {{t(listError)}}</p>
   <p v-else-if="listState==='ready'&&!files.length" role="status">{{t('fbEmpty')}}</p>
   <label class="field">{{t('archive')}}<select v-model="id" data-test="fb-file" :disabled="busy||listState!=='ready'" @change="pass=''"><option v-for="f in files" :key="f" :value="f">{{f}}.hdfamily</option></select></label>
   <label class="field">{{t('passBackup')}}<input v-model="pass" type="password" required maxlength="512" autocomplete="off" data-test="fb-pass" :disabled="busy||listState!=='ready'||!id"/></label>
   <div class="row wrap"><button class="primary" data-test="fb-preview" :disabled="busy||listState!=='ready'||!id">{{t('fbPreview')}}</button><button type="button" :disabled="busy" @click="close">{{t('cancel')}}</button></div>
  </form>
  <form v-else class="stack card" @submit.prevent="restore" autocomplete="off">
   <div data-test="fb-scope">
    <ul><li v-for="m in scope.members" :key="m.sourceMemberId">{{m.name}}{{m.label?' · '+m.label:''}} · {{t(m.role)}}<small v-if="m.state==='archived'"> · {{t('memberArchived')}}</small></li></ul>
    <p v-if="scope.includesHouseholdCabinet">{{t('fbCabinet')}}</p><small>{{t('fbPrivateHint')}}</small>
   </div>
   <label class="field">{{t('fbTarget')}}<input v-model="username" required maxlength="32" autocomplete="off" data-test="fb-username" :disabled="busy" @input="confirmed=false"/></label>
   <label class="field">{{t('fbNewPass')}}<input v-model="newPass" type="password" required maxlength="512" autocomplete="new-password" data-test="fb-new-pass" :disabled="busy" @input="confirmed=false"/></label>
   <label class="field">{{t('confirmPass')}}<input v-model="repeat" type="password" required maxlength="512" autocomplete="new-password" data-test="fb-pass-again" :disabled="busy" @input="confirmed=false"/></label>
   <label class="member"><input v-model="confirmed" type="checkbox" :disabled="busy" data-test="fb-confirm"/> {{t('fbConsent')}}</label>
   <div class="row wrap"><button class="primary" data-test="fb-restore-submit" :disabled="busy||!confirmed">{{t('fbRestore')}}</button><button type="button" :disabled="busy" @click="verifyAgain">{{t('lotBack')}}</button><button type="button" :disabled="busy" @click="close">{{t('cancel')}}</button></div>
  </form>
 </section>
</template>
<style scoped>
.family-backup,.family-backup>* {min-width:0;overflow-wrap:anywhere}
.family-backup .card {padding:clamp(12px,3vw,24px)}
.family-backup fieldset {min-width:0;border:1px solid var(--edge);border-radius:10px;padding:10px}
.family-backup h2,.family-backup p {margin:0}
.family-backup .field,.family-backup .field>* {width:100%;min-width:0}
.family-backup button {height:auto;min-height:36px;white-space:normal;text-align:start}
.family-backup .member {display:flex;align-items:baseline;gap:8px}
.family-backup input[type=checkbox] {flex:none}
</style>
