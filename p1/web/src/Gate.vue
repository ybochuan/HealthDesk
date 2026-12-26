<script setup lang="ts">
import {computed,ref,onDeactivated,onBeforeUnmount,onMounted,watch,nextTick} from 'vue'
import {useI18n} from 'vue-i18n'
import {invoke} from '@tauri-apps/api/core'
import {FolderOpen,RefreshCw,LockKeyhole,ArrowRight,UserPlus,LogOut,ChevronRight,ArrowLeft,UserRound} from 'lucide-vue-next'
import TInput from 'tdesign-vue-next/es/input'
import WelcomeArt from './WelcomeArt.vue'
import BrandMark from './BrandMark.vue'
import {isLockedError,presentError} from './errors.ts'
import {editableRoles,nameIssue,originKey,memberDisplayName,sameMenu,editArgs,transitionArgs,sessionMember} from './family-members'
import type {Session,Family,Member,MemberRole} from './model'
import type {FamilyGateEntry} from './settings-destinations'
const props=defineProps<{family:Family|null,initialMode?:FamilyGateEntry,r3Candidate?:boolean,readGeneration:()=>number,beginMenuTransition:()=>()=>void,programUpdates?:boolean,installingUpdate?:boolean,updateBusy?:boolean,updateNotice?:string}>()
const emit=defineEmits<{'r3-family':[event:MouseEvent],'offline-family-import':[event:MouseEvent],'family-backup':[event:MouseEvent],'family-storage':[event:MouseEvent],'household-cabinet':[event:MouseEvent],'medical-reference':[event:MouseEvent],'program-update':[event:MouseEvent],'landing-used':[],authenticated:[family:Family],opened:[session:Session,member:Member],lock:[],signedout:[]}>()
const {t,locale}=useI18n()
const mode=ref<'login'|'register'|'family'|'addMember'|'manageCopies'|'manageMembers'|'editMember'|'memberArchive'|'memberRestore'|'accountSecurity'>(props.family?props.initialMode??'family':'login')
onMounted(()=>{emit('landing-used');if(props.family&&mode.value!=='family')void nextTick(()=>heading.value?.focus())})
const currentPass=ref('')
const username=ref(''),password=ref(''),again=ref(''),error=ref(''),busy=ref(false)
const role=ref<MemberRole>('parent'),name=ref(''),label=ref(''),source=ref('')
const original=ref<Member|null>(null),latest=ref<Member|null>(null),needsReview=ref(false)
const tab=ref<'active'|'archived'>('active'),heading=ref<HTMLElement>(),manageButton=ref<HTMLElement>()
const active=computed(()=>props.family?.members.filter(m=>m.state==='active')??[])
const archived=computed(()=>props.family?.members.filter(m=>m.state==='archived')??[])
const isSelf=computed(()=>!!original.value&&original.value.id===props.family?.selfMemberId)
let listOpener:HTMLElement|null=null
function loadDraft(m:Member){original.value={...m};name.value=m.name;label.value=m.label;role.value=m.role}
function manage(m:Member,event:MouseEvent){
 if(busy.value)return
 listOpener=event.currentTarget as HTMLElement
 change(m.state==='active'?'editMember':'memberRestore');loadDraft(m)
}
function backToList(){
 if(busy.value)return
 change('manageMembers')
 void nextTick(()=>{
  const el=listOpener
  if(el?.isConnected)el.focus()
  else {const target=document.getElementById('hd-member-'+(el?.dataset.memberId??''));if(target)target.focus()}
 })
}
function familyBack(){
 const from=mode.value;change('family')
 void nextTick(()=>{if(from==='manageMembers')manageButton.value?.focus()})
}
function stateConfirm(){
 if(!original.value||isSelf.value||busy.value||needsReview.value)return
 mode.value='memberArchive';error.value=''
 void nextTick(()=>heading.value?.focus())
}

