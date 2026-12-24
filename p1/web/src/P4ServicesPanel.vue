<script setup lang="ts">
import {ref,computed,onMounted,onBeforeUnmount,watch,toRaw} from 'vue'
import {invoke} from '@tauri-apps/api/core'
import {useI18n} from 'vue-i18n'
import {presets,regions,classes,authOptions,defaultDraft,validDraft,parseProfiles,sameDraft,profileReceipt,keyReceipt,type Profile,type Draft} from './p4-settings'
import {useP4Panel} from './p4-panel-state'
import P4ProbePanel from './P4ProbePanel.vue'
import './p4-settings.css'
const props=defineProps<{token:string,readGeneration:()=>number,keyAvailable:boolean}>()
const emit=defineEmits<{lock:[],publishing:[v:boolean]}>()
const {t}=useI18n(),{busy,error,saved,needsRead,fresh,run,clearNotice}=useP4Panel(props,emit)
const profiles=ref<Profile[]|null>(null),selection=ref<string|null>(null),draft=ref<Draft>(defaultDraft('openai')),keyInput=ref<HTMLInputElement>(),confirm=ref<''|'delete'|'revoke'>('')
const current=computed(()=>profiles.value?.find(p=>p.id===selection.value)??null)
const preset=computed(()=>presets.find(x=>x.id===draft.value.presetId)!),auths=computed(()=>authOptions(draft.value.presetId,draft.value.protocol))
const dirty=computed(()=>!!current.value&&!sameDraft(draft.value,current.value.draft))
const guarded=computed(()=>!!current.value&&(current.value.hasKey||current.value.cleanupPending||current.value.needsRevoke))
function clearSecret(){if(keyInput.value)keyInput.value.value=''}
function select(p:Profile|null){clearSecret();confirm.value='';selection.value=p?.id??null;draft.value=p?structuredClone(toRaw(p.draft)):defaultDraft('openai');clearNotice()}
function changePreset(id:string){clearSecret();confirm.value='';draft.value=defaultDraft(id);clearNotice()}
function changeProtocol(){draft.value.authKind=authOptions(draft.value.presetId,draft.value.protocol)[0];clearSecret()}
function load(){clearSecret();confirm.value='';const wanted=selection.value
 void run(false,async n=>{const raw=await invoke('p4_list_ai_profiles',{token:props.token});if(!fresh(n))return;const values=parseProfiles(raw);profiles.value=values;select(values.find(p=>p.id===wanted)??values[0]??null)})}
function upsert(p:Profile){const list=profiles.value??[],idx=list.findIndex(row=>row.id===p.id);profiles.value=idx<0?[...list,p]:list.map(row=>row.id===p.id?p:row);select(p)}
function save(){const p=current.value;if(!profiles.value||guarded.value&&(!p||p.cleanupPending||p.needsRevoke||!sameDraft({...draft.value,modelId:p.draft.modelId},p.draft))||!validDraft(draft.value)||p&&!dirty.value||!p&&profiles.value.length>=16)return
 const expected=structuredClone(toRaw(draft.value));clearSecret();confirm.value=''
 void run(true,async n=>{const v=await invoke('p4_save_ai_profile',{token:props.token,id:p?.id??null,expectedRevision:p?.revision??0,draft:expected})
  if(!fresh(n))return;const next=profileReceipt(v,p?.id??null,p?.revision??0,expected);if(!p&&profiles.value?.some(x=>x.id===next.id))throw 'app.unexpected';upsert(next)})}
function keyAction(remove=false){const p=current.value;if(!p||!props.keyAvailable||dirty.value||remove&&confirm.value!=='revoke'||!remove&&(p.cleanupPending||p.needsRevoke||p.draft.authKind==='noKey'))return
 const key=remove?'':keyInput.value?.value??'';clearSecret();confirm.value=''
 if(!remove&&!/^[!-~]{1,2560}$/.test(key)){error.value='p4InvalidKey';return}
 void run(true,async n=>{const payload={token:props.token,id:p.id,expectedRevision:p.revision,expectedKeyRevision:p.keyRevision}
  const raw=await (remove?invoke('p4_revoke_ai_key',payload):invoke('p4_save_ai_key',{...payload,key}));if(!fresh(n))return;upsert(keyReceipt(raw,p,!remove))})}
