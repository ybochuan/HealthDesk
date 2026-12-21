<script setup lang="ts">
import {isLockedError,errorMessageKey,normalizeError} from './errors.ts'
import {computed,nextTick,onBeforeUnmount,onMounted,ref} from 'vue'
import {invoke} from '@tauri-apps/api/core'
import {useI18n} from 'vue-i18n'
import {LockKeyhole,ShieldCheck,KeyRound} from 'lucide-vue-next'
import {activityTime,elapsedSince} from './inactivity'

const props=defineProps<{token:string,member:string}>()
const emit=defineEmits<{close:[],lock:[]}>()
const {t,locale}=useI18n()
type Action='create'|'edit'|'void'|'restore'|'attach'|'detach'|'link'|'unlink'
type Asset={id:string,name:string,size:number,digest:string}
type Revision={action:Action,at:string|null,text:string,reason:string,file?:Asset,target?:string}
type Book={legacy:boolean,format:number,stamp:string,records:{id:string,revisions:Revision[]}[],daily:{id:string,kind:string,date:string,time:string,values:string[]}[],links:[string,string][],attached:string[]}
const book=ref<Book>(),index=ref(0),action=ref<Action>('create'),reason=ref('')
const current=computed(()=>book.value?.records[index.value])
const latest=computed(()=>current.value?.revisions.at(-1))
const phase=ref<'loading'|'create'|'key'|'confirm'|'unlock'|'view'|'change'|'preview'>('loading')
const target=ref(''),reverse=ref(''),upload=ref<File>(),image=ref(''),selected=ref<Asset>()
const files=computed(()=>current.value?.revisions.flatMap(r=>r.file&&book.value?.attached.includes(r.file.id)?[r.file]:[])??[])
const endpoints=computed(()=>[
 ...(book.value?.daily.map(d=>({id:'daily:'+d.id,label:[d.date,d.time,t(d.kind),d.values.join('/')].join(' · ')}))??[]),
 ...(book.value?.records.flatMap((r,i)=>r.revisions.at(-1)?.action==='void'?[]:[{id:'private:'+r.id,label:t('psNote')+' '+(i+1)}])??[])
])
const linked=computed(()=>book.value?.links.filter(([id])=>id===current.value?.id).map(([,to])=>to)??[])
const candidates=computed(()=>endpoints.value.filter(e=>e.id!=='private:'+current.value?.id&&!linked.value.includes(e.id)&&
 !book.value?.links.some(([from,to])=>'private:'+from===e.id&&to==='private:'+current.value?.id)))