const files=computed(()=>props.family?.backups??[])
watch(files,f=>{source.value=f[0]??'';if(mode.value==='manageCopies'){password.value='';error.value=''}},{immediate:true})
let alive=true
function clear(){currentPass.value='';password.value='';again.value='';error.value='';name.value='';label.value='';role.value='parent';original.value=null;latest.value=null;needsReview.value=false}
onDeactivated(()=>{currentPass.value='';password.value='';again.value=''})
onBeforeUnmount(()=>{alive=false;clear();listOpener=null})
function change(next:typeof mode.value){if(!busy.value){clear();mode.value=next;void nextTick(()=>heading.value?.focus())}}
async function run(action:(current:()=>boolean)=>Promise<void>,rotatesMenu=false){
 if(busy.value)return
 const before=props.family,stamp=props.readGeneration()
 const current=()=>alive&&props.readGeneration()===stamp&&(before?sameMenu(before,props.family):!props.family)
 busy.value=true;error.value=''
 const finish=before&&rotatesMenu?props.beginMenuTransition():undefined
 try{await action(current)}catch(e){
  if(!current())return
  const shown=presentError(e)
  if(isLockedError(e))emit('lock')
  else if(original.value&&['record.revisionConflict','record.stateConflict'].includes(shown.code)){
    needsReview.value=true;latest.value=null;error.value=mode.value==='editMember'?'memberReview':'memberConflictState'
  }else error.value=shown.messageKey
 }finally{finish?.();if(alive)busy.value=false}
}
// Includes enter, menu refresh and mutations which return a newly issued Family.
const rotateMenu=(action:(current:()=>boolean)=>Promise<void>)=>run(action,true)
function accept(f:Family,next:'family'|'manageMembers'){
 emit('authenticated',f);clear();mode.value=next
 void nextTick(()=>heading.value?.focus())
}
async function revise(){
 const f=props.family,m=original.value
 if(!f||!m||needsReview.value)return
 const edit=mode.value==='editMember'
 if(edit){
  const issue=nameIssue(f.members,name.value,label.value,m.id)
  if(issue){error.value=issue;return}
 }
 const args=edit?editArgs(f,m,{name:name.value,role:role.value,label:label.value}):transitionArgs(f,m,mode.value==='memberArchive')
 if(!args)return
 await rotateMenu(async current=>{
  const result=await invoke<Family>(edit?'edit_member':'change_member_state',args)
  if(current())accept(result,'manageMembers')
 })
}
async function reviewLatest(){
 const f=props.family,m=original.value
 if(!f||!m)return
 await rotateMenu(async current=>{
  const fresh=await invoke<Family>('refresh_family',{token:f.token})
  if(!current())return
  emit('authenticated',fresh)
  if(mode.value!=='editMember'){clear();mode.value='manageMembers';void nextTick(()=>heading.value?.focus());return}
  const row=fresh.members.find(v=>v.id===m.id)
  if(!row||row.state!=='active'){latest.value=null;error.value='memberNoLongerActive';return}
  latest.value={...row};error.value='memberReview'
 })
}
function keepDraft(){if(!latest.value)return;original.value=latest.value;latest.value=null;needsReview.value=false;error.value=''}
async function submit(){
 if(props.installingUpdate||props.updateBusy)return
 const f=props.family
 if(!f){
  if(!username.value.trim()){error.value='gateUsernameRequired';return}
  if(Array.from(password.value.trim()).length<10){error.value=mode.value==='login'?(password.value?'gateLoginPasswordCheck':'gateLoginPasswordRequired'):'shortPass';return}
  if(mode.value==='register'&&password.value!==again.value){error.value='passDiff';return}
  await run(async current=>{
   const data=await invoke<Family>('authenticate',{username:username.value.trim(),pass:password.value,register:mode.value==='register'})
   if(current())emit('authenticated',data)
  })
 }else if(mode.value==='accountSecurity'){
  if(!currentPass.value){error.value='gateCurrentPasswordRequired';return}
  if(Array.from(password.value.trim()).length<10){error.value='shortPass';return}
  if(password.value===currentPass.value){error.value='accountSamePass';return}
  if(password.value!==again.value){error.value='passDiff';return}
  await rotateMenu(async current=>{
   try{
    await invoke('change_account_password',{token:f.token,current:currentPass.value,next:password.value})
    if(current())emit('signedout')
   }finally{currentPass.value='';password.value='';again.value=''}
  })
 }else if(mode.value==='addMember'||mode.value==='manageCopies'){
  const copy=mode.value==='manageCopies'
  const issue=nameIssue(f.members,name.value,label.value)
  if(issue){error.value=issue;return}
  await rotateMenu(async current=>{
   const updated=await invoke<Family>('add_member',{token:f.token,name:name.value.trim(),role:copy?'restore':role.value,label:label.value.trim(),source:copy?source.value:'',pass:copy?password.value:''})
   if(current())accept(updated,'family')
  })
 }else if(mode.value==='editMember'||mode.value==='memberArchive'||mode.value==='memberRestore'){await revise()}
}
function enter(member:Member){
 if(member.state!=='active'||!member.profileAvailable)return
 void rotateMenu(async current=>{
  const s=await invoke<Session>('enter',{token:props.family!.token,member:member.id})
  if(!current())return
  const authoritative=sessionMember(s,member.id)
  if(!authoritative){emit('lock');return}
  emit('opened',s,authoritative)
 })
}
function refresh(){
 void rotateMenu(async current=>{
  const f=await invoke<Family>('refresh_family',{token:props.family!.token})
  if(current())emit('authenticated',f)
 })
}
async function signOut(){
 await rotateMenu(async current=>{await invoke('logout');if(current())emit('signedout')})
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
   <div class="spread"><h1 ref="heading" tabindex="-1">{{t(mode==='login'?'welcomeBack':mode==='register'?'signUp':mode)}}</h1>
   <button type="button" class="link" @click="locale=locale==='en'?'zh':'en'">{{locale==='zh'?'English':'中文'}}</button></div>
   <template v-if="!family">
    <div class="segment"><button v-for="m in (['login','register'] as const)" :key="m" type="button" :class="{on:m===mode}" :aria-pressed="m===mode" :disabled="busy" @click="change(m)">{{t(m)}}</button></div>
    <label class="field" data-test="username">{{t('userName')}}<TInput v-model="username" size="large" placeholder="" :maxlength="32" autocomplete="off"/></label>
    <label class="field">{{t('accountPass')}}<TInput v-model="password" size="large" type="password" placeholder="" autocomplete="off"/></label>
    <label v-if="mode==='register'" class="field">{{t('confirmPass')}}<TInput v-model="again" size="large" type="password" placeholder="" autocomplete="off"/></label>
    <small v-if="mode==='register'">{{t('signHint')}}</small>
   </template>
   <template v-else-if="mode==='family'">
    <div class="spread"><strong>{{family.username}}</strong><button type="button" class="link" data-test="signout" @click="signOut"><LogOut :size="16"/>{{t('signOut')}}</button></div>
    <small>{{t('memberHint')}}</small>
    <small v-if="family.restoreCleanupPending" role="status">{{t('fbCleanupPending')}}</small>
    <div class="people">
     <button type="button" class="person" v-for="m in active" :key="m.id" @click="enter(m)" :disabled="busy||!m.profileAvailable">
      <UserRound/><b>{{memberDisplayName(m)}}</b><small>{{t(m.role)}}<template v-if="!m.profileAvailable"> · {{t('memberFileUnavailable')}}</template></small><ChevronRight/>
     </button>
    </div>
    <button type="button" class="outline" data-test="family-storage-menu" :disabled="busy" @click="emit('family-storage',$event)">{{t('settingsCenterRow_data_storage')}}</button>
    <button type="button" class="outline" data-test="family-backup-menu" :disabled="busy" @click="emit('family-backup',$event)">{{t('fbTitle')}}</button>
    <button type="button" class="outline" data-test="offline-family-import-menu" :disabled="busy" @click="emit('offline-family-import',$event)">{{t('offlineFamilyImport')}}</button>
    <button v-if="r3Candidate" type="button" class="outline" data-test="r3-family-menu" :disabled="busy" @click="emit('r3-family',$event)">{{t('r3FamilyTitle')}}</button>
    <button type="button" class="outline" data-test="household-menu" :disabled="busy" @click="emit('household-cabinet',$event)">{{t('hhTitle')}}</button>
    <button type="button" class="primary" data-test="add-member" :disabled="busy" @click="change('addMember')"><UserPlus/>{{t('addMember')}}</button>
    <button type="button" class="link" ref="manageButton" data-test="manage-members" :disabled="busy" @click="tab='active';change('manageMembers')">{{t('manageMembers')}}</button>
    <button type="button" class="link" data-test="account-security" :disabled="busy" @click="change('accountSecurity')">{{t('accountSecurity')}}</button>
    <button type="button" class="link" data-test="copies"  :disabled="busy" @click="change('manageCopies')">{{t('manageCopies')}}</button>
   </template>
   <template v-else-if="mode==='accountSecurity'">
    <button type="button" class="link return" :disabled="busy" @click="familyBack"><ArrowLeft :size="16"/>{{t('familyBack')}}</button>
    <strong>{{family.username}}</strong>
    <small>{{t('accountRecoveryHint')}}</small>
    <button type="button" class="outline" data-test="security-backup" :disabled="busy" @click="clear();emit('family-backup',$event)">{{t('fbTitle')}}</button>
    <label class="field">{{t('accountCurrent')}}<TInput v-model="currentPass" :disabled="busy" type="password" placeholder="" autocomplete="off"/></label>
    <label class="field">{{t('accountNext')}}<TInput v-model="password" :disabled="busy" type="password" placeholder="" autocomplete="off"/></label>
    <label class="field">{{t('confirmPass')}}<TInput v-model="again" :disabled="busy" type="password" placeholder="" autocomplete="off"/></label>
    <small>{{t('accountChangeHint')}}</small>
   </template>
   <template v-else-if="mode==='manageMembers'">
    <button type="button" class="link return" @click="familyBack"><ArrowLeft :size="16"/>{{t('familyBack')}}</button>
    <div class="segment" role="group" :aria-label="t('manageMembers')"><button type="button" v-for="state in (['active','archived'] as const)" :key="state" :aria-pressed="tab===state" :class="{on:tab===state}" @click="tab=state">{{t(state==='active'?'memberActive':'memberArchived')}} ({{state==='active'?active.length:archived.length}})</button></div>
    <div class="people"><button type="button" class="person" v-for="m in (tab==='active'?active:archived)" :key="m.id" :id="'hd-member-'+m.id" :data-member-id="m.id" @click="manage(m,$event)">
     <b>{{memberDisplayName(m)}}</b><small>{{t(m.role)}}<template v-if="!m.profileAvailable"> · {{t('memberFileUnavailable')}}</template></small><ChevronRight/>
    </button></div>
    <small v-if="tab==='archived'&&!archived.length">{{t('memberNoArchived')}}</small>
   </template>
   <template v-else-if="(mode==='memberArchive'||mode==='memberRestore')&&original">
    <button type="button" class="link return" :disabled="busy" @click="backToList"><ArrowLeft :size="16"/>{{t('manageMembers')}}</button>
    <strong>{{memberDisplayName(original)}}</strong><small>{{t(mode==='memberArchive'?'memberArchiveHint':'memberRestoreHint')}}</small>
    <button v-if="needsReview" type="button" @click="reviewLatest" :disabled="busy">{{t('memberReload')}}</button>
   </template>
   <template v-else>
    <button type="button" class="link return" :disabled="busy" @click="mode==='editMember'?backToList():familyBack()"><ArrowLeft :size="16"/>{{t('familyBack')}}</button>
    <label class="field" data-test="member-name">{{t(mode==='manageCopies'?'copyName':'memberName')}}<TInput v-model="name" :disabled="busy" :maxlength="64" placeholder="" size="large"/></label>
    <label class="field" data-test="member-label">{{t('memberLabel')}}<TInput v-model="label" :disabled="busy" :maxlength="64" placeholder="" size="large"/></label>
    <small>{{t('memberLabelHint')}}</small>
    <template v-if="mode==='addMember'||mode==='editMember'">
     <label class="field">{{t('relation')}}<select v-model="role" :disabled="isSelf||busy"><option v-for="r in (isSelf?['selfRole']:editableRoles)" :key="r" :value="r">{{t(r)}}</option></select></label>
     <small v-if="original">{{t('memberOrigin')}}: {{t(originKey(original.creationOrigin))}}</small>
     <small>{{t(isSelf?'memberSelfHint':'familyHelp')}}</small>
     <button v-if="mode==='editMember'&&!isSelf" type="button" data-test="archive-member" :disabled="busy||needsReview" @click="stateConfirm">{{t('memberArchive')}}</button>
     <div v-if="needsReview" class="review-block">
      <button type="button" @click="reviewLatest" :disabled="busy">{{t('memberReload')}}</button>
      <template v-if="latest"><p>{{t('memberLatest')}}: <b>{{memberDisplayName(latest)}}</b> · {{t(latest.role)}}</p><button type="button" @click="keepDraft">{{t('memberApplyDraft')}}</button></template>
     </div>
    </template>
    <template v-else>
     <small>{{t('fbMemberCopyScope')}}</small>
     <label class="field">{{t('archive')}}<select v-model="source" :disabled="busy"><option v-for="id in files" :key="id" :value="id">{{id}}.hdb</option></select></label>
     <div class="row wrap"><button type="button" class="link" @click="run(()=>invoke('backup_folder',{token:family!.token}))"><FolderOpen :size="16"/>{{t('folder')}}</button><button type="button" :disabled="busy" @click="refresh"><RefreshCw :size="16"/>{{t('reload')}}</button></div>
     <label class="field">{{t('passBackup')}}<TInput type="password" v-model="password" placeholder="" autocomplete="off"/></label>
     <small>{{t('fbMemberCopyHint')}}</small>
    </template>
   </template>
   <p v-if="error" role="alert">{{t(error)}}</p>
   <button v-if="mode!=='family'&&mode!=='manageMembers'" class="primary" type="submit" :disabled="busy||installingUpdate||updateBusy||needsReview||(mode==='manageCopies'&&!source)">{{t(busy?'waiting':mode==='accountSecurity'?'accountChange':mode==='manageCopies'?'copyAction':mode==='editMember'?'save':mode)}}<ArrowRight :size="17"/></button>
   <button type="button" class="link" data-test="public-medical-reference" :disabled="busy||updateBusy||installingUpdate" @click="emit('medical-reference',$event)">{{locale==='zh'?'查阅医学参考':'Browse medical reference'}}</button>
   <button v-if="programUpdates&&!family" type="button" class="link" aria-haspopup="dialog" data-test="program-update-open" :disabled="busy||installingUpdate" @click="emit('program-update',$event)"><RefreshCw :size="16" aria-hidden="true"/>{{t('appUpdateTitle')}}</button>
   <small v-if="programUpdates&&updateBusy" role="status">{{t('appUpdateBusyLogin')}}</small>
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
.review-block{display:grid;gap:8px;padding:12px;border:1px solid var(--edge);border-radius:12px}.review-block p{overflow-wrap:anywhere}.gate h1:focus{outline:none}.return{justify-self:start;padding:0}
.gate select{min-width:0;width:100%}
.gate .field{min-width:0}
.gate small{line-height:1.5}
.update-notice{color:var(--muted);overflow-wrap:anywhere}
@media(max-height:600px){.gate{padding:8px}.entry form{gap:9px;padding:16px 24px}.entry form h1{font-size:21px}.tagline{margin-top:22px}.welcome .hills{min-height:110px}}
@media(max-width:719px){.tagline{display:none}}
</style>
