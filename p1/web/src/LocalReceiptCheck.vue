<script setup lang="ts">
import { onBeforeUnmount, onMounted, reactive, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { invoke } from '@tauri-apps/api/core'
import { isLockedError } from './errors'
import { localCounts, receiptQuery, type Counts } from './local-receipt'

const props=defineProps<{token:string;readGeneration:()=>number}>()
const emit=defineEmits<{lock:[]}>()
const {t}=useI18n()
const token=props.token, epoch=props.readGeneration()
const fields={bindingId:'r3InboxBinding',generation:'r3CheckGen',sourceInstance:'r3CheckInstance',batchId:'r3InboxBatch',digest:'r3InboxDigest'}
const empty=()=>({bindingId:'',generation:'',sourceInstance:'',batchId:'',digest:''})
const form=reactive(empty()), busy=ref(false), result=ref<Counts|null>()
let request=0, timer=0
function reset(clear=false){
 ++request
 clearTimeout(timer)
 busy.value=false
 result.value=undefined
 if(clear)Object.assign(form,empty())
}
function hidden(){if(document.hidden)reset(true)}
onMounted(()=>document.addEventListener('visibilitychange',hidden))
onBeforeUnmount(()=>{document.removeEventListener('visibilitychange',hidden);reset(true)})
async function check(){
 if(busy.value)return
 reset()
 const id=request
 const current=()=>id===request&&props.token===token&&props.readGeneration()===epoch&&!document.hidden
 if(!current())return
 const query=receiptQuery(form)
 if(!query){result.value=null;return}
 busy.value=true
 timer=window.setTimeout(()=>{if(current()){reset();result.value=null}},15000)
 try{
  const value=await invoke('r3_local_receipt',{token,query})
  if(current())result.value=localCounts(value,query.batchId)
 }catch(e){
  if(!current())return
  if(isLockedError(e)){reset(true);emit('lock');return}
  result.value=null
 }finally{
  if(current()){clearTimeout(timer);busy.value=false}
 }
}
</script>

<template>
 <details data-test="local-check" @toggle="!($event.target as HTMLDetailsElement).open&&reset(true)">
  <summary>{{t('r3LocalCheck')}}</summary>
  <p>{{t('r3CheckIntro')}}</p>
  <form autocomplete="off" class="stack" novalidate @submit.prevent="check" @input="reset()">
   <label v-for="(label,key) in fields" :key="key" class="field">
    {{t(label)}}<input v-model="form[key]" :data-test="'check-'+key" maxlength="128" :spellcheck="false" required/>
   </label>
   <button class="primary" type="submit" :disabled="busy">{{t('r3LocalCheck')}}</button>
  </form>
  <p role="status" aria-live="polite">
   <template v-if="busy">{{t('r3AwaitReceipt')}}</template>
   <template v-else-if="result">{{t('r3CheckFound')}} · {{t('externalReceiptInserted',{n:result.inserted})}} · {{t('externalReceiptRevised',{n:result.revised})}} · {{t('externalReceiptUnchanged',{n:result.unchanged})}}</template>
   <template v-else-if="result===null">{{t('r3CheckUnknown')}}</template>
  </p>
  <p>{{t('r3CheckFrozen')}}</p>
 </details>
</template>
<style scoped>
summary{cursor:pointer;font-weight:600}
form{max-width:40rem}
input{min-width:0;width:100%;font:inherit;color:inherit}
p{overflow-wrap:anywhere}
</style>
