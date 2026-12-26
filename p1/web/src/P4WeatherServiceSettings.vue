<script setup lang="ts">
import {computed,nextTick,ref,shallowRef,useId,watch} from 'vue'
import {Cloud,ShieldCheck,Database,MapPin} from 'lucide-vue-next'
import {providerIds,cities,refreshes,parseWeatherServicePreview,projectWeatherServiceSettings,requestPreviewAction,beginPreviewConfirmation,confirmPreviewAction,type WeatherServicePreferences,type WeatherPreviewAction,type WeatherPreviewConfirmation} from './weather-service-settings'
import {weatherSettingsCopy,weatherStatusCopy,providerLabels,cityLabels,refreshLabels,type WeatherServiceLang} from './weather-service-settings-copy'
const props=defineProps<{preview:unknown,lang:WeatherServiceLang,contextEpoch:number,disabled?:boolean}>()
const emit=defineEmits<{'preview-action':[action:WeatherPreviewAction]}>()
const id='wss-'+useId()
const copy=computed(()=>weatherSettingsCopy[props.lang])
const model=computed(()=>parseWeatherServicePreview(props.preview))
const draft=ref<WeatherServicePreferences|null>(null),confirmation=shallowRef<WeatherPreviewConfirmation|null>(null),notice=ref('')
const cancelButton=ref<HTMLButtonElement>(),cacheButton=ref<HTMLButtonElement>(),legacyButton=ref<HTMLButtonElement>(),statusTitle=ref<HTMLElement>()
const view=computed(()=>projectWeatherServiceSettings(model.value,draft.value))
const stateCopy=computed(()=>weatherStatusCopy[props.lang][view.value.status])
const locked=computed(()=>props.disabled||confirmation.value!==null)
const confirmTitle=computed(()=>confirmation.value?.kind==='clear-public-cache'?copy.value.confirmCache:copy.value.confirmLegacy)
const confirmText=computed(()=>confirmation.value?.kind==='clear-public-cache'?copy.value.confirmCacheText:copy.value.confirmLegacyText)
function resetDraft(){
 draft.value=model.value?{...model.value.preferences,favorites:[...model.value.preferences.favorites]}:null
 confirmation.value=null
 notice.value=''
}
// A semantically equal re-read (e.g. synthetic status check) must not erase a
// live announcement. A changed model/context cancels any unsaved/confirmed intent.
watch([()=>props.contextEpoch,()=>JSON.stringify(model.value)],resetDraft,{immediate:true,flush:'sync'})
watch(()=>props.disabled,v=>{if(v)confirmation.value=null},{flush:'sync'})
function edit(){notice.value='';confirmation.value=null}
function providerName(id:WeatherServicePreferences['provider']){return providerLabels[id][props.lang]}
function cityName(id:WeatherServicePreferences['city']){return id===null?copy.value.noCity:cityLabels[id][props.lang]}
function dateTime(value:string){return new Intl.DateTimeFormat(props.lang==='zh'?'zh-CN':'en-GB',{dateStyle:'short',timeStyle:'short',timeZone:'UTC'}).format(new Date(value))+' UTC'}
function checkOrSave(kind:'save-preferences'|'check-service'){
 if(locked.value)return
 const action=requestPreviewAction(model.value,draft.value,props.contextEpoch,kind)
 if(!action)return
 emit('preview-action',action)
 notice.value=kind==='check-service'?copy.value.checkNotice.replace('{status}',stateCopy.value[0]):copy.value.changedNotice
}
function startConfirm(kind:WeatherPreviewConfirmation['kind']){
 if(locked.value)return
 const requested=beginPreviewConfirmation(model.value,draft.value,props.contextEpoch,kind)
 if(!requested)return
 confirmation.value=requested
 notice.value=''
 void nextTick(()=>{if(confirmation.value===requested)cancelButton.value?.focus()})
}
function cancelConfirmation(){
 const kind=confirmation.value?.kind,epoch=props.contextEpoch
 confirmation.value=null
 void nextTick(()=>{if(epoch!==props.contextEpoch)return;(kind==='clear-public-cache'?cacheButton.value:legacyButton.value)?.focus()})
}
function confirmCleanup(){
 if(props.disabled||!confirmation.value)return
 const action=confirmPreviewAction(model.value,draft.value,props.contextEpoch,confirmation.value)
 confirmation.value=null
 if(!action)return
 const epoch=props.contextEpoch
 emit('preview-action',action)
 notice.value=copy.value.changedNotice
 void nextTick(()=>{if(epoch===props.contextEpoch)statusTitle.value?.focus()})
}
</script>
<template>
 <section class="wss-panel" :aria-labelledby="id+'-title'" data-test="weather-service-settings-preview">
  <div class="wss-head">
   <div class="wss-title"><Cloud :size="20" aria-hidden="true"/><h3 :id="id+'-title'">{{copy.heading}}</h3></div>
   <span class="wss-badge">{{copy.preview}}</span>
  </div>
  <p class="wss-muted">{{copy.summary}}</p>
  <section class="wss-card wss-status-card" :aria-labelledby="id+'-status'" data-test="wss-status" :data-state="view.status">
   <div class="wss-row wss-state-row">
    <div class="wss-label"><h4 :id="id+'-status'" ref="statusTitle" tabindex="-1">{{copy.service}}</h4><p>{{stateCopy[1]}}</p></div>
    <strong class="wss-state">{{stateCopy[0]}}</strong>
   </div>
   <template v-if="model&&draft">
    <div class="wss-row wss-meta"><span>{{copy.checkedAt}}</span><strong data-test="wss-checked">{{view.checkedAt?dateTime(view.checkedAt):copy.noCheck}}</strong></div>
    <div v-if="view.retryAt" class="wss-row wss-meta" data-test="wss-retry"><span>{{copy.retryAt}}</span><strong>{{dateTime(view.retryAt)}}</strong></div>
    <div class="wss-actions"><button type="button" class="sc-action" data-test="wss-check" :disabled="locked||!view.canCheck" @click="checkOrSave('check-service')">{{copy.check}}</button></div>
    <p v-if="notice" role="status" aria-live="polite" data-test="wss-notice" class="wss-muted wss-notice">{{notice}}</p>
   </template>
  </section>
  <template v-if="model&&draft">
   <section class="wss-card" :aria-labelledby="id+'-preferences'">
    <div class="wss-card-title"><MapPin :size="16" aria-hidden="true"/><h4 :id="id+'-preferences'">{{copy.preferences}}</h4></div>
    <form @submit.prevent="checkOrSave('save-preferences')">
     <fieldset :disabled="locked" @change="edit">
      <label class="wss-row wss-checkrow"><span>{{copy.enabled}}</span><input v-model="draft.weatherEnabled" type="checkbox" data-test="wss-enabled"></label>
      <div class="wss-grid">
       <label class="wss-row wss-selectrow"><span>{{copy.provider}}</span><select v-model="draft.provider" data-test="wss-provider"><option v-for="source in providerIds" :key="source" :value="source">{{providerName(source)}}</option></select></label>
       <label class="wss-row wss-selectrow"><span>{{copy.city}}</span><select v-model="draft.city" data-test="wss-city"><option :value="null">{{copy.noCity}}</option><option v-for="city in cities" :key="city" :value="city">{{cityName(city)}}</option></select></label>
       <label class="wss-row wss-selectrow"><span>{{copy.refresh}}</span><select v-model="draft.refresh" data-test="wss-refresh"><option v-for="frequency in refreshes" :key="frequency" :value="frequency">{{refreshLabels[frequency][lang]}}</option></select></label>
       <div class="wss-row wss-favorites" role="group" :aria-label="copy.favorites"><span>{{copy.favorites}}</span><span class="wss-favorite-options"><label v-for="city in cities" :key="city"><input v-model="draft.favorites" type="checkbox" :value="city">{{cityName(city)}}</label></span></div>
       <label class="wss-row wss-checkrow"><span>{{copy.autoLocate}}</span><input v-model="draft.autoLocate" type="checkbox" data-test="wss-auto-location"></label>
       <label class="wss-row wss-checkrow"><span>{{copy.alerts}}</span><input v-model="draft.notifyAlerts" type="checkbox" data-test="wss-alerts"></label>
      </div>
     </fieldset>
     <p class="wss-muted wss-hint">{{copy.preferencesHint}}</p>
     <div class="wss-actions">
      <button type="submit" class="sc-action" :disabled="locked||!view.canSave" data-test="wss-save">{{copy.save}}</button>
      <button v-if="view.dirty" type="button" class="sc-action" :disabled="locked" data-test="wss-discard" @click="resetDraft">{{copy.discard}}</button>
     </div>
    </form>
   </section>
   <section class="wss-card wss-policy" :aria-label="copy.purpose">
    <div class="wss-card-title"><ShieldCheck :size="16" aria-hidden="true"/><h4>{{copy.purpose}}</h4></div>
    <p>{{copy.purposeText}}</p>
    <div class="wss-row wss-policy-row"><strong>{{copy.quota}}</strong><span>{{copy.quotaText}}</span></div>
   </section>
   <section class="wss-card" :aria-labelledby="id+'-cache-title'">
    <div class="wss-card-title"><Database :size="16" aria-hidden="true"/><h4 :id="id+'-cache-title'">{{copy.receipt}}</h4></div>
    <div v-if="view.receipt" data-test="wss-receipt" :data-freshness="view.receipt.freshness" class="wss-receipt">
     <strong class="wss-badge">{{view.receipt.freshness==='expired'?copy.expired:copy.sampleOnly}}</strong>
     <dl>
      <div><dt>{{copy.source}}</dt><dd>{{providerName(view.receipt.provider)}} · {{cityName(view.receipt.city)}}</dd></div>
      <div><dt>{{copy.sourceAt}}</dt><dd>{{dateTime(view.receipt.sourceAt)}}</dd></div>
      <div><dt>{{copy.received}}</dt><dd>{{dateTime(view.receipt.receivedAt)}}</dd></div>
      <div><dt>{{copy.expires}}</dt><dd>{{dateTime(view.receipt.expiresAt)}}</dd></div>
      <div><dt>{{copy.attribution}}</dt><dd>{{view.receipt.attribution}}</dd></div>
      <div><dt>{{copy.licence}}</dt><dd>{{view.receipt.licenseRevision}}</dd></div>
     </dl>
    </div>
    <p v-else class="wss-muted">{{copy.noReceipt}}</p>
   </section>
   <section class="wss-card wss-migration" :aria-labelledby="id+'-migration'">
    <div class="wss-card-title"><h4 :id="id+'-migration'">{{copy.migration}}</h4></div>
    <div class="wss-row">
     <div class="wss-label"><strong>{{copy.cache}}</strong><p>{{model.publicCachePresent?copy.cacheYes:copy.cacheNo}}</p></div>
     <button ref="cacheButton" type="button" class="sc-action" :disabled="locked||!view.canClearCache" data-test="wss-clear-cache" @click="startConfirm('clear-public-cache')">{{copy.clearCache}}</button>
    </div>
    <div class="wss-row">
     <div class="wss-label"><strong>{{copy.legacy}}</strong><p>{{model.legacyWeatherConfig==='recognized'?copy.legacyYes:model.legacyWeatherConfig==='unknown'?copy.legacyUnknown:copy.legacyNone}}</p></div>
     <button v-if="model.legacyWeatherConfig==='recognized'" ref="legacyButton" type="button" class="sc-action" :disabled="locked||!view.canCleanLegacy" data-test="wss-clear-legacy" @click="startConfirm('clear-known-legacy-weather')">{{copy.clearLegacy}}</button>
    </div>
    <div v-if="confirmation" class="wss-confirm" role="group" :aria-labelledby="id+'-confirm'" data-test="wss-confirmation" @keydown.esc.stop.prevent="cancelConfirmation">
     <strong :id="id+'-confirm'">{{confirmTitle}}</strong><p>{{confirmText}}</p>
     <div class="wss-actions">
      <button type="button" ref="cancelButton" class="sc-action" data-test="wss-confirm-cancel" @click="cancelConfirmation">{{copy.cancel}}</button>
      <button type="button" class="sc-action" :disabled="disabled" data-test="wss-confirm-ok" @click="confirmCleanup">{{copy.confirm}}</button>
     </div>
    </div>
    <p class="wss-muted">{{copy.preserve}}</p>
   </section>
  </template>

 </section>
