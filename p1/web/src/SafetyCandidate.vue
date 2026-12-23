<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, shallowRef } from 'vue'
import { useI18n } from 'vue-i18n'
import { invoke } from '@tauri-apps/api/core'
import SafetyCardEditor from './SafetyCardEditor.vue'
import SafetyCardView from './SafetyCardView.vue'
import type { SafetyCard, CardEvidence } from './safetyCard'
import { activityTime, fixedGrantExpired } from './inactivity'
import { isLockedError, normalizeError, errorMessageKey } from './errors'

type Asset=Pick<CardEvidence,'id'|'name'|'size'|'digest'>
type Revision={card?:SafetyCard;action:string;at:string|null;reason:string;file?:Asset|null}
type CardRecord={id:string;revisions:Revision[]}
type Book={stamp:string;records:CardRecord[];attached:string[]}
type Status={code:'card';exists:boolean;enabled:boolean}
type Change={stamp:string;action:'create'|'edit'|'attach'|'detach'|'void'|'restore';id:string;text:string;reason:string;card?:SafetyCard;target?:string;name?:string;data?:string}
type Scope={stamp:string;bodies:string[];history:string[];files:string[];reviewed:boolean}
type Intent={kind:'write';change:Change}|{kind:'export';scope:Scope}
const props=defineProps<{token:string;member:string;readGeneration:()=>number}>()
const emit=defineEmits<{close:[];lock:[]}>()
const {t}=useI18n()
const token=props.token, epoch=props.readGeneration()
const status=ref<Status>()
const book=shallowRef<Book>(), intent=shallowRef<Intent>()
const currentRecord=computed(()=>book.value?.records.find(r=>r.revisions.at(-1)?.card))
const lastRevision=computed(()=>currentRecord.value?.revisions.at(-1))
const activeCard=computed(()=>lastRevision.value?.action==='void'?undefined:lastRevision.value?.card)
const evidence=computed<CardEvidence[]>(()=>currentRecord.value?.revisions.flatMap(r=>r.file?
 [{...r.file,owner:currentRecord.value!.id,current:book.value!.attached.includes(r.file.id)}]:[])??[])
