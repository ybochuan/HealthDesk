<script setup lang="ts">
import {ref,computed,onMounted,onBeforeUnmount} from 'vue'
import {useI18n} from 'vue-i18n'
import {invoke} from '@tauri-apps/api/core'
import {errorCatalog} from './error-catalog'
import {presentError,isLockedError} from './errors'
import {parseOcrState,parseDiagnostics,diagnosticText,type Diagnostics} from './settings-support'
const props=defineProps<{section:'devices'|'about',token:string,readGeneration:()=>number}>()
const emit=defineEmits<{lock:[],publishing:[boolean]}>()
const {t}=useI18n()
const stamp=props.readGeneration(),token=props.token
let alive=true,seq=0
const current=(n:number)=>alive&&props.readGeneration()===stamp&&props.token===token&&n===seq
const loaded=ref<boolean|null>(null),ocrPassed=ref(false),report=ref<Diagnostics|null>(null),confirmed=ref(false),exported=ref(false),busy=ref(false),error=ref(''),safeCode=ref(''),safeTrace=ref(''),query=ref(''),copyStatus=ref<'idle'|'success'|'failure'>('idle')
let copyAttempt=0
const errorRows=computed(()=>Object.values(errorCatalog).filter(e=>!query.value.trim()||e.code.toLowerCase().includes(query.value.trim().toLowerCase())||t(e.messageKey).toLowerCase().includes(query.value.trim().toLowerCase())))
const preview=computed(()=>diagnosticText(report.value))
async function run(fn:(n:number)=>Promise<void>,publishing=false){
 if(busy.value||!current(seq))return
 const n=++seq;busy.value=true;error.value='';safeCode.value='';safeTrace.value='';copyStatus.value='idle'
 if(publishing)emit('publishing',true)
 try{await fn(n)}catch(e){
  if(!current(n))return
  if(isLockedError(e))emit('lock')
  else {const p=presentError(e);error.value=p.messageKey;safeCode.value=p.code;safeTrace.value=p.traceId&&/^[a-f0-9]{32}$/.test(p.traceId)?p.traceId:''}
 }finally{if(current(n)){busy.value=false;if(publishing)emit('publishing',false)}}
}
function ocr(test=false){
 void run(async n=>{
  ocrPassed.value=false
  const data=parseOcrState(await invoke(test?'settings_ocr_test':'settings_ocr_status',{token}))
  if(!current(n))return
  if(!data||test&&!data.loaded)throw 'app.unexpected'
  loaded.value=data.loaded;ocrPassed.value=test
 })
}
function selfTest(){
 report.value=null;confirmed.value=false;exported.value=false
 void run(async n=>{
  const r=parseDiagnostics(await invoke('settings_diagnostics',{token}))
  if(!current(n))return;if(!r)throw 'app.unexpected';report.value=r
 })
}
function exportReport(){
 const expected=report.value
 if(!expected||!confirmed.value||busy.value)return
 confirmed.value=false;exported.value=false
 void run(async n=>{
  await invoke('settings_export_diagnostics',{token,preview:expected})
  if(current(n))exported.value=true
 },true)
}
function openFolder(){void run(async()=>{await invoke('settings_open_diagnostics_folder',{token})})}
function project(){void run(async()=>{await invoke('settings_project_page',{token})})}
async function copyCode(){
 if(!safeCode.value)return
 const n=seq,attempt=++copyAttempt,data=safeCode.value+(safeTrace.value?' · '+safeTrace.value:'')
 copyStatus.value='idle'
 try{await navigator.clipboard.writeText(data);if(current(n)&&attempt===copyAttempt)copyStatus.value='success'}catch{if(current(n)&&attempt===copyAttempt)copyStatus.value='failure'}
}
onMounted(()=>{if(props.section==='devices')ocr()})
onBeforeUnmount(()=>{alive=false;++seq;report.value=null;confirmed.value=false;query.value='';safeCode.value='';safeTrace.value='';emit('publishing',false)})
</script>
<template>
 <section class="sc-support" :data-test="'sc-support-'+section">
  <div v-if="section==='devices'" class="sc-support-box" data-test="sc-ocr-panel">
   <h3>{{t('settingsCenterRow_devices_ocrStatus')}}</h3>
   <p>PP-OCRv5 Mobile · ONNX Runtime · CPU</p>
   <p data-test="sc-ocr-state">{{t(loaded===null?'settingsCenterOcrUnknown':loaded?'settingsCenterOcrLoaded':'settingsCenterOcrNotLoaded')}}</p>
   <p>{{t('settingsCenterOcrHint')}}</p>
   <div class="sc-action-set"><button type="button" class="sc-action" :disabled="busy" @click="ocr()">{{t('reload')}}</button><button data-test="sc-ocr-test" type="button" class="sc-action" :disabled="busy" @click="ocr(true)">{{t('settingsCenterRow_devices_ocrTest')}}</button></div>
   <p v-if="ocrPassed" role="status" data-test="sc-ocr-test-result">{{t('settingsCenterOcrPass')}}</p>
  </div>
  <template v-else>
   <div class="sc-support-box" data-test="sc-diagnostics-panel">
    <h3>{{t('settingsCenterRow_about_selfTest')}}</h3>
    <p>{{t('settingsCenterDiagHint')}}</p>
    <button type="button" class="sc-action" data-test="sc-diag-test" :disabled="busy" @click="selfTest">{{t('settingsCenterRunCheck')}}</button>
    <div v-if="report" class="sc-diag-preview" tabindex="-1" data-test="sc-diag-preview">
     <p>{{t('settingsCenterDiagPass')}}</p><pre>{{preview}}</pre>
     <p>{{t('settingsCenterDiagExportHint')}}</p>
     <label><input v-model="confirmed" data-test="sc-diag-confirm" :disabled="busy" type="checkbox"/>{{t('settingsCenterDiagConfirm')}}</label>
     <div class="sc-action-set"><button type="button" class="sc-action" data-test="sc-diag-export" :disabled="busy||!confirmed" @click="exportReport">{{t('settingsCenterDiagExport')}}</button><button v-if="exported" type="button" class="sc-action" data-test="sc-diag-folder" :disabled="busy" @click="openFolder">{{t('settingsCenterDiagFolder')}}</button></div>
     <p v-if="exported" data-test="sc-diag-exported" role="status">{{t('settingsCenterDiagSaved')}}</p>
    </div>
   </div>
   <div class="sc-support-box" data-test="sc-errors-panel">
    <h3>{{t('settingsCenterRow_about_errors')}}</h3>
    <input v-model="query" type="search" class="sc-live-select" :placeholder="t('settingsCenterErrorSearch')" :aria-label="t('settingsCenterErrorSearch')" data-test="sc-error-search"/>
    <div class="sc-error-list" tabindex="0" :aria-label="t('settingsCenterRow_about_errors')">
     <div v-for="e in errorRows" :key="e.code"><code>{{e.code}}</code><span>{{t(e.messageKey)}}</span></div>
     <p v-if="!errorRows.length">{{t('settingsCenterNoErrorResults')}}</p>
    </div>
   </div>
   <div class="sc-support-box" data-test="sc-notices-panel">
    <h3>{{t('settingsCenterBlock_notice')}}</h3>
    <p>{{t('settingsCenterNoticeDraft')}}</p>
    <details><summary data-test="sc-notice-privacy">{{t('settingsCenterRow_about_privacy')}}</summary><p>{{t('settingsCenterPrivacyDraft')}}</p></details>
    <details><summary data-test="sc-notice-terms">{{t('settingsCenterRow_about_terms')}}</summary><p>{{t('settingsCenterTermsDraft')}}</p></details>
    <details><summary data-test="sc-notice-medical">{{t('settingsCenterRow_about_medical')}}</summary><p>{{t('settingsCenterMedicalDraft')}}</p></details>
    <details><summary data-test="sc-notice-licenses">{{t('settingsCenterRow_about_notices')}}</summary><p>{{t('settingsCenterKnownNotices')}}</p></details>
    <button type="button" class="sc-action" :disabled="busy" data-test="sc-project-page" @click="project">{{t('settingsCenterRow_about_project')}}</button>
   </div>
  </template>
  <p v-if="busy" role="status">{{t('waiting')}}</p>
  <div v-if="error" role="alert" data-test="sc-support-error"><p>{{t(error)}}</p><code>{{safeCode}}<template v-if="safeTrace"> · {{safeTrace}}</template></code><button type="button" class="sc-action" @click="copyCode">{{t(safeTrace?'settingsCenterCopyCode':'settingsCenterCopyErrorOnly')}}</button><small v-if="copyStatus!=='idle'" role="status">{{t(copyStatus==='success'?'settingsCenterCopied':'settingsCenterCopyFailed')}}</small></div>
 </section>
</template>
