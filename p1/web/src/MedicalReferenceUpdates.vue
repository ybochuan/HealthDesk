<script setup lang="ts">
import {nextTick,ref,onBeforeUnmount,watch,computed} from 'vue'
import {useI18n} from 'vue-i18n'
import {referenceMessages,extraCopy} from './medical-reference-copy'
import {referenceUpdate,type UpdateAction,type RollbackTarget} from './medical-reference-update'
import {errorMessageKey} from './errors.ts'

defineProps<{expanded?:boolean}>()
const {t,locale}=useI18n({useScope:'local',inheritLocale:true,messages:{zh:{...referenceMessages.zh,...extraCopy.zh},en:{...referenceMessages.en,...extraCopy.en}}})
const {t:globalT}=useI18n({useScope:'global',inheritLocale:true})
const summary=ref<HTMLElement>(),confirmButton=ref<HTMLButtonElement>(),rollbackButton=ref<HTMLButtonElement>()
const {status,candidate,busy,note,releaseNote,lastCheck,lastChange,read:readStatus,run}=referenceUpdate
const rollbackTarget=ref<RollbackTarget|null>(null)
const confirming=computed(()=>!!rollbackTarget.value)
watch(()=>[status.value?.activeVersion,status.value?.rollbackVersion],()=>{
 if(rollbackTarget.value&&(rollbackTarget.value.activeVersion!==status.value?.activeVersion||rollbackTarget.value.rollbackVersion!==status.value?.rollbackVersion))rollbackTarget.value=null
})
const doing={check:'checking',install:'installing',rollback:'rollingBack',status:'working'} as const
let mounted=true
async function afterReplacement(from:HTMLElement|undefined){
 await nextTick()
 if(mounted&&from&&!from.isConnected&&document.activeElement===document.body)summary.value?.focus()
}
async function read(event:MouseEvent){
 const from=event.currentTarget as HTMLElement
 const pending=readStatus()
 void afterReplacement(from)
 await pending
 void afterReplacement(from)
}
async function confirmRollback(on:boolean){
 rollbackTarget.value=on&&status.value&&status.value.rollbackVersion!==null?{activeVersion:status.value.activeVersion,rollbackVersion:status.value.rollbackVersion}:null
 await nextTick()
 if(mounted)(on?confirmButton.value:rollbackButton.value)?.focus()
}
async function action(kind:UpdateAction,event:MouseEvent){
 if(busy.value||!status.value||(kind==='rollback'&&!rollbackTarget.value))return
 const from=event.currentTarget as HTMLElement
 const target=rollbackTarget.value??undefined;rollbackTarget.value=null
 const pending=run(kind,target)
 void afterReplacement(from)
 await pending
 void afterReplacement(from)
}
onBeforeUnmount(()=>{mounted=false})
</script>
<template>
 <details class="med-update" :open="expanded||undefined">
  <summary ref="summary">{{t('upTitle')}}</summary>
  <div class="update-body">
   <p>{{t('upDescription')}}</p>
   <template v-if="status">
    <div class="reference-status" data-test="reference-update-status">
     <div><small>{{t('activeVersionLabel')}}</small><strong>v{{status.activeVersion}}</strong></div>
     <div><small>{{t('availableVersionLabel')}}</small><strong>{{candidate!==null?'v'+candidate:t('noCandidate')}}</strong></div>
     <div><small>{{t('rollbackVersionLabel')}}</small><strong>{{status.rollbackVersion!==null?'v'+status.rollbackVersion:t('noCandidate')}}</strong></div>
     <span class="reference-state" :data-revoked="status.revoked">{{t(status.revoked?'revokedShort':status.configured?'sourceConfigured':'sourceUnconfigured')}}</span>
    </div>
    <p v-if="status.revoked" role="alert">{{t('revoked')}}</p>
    <p v-if="!status.configured">{{t('noFeed')}}</p>
    <p v-if="releaseNote"><b>{{t('signedSummary')}}</b>: {{locale.startsWith('en')?releaseNote.en:releaseNote.zh}}</p>
    <div class="update-buttons">
     <button v-if="status.configured" type="button" class="outline" :aria-disabled="!!busy" @click="action('check',$event)">{{t('check')}}</button>
     <button v-if="status.configured&&candidate!==null" type="button" class="outline" :aria-disabled="!!busy" @click="action('install',$event)">{{t('install',{v:candidate})}}</button>
     <button v-if="status.rollbackVersion!==null&&!confirming" ref="rollbackButton" type="button" class="outline" :aria-disabled="!!busy" @click="!busy&&confirmRollback(true)">{{t('rollback',{v:status.rollbackVersion})}}</button>
     <template v-if="confirming">
      <span>{{t('rollbackConfirmTarget',{from:rollbackTarget?.activeVersion,to:rollbackTarget?.rollbackVersion})}}</span>
      <button ref="confirmButton" type="button" class="outline" :aria-disabled="!!busy" @click="action('rollback',$event)">{{t('confirmRollback')}}</button>
      <button type="button" class="outline" @click="confirmRollback(false)">{{t('cancel')}}</button>
     </template>
    </div>
   </template>
   <p v-if="lastCheck" data-test="reference-last-check">{{t('checkThisRun')}} · {{new Date(lastCheck.at).toLocaleString(locale.startsWith('en')?'en-US':'zh-CN')}} · {{t('checkOutcome_'+lastCheck.outcome)}}</p>
   <p v-else>{{t('noCheckThisRun')}}</p>
   <p v-if="lastChange" data-test="reference-last-change">{{t(lastChange.kind==='install'?'installedFromTo':'rolledBackFromTo',{from:lastChange.from,to:lastChange.to})}} · {{new Date(lastChange.at).toLocaleString(locale.startsWith('en')?'en-US':'zh-CN')}}</p>
   <p v-if="busy||note" role="status">{{busy?t(doing[busy]):note.startsWith('err') && note!=='errUpdate' && note!=='errStatus'?globalT(note,{v:candidate}):t(note,{v:candidate})}}</p>
   <button v-if="!status&&note" type="button" class="outline" :aria-disabled="!!busy" @click="read">{{t('retry')}}</button>
   <button v-else-if="status" type="button" class="outline" :aria-disabled="!!busy" data-test="reference-local-refresh" @click="read">{{t('localRefresh')}}</button>
  </div>
 </details>
</template>
<style scoped>
.med-update{margin-block:8px;color:var(--muted);font-size:13px;overflow-wrap:anywhere}
.med-update summary{color:var(--main);cursor:pointer;font-weight:600;border-radius:8px;width:fit-content;padding:5px 8px}
.med-update p{margin:.55em 0}.update-body{margin-top:4px;padding:6px 10px;background:var(--sub);border-radius:10px}
.update-buttons{display:flex;align-items:center;flex-wrap:wrap;gap:8px}.update-buttons button{max-width:100%;white-space:normal}
.reference-status{display:grid;grid-template-columns:repeat(auto-fit,minmax(96px,1fr));gap:6px;border:1px solid var(--edge);border-radius:10px;padding:9px;background:var(--card)}.reference-status div{display:grid;gap:3px;min-width:0}.reference-status strong{font-size:16px;color:var(--text)}.reference-state{font-size:12px;border-radius:7px;background:var(--tint);padding:4px 6px;align-self:start}.reference-state[data-revoked=true]{color:var(--muted);border:1px solid var(--edge)}
.med-update summary:focus-visible{outline:2px solid var(--main);outline-offset:2px}
</style>
