<script setup lang="ts">
import {computed,nextTick,onBeforeUnmount,ref,shallowRef} from 'vue'
import {useI18n} from 'vue-i18n'
import {invoke} from '@tauri-apps/api/core'
import {errorMessageKey,isLockedError,normalizeError} from './errors'
import {pairState,parseLinkBook,visiblePairs,type LinkBook,type LinkChange} from './cabinet-links'
const props=defineProps<{token:string;doseId:string;readGeneration:()=>number}>()
const emit=defineEmits<{lock:[],lot:[id:string]}>()
const {t}=useI18n(),token=props.token,doseId=props.doseId,stamp=props.readGeneration()
let alive=true
const current=()=>alive&&props.token===token&&props.doseId===doseId&&props.readGeneration()===stamp
const book=shallowRef<LinkBook|null>(null),editing=ref(false),busy=ref(false),error=ref(''),notice=ref('')
const lot=ref(''),reason=ref(''),pending=shallowRef<LinkChange|null>(null),unknown=ref(false)
const manage=ref<HTMLButtonElement>(),selectLot=ref<HTMLSelectElement>()
const dose=computed(()=>book.value?.doses.find(d=>d.id===doseId))
const selectedLot=computed(()=>book.value?.choices.find(d=>d.id===lot.value))
const state=computed(()=>pairState(book.value,doseId,lot.value))
const linkedLots=computed(()=>{const ids=new Set(visiblePairs(book.value).filter(p=>p.doseId===doseId).map(p=>p.lotId));return book.value?.choices.filter(l=>ids.has(l.id))??[]})
onBeforeUnmount(()=>{alive=false;book.value=null;pending.value=null;lot.value=reason.value=''})
async function run(fn:()=>Promise<void>){if(!current()||busy.value)return;busy.value=true;error.value=notice.value='';try{await fn()}catch(e){if(current()){if(isLockedError(e))emit('lock');else error.value=errorMessageKey(e)}}finally{if(current())busy.value=false}}
async function load(){
 book.value=null
 const raw=await invoke<unknown>('cabinet_links',{token})
 if(!current())return
 book.value=parseLinkBook(raw)
 // Do not silently pick a different lot if the selected one has since disappeared.
 if(!book.value?.choices.some(c=>c.id===lot.value))lot.value=''
}
void run(load)
function close(){editing.value=false;pending.value=null;unknown.value=false;reason.value=lot.value='';void nextTick(()=>manage.value?.focus())}
async function begin(){await load();if(!current()||!dose.value)return;editing.value=true;void nextTick(()=>selectLot.value?.focus())}
function review(){
 if(!current()||!state.value||!reason.value.trim()||pending.value||busy.value)return
 error.value=notice.value=''
 pending.value={operation:crypto.randomUUID().replaceAll('-',''),doseId,lotId:lot.value,expected:state.value.expected,linked:!state.value.linked,reason:reason.value.trim()}
}
async function confirm(){
 const change=pending.value;if(!change)return
 try{
  const raw=await invoke<unknown>('save_cabinet_link',{token,change})
  if(!current())return
  const updated=parseLinkBook(raw);if(!updated)throw Error('app.unexpected')
  book.value=updated;close();notice.value='cabLinkSaved'
 }catch(e){
  if(!current())return
  const code=normalizeError(e).code
  if(code==='record.revisionConflict'||code==='record.stateConflict'||code==='record.linkLost'){
   pending.value=null;unknown.value=false;book.value=null
   await load();if(current())error.value='cabLinkConflict'
  }else if(code==='app.unexpected'||code==='storage.failed'){unknown.value=true;error.value='cabLinkUncertain'}
  else{pending.value=null;unknown.value=false;throw e}
 }
}
async function openLot(id:string){book.value=null;await load();if(current()&&pairState(book.value,doseId,id)?.linked)emit('lot',id)}
async function cancel(){const uncertain=unknown.value;close();if(uncertain){book.value=null;await load()}}
</script>
<template>
 <section v-if="dose||error||editing" class="stack" data-test="dose-cabinet-links">
  <template v-if="dose"><h3>{{t('cabLinkTitle')}}</h3>
   <small>{{t('cabLinkBoundary')}}</small>
   <button v-for="item in linkedLots" :key="item.id" type="button" class="link" data-test="dose-open-lot" :disabled="busy" @click="run(()=>openLot(item.id))">{{item.label}}</button>
   <button v-if="!editing" type="button" class="outline" ref="manage" data-test="dose-manage-lots" :disabled="busy" @click="run(begin)">{{t('cabLinkManage')}}</button>
  </template>
  <form v-if="editing&&dose" class="stack" @submit.prevent="review">
   <label class="field">{{t('cabLinkTarget')}}<select ref="selectLot" v-model="lot" data-test="dose-lot-select" :disabled="busy||!!pending" required><option value="" disabled>{{t('cabLinkChoose')}}</option><option v-for="c in book?.choices" :value="c.id" :key="c.id">{{c.label}}</option></select></label>
   <label class="field">{{t('psReason')}}<input v-model="reason" data-test="dose-link-reason" :disabled="busy||!!pending" maxlength="200" required/></label>
   <div v-if="pending" class="stack"><strong>{{t(pending.linked?'cabLinkAdd':'cabLinkRemove')}}</strong><p>{{dose.label}} ↔ {{selectedLot?.label}}</p><p>{{pending.reason}}</p>
    <button type="button" class="primary" data-test="dose-link-confirm" :disabled="busy" @click="run(confirm)">{{t(unknown?'cabLinkRetry':'cabLinkConfirm')}}</button></div>
   <button v-else type="submit" class="outline" data-test="dose-link-review" :disabled="busy||!state||!reason.trim()">{{t(state?.linked?'cabLinkRemove':'cabLinkAdd')}}</button>
   <button type="button" class="link" :disabled="busy" @click="run(cancel)">{{t('cancel')}}</button>
  </form>
  <p v-if="error" role="alert">{{t(error)}}</p><button type="button" v-if="error&&!book" data-test="dose-links-refresh" class="link" :disabled="busy" @click="run(load)">{{t('reload')}}</button><small v-if="notice" role="status">{{t(notice)}}</small>
 </section>
</template>
