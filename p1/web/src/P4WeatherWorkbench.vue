<script setup lang="ts">
import {computed, onMounted, onBeforeUnmount, ref, watch} from 'vue'
import {useI18n} from 'vue-i18n'
import {invoke} from '@tauri-apps/api/core'
import {Cloud, MapPin, RefreshCw, Settings2} from 'lucide-vue-next'
import {cities,deviceChange,readDeviceView, type DeviceView} from './p4-settings'
import P4WeatherHistory from './P4WeatherHistory.vue'
import {historyWords} from './p4-weather-history-messages'
import P4Forecast from './P4Forecast.vue'
import P4LiveForecast from './P4LiveForecast.vue'
import P4LiveAir from './P4LiveAir.vue'
import P4CommercialWeather from './P4CommercialWeather.vue'
import {parseCommercialProducts,type CommercialProvider,type CommercialProduct} from './p4-commercial-weather'
import type {Forecast,ForecastReader} from './p4-forecast'
import {presentError} from './errors'
import {canUseOpenMeteo,providerDirectory,readProviderBook,type ProviderBook} from './p4-weather-providers'

const props=defineProps<{token:string,readGeneration:()=>number,visible:boolean,compact?:boolean,readForecast?:ForecastReader,historyRoute?:{id:string,stamp:number,record?:import('./p4-weather-history').Target}}>()
const emit=defineEmits<{configure:[],lock:[],record:[target:import('./p4-weather-history').Target,snapshot:string]}>()
const {locale,t}=useI18n()
const copy={
 zh:{manage:'选择城市和收藏',hint:'只修改这台设备的城市偏好，不会开启联网或定位。保存后，待确认的模型请求需要重新核对。',favorites:'常用城市',failed:'请重读设备设置，核对当前状态。',label:'天气工作台',local:'设备偏好',pending:'正在读取本机偏好…',paused:'P4 联网已暂停',off:'天气偏好未开启',unreleased:'所选天气数据源尚未开放',provider:'首选数据源',explain:'当前没有可展示的预报。城市和刷新频率是本机偏好，不是已获取的天气数据。',city:'所选公共城市',frequency:'期望刷新频率',scope:'定位与预警',scopeNote:'本版本不会获取设备位置、发布天气预警或发送成员健康资料。',retry:'重读本机设置'},
 en:{manage:'City and favorites',hint:'Only city preferences on this device will change. This does not enable networking or location. Review pending model requests again after saving.',favorites:'Favorite cities',failed:'Reload device settings to check the current state.',label:'Weather workbench',local:'Device preferences',pending:'Reading device preferences…',paused:'P4 networking paused',off:'Weather preference is off',unreleased:'Selected weather source not yet available',provider:'Preferred weather source',explain:'No forecast is available here. The city and refresh interval are local preferences, not retrieved weather data.',city:'Selected public city',frequency:'Preferred refresh interval',scope:'Location and alerts',scopeNote:'This version does not request device location, deliver weather alerts or send member health records.',retry:'Reload device settings'},
}
const words=computed(()=>locale.value==='zh'?copy.zh:copy.en)
const snapshot=ref<DeviceView|null>(null),busy=ref(false),err=ref('')
// Vite removes the isolated reader from all regular app builds.
const smokeReader:ForecastReader|undefined=import.meta.env.MODE==='forecast-smoke'?async()=>{
 if(!authorized())throw 'session.locked'
 try{
  const packet=await invoke<Forecast>('p4_forecast_smoke',{token:originalToken})
  // Only the isolated bundle can pause a completed IPC response for a lock race.
  if(document.documentElement.hasAttribute('data-hold-forecast')){
   await new Promise<void>(resolve=>{
    window.addEventListener('forecast-release',()=>resolve(),{once:true})
    window.dispatchEvent(new Event('forecast-held'))
   })
  }
  if(!authorized())throw 'session.locked'
  return packet
 }catch(e){
  if(authorized()&&presentError(e).ui==='lock')emit('lock')
  throw e
 }
}:undefined
const reader=computed(()=>props.readForecast??smokeReader)
const providers=ref<ProviderBook|null>(),providerName=computed(()=>providerDirectory.find(p=>p.id===providers.value?.provider)?.name)
const commercialAvailable=ref<CommercialProduct[]>([])
const commercialProvider=computed<CommercialProvider|null>(()=>providers.value?.provider==='qweather'||providers.value?.provider==='weatherapi'?providers.value.provider:null)
async function readCommercial(book:ProviderBook|null|undefined,device:DeviceView){
 const provider=book?.provider
 if(props.compact||reader.value||(provider!=='qweather'&&provider!=='weatherapi')||!device.weatherEnabled||device.networkPaused||!device.city)return []
 try{if(await invoke('p4_commercial_weather_available')!==true)return []
  return parseCommercialProducts(await invoke('p4_commercial_weather_products'))[provider]
 }catch{return []}
}
const canForecast=computed(()=>providers.value!==undefined&&canUseOpenMeteo(providers.value,'forecast'))
const canAir=computed(()=>providers.value!==undefined&&canUseOpenMeteo(providers.value,'air'))
async function readProviders(){
 // Old isolated synthetic reader never queries a provider service.
 if(reader.value)return null
 return readProviderBook(()=>invoke('p4_weather_providers_available'),()=>invoke('p4_weather_providers',{token:originalToken,change:null}))
}
const preview=computed(()=>reader.value&&snapshot.value?.weatherEnabled&&!snapshot.value.networkPaused&&snapshot.value.city)
const hasLive=computed(()=>!props.compact&&!reader.value&&canForecast.value&&snapshot.value?.weatherRuntimeAvailable===true&&snapshot.value.weatherEnabled&&!snapshot.value.networkPaused&&!!snapshot.value.city)
const hasAir=computed(()=>!props.compact&&!reader.value&&canAir.value&&snapshot.value?.airRuntimeAvailable===true&&snapshot.value.weatherEnabled&&!snapshot.value.networkPaused&&!!snapshot.value.city)
const hasCommercial=computed(()=>commercialAvailable.value.length>0&&!!commercialProvider.value&&!props.compact&&!reader.value&&snapshot.value?.weatherEnabled&&!snapshot.value.networkPaused&&!!snapshot.value.city)
const state=computed(()=>!snapshot.value||preview.value||hasLive.value||hasAir.value||hasCommercial.value?null:snapshot.value.networkPaused?'paused':!snapshot.value.weatherEnabled?'off':'unreleased')
const draft=ref<Pick<DeviceView,'city'|'favorites'>|null>(null)
const saved=ref(false),saving=ref(false)
function edit(city?:DeviceView['city']){
 const current=snapshot.value
 if(!authorized()||!current||busy.value)return
 draft.value={city:city===undefined?current.city:city,favorites:[...current.favorites]}
 saved.value=false
}
const dirty=computed(()=>{
 const original=snapshot.value,change=draft.value
 return original&&change&&(original.city!==change.city||cities.some(c=>original.favorites.includes(c)!==change.favorites.includes(c)))
})
async function save(){
 if(!authorized()||!snapshot.value||!draft.value||!dirty.value||busy.value)return
 const expected={...snapshot.value,...draft.value,favorites:[...draft.value.favorites]}
 const id=++seq
 saving.value=true;busy.value=true;saved.value=false
 try{
  const raw=await invoke('p4_device_settings',{token:originalToken,change:deviceChange(expected)})
  if(!authorized()||id!==seq)return
  const confirmed=await readDeviceView(raw,()=>invoke('p4_weather_live_available'),()=>invoke('p4_air_live_available'),()=>invoke('p4_location_available'))
  if(!authorized()||id!==seq)return
  const wanted=deviceChange({...expected,revision:expected.revision+1})
  if(JSON.stringify(deviceChange(confirmed))!==JSON.stringify(wanted))throw 'app.unexpected'
  const registry=await readProviders()
  const commercial=await readCommercial(registry,confirmed)
  if(!authorized()||id!==seq)return
  commercialAvailable.value=commercial;providers.value=registry;snapshot.value=confirmed;draft.value=null;saved.value=true
 }catch(e){
  if(!authorized()||id!==seq)return
  const info=presentError(e)
  snapshot.value=null;providers.value=undefined;commercialAvailable.value=[];draft.value=null;err.value=info.messageKey
  if(info.ui==='lock')emit('lock')
 }finally{if(authorized()&&id===seq){saving.value=false;busy.value=false}}
}
const originalToken=props.token, originalGeneration=props.readGeneration()
let seq=0,alive=true
function authorized(){return alive&&props.visible&&props.token===originalToken&&props.readGeneration()===originalGeneration}
const historyTab=ref<'now'|'history'|'timeline'>('now')
const historyAccess=ref(false),synthetic=ref(false)
const labels=computed(()=>historyWords[locale.value==='zh'?'zh':'en'])
onMounted(async()=>{
 if(props.compact||!authorized())return
 try{
  const cap=await invoke<{read:boolean,saveCandidate:boolean}>('p4_weather_history_available')
  if(authorized()&&cap?.read===true&&typeof cap.saveCandidate==='boolean'){
   synthetic.value=cap.saveCandidate
   historyAccess.value=true
   if(props.historyRoute?.stamp===originalGeneration)historyTab.value=props.historyRoute.record?'timeline':'history'
  }
 }catch{/* Default builds have no history capability. */}
})
watch(()=>props.historyRoute,route=>{if(authorized()&&historyAccess.value&&route?.stamp===originalGeneration)historyTab.value='history'})
function clear(){historyTab.value='now';++seq;saved.value=false;saving.value=false;draft.value=null;busy.value=false;err.value='';snapshot.value=null;providers.value=undefined;commercialAvailable.value=[]}
async function load(){
 if(!authorized()||busy.value)return
 const id=++seq
 const fresh=()=>authorized()&&seq===id
 err.value='';draft.value=null;saved.value=false;snapshot.value=null;providers.value=undefined;commercialAvailable.value=[];busy.value=true
 try{
  // Read only, no location, weather fetch, network consent, profile or archive access.
  const raw=await invoke('p4_device_settings',{token:originalToken, change:null})
  if(!fresh())return
  const confirmed=await readDeviceView(raw,()=>invoke('p4_weather_live_available'),()=>invoke('p4_air_live_available'),()=>invoke('p4_location_available'))
  if(!fresh())return
  const registry=await readProviders()
  const commercial=await readCommercial(registry,confirmed)
  if(fresh()){commercialAvailable.value=commercial;providers.value=registry;snapshot.value=confirmed}
 }catch(e){
  if(!fresh())return
  const info=presentError(e);err.value=info.messageKey
  if(info.ui==='lock')emit('lock')
 }finally{if(fresh())busy.value=false}
}
watch(()=>[props.visible,props.token,props.readGeneration()] as const,()=>{clear();if(authorized())void load()},{immediate:true,flush:'sync'})
function regain(){if(!props.compact&&!draft.value&&authorized()&&!busy.value)void load()}
onMounted(()=>window.addEventListener('focus',regain))
onBeforeUnmount(()=>{window.removeEventListener('focus',regain);alive=false;clear()})
</script>
<template>
 <span v-if="compact" data-test="forecast-summary" class="home-weather">
  <P4Forecast v-if="preview&&snapshot&&reader" compact :city="preview" :revision="snapshot.revision" :read="reader"/>
  <span v-else-if="busy">{{words.pending}}</span>
  <span v-else-if="err">{{t(err)}}</span>
  <span v-else-if="state">{{state==='unreleased'&&!snapshot?.city?t('p4NoCity'):words[state]}}</span>
 </span>
 <section v-else class="card p4-weather-workbench" data-test="p4-weather-workbench" :aria-label="words.label">
  <div class="weather-tools" v-if="historyAccess&&authorized()" role="group" :aria-label="words.label">
   <button type="button" class="outline" v-for="tab in (['now','history','timeline'] as const)" :key="tab" :data-test="'w12-'+tab" :aria-pressed="historyTab===tab" :disabled="busy||!!draft" @click="historyTab=tab">{{labels[tab]}}</button>
  </div>
  <P4WeatherHistory :initial-target="historyRoute?.record" :initial="historyRoute?.stamp===originalGeneration?historyRoute.id:undefined" @record="(record,id)=>emit('record',record,id)" v-if="historyTab!=='now'&&authorized()" :key="historyTab" :timeline="historyTab==='timeline'" :token="originalToken" :authorized="authorized" :synthetic="synthetic" @lock="emit('lock')"/>
  <template v-else>
  <div class="weather-kicker"><Cloud aria-hidden="true"/><span>{{words.local}}</span></div>
  <div aria-live="polite" class="weather-summary">
   <p v-if="busy" role="status">{{saving?t('p4Busy'):words.pending}}</p>
   <p v-if="err" role="alert">{{t(err)}} {{words.failed}}</p>
   <p v-if="saved" role="status" data-test="p4-wb-saved">{{t('p4Saved')}}</p>
   <h2 v-if="state" data-test="p4-wb-status" :data-state="state">{{words[state]}}</h2>
   <p v-if="state">{{words.explain}}</p>
  </div>
  <P4Forecast v-if="preview&&snapshot&&reader" :city="preview" :revision="snapshot.revision" :read="reader"/>
  <P4LiveForecast v-if="hasLive&&snapshot?.city&&!draft&&!busy" :key="token+':'+snapshot.revision" :city="snapshot.city" :revision="snapshot.revision" :token="token" :authorized="authorized" @lock="emit('lock')"/>
  <P4LiveAir v-if="hasAir&&snapshot?.city&&!draft&&!busy" :key="token+':air:'+snapshot.revision" :city="snapshot.city" :revision="snapshot.revision" :token="token" :authorized="authorized" @lock="emit('lock')"/>
  <P4CommercialWeather v-if="hasCommercial&&snapshot?.city&&providers&&commercialProvider&&!draft&&!busy" :key="token+':commercial:'+snapshot.revision+':'+providers.revision" :token="token" :city="snapshot.city" :revision="snapshot.revision" :provider-revision="providers.revision" :provider="commercialProvider" :products="commercialAvailable" :authorized="authorized" @configure="emit('configure')" @scope-invalidated="load" @lock="emit('lock')"/>
  <dl v-if="snapshot" class="weather-facts">
   <div v-if="providerName"><dt>{{words.provider}}</dt><dd data-test="p4-wb-provider">{{providerName}}</dd></div>
   <div><dt><MapPin aria-hidden="true"/>{{words.city}}</dt><dd data-test="p4-wb-city">{{snapshot.city?t('p4City_'+snapshot.city):t('p4NoCity')}}</dd></div>
   <div><dt>{{words.frequency}}</dt><dd>{{t('p4Refresh_'+snapshot.refresh)}}</dd></div>
  </dl>
  <section v-if="snapshot" class="city-picker">
   <h3>{{words.manage}}</h3>
   <p>{{words.hint}}</p>
   <div v-if="!draft" class="weather-tools">
    <button v-for="city in snapshot.favorites" :key="city" type="button" class="outline" :disabled="city===snapshot.city" :data-test="'wb-quick-'+city" @click="edit(city)">★ {{t('p4City_'+city)}}</button>
    <button class="outline" type="button" data-test="wb-edit" @click="edit()">{{words.manage}}</button>
   </div>
   <form v-else @submit.prevent="save">
    <fieldset :disabled="busy">
     <legend>{{words.city}}</legend>
     <label v-for="city in cities" :key="city"><input type="radio" name="wb-city" :value="city" v-model="draft.city" :data-test="'wb-city-'+city">{{t('p4City_'+city)}}</label>
     <label><input type="radio" name="wb-city" :value="null" v-model="draft.city">{{t('p4NoCity')}}</label>
    </fieldset>
    <fieldset :disabled="busy">
     <legend>{{words.favorites}}</legend>
     <label v-for="city in cities" :key="city"><input type="checkbox" :value="city" v-model="draft.favorites" :data-test="'wb-star-'+city">{{t('p4City_'+city)}}</label>
    </fieldset>
    <div class="weather-tools">
     <button type="submit" class="primary" data-test="wb-save" :disabled="!dirty||busy">{{t('p4SaveLocal')}}</button>
     <button type="button" class="outline" data-test="wb-discard" :disabled="busy" @click="draft=null">{{t('p4Discard')}}</button>
    </div>
   </form>
  </section>
  <div class="weather-scope"><h3>{{words.scope}}</h3><p>{{words.scopeNote}}</p></div>
  <div class="weather-tools">
   <button class="outline" type="button" data-test="p4-wb-configure" :disabled="!!draft" @click="emit('configure')"><Settings2 aria-hidden="true"/>{{t('p4HomeWeather')}}</button>
   <button class="outline" type="button" data-test="p4-wb-reread" @click="load" :disabled="busy||!!draft"><RefreshCw aria-hidden="true"/>{{words.retry}}</button>
  </div>
  </template>
 </section>
