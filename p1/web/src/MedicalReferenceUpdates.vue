<script setup lang="ts">
import {nextTick,ref,onMounted,onBeforeUnmount} from 'vue'
import {useI18n} from 'vue-i18n'
import {invoke} from '@tauri-apps/api/core'
import {referenceMessages,extraCopy} from './medical-reference-copy'

const emit=defineEmits<{'catalog-state':[state:'ready'|'changed'|'revoked'|'uncertain']}>()
const {t,locale}=useI18n({useScope:'local',inheritLocale:true,messages:{zh:{...referenceMessages.zh,...extraCopy.zh},en:{...referenceMessages.en,...extraCopy.en}}})
type Status={configured:boolean;activeVersion:number;rollbackVersion:number|null;revoked:boolean}
type Action='check'|'install'|'rollback'
const summary=ref<HTMLElement>(),confirmButton=ref<HTMLButtonElement>(),rollbackButton=ref<HTMLButtonElement>()
const status=ref<Status|null>(null),candidate=ref<number|null>(null),busy=ref<Action|'status'|null>(null),confirming=ref(false),note=ref('')
const releaseNote=ref<{zh:string,en:string}|null>(null)
const doing={check:'checking',install:'installing',rollback:'rollingBack',status:'working'} as const
let mounted=true,lastVersion:number|undefined,pollTimer=0,pollEpoch=0

function accept(s:Status){
  const changed=lastVersion!==undefined&&lastVersion!==s.activeVersion
  status.value=s;lastVersion=s.activeVersion
  emit('catalog-state',s.revoked?'revoked':changed?'changed':'ready')
}
async function afterReplacement(from:HTMLElement|undefined){
  await nextTick()
  if(mounted&&from&&!from.isConnected&&document.activeElement===document.body)summary.value?.focus()
}
async function read(event?:MouseEvent){
  if(busy.value)return
  const from=event?.currentTarget as HTMLElement|undefined
  busy.value='status';note.value=''
  void afterReplacement(from)
  try{const s=await invoke<Status>('medical_update_status');if(mounted)accept(s)}
  catch{if(mounted){status.value=null;note.value='errStatus'}}
  finally{if(mounted)busy.value=null}
}
async function confirmRollback(on:boolean){
  confirming.value=on
  await nextTick()
  if(mounted)(on?confirmButton.value:rollbackButton.value)?.focus()
}
function stopPoll(){++pollEpoch;clearTimeout(pollTimer)}
function watchWithdrawal(){
  const epoch=++pollEpoch
  const active=()=>mounted&&epoch===pollEpoch&&busy.value==='install'
  const poll=async()=>{
    if(!active())return
    try{
      const current=await invoke<Status>('medical_update_status')
      if(active()&&current.revoked){emit('catalog-state','revoked');return}
    }catch{/* The install's final status check handles an unavailable ledger. */}
    if(active())pollTimer=window.setTimeout(poll,500)
  }
  pollTimer=window.setTimeout(poll,500)
}
async function action(kind:Action,event:MouseEvent){
  if(busy.value||!status.value)return
  const next=candidate.value,last=status.value.rollbackVersion
  if((kind==='install'&&next===null)||(kind==='rollback'&&(last===null||!confirming.value)))return
  const from=event.currentTarget as HTMLElement
  busy.value=kind;note.value='';confirming.value=false;candidate.value=null;releaseNote.value=null
  void afterReplacement(from)
  if(kind==='install')watchWithdrawal()
  try{
    if(kind==='check'){
      const found=await invoke<{version:number;available:boolean;summaryZh:string;summaryEn:string}>('medical_update_check',{consent:true})
      const current=await invoke<Status>('medical_update_status')
      if(mounted){
        accept(current);candidate.value=found.available?found.version:null
        releaseNote.value=found.available?{zh:found.summaryZh,en:found.summaryEn}:null
        note.value=found.available?'available':current.revoked?'':'current'
      }
    }else{
      const s=kind==='install'?await invoke<Status>('medical_update_install',{consent:true,expectedVersion:next}):await invoke<Status>('medical_update_rollback',{expectedVersion:last})
      stopPoll()
      if(mounted){accept(s);note.value='changed'}
    }
  }catch{
    stopPoll()
    // Failed downloading may have accepted a signed revocation.
    // Keep existing cards only if local status confirms the previously active version is valid.
    if(!mounted)return
    try{const current=await invoke<Status>('medical_update_status');if(mounted)accept(current)}
    catch{if(mounted){status.value=null;emit('catalog-state','uncertain')}}
    if(mounted){note.value='errUpdate';void afterReplacement(from)}
  }
  finally{if(mounted)busy.value=null}
}
onMounted(()=>{void read()})
onBeforeUnmount(()=>{mounted=false;stopPoll()})
</script>
<template>
 <details class="med-update">
  <summary ref="summary">{{t('upTitle')}}</summary>
  <div class="update-body">
   <p>{{t('upDescription')}}</p>
   <template v-if="status">
    <p>{{t('localStatus',{v:status.activeVersion})}}</p>
    <p v-if="!status.configured">{{t('noFeed')}}</p>
    <p v-if="releaseNote"><b>{{t('signedSummary')}}</b>: {{locale.startsWith('en')?releaseNote.en:releaseNote.zh}}</p>
    <div class="update-buttons">
     <button v-if="status.configured" type="button" class="outline" :aria-disabled="!!busy" @click="action('check',$event)">{{t('check')}}</button>
     <button v-if="candidate!==null" type="button" class="outline" :aria-disabled="!!busy" @click="action('install',$event)">{{t('install',{v:candidate})}}</button>
     <button v-if="status.rollbackVersion!==null&&!confirming" ref="rollbackButton" type="button" class="outline" :aria-disabled="!!busy" @click="!busy&&confirmRollback(true)">{{t('rollback',{v:status.rollbackVersion})}}</button>
     <template v-if="confirming">
      <span>{{t('rollback',{v:status.rollbackVersion})}}?</span>
      <button ref="confirmButton" type="button" class="outline" :aria-disabled="!!busy" @click="action('rollback',$event)">{{t('confirmRollback')}}</button>
      <button type="button" class="outline" @click="confirmRollback(false)">{{t('cancel')}}</button>
     </template>
    </div>
   </template>
   <p v-if="busy||note" role="status">{{busy?t(doing[busy]):t(note,{v:candidate})}}</p>
   <button v-if="!status&&note" type="button" class="outline" :aria-disabled="!!busy" @click="read">{{t('retry')}}</button>
  </div>
 </details>
</template>
<style scoped>
.med-update{margin-block:8px;color:var(--muted);font-size:13px;overflow-wrap:anywhere}
.med-update summary{color:var(--main);cursor:pointer;font-weight:600;border-radius:8px;width:fit-content;padding:5px 8px}
.med-update p{margin:.55em 0}.update-body{margin-top:4px;padding:6px 10px;background:var(--sub);border-radius:10px}
.update-buttons{display:flex;align-items:center;flex-wrap:wrap;gap:8px}.update-buttons button{max-width:100%;white-space:normal}
.med-update summary:focus-visible{outline:2px solid var(--main);outline-offset:2px}
</style>
