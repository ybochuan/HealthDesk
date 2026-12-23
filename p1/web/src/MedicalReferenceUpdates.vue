<script setup lang="ts">
import {nextTick,ref,onBeforeUnmount} from 'vue'
import {useI18n} from 'vue-i18n'
import {referenceMessages,extraCopy} from './medical-reference-copy'
import {referenceUpdate,type UpdateAction} from './medical-reference-update'
import {errorMessageKey} from './errors.ts'

defineProps<{expanded?:boolean}>()
const {t,locale}=useI18n({useScope:'local',inheritLocale:true,messages:{zh:{...referenceMessages.zh,...extraCopy.zh},en:{...referenceMessages.en,...extraCopy.en}}})
const {t:globalT}=useI18n({useScope:'global',inheritLocale:true})
const summary=ref<HTMLElement>(),confirmButton=ref<HTMLButtonElement>(),rollbackButton=ref<HTMLButtonElement>()
const {status,candidate,busy,note,releaseNote,read:readStatus,run}=referenceUpdate
const confirming=ref(false)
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
 confirming.value=on
 await nextTick()
 if(mounted)(on?confirmButton.value:rollbackButton.value)?.focus()
}
async function action(kind:UpdateAction,event:MouseEvent){
 if(busy.value||!status.value||(kind==='rollback'&&!confirming.value))return
 const from=event.currentTarget as HTMLElement
 confirming.value=false
 const pending=run(kind)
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
   <p v-if="busy||note" role="status">{{busy?t(doing[busy]):note.startsWith('err')?globalT(note,{v:candidate}):t(note,{v:candidate})}}</p>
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
