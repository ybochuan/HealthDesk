<script setup lang="ts">
import {computed,ref,watch,nextTick} from 'vue'
import {useI18n} from 'vue-i18n'
import {Download,RefreshCw} from 'lucide-vue-next'
import type {programUpdate} from './program-update'
const {t,locale}=useI18n()
const props=defineProps<{updater:ReturnType<typeof programUpdate>}>()
const state=props.updater.state
const busy=computed(()=>props.updater.busy())
const confirming=ref<string|null>(null),confirmButton=ref<HTMLButtonElement>(),installButton=ref<HTMLButtonElement>()
watch(()=>[state.phase,state.release?.version],()=>{if(state.phase!=='downloaded'||confirming.value!==state.release?.version)confirming.value=null})
const status=computed(()=>({
 idle:'',checking:'appUpdateChecking',current:'appUpdateCurrent',available:'appUpdateAvailable',
 downloading:'appUpdateDownloading',downloaded:'appUpdateDownloaded',installing:'appUpdateInstalling',
})[state.phase])
const progress=computed(()=>state.transfer?.phase==='receiving'&&state.transfer.total!==null?Math.floor(100*state.transfer.received/state.transfer.total):null)
const size=(n:number)=>new Intl.NumberFormat(locale.value,{maximumFractionDigits:1}).format(n/1048576)+' MiB'
function requestInstall(){if(state.phase==='downloaded'&&state.release){confirming.value=state.release.version;void nextTick(()=>confirmButton.value?.focus())}}
function cancelInstall(){confirming.value=null;void nextTick(()=>installButton.value?.focus())}
function install(){if(confirming.value!==state.release?.version||state.phase!=='downloaded')return;confirming.value=null;void props.updater.install()}
</script>
<template>
 <section class="update-stack" data-test="program-update-controls">
  <div class="update-header">
   <p class="update-version" tabindex="-1" data-dialog-initial-focus>{{t('appUpdateVersion',{version:state.info?.currentVersion})}}</p>
   <span class="update-tag">{{t('appUpdateCandidateChannel')}}</span>
  </div>
  <p v-if="updater.lastResult()" role="status" data-test="program-update-last-attempt">{{t(updater.lastResult(),{target:state.info?.lastAttempt?.targetVersion,current:state.info?.currentVersion})}}</p>
  <p v-if="state.lastCheck" class="update-meta" data-test="program-update-last-check">{{t('appUpdateCheckThisRun')}} · {{new Date(state.lastCheck.at).toLocaleString(locale==='zh'?'zh-CN':'en-US')}} · {{t('appUpdateCheckOutcome_'+state.lastCheck.outcome)}}</p>
  <p v-else class="update-meta">{{t('appUpdateNoCheckThisRun')}}</p>
  <p>{{t('appUpdatePrivacy')}}</p>
  <div class="row wrap">
   <button type="button" class="outline" data-test="program-update-check" :aria-disabled="busy" @click="updater.check"><RefreshCw :size="16" aria-hidden="true"/>{{t('appUpdateCheck')}}</button>
  </div>
  <p v-if="state.error" role="alert">{{t(state.error)}}</p>
  <p v-if="state.cancelled" role="status" data-test="program-update-cancelled">{{t('appUpdateCancelled')}}</p>
  <div role="status">
   <p v-if="status&&(!state.error||state.phase==='downloading')&&!state.cancelled">{{t(status,{version:state.release?.version})}}</p>
  </div>
  <div v-if="state.phase==='downloading'" class="update-transfer" data-test="program-update-transfer">
   <progress v-if="progress!==null" :value="progress" max="100" :aria-label="t('appUpdateTransferProgress')"/>
   <progress v-else :aria-label="t('appUpdateTransferProgress')"/>
   <p data-test="program-update-bytes">{{state.transfer?size(state.transfer.received)+(state.transfer.total===null?'':(' / '+size(state.transfer.total))):t('appUpdateTransferUnknown')}}<template v-if="progress!==null"> · {{progress}}%</template></p>
   <p v-if="state.transfer?.phase==='verifying'">{{t('appUpdateVerifying')}}</p>
   <p v-if="state.cancelRequested" role="status" data-test="program-update-cancelling">{{t('appUpdateCancelling')}}</p>
   <button type="button" class="outline" data-test="program-update-cancel" :disabled="!state.transfer||state.cancelRequested" @click="updater.cancelDownload">{{t('appUpdateCancel')}}</button>
   <p class="update-meta">{{t('appUpdateCloseKeepsTransfer')}}</p>
  </div>
  <template v-if="state.release">
   <section v-if="state.release.notes" class="update-notes">
    <h2>{{t('appUpdateNotes')}}</h2>
    <p tabindex="0">{{state.release.notes}}</p>
   </section>
   <p>{{t('appUpdateRestartHint')}}</p>
   <div class="row wrap">
    <button type="button" class="outline" data-test="program-update-download" :aria-disabled="state.phase!=='available'" @click="updater.download"><Download :size="16" aria-hidden="true"/>{{t('appUpdateDownload')}}</button>
    <button type="button" class="primary" ref="installButton" data-test="program-update-install" :aria-disabled="state.phase!=='downloaded'" @click="requestInstall">{{t('appUpdateInstall')}}</button>
   </div>
   <div v-if="confirming&&state.phase==='downloaded'" class="update-notes" data-test="program-update-confirmation">
    <p>{{t('appUpdateConfirmVersion',{v:confirming})}}</p>
    <div class="row wrap"><button type="button" class="primary" ref="confirmButton" data-test="program-update-install-confirm" @click="install">{{t('appUpdateConfirmInstall')}}</button><button type="button" class="outline" @click="cancelInstall">{{t('cancel')}}</button></div>
   </div>
  </template>
 </section>
</template>
<style scoped>
.update-stack{display:grid;gap:12px;overflow-wrap:anywhere}
.update-stack p{line-height:1.5;margin:0}
.update-header{display:flex;gap:8px;align-items:center;flex-wrap:wrap;justify-content:space-between}
.update-tag{border-radius:9px;background:var(--tint);color:var(--main);padding:3px 8px;font-size:12px}
.update-meta{color:var(--muted);font-size:12px}
.update-version,.update-notes h2{font-weight:650}
.update-notes,.update-transfer{border:1px solid var(--edge);border-radius:10px;background:var(--tint);padding:10px}
.update-notes h2{font-size:inherit;margin:0 0 6px}
.update-notes p{white-space:pre-wrap;max-height:25vh;overflow:auto}
.update-notes .row{margin-top:8px}
.update-transfer{display:grid;gap:8px}.update-transfer progress{width:100%;height:10px;accent-color:var(--main)}
[aria-disabled=true],button:disabled{opacity:.55;cursor:not-allowed}
</style>
