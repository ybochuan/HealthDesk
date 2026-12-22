<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, shallowRef } from 'vue'
import { useI18n } from 'vue-i18n'
import { invoke } from '@tauri-apps/api/core'
import {localDate} from './model'
import { activityTime, elapsedSince } from './inactivity'
import { isLockedError, normalizeError, errorMessageKey } from './errors'


type Status={code:string;exists:boolean;enabled:boolean}
type Revision={action:string;text:string;reason:string;at:string}
type Item={id:string;revisions:Revision[]}
type Book={stamp:string;records:Item[]}
const props=defineProps<{token:string;member:string;readGeneration:()=>number}>()
const emit=defineEmits<{close:[];lock:[]}>()
const {t}=useI18n()
const token=props.token, epoch=props.readGeneration()
const status=ref<Status>()

const book=shallowRef<Book>(),busy=ref(false),error=ref('')
const modes=['protection','consent','discomfort'] as const
const answers=['notRecorded','yes','no','unknown']
const states=['notTested','pending','unknown','negative','positive','inconclusive']
const fields=['category','anonymousTag','symptoms','medicationNote','summary'] as const
const blank=()=>({date:localDate(new Date()),count:1,durationMinutes:'',testState:'notTested',testedOn:'',followUp:'',category:'',anonymousTag:'',symptoms:'',medicationNote:'',summary:'',protection:'notRecorded',consent:'notRecorded',discomfort:'notRecorded'})
const form=ref(blank()),mode=ref(''),id=ref(''),reason=ref(''),permit=ref(''),operation=ref('')
const payload=computed(()=>JSON.stringify({...form.value,durationMinutes:form.value.durationMinutes===''?null:Number(form.value.durationMinutes)},(_,v)=>v===''?null:v))
const fieldLimits={category:64,anonymousTag:48,symptoms:500,medicationNote:500,summary:1000}
const tooLong=computed(()=>fields.some(k=>[...form.value[k]].length>fieldLimits[k]))
const remaining=computed(()=>16*1024-new TextEncoder().encode(payload.value).length)
const parse=(r:Revision):ReturnType<typeof blank>=>({...blank(),...JSON.parse(r.text,(_,v)=>v===null?'':v)})
const latest=(r:Item)=>r.revisions[r.revisions.length-1]!
const labels=(r:Revision)=>{
 const e=parse(r)
 return ['date','count','durationMinutes',...fields,...modes,'testState','testedOn','followUp'].flatMap(k=>{
 const v=e[k as keyof typeof e]
 return v===''?[]:[{key:k,value:['protection','consent','discomfort','testState'].includes(k)?t('b2_'+v):String(v)}]
 })
}
const secret=ref(''),recovery=ref(false),again=ref(''),newCode=ref('')
let alive=true, sequence=0, nonce='', issued:ReturnType<typeof activityTime>|undefined, timer:number|undefined
const mounted=()=>alive&&props.token===token&&props.readGeneration()===epoch
const revokeNonce=(n:string)=>{if(n)void invoke('b2_revoke',{token,nonce:n}).catch(()=>{})}

function reset(){
 snapshot.value=undefined
 mode.value=id.value=reason.value=permit.value=operation.value=secret.value=again.value=error.value=''
 recovery.value=false;form.value=blank()
}
function clear(release=true){
 ++sequence
 const n=nonce
 nonce='';issued=undefined;book.value=undefined;newCode.value='';reset();busy.value=false
 if(release)revokeNonce(n)
 return n
}
function close(){clear();emit('close')}
function valid(seq:number){
 if(!mounted()||sequence!==seq)return false
 if(issued&&elapsedSince(issued,activityTime())>=300_000){clear();error.value='pvExpired';return false}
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
 const s=await invoke<Status>('b2_status',{token})
 if(valid(seq)&&s.code==='b2-event')status.value=s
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
   await invoke('b2_set_enabled',{token,enabled:true,...proof})
   if(valid(seq)){recovery.value=false;await loadStatus(seq)}
   return
  }
  const start=activityTime()
  const n=await invoke<string>('b2_authorize',{token,...proof})
  if(!valid(seq)){revokeNonce(n);return}
  nonce=n;issued=start
  try{
   const b=await invoke<Book>('b2_view',{token,nonce:n})
   if(valid(seq)){book.value=b;newCode.value='';recovery.value=false}
  }catch(e){revokeNonce(n);if(valid(seq)){nonce='';issued=undefined;throw e}}
 })
}
function initialize(){
 const pass=secret.value
 if([...pass.trim()].length<10||new TextEncoder().encode(pass).length>512||pass!==again.value){error.value='scPass';return}
 secret.value=again.value=''
 void run(async seq=>{
  const code=await invoke<string>('b2_init',{token,pass})
  if(valid(seq)){newCode.value=code;recovery.value=true;await loadStatus(seq)}
 })
}

