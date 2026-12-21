<script setup lang="ts">
import {computed} from 'vue'
import {useI18n} from 'vue-i18n'
import {Download,RefreshCw} from 'lucide-vue-next'
import type {programUpdate} from './program-update'

const {t}=useI18n()
const props=defineProps<{updater:ReturnType<typeof programUpdate>}>()
const state=props.updater.state
const busy=computed(()=>['checking','downloading','installing'].includes(state.phase))
const status=computed(()=>({
 idle:'',checking:'appUpdateChecking',current:'appUpdateCurrent',available:'appUpdateAvailable',
 downloading:'appUpdateDownloading',downloaded:'appUpdateDownloaded',installing:'appUpdateInstalling',
})[state.phase])
</script>

<template>
 <section class="update-stack" data-test="program-update-controls">
  <p class="update-version" tabindex="-1" data-dialog-initial-focus>{{t('appUpdateVersion',{version:state.info?.currentVersion})}}</p>
  <p v-if="updater.lastResult()" role="status" data-test="program-update-last-attempt">{{t(updater.lastResult(),{target:state.info?.lastAttempt?.targetVersion,current:state.info?.currentVersion})}}</p>
  <p>{{t('appUpdatePrivacy')}}</p>
  <div class="row wrap">
   <button type="button" class="outline" data-test="program-update-check" :aria-disabled="busy" @click="updater.check"><RefreshCw :size="16" aria-hidden="true"/>{{t('appUpdateCheck')}}</button>
  </div>
  <p v-if="state.error" role="alert">{{t(state.error)}}</p>
  <div role="status">
   <p v-if="status&&!state.error">{{t(status,{version:state.release?.version})}}</p>
  </div>
  <template v-if="state.release">
   <section v-if="state.release.notes" class="update-notes">
    <h2>{{t('appUpdateNotes')}}</h2>
    <p tabindex="0">{{state.release.notes}}</p>
   </section>
   <p>{{t('appUpdateRestartHint')}}</p>
   <div class="row wrap">
    <button type="button" class="outline" data-test="program-update-download" :aria-disabled="state.phase!=='available'" @click="updater.download"><Download :size="16" aria-hidden="true"/>{{t('appUpdateDownload')}}</button>
    <button type="button" class="primary" data-test="program-update-install" :aria-disabled="state.phase!=='downloaded'" @click="updater.install">{{t('appUpdateInstall')}}</button>
   </div>
  </template>
 </section>
</template>

<style scoped>
.update-stack{display:grid;gap:12px;overflow-wrap:anywhere}
.update-stack p{line-height:1.5;margin:0}
.update-version,.update-notes h2{font-weight:650}
.update-notes{border:1px solid var(--edge);border-radius:10px;background:var(--tint);padding:10px}
.update-notes h2{font-size:inherit;margin:0 0 6px}
.update-notes p{white-space:pre-wrap;max-height:25vh;overflow:auto}
[aria-disabled=true]{opacity:.55;cursor:not-allowed}
</style>
