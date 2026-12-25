<script setup lang="ts">
import {computed,onMounted,ref} from 'vue'
import {invoke} from '@tauri-apps/api/core'
import {useI18n} from 'vue-i18n'
import P4WeatherCredentials from './P4WeatherCredentials.vue'
import {isCredentialProvider} from './p4-weather-credentials'
import {useP4Panel} from './p4-panel-state'
import {providerDirectory,providerReceipt,readProviderBook,type WeatherProvider,type ProviderBook} from './p4-weather-providers'
const props=defineProps<{token:string,readGeneration:()=>number,disabled?:boolean}>()
const emit=defineEmits<{lock:[],publishing:[value:boolean]}>()
const providerPublishing=ref(false),credentialPublishing=ref(false)
function panelEmit(e:'lock'|'publishing',v?:boolean){
 if(e==='lock')emit('lock')
 else{providerPublishing.value=v===true;emit('publishing',providerPublishing.value||credentialPublishing.value)}
}
function credentialPublish(v:boolean){credentialPublishing.value=v;emit('publishing',v||providerPublishing.value)}
const {locale,t}=useI18n(),{busy,error,saved,needsRead,fresh,run,clearNotice}=useP4Panel(props,panelEmit)
const w=computed(()=>locale.value==='zh'?{
 heading:'天气数据源',selection:'首选服务',current:'当前保存的选择',candidate:'个人非商用开发候选',notConnected:'尚未接通',commercialCandidate:'单次当前天气候选 · 连接未验证',currentOnly:'手动单次当前天气；逐时、逐日与空气质量尚未开放',notice:'保存只改变本机首选服务，不会发起网络请求，也不会自动回退。实际请求须在工作台明确确认。',credential:'接入要求',license:'商业使用',quota:'接口配额',products:'供应商产品',docs:'官方文档',terms:'许可与条款',pricing:'配额与定价',date:'条款信息核对于 2026-12-25，非实时余额、不是商用授权；上线前须复核实际合同。',confirm:'保存数据源',forecast:'天气预报',air:'空气质量',available:'候选可用',unavailable:'尚未开放',saving:'保存的只是来源偏好，实际查询仍需单独确认；不自动切换供应商。'
}:{
 heading:'Weather data source',selection:'Preferred provider',current:'Saved selection',candidate:'Personal noncommercial development candidate',notConnected:'Not connected',commercialCandidate:'Manual current-weather candidate · unverified',currentOnly:'One manual current-weather query; hourly, daily and air quality are not enabled',notice:'Saving changes only this device’s preferred service. It does not send a request or fall back automatically. Confirm actual queries in the workbench.',credential:'Integration requirements',license:'Commercial use',quota:'Provider limits',products:'Provider products',docs:'Official documentation',terms:'Licence & terms',pricing:'Limits & pricing',date:'Terms reviewed 2026-12-25: not live allowance or commercial approval. Review the actual contract before deployment.',confirm:'Save provider',forecast:'Forecast',air:'Air quality',available:'Candidate available',unavailable:'Not enabled',saving:'Only the source preference is saved. Every actual query requires separate consent; no automatic provider changes.'
})
const lang=computed(()=>locale.value==='zh'?'zh':'en')
const source=ref<ProviderBook|null>(null),picked=ref<WeatherProvider>(),commercialAvailable=ref(false)
function providerLabel(id:WeatherProvider){return id==='qweather'&&commercialAvailable.value?w.value.commercialCandidate:source.value?.providers.find(p=>p.id===id)?.status==='personalDebugCandidate'?w.value.candidate:w.value.notConnected}
function providerState(id:WeatherProvider){return id==='qweather'&&commercialAvailable.value?'manualCurrentCandidate':source.value?.providers.find(p=>p.id===id)?.status??'notConnected'}
const detail=computed(()=>providerDirectory.find(p=>p.id===picked.value))
const selected=computed(()=>source.value?.providers.find(p=>p.id===picked.value))
const savedName=computed(()=>providerDirectory.find(p=>p.id===source.value?.provider)?.name)
const dirty=computed(()=>source.value!==null&&picked.value!==undefined&&source.value.provider!==picked.value)
function accept(v:ProviderBook|null){source.value=v;picked.value=v?.provider}
function load(){void run(false,async n=>{
 const value=await readProviderBook(()=>invoke('p4_weather_providers_available'),()=>invoke('p4_weather_providers',{token:props.token,change:null}))
 let commercial=false
 if(value)try{commercial=await invoke('p4_commercial_weather_available')===true}catch{}
 if(fresh(n)){commercialAvailable.value=commercial;accept(value)}
})}
function save(){
 if(!source.value||!picked.value||!dirty.value||props.disabled||credentialPublishing.value)return
 const wanted=picked.value,prior=source.value.revision
 void run(true,async n=>{
  const raw=await invoke('p4_weather_providers',{token:props.token,change:{expectedRevision:prior,provider:wanted}})
  if(fresh(n))accept(providerReceipt(raw,prior,wanted))
 })
}
onMounted(load)
</script>
<template>
 <section v-if="source||error" class="weather-provider" data-test="weather-provider-panel" :aria-label="w.heading">
  <h3>{{w.heading}}</h3>
  <p>{{w.notice}}</p>
  <template v-if="source">
   <p class="provider-saved" data-test="weather-provider-current">{{w.current}}: <strong>{{savedName}}</strong></p>
   <form @submit.prevent="save" @change="clearNotice">
    <fieldset :disabled="busy||disabled||needsRead||credentialPublishing">
     <label>{{w.selection}}
      <select v-model="picked" data-test="weather-provider-select">
       <option v-for="entry in providerDirectory" :key="entry.id" :value="entry.id">{{entry.name}} · {{providerLabel(entry.id)}}</option>
      </select>
     </label>
    </fieldset>
    <div v-if="detail&&selected" class="provider-detail" data-test="weather-provider-detail">
     <strong>{{detail.name}}</strong><span class="provider-badge" :data-state="providerState(selected.id)">{{providerLabel(selected.id)}}</span>
     <dl>
      <div><dt>{{w.forecast}}</dt><dd>{{selected.id==='qweather'&&commercialAvailable?w.currentOnly:selected.forecastRuntimeAvailable?w.available:w.unavailable}}</dd></div>
      <div><dt>{{w.air}}</dt><dd>{{selected.airRuntimeAvailable?w.available:w.unavailable}}</dd></div>
      <div><dt>{{w.credential}}</dt><dd>{{detail.credentials[lang]}}</dd></div>
      <div><dt>{{w.license}}</dt><dd>{{detail.commercial[lang]}}</dd></div>
      <div><dt>{{w.quota}}</dt><dd>{{detail.quota[lang]}}</dd></div>
      <div><dt>{{w.products}}</dt><dd>{{detail.products[lang]}}</dd></div>
     </dl>
     <div class="provider-links">
      <a :href="detail.docs" target="_blank" rel="noopener noreferrer" referrerpolicy="no-referrer">{{w.docs}}</a>
      <a :href="detail.terms" target="_blank" rel="noopener noreferrer" referrerpolicy="no-referrer">{{w.terms}}</a>
      <a :href="detail.pricing" target="_blank" rel="noopener noreferrer" referrerpolicy="no-referrer">{{w.pricing}}</a>
     </div>
     <small>{{w.date}}</small>
    </div>
    <div class="p4-actions"><button type="submit" class="sc-action" :disabled="!dirty||busy||disabled||needsRead||credentialPublishing" data-test="weather-provider-save">{{w.confirm}}</button><button v-if="dirty&&!needsRead" type="button" class="sc-action" :disabled="busy||disabled||credentialPublishing" @click="picked=source.provider;clearNotice()">{{t('p4Discard')}}</button></div>
   </form>
   <P4WeatherCredentials v-if="!dirty&&!needsRead&&isCredentialProvider(source.provider)" :key="token+':'+source.provider+':'+source.revision" :token="token" :provider="source.provider" :read-generation="readGeneration" :disabled="busy||disabled" @lock="emit('lock')" @publishing="credentialPublish"/>
   <p v-if="saved" role="status" data-test="weather-provider-saved">{{w.saving}}</p>
   <p v-if="busy" role="status">{{t('p4Busy')}}</p>
  </template>
  <p v-if="error" role="alert">{{t(error)}} {{t('p4Reconcile')}}</p>
  <button v-if="needsRead" class="sc-action" type="button" data-test="weather-provider-reload" :disabled="busy||disabled" @click="load">{{t('reload')}}</button>
 </section>