const incoming=computed(()=>book.value?.links.filter(([,to])=>to===reverse.value).map(([from])=>from)??[])
function label(id:string){return endpoints.value.find(e=>e.id===id)?.label}
function jump(id:string){
 const i=book.value?.records.findIndex(r=>r.id===id)
 if(i!==undefined&&i>=0){index.value=i;reverse.value='';focus()}
}
let picker=false
let destination:{id:string,stamp:string}|undefined
function choose(){
 // A native file picker can blur the WebView. Discard the unlocked book first.
 picker=true
 book.value=undefined
 secret.value=note.value=reason.value=error.value=''
 upload.value=undefined
}
function picked(event:Event){
 picker=false
 const input=event.target as HTMLInputElement
 const file=input.files?.[0]
 input.value=''
 if(!file||!file.size||file.size>1048576||!file.name.toLowerCase().endsWith('.png')){
  upload.value=undefined;error.value=errorMessageKey('private.fileInvalid');return
 }
 upload.value=file;error.value=''
}
function blurred(){if(!picker||book.value||secret.value||upload.value)dismiss()}
function preview(file:Asset){
 selected.value=file;phase.value='preview'
 secret.value=error.value=image.value='';recovery.value=false
 focus()
}
async function asBase64(file:File){
 const bytes=new Uint8Array(await file.arrayBuffer())
 let text=''
 for(let i=0;i<bytes.length;i+=8192)text+=String.fromCharCode(...bytes.subarray(i,i+8192))
 return btoa(text)
}
const secret=ref(''),again=ref(''),note=ref(''),code=ref(''),recovery=ref(false)
const error=ref(''),busy=ref(false),root=ref<HTMLElement>()
let alive=true,epoch=0,start=activityTime(),timer=0
function clear(){
 picker=false;destination=undefined
 image.value=reverse.value=target.value=''
 upload.value=selected.value=undefined
 book.value=undefined
 reason.value=''
 secret.value=again.value=note.value=code.value=error.value=''
 recovery.value=false
}
function focus(){
 void nextTick(()=>root.value?.querySelector<HTMLElement>('textarea[data-test=ps-text],input,button.primary')?.focus())
}
function begin(kind:Action,to='',file?:Asset){
 destination={id:current.value!.id,stamp:book.value!.stamp}
 target.value=to;selected.value=file;upload.value=undefined
 action.value=kind
 note.value=kind==='edit'?latest.value!.text:''
 reason.value=secret.value=error.value=''
 recovery.value=false
 phase.value='change'
 focus()
}
function cancelChange(){
 if(!book.value){dismiss();return}
 image.value=target.value='';selected.value=upload.value=undefined;destination=undefined
 secret.value=note.value=reason.value=error.value=''
 recovery.value=false
 phase.value='view'
 focus()
}
function dismiss(){
 if(!alive)return
 alive=false
 ++epoch
 clear()
 emit('close')
}
function expired(){
 if(elapsedSince(start,activityTime())>=300000){dismiss();return true}
 return !alive
}
function hide(){if(document.hidden)dismiss()}
function toggle(){secret.value=error.value='';recovery.value=!recovery.value;focus()}
async function submit(){
 if(busy.value||expired())return
 const token=props.token,request=++epoch
 const valid=()=>request===epoch&&!expired()
 busy.value=true
 error.value=''
 try{
  switch(phase.value){
   case 'loading':{
    const exists=await invoke<boolean>('private_exists',{token})
    if(valid())phase.value=exists?'unlock':'create'
    break
   }
   case 'create':{
    if(secret.value!==again.value||[...secret.value.trim()].length<10||!note.value.trim()){
     error.value='psRequired';return
    }
    const result=await invoke<string>('private_prepare',{token,pass:secret.value,text:note.value})
    if(valid()){clear();code.value=result;phase.value='key'}
    break
   }
   case 'key':
    code.value='';phase.value='confirm';break
   case 'confirm':
    await invoke('private_confirm',{token,code:secret.value.trim()})
    if(valid()){clear();phase.value='unlock'}
    break
   case 'preview':{
    const data=await invoke<string>('private_original',{token,secret:recovery.value?secret.value.trim():secret.value,recovery:recovery.value,stamp:book.value!.stamp,owner:current.value!.id,file:selected.value!.id})
    if(valid()){secret.value='';image.value='data:image/png;base64,'+data;start=activityTime()}
    break
   }
   case 'change':
   case 'unlock':{
    if(phase.value==='change'&&action.value==='attach'&&!upload.value){error.value=errorMessageKey('private.fileInvalid');return}
    const change=phase.value==='change'?{action:action.value,stamp:destination!.stamp,id:action.value==='create'?'':destination!.id,text:note.value,reason:reason.value,target:target.value,
     name:upload.value?.name??'',data:upload.value?await asBase64(upload.value):''}:null
    if(!valid())return
    if(change&&((['create','edit'].includes(change.action)&&!change.text.trim())||
     (change.action!=='create'&&!change.reason.trim())||(change.action==='edit'&&change.text===latest.value?.text))){
     error.value='psInvalid';return
    }
    const result=await invoke<Book>('private_view',{token,secret:recovery.value?secret.value.trim():secret.value,recovery:recovery.value,change})
    if(valid()){
     clear()
     index.value=!change?0:change.action==='create'?result.records.length-1:index.value
     book.value=result;phase.value='view';start=activityTime()
    }
    break
   }
   case 'view':
    dismiss();return
  }
  focus()
 }catch(e){
  if(!valid())return
  if(isLockedError(e)){dismiss();emit('lock');return}
  const code=normalizeError(e).code
  if(phase.value==='change'||phase.value==='preview'){
   secret.value=''
   if(code==='record.revisionConflict'||code==='record.stateConflict'||code==='operation.conflict'){clear();phase.value='unlock';error.value='psConflict'}
   else if(code==='private.credentialInvalid'||code==='private.grantExpired')error.value='psDenied'
   else if(code==='private.full')error.value='psFull'
   else if(code==='input.invalid')error.value='psInvalid'
   else if(code==='private.fileInvalid'||code==='private.duplicate')error.value=errorMessageKey(e)
   else error.value=errorMessageKey(e)
   focus();return
  }
  clear()
  if(phase.value==='confirm'){phase.value='create';error.value='psMismatch'}
  else error.value=phase.value==='unlock'?'psDenied':errorMessageKey(e)
  focus()
 }finally{busy.value=false}
}
onMounted(()=>{
 timer=window.setInterval(expired,500)
 document.addEventListener('visibilitychange',hide)
 window.addEventListener('pagehide',dismiss)
 window.addEventListener('blur',blurred)
 window.addEventListener('focus',expired)
 void submit()
})
onBeforeUnmount(()=>{
 alive=false;++epoch;clear()
 clearInterval(timer)
 document.removeEventListener('visibilitychange',hide)
 window.removeEventListener('pagehide',dismiss)
 window.removeEventListener('blur',blurred)
 window.removeEventListener('focus',expired)
 void invoke('private_close',{token:props.token}).catch(()=>{})
})
</script>

