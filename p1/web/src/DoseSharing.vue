<script setup lang="ts">
import {onBeforeUnmount,ref,shallowRef} from 'vue'
import {invoke} from '@tauri-apps/api/core'
import {useI18n} from 'vue-i18n'
import {isLockedError,errorMessageKey} from './errors'

type View={current:null|{name:string;enabled:boolean;revision:number};version:string;groups:{name:string;rows:string[]}[]}
const props=defineProps<{token:string;readGeneration:()=>number}>()
const emit=defineEmits<{lock:[]}>()
const {t}=useI18n()
const token=props.token,epoch=props.readGeneration()
const expanded=ref(false),busy=ref(false),confirming=ref(false),showing=ref(false),error=ref('')
const view=shallowRef<View>()
let seq=0,timer:number|undefined
const current=(id:number)=>id===seq&&props.token===token&&props.readGeneration()===epoch
function clear(){
 ++seq
 window.clearTimeout(timer)
 view.value=undefined
 confirming.value=busy.value=showing.value=false
 error.value=''
}
function close(){clear();expanded.value=false}
function fail(e:unknown){
 clear()
 if(isLockedError(e))emit('lock')
 else error.value=errorMessageKey(e)
}
const read=(records:boolean)=>invoke<View>('dose_sharing',{token,records})
function monitor(id:number,version:string){
 timer=window.setTimeout(async()=>{
  if(!current(id))return
  try{
   const fresh=await read(false)
   if(!current(id))return
   if(fresh.version!==version){clear();error.value='dsChanged';return}
   monitor(id,version)
  }catch(e){if(current(id))fail(e)}
 },2000)
}
async function load(records=false,enabled?:boolean){
 if(busy.value)return
 const expected=view.value?.current?.revision
 clear()
 expanded.value=busy.value=true
 const id=seq
 try{
  if(enabled!==undefined){
   if(expected===undefined)return
   await invoke('set_dose_sharing',{token,enabled,expected})
   if(!current(id))return
  }
  const result=await read(records)
  if(!current(id))return
  view.value=result
  showing.value=records
  if(records)monitor(id,result.version)
 }catch(e){if(current(id))fail(e)}
 finally{if(current(id))busy.value=false}
}
function hidden(){if(document.hidden)close()}
window.addEventListener('blur',close)
document.addEventListener('visibilitychange',hidden)
onBeforeUnmount(()=>{
 close()
 window.removeEventListener('blur',close)
 document.removeEventListener('visibilitychange',hidden)
})
</script>
<template>
 <section class="sharing stack">
  <button type="button" class="outline" data-test="ds-toggle" :aria-expanded="expanded" @click="expanded?close():load()">{{t('dsTitle')}} {{expanded?'−':'+'}}</button>
  <template v-if="expanded">
   <p v-if="error" role="alert">{{t(error)}}</p>
   <button v-if="error" type="button" @click="load()">{{t('reload')}}</button>
   <p v-if="busy" role="status">{{t('waiting')}}</p>
   <template v-if="view">
    <template v-if="view.current">
     <strong data-test="ds-status">{{view.current.name}} · {{t(view.current.enabled?'dsOn':'dsOff')}}</strong>
     <p>{{t('dsScope')}}</p><small>{{t('dsPrivacy')}}</small>
     <div class="row wrap">
      <button v-if="view.current.enabled" class="outline" type="button" data-test="ds-stop" @click="load(false,false)">{{t('dsStop')}}</button>
      <template v-else-if="confirming">
       <button class="primary" type="button" data-test="ds-confirm" @click="load(false,true)">{{t('dsConfirm')}}</button>
       <button class="outline" type="button" @click="confirming=false">{{t('cancel')}}</button>
      </template>
      <button v-else type="button" class="outline" data-test="ds-enable" @click="confirming=true">{{t('dsEnable')}}</button>
     </div>
    </template>
    <p v-else>{{t('dsMenu')}}</p>
    <button type="button" class="outline" data-test="ds-show" :aria-expanded="showing" @click="load(!showing)">{{t(showing?'dsHide':'dsShow')}}</button>
    <template v-if="showing">
     <p v-if="!view.groups.some(g=>g.rows.length)" data-test="ds-empty">{{t('dsNone')}}</p>
     <article v-for="(group,i) in view.groups.filter(g=>g.rows.length)" :key="i" data-test="ds-group">
      <strong>{{group.name}}</strong>
      <p v-for="(entry,j) in group.rows" :key="j">{{entry}}</p>
     </article>
    </template>
   </template>
  </template>
 </section>
</template>
<style scoped>
.sharing{min-width:0;overflow-wrap:anywhere}
.sharing button{white-space:normal;height:auto;min-height:36px;max-width:100%}
.sharing p{margin:0}
article{background:var(--sub);padding:10px;border-radius:10px}
article p{padding:8px 0;border-top:1px solid var(--rule)}
</style>