</template>
<style scoped>
.wss-panel{container:wss / inline-size;display:grid;gap:8px;padding:12px;color:var(--ink);min-width:0;max-width:100%;font-size:calc(13px * var(--hd-text-scale,1));overflow-wrap:anywhere;line-height:1.45}
.wss-panel :is(h3,h4,p,dl,dd,fieldset){margin:0;min-width:0}
.wss-panel h3{font-size:calc(15px * var(--hd-text-scale,1));line-height:1.35}
.wss-panel h4{font-size:calc(14px * var(--hd-text-scale,1));line-height:1.35;font-weight:650}
.wss-head,.wss-title,.wss-card-title{display:flex;align-items:center;gap:8px;min-width:0;flex-wrap:wrap}
.wss-head{justify-content:space-between}
.wss-title svg,.wss-card-title svg{color:var(--main)}
.wss-badge{display:inline-block;font-weight:550;font-size:calc(11.5px * var(--hd-text-scale,1));color:var(--main);background:var(--tint);border:1px solid var(--edge);border-radius:8px;padding:2px 7px;white-space:normal;max-width:100%}
.wss-muted,.wss-label p,.wss-meta>span,.wss-receipt dt{color:var(--muted);font-size:calc(12px * var(--hd-text-scale,1));line-height:1.45}
.wss-card{display:grid;gap:7px;border:1px solid var(--rule);border-radius:10px;padding:9px 11px;background:var(--card);min-width:0}
.wss-status-card{background:var(--sub)}
.wss-row{display:flex;justify-content:space-between;align-items:center;gap:8px;min-width:0;min-height:32px}
.wss-label{flex:1 1 auto;min-width:0}
.wss-label p{margin-top:3px}
.wss-state{flex:0 1 auto;color:var(--ink);background:var(--card);border:1px solid var(--edge);border-radius:8px;padding:5px 8px;font-size:calc(12px * var(--hd-text-scale,1));max-width:48%;text-align:end}
.wss-grid{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:4px 12px;min-width:0}
.wss-panel fieldset{border:0;padding:0;display:grid;gap:4px}
.wss-checkrow{cursor:pointer}.wss-panel input[type=checkbox]{width:17px;height:17px;flex:none;accent-color:var(--main)}
.wss-selectrow>span,.wss-favorites>span:first-child{color:var(--muted)}
.wss-panel select{border:1px solid var(--edge);background:var(--card);color:var(--ink);border-radius:8px;padding:4px 8px;min-height:36px;max-width:60%;width:60%;min-width:0}
.wss-favorites,.wss-favorite-options{flex-wrap:wrap}.wss-favorite-options{display:flex;gap:4px 10px;justify-content:flex-end;min-width:0}
.wss-favorite-options label{display:inline-flex;gap:3px;align-items:center;white-space:normal;min-height:28px}
.wss-hint{margin:5px 0!important}.wss-actions{display:flex;flex-wrap:wrap;gap:7px;align-items:center;min-width:0}
.wss-panel button.sc-action{border:1px solid var(--edge);background:var(--card);min-height:33px;white-space:normal;overflow-wrap:anywhere;text-align:center;max-width:100%}
.wss-panel button.sc-action:not(:disabled):hover{background:var(--tint);border-color:var(--main)}
.wss-panel :is(button,select,input,[tabindex]):focus-visible{outline:2px solid var(--main);outline-offset:2px}
.wss-policy p,.wss-policy-row>span{color:var(--muted)}
.wss-policy-row{justify-content:flex-start;align-items:flex-start;border-top:1px solid var(--rule);padding-top:6px}
.wss-policy-row strong{flex:0 0 auto}
.wss-receipt dl{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:4px 10px;margin-top:6px}
.wss-receipt dl>div{display:grid;gap:1px;border-top:1px solid var(--rule);padding-top:3px;min-width:0}
.wss-receipt dd{font-size:calc(12px * var(--hd-text-scale,1));color:var(--ink);min-width:0}
.wss-migration>.wss-row{border-top:1px solid var(--rule);padding-top:6px}
.wss-confirm{display:grid;gap:7px;border:1px solid var(--main);border-radius:8px;background:var(--tint);padding:8px}
.wss-notice{border-inline-start:2px solid var(--main);padding-inline-start:8px}
@container wss (max-width:590px){.wss-grid,.wss-receipt dl{grid-template-columns:minmax(0,1fr)}}
@container wss (max-width:400px){.wss-row{align-items:flex-start;flex-wrap:wrap;gap:3px 6px}.wss-checkrow{align-items:center}.wss-selectrow select{width:100%;max-width:100%}.wss-state{max-width:100%;text-align:start}.wss-meta strong{text-align:start}.wss-row .sc-action{margin-block:3px}.wss-policy-row>span{flex:1 1 100%}}
@media(forced-colors:active){.wss-card,.wss-state,.wss-badge,.wss-confirm,.wss-panel select,.wss-panel button.sc-action{border:1px solid ButtonText}.wss-panel :is(button,select,input,[tabindex]):focus-visible{outline:2px solid Highlight;outline-offset:2px}.wss-panel button:disabled{color:GrayText}}
@media(prefers-reduced-motion:reduce){.wss-panel *{transition:none!important;animation:none!important}}
</style>