<template>
 <form ref="root" class="stack private-panel" data-test="private-panel" autocomplete="off" @submit.prevent="submit">
  <div class="identity"><ShieldCheck aria-hidden="true"/><strong>{{member}}</strong><small>{{t('psPreview')}}</small></div>
  <template v-if="phase==='create'">
   <p class="small">{{t('psSetup')}}</p>
   <label class="field">{{t('psPass')}}<input data-test="ps-pass" v-model="secret" autocomplete="new-password" type="password" maxlength="100" required></label>
   <label class="field">{{t('psAgain')}}<input data-test="ps-again" v-model="again" autocomplete="new-password" type="password" maxlength="100" required></label>
   <label class="field">{{t('psNote')}}<textarea data-test="ps-note" v-model="note" rows="2" maxlength="250" autocomplete="off" spellcheck="false" required/></label>
  </template>
  <template v-else-if="phase==='key'">
   <strong>{{t('psCode')}}</strong>
   <code data-test="ps-code" dir="ltr">{{code}}</code>
   <p class="small">{{t('psKeep')}}</p>
  </template>
  <label v-else-if="phase==='confirm'" class="field">{{t('psConfirm')}}<input data-test="ps-confirm" type="password" v-model="secret" autocomplete="off" required></label>
  <template v-else-if="phase==='preview'&&image">
   <strong class="filename">{{selected?.name}}</strong>
   <img data-test="ps-image" :src="image" :alt="t('psOriginal')">
   <small>{{t('psLimit')}}</small>
  </template>
  <template v-else-if="phase==='unlock'||phase==='change'||phase==='preview'">
   <strong v-if="phase==='preview'" class="filename">{{t('psOriginal')}} · {{selected?.name}}</strong>
   <template v-if="phase==='change'">
    <strong>{{t('psAction_'+action)}} · {{t('psNote')}} {{action==='create'?book!.records.length+1:index+1}}</strong>
    <p v-if="book?.legacy||((action==='attach'||action==='link')&&book?.format!==14)" class="small" role="status">{{t('psUpgrade')}}</p>
    <label v-if="action==='create'||action==='edit'" class="field">{{t('psNote')}}<textarea data-test="ps-text" v-model="note" rows="3" maxlength="250" autocomplete="off" spellcheck="false" required/></label>
    <template v-else-if="action==='attach'">
     <label class="field">{{t('psFileHint')}}<input data-test="ps-file" type="file" accept="image/png" :disabled="busy" @click="choose" @change="picked" @cancel="picker=false"/></label>
     <small v-if="upload" class="filename">{{upload.name}} · {{upload.size}} B</small>
    </template>
    <strong v-else-if="action==='detach'" class="filename">{{selected?.name}} · {{t('psKeepHistory')}}</strong>
    <label v-else-if="action==='link'" class="field">{{t('psEndpoint')}}<select data-test="ps-target" v-model="target" required>
     <option value="" disabled>{{t('psChoose')}}</option>
     <option v-for="e in candidates" :value="e.id" :key="e.id">{{e.label}}</option>
    </select></label>
    <strong v-else-if="action==='unlink'">{{label(target)}}</strong>
    <div v-else class="reading">{{latest?.text}}</div>
    <label v-if="action!=='create'" class="field">{{t('psReason')}}<input data-test="ps-reason" v-model="reason" maxlength="160" autocomplete="off" spellcheck="false" required></label>
    <small>{{t('psReauth')}}</small>
   </template>
   <label class="field">{{t(recovery?'psCode':'psPass')}}<input data-test="ps-secret" :key="String(recovery)" v-model="secret" type="password" autocomplete="off" required></label>
   <button type="button" class="link" :disabled="busy" data-test="ps-toggle" @click="toggle"><KeyRound/>{{t(recovery?'psUsePass':'psUseCode')}}</button>
  </template>
  <template v-else-if="phase==='view'&&book&&current&&latest">
   <div class="row">
    <select data-test="ps-select" :aria-label="t('psNote')" v-model="index">
     <option v-for="(record,i) in book.records" :key="record.id" :value="i">{{t('psNote')}} {{i+1}} · {{record.revisions.at(-1)?.action==='void'?t('psVoided'):record.revisions.at(-1)?.text.slice(0,18)}}</option>
    </select>
    <button type="button" data-test="ps-add" class="outline" @click="begin('create')">{{t('psAction_create')}}</button>
   </div>
   <strong v-if="latest.action==='void'">{{t('psVoided')}}</strong>
   <div v-else class="reading" data-test="ps-reading">{{latest.text}}</div>
   <div class="row wrap">
    <button v-if="latest.action==='void'" type="button" data-test="ps-restore" class="outline" @click="begin('restore')">{{t('psAction_restore')}}</button>
    <template v-else>
     <button type="button" data-test="ps-edit" class="outline" @click="begin('edit')">{{t('psAction_edit')}}</button>
     <button type="button" data-test="ps-void" class="outline" @click="begin('void')">{{t('psAction_void')}}</button>
    </template>
   </div>
   <section v-if="latest.action!=='void'" class="evidence">
    <div class="row wrap">
     <button type="button" class="outline" data-test="ps-attach" @click="begin('attach')">{{t('psAction_attach')}}</button>
     <button type="button" class="outline" data-test="ps-link" :disabled="!candidates.length" @click="begin('link')">{{t('psAction_link')}}</button>
    </div>
    <div class="row wrap" v-for="f in files" :key="f.id">
     <button type="button" class="link filename" data-test="ps-preview" @click="preview(f)">{{f.name}} · {{f.size}} B</button>
     <button type="button" class="outline" data-test="ps-detach" @click="begin('detach',f.id,f)">{{t('psAction_detach')}}</button>
    </div>
    <div class="row wrap" v-for="to in linked" :key="to">
     <button type="button" data-test="ps-forward" class="link filename" @click="to.startsWith('private:')?jump(to.slice(8)):reverse=to">{{label(to)}}</button>
     <button type="button" data-test="ps-unlink" class="outline" @click="begin('unlink',to)">{{t('psAction_unlink')}}</button>
    </div>
    <label class="field" v-if="book.links.length">{{t('psReverse')}}<select data-test="ps-reverse" v-model="reverse">
     <option value="">{{t('psChoose')}}</option>
     <option v-for="e in endpoints.filter(e=>book?.links.some(([,to])=>to===e.id))" :key="e.id" :value="e.id">{{e.label}}</option>
    </select></label>
    <button type="button" v-for="from in incoming" :key="from" class="link" data-test="ps-backlink" @click="jump(from)">{{t('psGo')}} · {{label('private:'+from)}}</button>
   </section>
   <details :key="current.id" data-test="ps-history">
    <summary>{{t('psHistory')}} · {{current.revisions.length}}</summary>
    <article v-for="(version,i) in current.revisions.slice().reverse()" :key="current.revisions.length-i">
     <strong>{{current.revisions.length-i}} · {{t('psAction_'+version.action)}}</strong>
     <small>{{version.at?new Date(version.at).toLocaleString(locale):t('psUnknown')}}</small>
     <p>{{version.text}}</p>
     <button v-if="version.file&&latest.action!=='void'" type="button" class="link filename" data-test="ps-historical" @click="preview(version.file)">{{version.file.name}} · {{version.file.size}} B</button>
     <small v-if="version.target&&label(version.target)">{{label(version.target)}}</small>
     <small v-if="version.reason">{{t('psReason')}} · {{version.reason}}</small>
    </article>
   </details>
   <small>{{t('psLimit')}}</small>
  </template>
  <p v-if="error" role="alert">{{t(error)}}</p>
  <div class="row wrap">
   <button v-if="phase==='change'||phase==='preview'" type="button" class="outline" :disabled="busy" @click="cancelChange">{{t(image?'close':'cancel')}}</button>
   <button v-else-if="phase!=='view'" class="outline" type="button" @click="dismiss">{{t('cancel')}}</button>
   <button v-if="image" type="button" class="primary" data-test="ps-lock" @click="dismiss">{{t('psLock')}}</button>
   <button v-else data-test="ps-submit" class="primary" type="submit" :disabled="busy||phase==='loading'"><LockKeyhole/>{{t(busy||phase==='loading'?'waiting':phase==='create'?'psGenerate':phase==='key'?'psSaved':phase==='confirm'?'psCreate':phase==='view'?'psLock':phase==='change'?'psApply':'psOpen')}}</button>
  </div>
 </form>
</template>

<style scoped>
.private-panel{grid-template-columns:minmax(0,1fr)}
.identity{display:flex;align-items:center;gap:8px;color:var(--main)}
.identity strong{overflow-wrap:anywhere}
.identity small{margin-left:auto;flex:none}
code,.reading{background:var(--sub);border:1px solid var(--edge);border-radius:10px;padding:14px;line-height:1.6;overflow-wrap:anywhere;white-space:pre-wrap;user-select:text}
.private-panel .primary{flex:1}
.private-panel .link{justify-self:start}
.private-panel select{flex:1}
summary{cursor:pointer;color:var(--main);font-weight:600}
article{display:grid;gap:5px;border-top:1px solid var(--edge);padding:10px 0;overflow-wrap:anywhere;white-space:pre-wrap}
details{min-width:0}
.evidence{display:grid;grid-template-columns:minmax(0,1fr);gap:10px;border-block:1px solid var(--edge);padding-block:12px}
.filename{overflow-wrap:anywhere;white-space:normal;max-width:100%;min-width:0;text-align:left}
img{display:block;max-width:100%;max-height:42dvh;object-fit:contain;margin:auto}
</style>
