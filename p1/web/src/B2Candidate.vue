<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, shallowRef } from 'vue'
import { useI18n } from 'vue-i18n'
import { invoke } from '@tauri-apps/api/core'
import B2Fields from './B2Fields.vue'
import B2Stats from './B2Stats.vue'
import B2Diagram from './B2Diagram.vue'
import {describe,type Details} from './b2.ts'
import type {EncounterRecord} from './encounter'
import type {LinkBook} from './cabinet-links'
import {localDate} from './model'
import { activityTime, fixedGrantExpired } from './inactivity'
import { isLockedError, normalizeError, errorMessageKey } from './errors'


type Status={code:string;exists:boolean;enabled:boolean}
type Revision={file?:{id:string,name:string};action:string;text:string;reason:string;at:string}
type Item={id:string;revisions:Revision[]}
type Book={attached:string[];stamp:string;records:Item[]}
const props=defineProps<{visits:EncounterRecord[];token:string;member:string;readGeneration:()=>number}>()
const emit=defineEmits<{close:[];lock:[]}>()
const {t}=useI18n()
const token=props.token, epoch=props.readGeneration()
const status=ref<Status>()

const book=shallowRef<Book>(),busy=ref(false),error=ref('')
const modes=['protection','consent','discomfort'] as const
const answers=['notRecorded','yes','no','unknown']
const states=['notTested','pending','unknown','negative','positive','inconclusive']
const fields=['category','anonymousTag','symptoms','medicationNote','summary'] as const
const tab=ref(1),show=ref(false),quick=ref(false)
const selected=ref<string[]>([]),summary=ref<[string,string][]>(),external=ref<string[]>([])
const blank=()=>({section:1,details:{} as Details,date:localDate(new Date()),count:1,durationMinutes:'',testState:'notTested',testedOn:'',followUp:'',category:'',anonymousTag:'',symptoms:'',medicationNote:'',summary:'',protection:'notRecorded',consent:'notRecorded',discomfort:'notRecorded'})
const form=ref(blank()),mode=ref(''),id=ref(''),reason=ref(''),permit=ref(''),operation=ref('')
const payload=computed(()=>JSON.stringify({...form.value,details:Object.fromEntries(Object.entries(form.value.details).filter(([,v])=>v!=='')),durationMinutes:form.value.durationMinutes===''?null:Number(form.value.durationMinutes)},(_,v)=>v===''?null:v))
const fieldLimits={category:64,anonymousTag:48,symptoms:500,medicationNote:500,summary:1000}
const tooLong=computed(()=>fields.some(k=>[...form.value[k]].length>fieldLimits[k]))
const remaining=computed(()=>16*1024-new TextEncoder().encode(payload.value).length)
const parse=(r:Revision):ReturnType<typeof blank>=>({...blank(),...JSON.parse(r.text,(_,v)=>v===null?'':v)})
const latest=(r:Item)=>r.revisions[r.revisions.length-1]!
const all=computed(()=>(book.value?.records??[]).map(item=>({item,row:parse(latest(item))})).reverse().sort((a,b)=>(b.row.date+(b.row.details.time||'')).localeCompare(a.row.date+(a.row.details.time||''))))
const active=computed(()=>all.value.filter(x=>latest(x.item).action!=='void'))
const rows=computed(()=>active.value.map(x=>x.row))
const visible=computed(()=>all.value.filter(x=>x.row.section===tab.value).map(x=>x.item))
const choices=computed(()=>[
 ...active.value.filter(x=>x.item.id!==id.value).map(({item,row})=>t('b2_tab'+row.section)+' · '+row.date+' '+(row.details.time||'')+' #'+item.id.slice(-8)),
 ...props.visits.filter(x=>!x.voided).map(x=>t('b2_visit')+' · '+x.row.date+' '+x.row.hospital+' #'+x.id.slice(-8)),...external.value
].map(s=>s.replace(/[\r\n]/g,' ')))
function loadLinks(){
 void run(async seq=>{
  const b=await invoke<LinkBook>('cabinet_links',{token})
  if(!valid(seq))return
  external.value=[...b.doses.map(x=>t('b2_medicine')+' · '+x.label+' #'+x.id.slice(-8)),...b.choices.map(x=>t('b2_lot')+' · '+x.label+' #'+x.id.slice(-8))]
  const c=await invoke<{items:{voided:boolean,id:string,period:{start:string}}[]}>('member_book',{token,kind:'cycle'})
  if(valid(seq))external.value.push(...c.items.filter(x=>!x.voided).map(x=>t('b2_cycle')+' · '+x.period.start+' #'+x.id.slice(-8)))
 })
}
function review(){
 const proof=credential();secret.value=''
 void run(async seq=>{
  const result=await invoke<[string,string][]>('b2_summary',{token,nonce,stamp:book.value?.stamp,ids:[...selected.value],...proof})
  if(valid(seq)){reset();summary.value=result}
 })
}
const inputs=computed(()=>fields.filter(k=>tab.value===1||k==='summary'||(k==='symptoms'&&tab.value===2)||(k==='medicationNote'&&[5,6].includes(tab.value))))
const labels=(r:Revision)=>{
 const e=parse(r)
 const extra=Object.keys(e.details).filter(k=>!['reading','unit','custom','metric'].includes(k)||show.value).map(k=>({key:k,value:describe(k,e.details,t)}))
 return ['date',...(e.section===1?['count','durationMinutes',...modes]:e.section===2?['discomfort']:[]),...fields,...([1,4].includes(e.section)?['testState','testedOn']:[]),'followUp'].flatMap(k=>{
 const v=e[k as keyof typeof e]
 return v===''?[]:[{key:k,value:['protection','consent','discomfort','testState'].includes(k)?t('b2_'+v):String(v)}]
 }).concat(extra)
}
const secret=ref(''),recovery=ref(false),again=ref(''),newCode=ref('')
let alive=true, sequence=0, nonce='', issued:ReturnType<typeof activityTime>|undefined, timer:number|undefined
const mounted=()=>alive&&props.token===token&&props.readGeneration()===epoch
const revokeNonce=(n:string)=>{if(n)void invoke('b2_revoke',{token,nonce:n}).catch(()=>{})}