</template>
<style scoped>
.home-weather{color:var(--muted);white-space:normal;text-align:start;overflow-wrap:anywhere}
.city-picker,.city-picker form{display:grid;gap:12px;min-width:0}
.city-picker h3,.city-picker p{margin:0}
.city-picker p{color:var(--muted);line-height:1.5}
.city-picker fieldset{display:flex;gap:8px 18px;flex-wrap:wrap;min-width:0;margin:0;border:1px solid var(--edge);border-radius:10px}
.city-picker label{display:flex;align-items:center;gap:6px;min-height:36px}
.city-picker input{width:16px;height:16px;accent-color:var(--main)}
.p4-weather-workbench{margin-block:1rem;padding:clamp(16px,2.4vw,30px);display:grid;grid-template-columns:minmax(0,1fr);min-width:0;gap:18px;max-inline-size:56rem;overflow-wrap:anywhere;align-content:start}
.weather-kicker,.weather-facts dt,.weather-tools{display:flex;align-items:center;gap:.5rem}
.weather-kicker{color:var(--main);font-weight:650;font-size:.82rem}.weather-kicker svg{width:1.2rem;height:1.2rem}
.weather-summary h2,.weather-scope h3,.weather-facts dd,.weather-summary p,.weather-scope p,.weather-facts{margin:0}
.weather-summary h2{font-size:clamp(1.2rem,2.5vw,1.65rem);line-height:1.35}.weather-summary p,.weather-scope p{margin-top:.4rem;color:var(--muted);max-width:64ch;line-height:1.6}
.weather-facts{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,12rem),1fr));gap:.6rem}
.weather-facts>div{padding:.8rem 1rem;border:1px solid var(--edge);border-radius:var(--control-radius);background:var(--card)}
.weather-facts dt{font-size:.83em;color:var(--muted)}.weather-facts dt svg,.weather-tools svg{width:1em;height:1em}
.weather-facts dd{font-weight:600;padding-top:.35rem}.weather-scope{border-top:1px solid var(--edge);padding-top:1rem}
.weather-tools{flex-wrap:wrap}.weather-tools button{white-space:normal;max-width:100%}
</style>