function start(action:string,item?:Item){
 reset();mode.value=action;id.value=item?.id??''
 if(item)form.value=parse(latest(item))
 operation.value=crypto.randomUUID()
}
const change=computed(()=>({action:mode.value,id:id.value,stamp:book.value?.stamp,text:['create','edit'].includes(mode.value)?payload.value:'',reason:reason.value}))
const snapshot=shallowRef<typeof change.value>()
function prepare(){
 if(permit.value||busy.value)return
 if((mode.value==='create'||mode.value==='edit')&&(tooLong.value||remaining.value<0))return
 if(mode.value==='disable'){disable();return}
 const proof=credential();secret.value=''
 const request={...change.value}
 void run(async seq=>{
 const ticket=await invoke<string>('b2_prepare_write',{token,nonce,operation:operation.value,change:request,...proof})
 if(valid(seq)){snapshot.value=request;permit.value=ticket}
 })
}
function confirm(){
 const ticket=permit.value,request=snapshot.value
 permit.value='';snapshot.value=undefined
 void run(async seq=>{
 const b=await invoke<Book>('b2_confirm_write',{token,ticket,change:request})
 if(valid(seq)){book.value=b;reset()}
 })
}
function disable(){
 if(!secret.value.trim())return
 const proof=credential()
 secret.value=''
 // Hide already-visible content before relying on the native invalidation.
 const previous=clear(false)
 void run(async seq=>{
  if(previous)await invoke('b2_revoke',{token,nonce:previous})
  if(!valid(seq))return
  await invoke('b2_set_enabled',{token,enabled:false,...proof})
  if(valid(seq))await loadStatus(seq)
 })
}
function onBlur(){close()}
function onHidden(){if(document.hidden)close()}
function onFocus(){valid(sequence)}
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
 <section class="stack b2-candidate" data-test="b2-candidate">
  <p>{{t('safetyDuration')}}</p>
  <p v-if="error" role="alert">{{t(error)}}</p>


  <button v-if="!status&&!busy" type="button" @click="run(loadStatus)">{{t('reload')}}</button>
  <form v-else-if="status&&!status.exists&&!newCode" class="stack" autocomplete="off" @submit.prevent="initialize">
   <p>{{t('b2Setup')}}</p>
   <label class="field">{{t('pvPass')}}<input v-model="secret" data-test="b2-secret" type="password" autocomplete="new-password" required maxlength="512"/></label>
   <label class="field">{{t('confirmPass')}}<input v-model="again" data-test="b2-again" type="password" autocomplete="new-password" required maxlength="512"/></label>
   <button type="submit" class="primary" :disabled="busy" data-test="b2-init">{{t('pvCreate')}}</button>
  </form>
  <form v-else-if="status&&!book" class="stack" autocomplete="off" @submit.prevent="unlock">
   <template v-if="newCode">
    <p>{{t('safetyRecovery')}}</p><code data-test="b2-recovery-code">{{newCode}}</code>
   </template>
   <p v-else-if="!status.enabled">{{t('pvDisabledHint')}}</p>
   <label v-if="!newCode" class="field">{{t('safetyMode')}}<select v-model="recovery" @change="secret=''"><option :value="false">{{t('pvPass')}}</option><option :value="true">{{t('pvCode')}}</option></select></label>
   <label class="field">{{t(newCode?'pvConfirm':recovery?'pvCode':'pvPass')}}<input v-model="secret" data-test="b2-secret" type="password" autocomplete="off" required maxlength="512"/></label>
   <button type="submit" class="primary" :disabled="busy" data-test="b2-unlock">{{t(status.enabled?'pvOpen':'pvEnable')}}</button>
  </form>
  <template v-if="book">
   <div class="row wrap"><strong>{{member}}</strong>
    <button class="outline" data-test="b2-revoke" @click="clear()">{{t('pvRevoke')}}</button>
   </div>
   <template v-if="!mode">
    <div class="row wrap">
     <button class="primary" data-test="b2-add" @click="start('create')">{{t('psAction_create')}}</button>
     <button class="link" data-test="b2-disable" @click="start('disable')">{{t('pvDisable')}}</button>
    </div>
    <p v-if="!book.records.length">{{t('b2Empty')}}</p>
    <article v-for="item in [...book.records].reverse()" :key="item.id" class="stack" data-test="b2-row">
     <strong>{{parse(latest(item)).date}} · {{t('b2_'+parse(latest(item)).testState)}}</strong>
     <div class="row wrap">
      <template v-if="latest(item).action!=='void'">
       <button class="outline" data-test="b2-edit" @click="start('edit',item)">{{t('psAction_edit')}}</button>
       <button class="link" data-test="b2-void" @click="start('void',item)">{{t('psAction_void')}}</button>
      </template>
      <template v-else><span>{{t('psVoided')}}</span><button class="outline" data-test="b2-restore" @click="start('restore',item)">{{t('psAction_restore')}}</button></template>
     </div>
     <details><summary>{{t('psHistory')}} · {{item.revisions.length}}</summary>
      <section v-for="(r,i) in [...item.revisions].reverse()" :key="i">
       <b>{{t('psAction_'+r.action)}} · {{r.at}}</b><p>{{r.reason}}</p>
       <p v-for="f in labels(r)" :key="f.key">{{t('b2_'+f.key)}} · {{f.value}}</p>
      </section>
     </details>
    </article>
   </template>
   <form v-else class="stack" autocomplete="off" @submit.prevent="prepare">
    <strong>{{t(mode==='disable'?'pvDisable':'psAction_'+mode)}}</strong>
    <fieldset :disabled="busy||!!permit" class="stack">
     <template v-if="mode==='create'||mode==='edit'">
      <div class="columns">
       <label class="field">{{t('b2_date')}}<input v-model="form.date" required type="date" :max="localDate(new Date())"/></label>
       <label class="field">{{t('b2_count')}}<input v-model.number="form.count" type="number" min="1" max="65535" required/></label>
       <label class="field">{{t('b2_durationMinutes')}}<input v-model="form.durationMinutes" type="number" min="0"/></label>
       <label v-for="key in modes" :key="key" class="field">{{t('b2_'+key)}}<select v-model="form[key]"><option v-for="a in answers" :key="a" :value="a">{{t('b2_'+a)}}</option></select></label>
       <label class="field">{{t('b2_testState')}}<select v-model="form.testState" data-test="b2-state" @change="form.testedOn=''"><option v-for="a in states" :key="a" :value="a">{{t('b2_'+a)}}</option></select></label>
       <label v-if="form.testState!=='notTested'" class="field">{{t('b2_testedOn')}}<input v-model="form.testedOn" type="date" :min="form.date" :max="localDate(new Date())"/></label>
       <label class="field">{{t('b2_followUp')}}<input v-model="form.followUp" type="date" :min="form.date"/></label>
      </div>
      <label v-for="key in fields" :key="key" class="field">{{t('b2_'+key)}}<textarea v-model="form[key]" :data-test="'b2-'+key" rows="2" :aria-invalid="[...form[key]].length>fieldLimits[key]"/><small :class="{over:[...form[key]].length>fieldLimits[key]}">{{[...form[key]].length}} / {{fieldLimits[key]}}</small></label>
      <small aria-live="polite">{{tooLong?t('b2Over'):t('b2Bytes',{n:remaining})}}</small>
     </template>
     <p v-else-if="mode==='disable'">{{t('b2Off')}}</p>
     <p v-else>{{form.date}} · {{form.summary}}</p>
     <label v-if="id" class="field">{{t('psReason')}}<input v-model="reason" data-test="b2-reason" maxlength="120" required/></label>
    </fieldset>
    <template v-if="!permit">
     <p>{{t('safetyReauth')}}</p>
     <label class="field">{{t('safetyMode')}}<select v-model="recovery" @change="secret=''"><option :value="false">{{t('pvPass')}}</option><option :value="true">{{t('pvCode')}}</option></select></label>
     <label class="field">{{t(recovery?'pvCode':'pvPass')}}<input v-model="secret" type="password" data-test="b2-proof" required maxlength="512" autocomplete="off"/></label>
     <button class="primary" data-test="b2-prepare" :disabled="busy||((mode==='create'||mode==='edit')&&(remaining<0||tooLong))">{{t(mode==='disable'?'pvDisable':'b2Review')}}</button>
    </template>
    <button v-else class="primary" type="button" data-test="b2-confirm" :disabled="busy" @click="confirm">{{t('safetyConfirmWrite')}}</button>
    <button type="button" class="outline" :disabled="busy" @click="reset">{{t('cancel')}}</button>
   </form>
  </template>
 </section>
</template>
<style scoped>
.b2-candidate{overflow-wrap:anywhere}
.columns{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(210px,100%),1fr));gap:12px}
fieldset,.field,.field>*{min-width:0;max-width:100%}
fieldset{margin:0;padding:0;border:0}
article,code{background:var(--sub);border-radius:10px;padding:12px}
.over{font-weight:700;text-decoration:underline}
summary{cursor:pointer;padding:8px 0}
p{white-space:pre-wrap;margin:0}
button{height:auto;min-height:36px;white-space:normal}
</style>
