<script setup lang="ts">
import {ref,onMounted,onBeforeUnmount} from 'vue'
import {useI18n} from 'vue-i18n'
import {invoke} from '@tauri-apps/api/core'
import {isLockedError,errorMessageKey} from './errors'
import {parseStorage,parseBackupIds,type StorageUsage,type BackupKind} from './settings-support'
const props=defineProps<{token:string,readGeneration:()=>number}>()
const emit=defineEmits<{lock:[]}>()
const {t,locale}=useI18n()
const stamp=props.readGeneration(),token=props.token
let alive=true,request=0
const current=(n:number)=>alive&&props.readGeneration()===stamp&&props.token===token&&n===request
const storage=ref<StorageUsage|null>(null),kind=ref<BackupKind>('member'),files=ref<string[]>([]),selected=ref(''),pass=ref(''),busy=ref(false),error=ref(''),verified=ref(false)
const types:BackupKind[]=['member','family','cabinet']
const label=(k:BackupKind)=>t('settingsCenterBackup_'+k)
const bytes=(n:number)=>new Intl.NumberFormat(locale.value,{maximumFractionDigits:2}).format(n/1048576)+' MiB'
const date=(n:number|null)=>n===null?t('settingsCenterNoCopyTime'):new Date(n).toLocaleString(locale.value==='zh'?'zh-CN':'en-US')
function fail(e:unknown,n:number){if(!current(n))return;if(isLockedError(e))emit('lock');else error.value=errorMessageKey(e)}
async function load(refresh:boolean){
 const n=++request;busy.value=true;pass.value='';verified.value=false;error.value='';files.value=[];selected.value=''
 if(refresh)storage.value=null
 try{
  if(refresh){const s=parseStorage(await invoke('settings_storage',{token}));if(!current(n))return;if(!s)throw 'app.unexpected';storage.value=s}
  const ids=parseBackupIds(await invoke('settings_backup_ids',{token,kind:kind.value}));if(!current(n))return;if(!ids)throw 'app.unexpected'
  files.value=ids;selected.value=ids[0]??''
 }catch(e){fail(e,n)}finally{if(current(n))busy.value=false}
}
async function verify(){
 if(busy.value||!files.value.includes(selected.value)||!pass.value)return
 const n=++request;const secret=pass.value;pass.value='';verified.value=false;error.value='';busy.value=true
 try{await invoke('settings_verify_backup',{token,kind:kind.value,id:selected.value,pass:secret});if(current(n))verified.value=true}
 catch(e){fail(e,n)}finally{if(current(n))busy.value=false}
}
onMounted(()=>load(true))
onBeforeUnmount(()=>{alive=false;++request;pass.value='';selected.value='';files.value=[];storage.value=null})
</script>
<template>
 <section class="stack family-backup" data-test="family-storage">
  <h2>{{t('settingsCenterRow_data_storage')}}</h2>
  <p>{{t('settingsCenterStorageHint')}}</p>
  <div v-if="storage" class="stack card" data-test="sc-storage-summary">
   <div class="spread"><span>{{t('settingsCenterStorageArchive')}}</span><strong>{{bytes(storage.archiveBytes)}}</strong></div>
   <div v-for="k in types" :key="k" class="stack">
    <div class="spread"><span>{{label(k)}}</span><strong>{{storage[k==='member'?'memberBackups':k==='family'?'familyBackups':'cabinetBackups'].count}} · {{bytes(storage[k==='member'?'memberBackups':k==='family'?'familyBackups':'cabinetBackups'].bytes)}}</strong></div>
    <small>{{t('settingsCenterLatestFile')}} · {{date(storage[k==='member'?'memberBackups':k==='family'?'familyBackups':'cabinetBackups'].latestMs)}}</small>
   </div>
  </div>
  <button type="button" class="outline" data-test="sc-storage-refresh" :disabled="busy" @click="load(true)">{{t('reload')}}</button>
  <form class="stack card" autocomplete="off" @submit.prevent="verify">
   <h3>{{t('settingsCenterRow_data_verifyBackup')}}</h3>
   <p>{{t('settingsCenterVerifyHint')}}</p>
   <label class="field">{{t('settingsCenterBackupKind')}}<select v-model="kind" :disabled="busy" data-test="sc-verify-kind" @change="load(false)"><option v-for="k in types" :key="k" :value="k">{{label(k)}}</option></select></label>
   <label v-if="files.length" class="field">{{t('settingsCenterBackupFile')}}<select v-model="selected" data-test="sc-verify-file" :disabled="busy" @change="pass='';verified=false;error=''"><option v-for="f in files" :key="f" :value="f">{{f}}.{{kind==='member'?'hdb':kind==='family'?'hdfamily':'hdcab'}}</option></select></label>
   <p v-else-if="!busy">{{t('settingsCenterNoBackups')}}</p>
   <label class="field">{{t('settingsCenterBackupPassword')}}<input v-model="pass" type="password" required maxlength="512" autocomplete="off" data-test="sc-verify-pass" :disabled="busy||!selected"/></label>
   <button type="submit" class="primary" data-test="sc-verify-backup" :disabled="busy||!selected||!pass">{{t(busy?'waiting':'settingsCenterVerifyNow')}}</button>
   <p v-if="verified" role="status" data-test="sc-verify-pass-result">{{t(kind==='member'?'settingsCenterVerifyMemberPass':'settingsCenterVerifyContainerPass')}}</p>
   <p v-if="error" role="alert" data-test="sc-storage-error">{{t(error)}}</p>
  </form>
 </section>
</template>
