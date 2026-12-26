<script setup lang="ts">
import {computed,onMounted,ref} from 'vue'
import {useI18n} from 'vue-i18n'
import {invoke} from '@tauri-apps/api/core'
import {Cloud,ShieldCheck} from 'lucide-vue-next'
import {providerIds,providerDirectory,providerReceipt,readProviderBook,type WeatherProvider,type ProviderBook} from './p4-weather-providers'
import {presentError} from './errors'
import {useP4Panel} from './p4-panel-state'
import {readClosedWeatherServiceCapabilities,parseLegacyWeatherStatus,legacyWeatherProviders,type ClosedWeatherServiceCapabilities,type ClosedLegacyWeatherStatus,type LegacyWeatherState} from './weather-service-route'
const props=defineProps<{token:string,readGeneration:()=>number,disabled?:boolean}>()
const emit=defineEmits<{lock:[],publishing:[value:boolean]}>()
const {locale,t}=useI18n(),{busy,error,saved,needsRead,fresh,run,clearNotice}=useP4Panel(props,emit)
const words=computed(()=>locale.value==='zh'?{
 heading:'应用级天气服务',intro:'统一由 HealthDesk 管理天气服务，用户无需分别配置供应商凭据。',state:'服务状态',reading:'正在读取本机状态',notConnected:'服务尚未接通',windowUnavailable:'当前窗口不支持',unknown:'服务状态未知',closed:'当前未开放天气查询或联网授权。不会自动回退到旧直连接口。',unknownNote:'无法核对此版本的本机服务能力，保持关闭。',reload:'重读本机状态',
 provider:'首选来源',savedProvider:'当前保存的来源',unavailablePreference:'本构建未提供可保存的来源偏好。',localOnly:'设置只保存本机来源偏好，不联网，不授予访问权限。',save:'保存来源偏好',
 purpose:'联网用途',purposeNote:'后续仅经明确授权查询公共城市天气，由统一服务转接。当前不发送位置或健康档案。',quota:'全应用共享额度',quotaNote:'实际配额尚未确认；未知或用尽时停止，不自动付费、重试或切换来源。',cache:'公共运行缓存',cacheNote:'新服务尚未提供可读缓存或清理能力。成员历史不随配置迁移删除。',
 migration:'旧天气配置',legacyNote:'仅核对原生元数据，不读取 Host、Key 或系统凭据实物。旧天气授权不继承；待原生清理授权开放后再处理。AI 配置不受影响。',legacyUnknown:'旧配置状态未知，不能清理。',legacyLabels:{unavailable:'不可核对',absent:'未登记旧配置',configured:'有配置元数据，实物未核实','bound-metadata':'已登记凭据元数据，实物未核实','cleanup-pending':'有待清理元数据',unknown:'状态未知'} as Record<LegacyWeatherState,string>,cleanup:'清理尚未开放',savedNotice:'来源偏好已保存；未请求天气。'
}:{
 heading:'Application weather service',intro:'HealthDesk manages weather service centrally. No personal provider credentials are required.',state:'Service status',reading:'Reading local status',notConnected:'Service not connected',windowUnavailable:'Unavailable in this window',unknown:'Service status unknown',closed:'Weather requests and live authorization are not enabled. No fallback to former direct providers.',unknownNote:'Local service capabilities could not be verified for this version; the service stays closed.',reload:'Reload local status',
 provider:'Preferred source',savedProvider:'Saved source',unavailablePreference:'Source preference cannot be saved in this build.',localOnly:'Saving only changes the local source preference; no network requests or authorization.',save:'Save source preference',
 purpose:'Network purpose',purposeNote:'A future explicitly authorized request may query public city weather through the application service. No location or health archive is sent now.',quota:'Application-wide quota',quotaNote:'Actual allowance is unverified. Stop when unknown or exhausted; never automatically charge, retry or switch sources.',cache:'Public operational cache',cacheNote:'The new service does not provide readable cache or cleanup capability yet. Member history is not deleted by configuration migration.',
 migration:'Legacy weather configuration',legacyNote:'Native metadata only; no reading of hosts, keys or system credential contents. Former weather grants are not inherited. Cleanup awaits native authorization; AI configuration is unchanged.',legacyUnknown:'Legacy configuration status is unknown; cleanup is blocked.',legacyLabels:{unavailable:'Not verifiable',absent:'No registered legacy configuration',configured:'Configuration metadata; credential contents unverified','bound-metadata':'Registered credential metadata; contents unverified','cleanup-pending':'Cleanup metadata pending',unknown:'Status unknown'} as Record<LegacyWeatherState,string>,cleanup:'Cleanup not enabled',savedNotice:'Source preference saved; no weather request.'
})
const capabilities=ref<ClosedWeatherServiceCapabilities|null>(null),source=ref<ProviderBook|null>(null),legacy=ref<ClosedLegacyWeatherStatus|null>(null),picked=ref<WeatherProvider>()
const readCompleted=ref(false)
const providerName=(p:WeatherProvider)=>providerDirectory.find(d=>d.id===p)?.name??p
const dirty=computed(()=>source.value!==null&&picked.value!==undefined&&source.value.provider!==picked.value)
const serviceState=computed(()=>!readCompleted.value?'reading':capabilities.value?.reason??'unknown')
const serviceLabel=computed(()=>serviceState.value==='reading'?words.value.reading:serviceState.value==='not-connected'?words.value.notConnected:serviceState.value==='window-unavailable'?words.value.windowUnavailable:words.value.unknown)
function accept(book:ProviderBook|null){source.value=book;picked.value=book?.provider}
function load(){
 void run(false,async n=>{
  readCompleted.value=false;capabilities.value=null;legacy.value=null;accept(null)
  const capability=await readClosedWeatherServiceCapabilities(()=>invoke('p4_weather_service_capabilities'))
  if(!fresh(n))return
  capabilities.value=capability;readCompleted.value=true
  // Existing validated book is used only as a local preference. Never read
  // old direct product/credential capabilities, even when a build exposes them.
  const book=await readProviderBook(()=>invoke('p4_weather_providers_available'),()=>invoke('p4_weather_providers',{token:props.token,change:null}))
  if(!fresh(n))return;accept(book)
  try{
   const metadata=await invoke('p4_weather_legacy_status',{token:props.token})
   if(fresh(n))legacy.value=parseLegacyWeatherStatus(metadata)
  }catch(e){if(fresh(n)&&presentError(e).ui==='lock')throw e}
 })
}
function save(){
 if(!source.value||!picked.value||!dirty.value||props.disabled)return
 const chosen=picked.value,revision=source.value.revision
 void run(true,async n=>{
  const value=await invoke('p4_weather_providers',{token:props.token,change:{expectedRevision:revision,provider:chosen}})
  if(fresh(n))accept(providerReceipt(value,revision,chosen))
 })
}
onMounted(load)
</script>
<template>
 <section class="app-weather-route" data-test="weather-service-route" :aria-label="words.heading">
  <div class="service-title"><Cloud :size="18" aria-hidden="true"/><h3>{{words.heading}}</h3></div>
  <p class="muted">{{words.intro}}</p>
  <div class="service-card service-summary" role="status" data-test="weather-service-status" :data-state="serviceState" data-authorization="false" data-runtime="false">
   <div class="service-row"><strong>{{words.state}}</strong><span class="service-badge">{{serviceLabel}}</span></div>
   <p>{{serviceState==='unknown'?words.unknownNote:words.closed}}</p>
   <div class="service-actions"><button type="button" data-test="weather-service-reload" class="sc-action" :disabled="busy||disabled||(dirty&&!needsRead)" @click="load">{{words.reload}}</button></div>
  </div>
  <form v-if="source" @submit.prevent="save" @change="clearNotice" class="service-card">
   <p class="muted" data-test="weather-service-saved-provider">{{words.savedProvider}}: <strong>{{providerName(source.provider)}}</strong></p>
   <fieldset :disabled="busy||disabled||needsRead">
    <label class="service-row">{{words.provider}}<select v-model="picked" data-test="weather-service-provider-select"><option v-for="p in providerIds" :key="p" :value="p">{{providerName(p)}}</option></select></label>
   </fieldset>
   <p class="muted">{{words.localOnly}}</p>
   <div class="service-actions"><button type="submit" class="sc-action" data-test="weather-service-provider-save" :disabled="!dirty||busy||disabled||needsRead">{{words.save}}</button><button v-if="dirty&&!needsRead" type="button" class="sc-action" :disabled="busy||disabled" @click="picked=source.provider;clearNotice()">{{t('p4Discard')}}</button></div>
   <p v-if="saved" role="status" data-test="weather-service-provider-saved">{{words.savedNotice}}</p>
  </form>
  <p v-else-if="readCompleted&&!busy" class="muted">{{words.unavailablePreference}}</p>
  <section class="service-card" :aria-label="words.purpose">
   <div class="service-title"><ShieldCheck :size="15" aria-hidden="true"/><strong>{{words.purpose}}</strong></div><p>{{words.purposeNote}}</p>
   <div class="service-row facts"><strong>{{words.quota}}</strong><span>{{words.quotaNote}}</span></div>
   <div class="service-row facts"><strong>{{words.cache}}</strong><span>{{words.cacheNote}}</span></div>
  </section>
  <section class="service-card" data-test="weather-legacy-status" :aria-label="words.migration">
   <div class="service-row"><strong>{{words.migration}}</strong><span class="service-badge">{{words.cleanup}}</span></div>
   <p>{{words.legacyNote}}</p>
   <dl v-if="legacy"><div v-for="id in legacyWeatherProviders" :key="id" class="service-row facts" :data-test="'weather-legacy-'+id"><dt>{{providerName(id)}}</dt><dd>{{words.legacyLabels[legacy.providers.find(p=>p.providerId===id)!.state]}}</dd></div></dl>
   <p v-else data-test="weather-legacy-unknown">{{words.legacyUnknown}}</p>
  </section>
  <p v-if="error" role="alert">{{t(error)}} {{t('p4Reconcile')}}</p>
 </section>