const revisions=computed(()=>currentRecord.value?.revisions.filter(r=>['create','edit','void','restore'].includes(r.action))??[])
const busy=ref(false),error=ref(''),exported=ref(''),viewUrl=ref('')
const secret=ref(''),recovery=ref(false),again=ref(''),newCode=ref('')
const mode=ref<''|'edit'|'attach'|'detach'|'void'|'restore'|'export'|'disable'>('')
const reason=ref(''),file=shallowRef<File>(),target=ref('')
const withBody=ref(false),withHistory=ref(false),withFiles=ref<string[]>([]),reviewed=ref(false)
const saved=ref(''), permit=ref('')
let alive=true, sequence=0, nonce='', issued:ReturnType<typeof activityTime>|undefined, timer:number|undefined, picking=false
const mounted=()=>alive&&props.token===token&&props.readGeneration()===epoch
const revokeNonce=(n:string)=>{if(n)void invoke('safety_revoke',{token,nonce:n}).catch(()=>{})}
function clearPreview(){if(viewUrl.value)URL.revokeObjectURL(viewUrl.value);viewUrl.value=''}
function clearAction(){
 if(intent.value?.kind==='write')intent.value.change.data=''
 intent.value=undefined;permit.value='';mode.value='';file.value=undefined;reason.value=target.value='';secret.value=again.value='';recovery.value=false
 withBody.value=withHistory.value=reviewed.value=false;withFiles.value=[]
 clearPreview()
}
function clear(release=true){
 ++sequence
 const n=nonce
 nonce='';issued=undefined;book.value=undefined;newCode.value='';clearAction();error.value=exported.value=saved.value=''
 busy.value=false;picking=false;if(release)revokeNonce(n)
 return n
}
function close(){clear();emit('close')}
function valid(seq:number){
 if(!mounted()||sequence!==seq)return false
 if(issued&&fixedGrantExpired(issued,activityTime())){clear();error.value='pvExpired';return false}
 return true
}
function fail(e:unknown){
 if(isLockedError(e)){clear();emit('lock');return}
 const code=normalizeError(e).code
 if(['private.revoked','private.grantExpired','private.disabled','record.revisionConflict','record.stateConflict','operation.conflict'].includes(code)){
  clear();error.value=code.startsWith('private.')?'pvExpired':'pvConflict'
  void run(loadStatus,false);return
 }
 error.value=errorMessageKey(e)
}
async function run(fn:(seq:number)=>Promise<void>,clearError=true){
 if(!mounted()||busy.value)return
 const seq=sequence
 if(!valid(seq))return
 busy.value=true
 if(clearError)error.value=''
 try{await fn(seq)}catch(e){if(valid(seq))fail(e)}finally{if(mounted()&&sequence===seq)busy.value=false}
}
async function loadStatus(seq:number){
 const s=await invoke<Status>('safety_status',{token})
 if(valid(seq)&&s.code==='card')status.value=s
}
function credential(){
 const s=recovery.value?secret.value.trim():secret.value
 return {secret:s,recovery:recovery.value}
}
function unlock(){
 if(!secret.value.trim()){error.value='pvDenied';return}
 if(newCode.value&&(secret.value.trim()!==newCode.value||!recovery.value)){error.value='psMismatch';return}
 const proof=credential()
 secret.value=''
 void run(async seq=>{
  if(status.value?.exists&&!status.value.enabled){
   await invoke('safety_set_enabled',{token,enabled:true,...proof})
   if(valid(seq)){recovery.value=false;await loadStatus(seq)}
   return
  }
  const start=activityTime()
  const n=await invoke<string>('safety_authorize',{token,...proof})
  if(!valid(seq)){revokeNonce(n);return}
  nonce=n;issued=start
  try{
   const b=await invoke<Book>('safety_view',{token,nonce:n})
   if(valid(seq)){book.value=b;newCode.value='';recovery.value=false}
  }catch(e){revokeNonce(n);if(valid(seq)){nonce='';issued=undefined;throw e}}
 })
}
function initialize(){
 const pass=secret.value
 if([...pass.trim()].length<10||new TextEncoder().encode(pass).length>512||pass!==again.value){error.value='scPass';return}
 secret.value=again.value=''
 void run(async seq=>{
  const code=await invoke<string>('safety_init',{token,pass})
  if(valid(seq)){newCode.value=code;recovery.value=true;await loadStatus(seq)}
 })
}
function begin(next:typeof mode.value,id=''){
 if(busy.value||!book.value||!valid(sequence))return
 clearAction();error.value='';exported.value=saved.value='';mode.value=next;target.value=id
}
function beginWrite(change:Omit<Change,'stamp'|'text'>){
 if(!book.value||!valid(sequence))return
 intent.value={kind:'write',change:{...change,text:'',stamp:book.value.stamp}}
 clearPreview();mode.value=''
}
function save(card:SafetyCard,why:string){
 beginWrite({action:activeCard.value?'edit':'create',id:activeCard.value?currentRecord.value!.id:'',card,reason:activeCard.value?why:''})
}
function choose(e:Event){
 picking=false
 const input=e.target as HTMLInputElement
 const f=input.files?.[0]
 input.value=''
 if(!valid(sequence)||!book.value)return
 if(f&&(!f.size||f.size>1048576||f.type!=='image/png')){file.value=undefined;error.value='safetyBadPicture';return}
 file.value=f;error.value=''
}
function toBase64(bytes:Uint8Array){
 let raw=''
 for(let i=0;i<bytes.length;i+=8192)raw+=String.fromCharCode(...bytes.subarray(i,i+8192))
 return btoa(raw)
}
function prepareSimple(){
 const action=mode.value,id=currentRecord.value?.id
 if(!id||!reason.value.trim()||!['attach','detach','void','restore'].includes(action))return
 const why=reason.value
 const f=file.value
 void run(async seq=>{
  if(action==='attach'){
   if(!f){error.value='safetyBadPicture';return}
   const bytes=new Uint8Array(await f.arrayBuffer())
   try{
    if(!valid(seq))return
    beginWrite({action,id,reason:why,name:f.name,data:toBase64(bytes)})
    viewUrl.value=URL.createObjectURL(new Blob([bytes],{type:'image/png'}))
   }finally{bytes.fill(0)}
  }else{
   if(!valid(seq))return
   beginWrite({action:action as 'detach'|'void'|'restore',id,reason:why,...(action==='detach'?{target:target.value}:{})})
  }
  file.value=undefined;reason.value=target.value=''
 })
}
function showImage(asset:CardEvidence){
 if(!book.value||!valid(sequence))return
 void run(async seq=>{
  clearPreview()
  const raw=await invoke<ArrayBuffer|number[]>('safety_original',{token,nonce,owner:asset.owner,file:asset.id})
  const bytes=new Uint8Array(raw)
  try{if(valid(seq))viewUrl.value=URL.createObjectURL(new Blob([bytes],{type:'image/png'}))}finally{bytes.fill(0)}
 })
}
function prepareExport(){
 if(!activeCard.value||!book.value||!reviewed.value||!currentRecord.value||!(withBody.value||withHistory.value||withFiles.value.length))return
 const id=currentRecord.value.id
 intent.value={kind:'export',scope:{stamp:book.value.stamp,bodies:withBody.value?[id]:[],history:withHistory.value?[id]:[],files:[...withFiles.value],reviewed:true}}
 clearPreview();mode.value=''
}
function authorizeIntent(){
 const i=intent.value
 if(!i||!secret.value.trim()||!nonce)return
 const proof=credential()
 secret.value=''
 void run(async seq=>{
  const operation='sa-'+crypto.randomUUID()
  const p=i.kind==='write'
   ? await invoke<string>('safety_prepare_write',{token,nonce,operation,change:i.change,...proof})
   : await invoke<string>('safety_prepare_export',{token,nonce,operation,scope:i.scope,...proof})
  if(valid(seq)&&intent.value===i)permit.value=p
 })
}
function confirmIntent(){
 const i=intent.value,p=permit.value
 if(!i||!p||busy.value)return
 permit.value=''
 void run(async seq=>{
  try{
   if(i.kind==='write'){
    const b=await invoke<Book>('safety_confirm_write',{token,ticket:p,change:i.change})
    if(valid(seq)){book.value=b;clearAction();saved.value='success'}
   }else{
    const name=await invoke<string>('safety_confirm_export',{token,permit:p})
    if(valid(seq)){clearAction();exported.value=name}
   }
  }finally{if(valid(seq))clearAction()}
 })
}
function disable(){
 if(!secret.value.trim())return
 const proof=credential()
 secret.value=''
 // Hide already-visible content before relying on the native invalidation.
 const previous=clear(false)
 void run(async seq=>{
  if(previous)await invoke('safety_revoke',{token,nonce:previous})
  if(!valid(seq))return
  await invoke('safety_set_enabled',{token,enabled:false,...proof})
  if(valid(seq))await loadStatus(seq)
 })
}
function onBlur(){if(!picking)close()}
function onHidden(){if(document.hidden)close()}
function onFocus(){picking=false;valid(sequence)}
onMounted(()=>{
 void run(loadStatus)
 timer=window.setInterval(()=>valid(sequence),250)
 window.addEventListener('blur',onBlur);window.addEventListener('focus',onFocus)
 window.addEventListener('pagehide',close);document.addEventListener('visibilitychange',onHidden)
})
onBeforeUnmount(()=>{
 alive=false;clearInterval(timer);clear()
 window.removeEventListener('blur',onBlur);window.removeEventListener('focus',onFocus)
 window.removeEventListener('pagehide',close);document.removeEventListener('visibilitychange',onHidden)
})
</script>
<template>
 <section class="stack safety-candidate" data-test="safety-candidate">
  <p>{{t('safetyDuration')}}</p>
  <p v-if="error" role="alert">{{t(error)}}</p>
  <p v-if="saved" role="status">{{t(saved)}}</p>
  <p v-if="exported" role="status">{{t('pvExported',{name:exported})}}</p>
  <button v-if="!status&&!busy" type="button" @click="run(loadStatus)">{{t('reload')}}</button>
  <form v-else-if="status&&!status.exists&&!newCode" class="stack" autocomplete="off" @submit.prevent="initialize">
   <p>{{t('safetySetup')}}</p>
   <label class="field">{{t('pvPass')}}<input v-model="secret" data-test="safety-secret" type="password" autocomplete="new-password" required maxlength="512"/></label>
   <label class="field">{{t('confirmPass')}}<input v-model="again" data-test="safety-again" type="password" autocomplete="new-password" required maxlength="512"/></label>
   <button type="submit" class="primary" :disabled="busy" data-test="safety-init">{{t('pvCreate')}}</button>
  </form>
  <form v-else-if="status&&!book" class="stack" autocomplete="off" @submit.prevent="unlock">
   <template v-if="newCode">
    <p>{{t('safetyRecovery')}}</p><code data-test="safety-recovery-code">{{newCode}}</code>
   </template>
   <p v-else-if="!status.enabled">{{t('pvDisabledHint')}}</p>
   <label v-if="!newCode" class="field">{{t('safetyMode')}}<select v-model="recovery" @change="secret=''"><option :value="false">{{t('pvPass')}}</option><option :value="true">{{t('pvCode')}}</option></select></label>
   <label class="field">{{t(newCode?'pvConfirm':recovery?'pvCode':'pvPass')}}<input v-model="secret" data-test="safety-secret" type="password" autocomplete="off" required maxlength="512"/></label>
   <button type="submit" class="primary" :disabled="busy" data-test="safety-unlock">{{t(status.enabled?'pvOpen':'pvEnable')}}</button>
  </form>
  <template v-if="book">
   <div class="row wrap"><button type="button" data-test="safety-revoke" class="outline" @click="clear()">{{t('pvRevoke')}}</button><button v-if="!intent&&!mode" type="button" class="link" :disabled="busy" @click="begin('disable')">{{t('pvDisable')}}</button></div>
   <div v-if="intent" class="stack">
    <h3>{{t(intent.kind==='write'?'safetyReviewWrite':'pvReview')}}</h3>
    <template v-if="intent.kind==='write'">
     <strong>{{t('psAction_'+intent.change.action)}}</strong>
     <SafetyCardView v-if="intent.change.card" :card="intent.change.card"/>
     <p v-if="intent.change.name">{{intent.change.name}}</p>
     <p v-if="intent.change.target">{{evidence.find(f=>intent?.kind==='write'&&f.id===intent.change.target)?.name}}</p>
     <p v-if="intent.change.reason">{{t('psReason')}} · {{intent.change.reason}}</p>
    </template>
    <template v-else>
     <p>{{t('safetyPayload')}}</p>
     <SafetyCardView v-if="intent.scope.bodies.length&&activeCard" :card="activeCard"/>
     <div v-if="intent.scope.history.length" class="stack">
      <div v-for="(r,i) in revisions" :key="i"><strong>{{t('psAction_'+r.action)}}</strong><p>{{r.at&&new Date(r.at).toLocaleString()}} · {{r.reason}}</p><SafetyCardView v-if="r.card" :card="r.card"/></div>
     </div>
     <ul v-if="intent.scope.files.length"><li v-for="f in evidence.filter(f=>intent?.kind==='export'&&intent.scope.files.includes(f.id))" :key="f.id">{{f.name}} · {{f.size}} B · {{f.digest.slice(0,10)}}</li></ul>
    </template>
    <button v-if="permit" class="primary" type="button" data-test="safety-confirm" :disabled="busy" @click="confirmIntent">{{t(intent.kind==='write'?'safetyConfirmWrite':'pvPublish')}}</button>
    <button v-if="permit" type="button" class="link" :disabled="busy" @click="clear()">{{t('safetyCancelAuth')}}</button>
   </div>
   <form v-if="intent&&!permit||mode==='disable'" class="stack" autocomplete="off" @submit.prevent="mode==='disable'?disable():authorizeIntent()">
    <p>{{t('safetyReauth')}}</p>
    <label class="field">{{t('safetyMode')}}<select v-model="recovery" @change="secret=''"><option :value="false">{{t('pvPass')}}</option><option :value="true">{{t('pvCode')}}</option></select></label>
    <label class="field">{{t(recovery?'pvCode':'pvPass')}}<input data-test="safety-proof" v-model="secret" type="password" autocomplete="off" required maxlength="512"/></label>
    <button type="submit" data-test="safety-prepare" class="primary" :disabled="busy">{{t(mode==='disable'?'pvDisable':'pvOpen')}}</button>
    <button type="button" class="link" :disabled="busy" @click="clearAction">{{t('cancel')}}</button>
   </form>
   <SafetyCardEditor v-else-if="mode==='edit'" :card="activeCard" :evidence="evidence" :busy="busy" @save="save" @cancel="clearAction"/>
   <form v-else-if="mode==='attach'||mode==='detach'||mode==='void'||mode==='restore'" class="stack" @submit.prevent="prepareSimple">
    <strong>{{t('psAction_'+mode)}}</strong><p>{{t('safetyRetain')}}</p>
    <label v-if="mode==='attach'" class="field">{{t('safetyPick')}}<input type="file" data-test="safety-file" accept="image/png" @click="picking=true" @change="choose" @cancel="picking=false"/></label>
    <p v-if="file">{{file.name}}</p>
    <label class="field">{{t('psReason')}}<input v-model="reason" data-test="safety-reason" required maxlength="120"/></label>
    <button class="primary" type="submit" :disabled="busy||(mode==='attach'&&!file)">{{t('safetyReviewWrite')}}</button>
    <button class="link" type="button" :disabled="busy" @click="clearAction">{{t('cancel')}}</button>
   </form>
   <div v-else-if="mode==='export'" class="stack">
    <p>{{t('safetyPayload')}}</p>
    <label><input v-model="withBody" type="checkbox" data-test="safety-export-body" @change="reviewed=false"/> {{t('pvBody')}}</label>
    <SafetyCardView v-if="withBody&&activeCard" :card="activeCard"/>
    <label><input v-model="withHistory" type="checkbox" data-test="safety-export-history" @change="reviewed=false"/> {{t('pvChanges')}}</label>
    <details v-if="withHistory"><summary>{{t('pvHistory')}}</summary><div v-for="(r,i) in revisions" :key="i"><strong>{{t('psAction_'+r.action)}}</strong><p>{{r.reason}}</p><SafetyCardView v-if="r.card" :card="r.card"/></div></details>
    <div class="row wrap" v-for="f in evidence.filter(f=>f.current)" :key="f.id">
     <label><input v-model="withFiles" type="checkbox" :value="f.id" @change="reviewed=false"/> {{f.name}} · {{f.size}} B</label>
     <button type="button" class="link" :disabled="busy" @click="showImage(f)">{{t('pvPreview')}}</button>
    </div>
    <label><input v-model="reviewed" type="checkbox" data-test="safety-export-reviewed"/> {{t('safetyConfirmScope')}}</label>
    <button class="primary" type="button" data-test="safety-export-review" :disabled="busy||!reviewed||!(withBody||withHistory||withFiles.length)" @click="prepareExport">{{t('pvReview')}}</button>
    <button class="link" type="button" :disabled="busy" @click="clearAction">{{t('cancel')}}</button>
   </div>
   <div v-else-if="!intent&&!mode" class="stack">
    <SafetyCardView v-if="activeCard" :card="activeCard" :evidence="evidence" @preview="showImage"/>
    <p v-else>{{t(currentRecord?'psVoided':'safetyEmpty')}}</p>
    <div class="row wrap">
     <button v-if="activeCard||!currentRecord" class="primary" type="button" data-test="safety-edit" :disabled="busy" @click="begin('edit')">{{t(activeCard?'psAction_edit':'scCreate')}}</button>
     <button v-if="activeCard" type="button" :disabled="busy" @click="begin('attach')">{{t('pvAttach')}}</button>
     <button v-if="activeCard" type="button" data-test="safety-export" :disabled="busy" @click="begin('export')">{{t('pvExport')}}</button>
     <button v-if="activeCard" class="link" type="button" :disabled="busy" @click="begin('void')">{{t('psAction_void')}}</button>
     <button v-else-if="currentRecord" type="button" :disabled="busy" @click="begin('restore')">{{t('psAction_restore')}}</button>
    </div>
    <div v-if="activeCard" class="stack">
     <div v-for="f in evidence.filter(f=>f.current)" :key="f.id" class="row wrap">
      <button class="link" type="button" data-test="safety-preview" :disabled="busy" @click="showImage(f)">{{t('pvPreview')}} · {{f.name}}</button>
      <button class="link" type="button" :disabled="busy" @click="begin('detach',f.id)">{{t('psAction_detach')}}</button>
     </div>
    </div>
    <details v-if="revisions.length"><summary>{{t('pvHistory')}}</summary><div v-for="(r,i) in revisions" :key="i"><strong>{{t('psAction_'+r.action)}}</strong><p>{{r.at&&new Date(r.at).toLocaleString()}} · {{r.reason}}</p><SafetyCardView v-if="r.card" :card="r.card"/></div></details>
   </div>
   <div v-if="viewUrl" class="stack"><img :src="viewUrl" :alt="t('pvPreview')"/><button type="button" @click="clearPreview">{{t('pvClearPreview')}}</button></div>
  </template>
 </section>
</template>

<style scoped>
.safety-candidate,.safety-candidate *{min-width:0;overflow-wrap:anywhere}
.safety-candidate h3,.safety-candidate p,.safety-candidate ul{margin:0}
.safety-candidate code{display:block;padding:10px;border-radius:10px;background:var(--sub);user-select:text}
.safety-candidate img{max-width:100%;max-height:44vh;object-fit:contain}
.safety-candidate input:not([type=checkbox]),.safety-candidate select{width:100%}
.safety-candidate button{min-height:36px;height:auto;white-space:normal}
.safety-candidate details{background:var(--sub);border-radius:10px;padding:10px}
</style>