const image=ref(''),attachment=ref(''),target=ref('')
function releaseImage(){
 if(image.value)URL.revokeObjectURL(image.value)
 image.value=attachment.value=target.value=''
}
function paste(e:ClipboardEvent){
 if(busy.value||permit.value||mode.value!=='attach')return
 const f=e.clipboardData?.files[0]
 releaseImage()
 if(!f||f.type!=='image/png'||!f.size||f.size>1048576){error.value='safetyBadPicture';return}
 void run(async seq=>{
  const bytes=new Uint8Array(await f.arrayBuffer())
  try{
   if(!valid(seq))return
   let raw=''
   for(let i=0;i<bytes.length;i+=8192)raw+=String.fromCharCode(...bytes.subarray(i,i+8192))
   attachment.value=btoa(raw)
   image.value=URL.createObjectURL(f)
  }finally{bytes.fill(0)}
 })
}
function preview(owner:string,file:string){
 releaseImage()
 void run(async seq=>{
  const raw=await invoke<ArrayBuffer>('b2_original',{token,nonce,owner,file})
  if(valid(seq))image.value=URL.createObjectURL(new Blob([raw],{type:'image/png'}))
 })
}
function reset(){
 releaseImage()
 selected.value=[];summary.value=undefined;external.value=[];quick.value=false;show.value=false
 snapshot.value=undefined
 mode.value=id.value=reason.value=permit.value=operation.value=secret.value=again.value=error.value=''
 recovery.value=false;form.value=blank()
}
function clear(release=true){
 tab.value=1; ++sequence
 const n=nonce
 nonce='';issued=undefined;book.value=undefined;newCode.value='';reset();busy.value=false
 if(release)revokeNonce(n)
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
 if(busy.value)return
 reset();mode.value=action;id.value=item?.id??''
 form.value.section=tab.value
 if(item)form.value=parse(latest(item))
 operation.value=crypto.randomUUID()
}
const change=computed(()=>({action:mode.value,id:id.value,stamp:book.value?.stamp,text:['create','edit'].includes(mode.value)?payload.value:'',reason:reason.value,...(mode.value==='attach'?{name:'screening.png',data:attachment.value}:mode.value==='detach'?{target:target.value}:{})}))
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
    <nav class="columns" v-if="!summary"><button v-for="n in 9" :key="n" :data-test="'b2-tab'+n" :disabled="busy" :class="tab===n?'primary':'outline'" :aria-pressed="tab===n" @click="reset();tab=n">{{t('b2_tab'+n)}}</button></nav>
    <B2Stats v-if="tab===7" :rows="rows"/>
    <template v-else-if="tab===8">
     <template v-if="summary"><p v-for="([date,note],i) in summary" :key="i">{{date}} · {{note}}</p><button class="outline" @click="reset">{{t('cancel')}}</button></template>
     <form v-else class="stack" autocomplete="off" @submit.prevent="review">
      <p>{{t('b2_hint')}}</p><p>{{t('b2_scope')}}</p>
      <fieldset :disabled="busy"><label v-for="{item,row} in active" :key="item.id" class="pick"><input type="checkbox" v-model="selected" :value="item.id"/>{{row.date}} · {{t('b2_tab'+row.section)}} · {{row.summary}}</label></fieldset>
      <label class="field">{{t('pvPass')}}<input v-model="secret" type="password" data-test="b2-proof" required maxlength="512" autocomplete="off"/></label>
      <button class="primary" data-test="b2-review" :disabled="busy||!selected.length||selected.length>100">{{t('b2_review')}}</button>
      <button type="button" class="link" :disabled="busy" @click="start('disable')">{{t('pvDisable')}}</button>
     </form>
    </template>
    <template v-else>
    <template v-if="tab===9">
     <button class="outline" data-test="b2-show" @click="show=!show">{{t(show?'b2_hide':'b2_show')}}</button>
     <B2Diagram v-if="show" :rows="rows"/>
    </template>
    <div class="row wrap">
     <button class="primary" data-test="b2-add" @click="start('create')">{{t('psAction_create')}}</button>
     <button v-if="tab===1" class="outline" @click="start('create');quick=true">{{t('b2_quick')}}</button>
     <button class="link" data-test="b2-disable" @click="start('disable')">{{t('pvDisable')}}</button>
    </div>
    <div v-if="image" class="stack"><button class="outline" @click="releaseImage">{{t('cancel')}}</button><img :src="image" :alt="t('pvPreview')" data-test="b2-original"/></div>
    <p v-if="!visible.length">{{t('b2Empty')}}</p>
    <article v-for="item in visible" :key="item.id" class="stack" data-test="b2-row">
     <strong>{{parse(latest(item)).date}} · {{parse(latest(item)).details.time}} {{t([1,4].includes(tab)?'b2_'+parse(latest(item)).testState:'b2_tab'+tab)}}</strong>
     <div class="row wrap">
      <template v-if="latest(item).action!=='void'">
       <button v-if="tab===4" class="outline" data-test="b2-attach" @click="start('attach',item)">{{t('psAction_attach')}}</button>
       <button class="outline" data-test="b2-edit" @click="start('edit',item)">{{t('psAction_edit')}}</button>
       <button class="link" data-test="b2-void" @click="start('void',item)">{{t('psAction_void')}}</button>
      </template>
      <template v-else><span>{{t('psVoided')}}</span><button class="outline" data-test="b2-restore" @click="start('restore',item)">{{t('psAction_restore')}}</button></template>
     </div>
     <details><summary>{{t('psHistory')}} · {{item.revisions.length}}</summary>
      <section v-for="(r,i) in [...item.revisions].reverse()" :key="i">
       <b>{{t('psAction_'+r.action)}} · {{r.at}}</b><p>{{r.reason}}</p>
       <div v-if="r.file" class="row wrap">
        <button class="outline" :disabled="busy" data-test="b2-preview" @click="preview(item.id,r.file.id)">{{t('pvPreview')}} · {{r.file.name}}</button>
        <button v-if="book.attached.includes(r.file.id)" class="link" :disabled="busy" data-test="b2-detach" @click="start('detach',item);target=r.file.id">{{t('psAction_detach')}}</button>
       </div>
       <p v-for="f in labels(r)" :key="f.key">{{t('b2_'+f.key)}} · {{f.value}}</p>
      </section>
     </details>
    </article>
    </template>
   </template>
   <form v-else class="stack" autocomplete="off" @submit.prevent="prepare">
    <strong>{{t(mode==='disable'?'pvDisable':'psAction_'+mode)}}</strong>
    <fieldset :disabled="busy||!!permit" class="stack">
     <template v-if="mode==='create'||mode==='edit'">
      <div class="columns">
       <label class="field">{{t('b2_date')}}<input v-model="form.date" required type="date" :max="localDate(new Date())"/></label>
       <template v-if="tab===1">
       <label class="field">{{t('b2_count')}}<input v-model.number="form.count" type="number" min="1" max="65535" required/></label>
       <label class="field">{{t('b2_durationMinutes')}}<input v-model="form.durationMinutes" type="number" min="0"/></label>
       </template>
       <label v-for="key in modes.filter(k=>tab===1||tab===2&&k==='discomfort')" :key="key" class="field">{{t('b2_'+key)}}<select v-model="form[key]"><option v-for="a in answers" :key="a" :value="a">{{t('b2_'+(key==='consent'?({yes:'voluntary',no:'involuntary',unknown:'unsure'} as Record<string,string>)[a]||a:a))}}</option></select></label>
       <template v-if="!quick&&[1,4].includes(tab)">
       <label class="field">{{t('b2_testState')}}<select v-model="form.testState" data-test="b2-state" @change="form.testedOn=''"><option v-for="a in states" :key="a" :value="a">{{t('b2_'+a)}}</option></select></label>
       <label v-if="form.testState!=='notTested'" class="field">{{t('b2_testedOn')}}<input v-model="form.testedOn" type="date" :min="form.date" :max="localDate(new Date())"/></label>
       </template>
       <label v-if="!quick" class="field">{{t('b2_followUp')}}<input v-model="form.followUp" type="date" :min="form.date"/></label>
      </div>
      <button v-if="quick" class="outline" type="button" @click="quick=false">{{t('b2_detail')}}</button>
      <B2Fields v-else v-model="form.details" :section="tab" :choices="choices" :busy="busy" @load="loadLinks"/>
      <label v-for="key in inputs.filter(k=>!quick||k==='summary')" :key="key" class="field">{{t('b2_'+key)}}<textarea v-model="form[key]" :data-test="'b2-'+key" rows="2" :aria-invalid="[...form[key]].length>fieldLimits[key]"/><small :class="{over:[...form[key]].length>fieldLimits[key]}">{{[...form[key]].length}} / {{fieldLimits[key]}}</small></label>
      <small aria-live="polite">{{tooLong?t('b2Over'):t('b2Bytes',{n:remaining})}}</small>
     </template>
     <p v-else-if="mode==='disable'">{{t('b2Off')}}</p>
     <p v-else>{{form.date}} · {{form.summary}}</p>
     <template v-if="mode==='attach'">
      <button type="button" data-test="b2-paste" class="outline" @paste.prevent="paste">{{t('b2_paste')}}</button>
      <img v-if="image" :src="image" :alt="t('pvPreview')"/>
     </template>
     <label v-if="id" class="field">{{t('psReason')}}<input v-model="reason" data-test="b2-reason" maxlength="120" required/></label>
    </fieldset>
    <template v-if="!permit">
     <p>{{t('safetyReauth')}}</p>
     <label class="field">{{t('safetyMode')}}<select v-model="recovery" @change="secret=''"><option :value="false">{{t('pvPass')}}</option><option :value="true">{{t('pvCode')}}</option></select></label>
     <label class="field">{{t(recovery?'pvCode':'pvPass')}}<input v-model="secret" type="password" data-test="b2-proof" required maxlength="512" autocomplete="off"/></label>
     <button class="primary" data-test="b2-prepare" :disabled="busy||(mode==='attach'&&!attachment)||((mode==='create'||mode==='edit')&&(remaining<0||tooLong))">{{t(mode==='disable'?'pvDisable':'b2Review')}}</button>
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
img{max-width:100%;max-height:60vh;object-fit:contain}
article,code{background:var(--sub);border-radius:10px;padding:12px}
.pick{display:flex;align-items:center;gap:8px}
.pick input{width:16px;height:16px;flex-shrink:0}
.over{font-weight:700;text-decoration:underline}
summary{cursor:pointer;padding:8px 0}
p{white-space:pre-wrap;margin:0}
button{height:auto;min-height:36px;white-space:normal}
</style>