</template>
<style scoped>
.weather-provider,.weather-provider form,.provider-detail{display:grid;min-width:0;gap:8px;align-content:start;overflow-wrap:anywhere}
.weather-provider{border-top:1px solid var(--edge);padding-top:12px}
h3,p,dl,dd{margin:0}
.weather-provider p,.provider-detail small{color:var(--muted);line-height:1.5}
.provider-badge{color:var(--muted);font-size:.85rem}
.provider-badge[data-state=personalDebugCandidate]{color:var(--main)}
.weather-provider fieldset{border:0;margin:0;padding:0;min-width:0}
.weather-provider label{display:grid;gap:6px}
.weather-provider select{width:100%;min-width:0;max-width:100%}
.provider-detail{border:1px solid var(--edge);border-radius:10px;background:var(--card);padding:12px}
.provider-detail dl{display:grid;gap:8px}
.provider-detail dl>div{display:grid;grid-template-columns:minmax(0,7.75rem) minmax(0,1fr);gap:8px;border-top:1px solid var(--edge);padding-top:8px}
dt{color:var(--muted);font-size:.85em}
.provider-links{display:flex;gap:6px 14px;flex-wrap:wrap}
@media(max-width:560px){.provider-detail dl>div{grid-template-columns:minmax(0,1fr);gap:3px}}
</style>