function del(){const p=current.value;if(!p||guarded.value||confirm.value!=='delete')return;clearSecret();confirm.value=''
 void run(true,async n=>{const v=await invoke('p4_delete_ai_profile',{token:props.token,id:p.id,expectedRevision:p.revision});if(!fresh(n))return;if(v!==null&&v!==undefined)throw 'app.unexpected'
  profiles.value=(profiles.value??[]).filter(row=>row.id!==p.id);select(profiles.value[0]??null)})}
watch(dirty,v=>{if(v){clearSecret();confirm.value=''}},{flush:'sync'})
watch(()=>props.keyAvailable,()=>{clearSecret();confirm.value=''},{flush:'sync'})
onMounted(load);onBeforeUnmount(clearSecret)
</script>
<template>
 <section class="p4-panel" data-test="p4-models" :aria-label="t('settingsCenterRow_ai_services')">
  <p class="p4-note">{{t('p4AiNote')}}</p>
  <template v-if="profiles">
   <label class="p4-picker">{{t('p4ChooseService')}}
    <select data-test="p4-picker" :value="selection??''" :disabled="busy||needsRead" @change="select(profiles.find(p=>p.id===($event.target as HTMLSelectElement).value)??null)">
     <option v-if="profiles.length<16" value="">{{t('p4NewService')}}</option>
     <option v-for="p in profiles" :key="p.id" :value="p.id">{{presets.find(x=>x.id===p.draft.presetId)?.label}} · {{p.draft.modelId}} · {{p.id.slice(-6)}}</option>
    </select>
   </label>
   <form @submit.prevent="save" @input="clearNotice">
    <fieldset class="p4-fields" :disabled="busy||needsRead||guarded">
     <label>{{t('p4Preset')}}<select :value="draft.presetId" data-test="p4-preset" @change="changePreset(($event.target as HTMLSelectElement).value)"><option v-for="p in presets" :key="p.id" :value="p.id">{{p.label}}</option></select></label>
     <label>{{t('p4Protocol')}}<select v-model="draft.protocol" @change="changeProtocol"><option v-for="p in preset.protocols" :key="p" :value="p">{{t('p4Proto_'+p)}}</option></select></label>
     <label>{{t('p4Auth')}}<select v-model="draft.authKind"><option v-for="a in auths" :key="a" :value="a">{{t('p4Auth_'+a)}}</option></select></label>
     <template v-if="draft.destination.kind==='workspace'">
      <label>{{t('p4Region')}}<select v-model="draft.destination.region"><option v-for="r in regions" :key="r" :value="r">{{t('p4Region_'+r)}}</option></select></label>
      <label>{{t('p4Workspace')}}<input v-model="draft.destination.workspace" maxlength="63" placeholder="ws-…" required spellcheck="false" autocomplete="off"></label>
     </template>
     <template v-if="draft.destination.kind==='custom'">
      <label>{{t('p4Class')}}<select v-model="draft.destination.networkClass"><option v-for="c in classes" :key="c" :value="c">{{t('p4Class_'+c)}}</option></select></label>
      <label>{{t('p4Origin')}}<input v-model="draft.destination.origin" type="url" maxlength="300" placeholder="https://api.example.org" required spellcheck="false" autocomplete="off"></label>
      <label>{{t('p4Prefix')}}<input v-model="draft.destination.prefix" maxlength="256" placeholder="/v1" spellcheck="false" autocomplete="off"></label>
     </template>
     </fieldset>
    <fieldset class="p4-fields" :disabled="busy||needsRead||current?.cleanupPending||current?.needsRevoke">
     <label>{{t('p4Model')}}<input v-model="draft.modelId" data-test="p4-model" maxlength="128" required spellcheck="false" autocomplete="off" :placeholder="t('p4ModelHint')"></label>
    </fieldset>
    <p v-if="guarded" class="p4-note">{{t('p4RevokeFirst')}}</p>
    <p v-if="['ollama','lmstudio','openrouter','custom'].includes(draft.presetId)" class="p4-note">{{t('p4RouteHint')}}</p>
    <div class="p4-actions"><button type="submit" class="sc-action" data-test="p4-save-service" :disabled="busy||needsRead||current?.cleanupPending||current?.needsRevoke||!validDraft(draft)||!!current&&!dirty||!current&&profiles.length>=16">{{t('p4SaveLocal')}}</button>
     <button v-if="current&&dirty" type="button" class="sc-action" :disabled="busy||needsRead" @click="select(current)">{{t('p4Discard')}}</button></div>
   </form>
   <div v-if="current" class="p4-bound">
    <small>{{t('p4BoundTarget')}}</small><p data-test="p4-saved-target"><bdi>{{current.origin}}{{current.pathPrefix}}</bdi></p>
    <p data-test="p4-key-status">{{t(current.cleanupPending?'p4Cleanup':current.needsRevoke?'p4NeedsRevoke':current.hasKey?'p4KeyBound':'p4KeyNone')}}</p>
    <p v-if="!keyAvailable" class="p4-note">{{t('p4WinOnly')}}</p>
    <form v-if="keyAvailable&&current.draft.authKind!=='noKey'&&!current.cleanupPending&&!current.needsRevoke&&!dirty&&!needsRead" @submit.prevent="keyAction(false)">
      <label>{{t('p4Key')}}<input ref="keyInput" data-test="p4-key" type="password" autocomplete="new-password" spellcheck="false" maxlength="2560" required :disabled="busy"></label>
      <button type="submit" class="sc-action" data-test="p4-save-key" :disabled="busy">{{t(current.hasKey?'p4ReplaceKey':'p4StoreKey')}}</button>
    </form>
    <div class="p4-actions" v-if="!confirm">
     <button v-if="keyAvailable&&guarded" data-test="p4-revoke-key" class="sc-action" type="button" :disabled="busy||needsRead" @click="clearSecret();confirm='revoke'">{{t('p4Revoke')}}</button>
     <button v-if="!guarded" data-test="p4-delete-service" class="sc-action" type="button" :disabled="busy||needsRead" @click="clearSecret();confirm='delete'">{{t('p4Delete')}}</button>
    </div>
    <div v-else class="p4-confirm"><p>{{t(confirm==='delete'?'p4ConfirmDelete':'p4ConfirmRevoke')}}</p><button type="button" data-test="p4-confirm" class="sc-action" :disabled="busy||needsRead" @click="confirm==='delete'?del():keyAction(true)">{{t('p4Confirm')}}</button> <button type="button" class="sc-action" :disabled="busy" @click="confirm=''">{{t('p4Cancel')}}</button></div>
   </div>
   <P4ProbePanel v-if="current&&!dirty&&!busy&&!needsRead&&!confirm" :key="token+':'+current.id+':'+current.revision+':'+current.keyRevision" :token="token" :profile="current" :key-available="props.keyAvailable" :read-generation="readGeneration" @lock="emit('lock')"/>
  </template>
  <p v-if="busy||saved" role="status">{{t(busy?'p4Busy':current?.cleanupPending?'p4Cleanup':'p4Saved')}}</p><p v-if="error" role="alert">{{t(error)}} <span v-if="needsRead">{{t('p4Reconcile')}}</span></p>
  <button v-if="needsRead" class="sc-action" type="button" :disabled="busy" data-test="p4-reload" @click="load">{{t('reload')}}</button>
 </section>
</template>
