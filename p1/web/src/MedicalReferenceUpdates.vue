<script setup lang="ts">
import {ref,onMounted,onBeforeUnmount} from 'vue'
import {useI18n} from 'vue-i18n'
import {invoke} from '@tauri-apps/api/core'
import {referenceMessages,extraCopy} from './medical-reference-copy'
const emit=defineEmits<{changed:[];revoked:[value:boolean]}>()
const {t,locale}=useI18n({useScope:'local',inheritLocale:true,messages:{zh:{...referenceMessages.zh,...extraCopy.zh},en:{...referenceMessages.en,...extraCopy.en}}})
type Status={configured:boolean;activeVersion:number;rollbackVersion:number|null;revoked:boolean}
const status=ref<Status|null>(null),candidate=ref<number|null>(null),busy=ref(false),confirming=ref(false),note=ref(''),problem=ref(false)
const releaseNote=ref<{zh:string,en:string}|null>(null)
let mounted=true
function assign(s:Status){status.value=s;emit('revoked',s.revoked)}
async function read(){
  busy.value=true
  try{const s=await invoke<Status>('medical_update_status');if(mounted){assign(s);problem.value=false}}
  catch{if(mounted){status.value=null;problem.value=true;note.value='errStatus'}}
  finally{if(mounted)busy.value=false}
}
async function action(kind:'check'|'install'|'rollback'){
  if(busy.value||!status.value)return
  const next=candidate.value,last=status.value.rollbackVersion
  if((kind==='install'&&next===null)||(kind==='rollback'&&(last===null||!confirming.value)))return
  busy.value=true;note.value='';problem.value=false;confirming.value=false;candidate.value=null;releaseNote.value=null
  try{
    if(kind==='check'){
      const found=await invoke<{version:number;available:boolean;summaryZh:string;summaryEn:string}>('medical_update_check',{consent:true})
      const current=await invoke<Status>('medical_update_status')
      if(mounted){assign(current);candidate.value=found.available?found.version:null;releaseNote.value=found.available?{zh:found.summaryZh,en:found.summaryEn}:null;note.value=found.available?'available':'current'}
    }else{
      const s=kind==='install'?await invoke<Status>('medical_update_install',{consent:true,expectedVersion:next}):await invoke<Status>('medical_update_rollback',{expectedVersion:last})
      if(mounted){assign(s);note.value='changed';emit('changed')}
    }
  }catch{
    // A failed fetch can still have accepted a signed revocation. Drop cached public cards.
    if(mounted){emit('changed');status.value=null;note.value='errUpdate';problem.value=true}
  }
  finally{if(mounted)busy.value=false}
}
onMounted(read)
onBeforeUnmount(()=>{mounted=false})
</script>
<template>
 <details class="med-update">
  <summary>{{t('upTitle')}}</summary>
  <p>{{t('upDescription')}}</p>
  <template v-if="status">
   <p>{{t('localStatus',{v:status.activeVersion})}}<span v-if="status.revoked"> · {{t('revoked')}}</span></p>
   <p v-if="!status.configured">{{t('noFeed')}}</p>
   <p v-if="releaseNote"><b>{{t('signedSummary')}}</b>: {{locale.startsWith('en')?releaseNote.en:releaseNote.zh}}</p>
   <div class="update-buttons">
    <button v-if="status.configured" type="button" class="outline" :disabled="busy" @click="action('check')">{{t('check')}}</button>
    <button v-if="candidate!==null" type="button" class="outline" :disabled="busy" @click="action('install')">{{t('install',{v:candidate})}}</button>
    <button v-if="status.rollbackVersion!==null&&!confirming" type="button" class="outline" :disabled="busy" @click="confirming=true">{{t('rollback',{v:status.rollbackVersion})}}</button>
    <template v-if="confirming">
     <span>{{t('rollback',{v:status.rollbackVersion})}}?</span>
     <button type="button" class="outline" :disabled="busy" @click="action('rollback')">{{t('confirmRollback')}}</button>
     <button type="button" class="outline" @click="confirming=false">{{t('cancel')}}</button>
    </template>
   </div>
  </template>
  <p role="status">{{busy?t('working'):note?t(note,{v:candidate}):''}}</p>
  <button v-if="problem&&!busy" type="button" class="outline" @click="note='';read()">{{t('retry')}}</button>
 </details>
</template>
<style scoped>
.med-update{margin-block-start:12px;border-block-start:1px solid var(--edge);padding:12px 4px;color:var(--muted);font-size:13px;overflow-wrap:anywhere}.med-update summary{color:var(--ink);cursor:pointer;font-weight:600}.med-update p{margin:.55em 0}.update-buttons{display:flex;align-items:center;flex-wrap:wrap;gap:8px}.update-buttons button{max-width:100%;white-space:normal}.med-update summary:focus-visible{outline:2px solid var(--main);outline-offset:2px}
</style>