</template>
<style scoped>
.app-weather-route{container:service-route / inline-size;display:grid;gap:8px;min-width:0;border-top:1px solid var(--rule);padding-top:10px;overflow-wrap:anywhere}
.app-weather-route h3,.app-weather-route p,.app-weather-route dl,.app-weather-route dd,.app-weather-route fieldset{margin:0;min-width:0}
.service-title,.service-row,.service-actions{display:flex;align-items:center;gap:8px;min-width:0;flex-wrap:wrap}
.service-title svg{color:var(--main)}
.service-row{justify-content:space-between}
.service-card{display:grid;min-width:0;gap:7px;padding:9px 11px;border:1px solid var(--rule);border-radius:10px;background:var(--card)}
.service-summary{background:var(--sub)}
.service-badge{border:1px solid var(--edge);background:var(--card);border-radius:8px;padding:3px 8px;font-size:calc(12px * var(--hd-text-scale,1));max-width:100%}
.service-card p,.muted,.facts span,.facts dd{font-size:calc(12px * var(--hd-text-scale,1));line-height:1.45;color:var(--muted)}
.service-row.facts{align-items:baseline;justify-content:flex-start;padding-top:5px;border-top:1px solid var(--rule)}
.facts>strong,.facts dt{flex:0 0 auto}
.facts>span,.facts dd{flex:1 1 12rem;min-width:0}
.service-card fieldset{padding:0;border:0}
.service-card select{width:min(60%,20rem);min-width:0;max-width:100%;min-height:34px;border:1px solid var(--edge);border-radius:8px;color:var(--ink);background:var(--card);padding:4px 8px}
.app-weather-route :is(button,select):focus-visible{outline:2px solid var(--main);outline-offset:2px}
@container service-route (max-width:400px){.service-row{align-items:flex-start}.service-card select{width:100%}.facts>span,.facts dd{flex:1 1 100%}}
@media(forced-colors:active){.service-card,.service-badge,.service-card select,.service-card button{border:1px solid ButtonText}.app-weather-route :is(button,select):focus-visible{outline:2px solid Highlight}}
</style>
