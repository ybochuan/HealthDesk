<script setup lang="ts">
import {ref,onMounted,computed} from 'vue'
import {invoke} from '@tauri-apps/api/core'
import {useI18n} from 'vue-i18n'
import {cities,refreshes,readDeviceView,deviceChange,type DeviceView} from './p4-settings'
import P4WeatherProviders from './P4WeatherProviders.vue'
import P4LocationPanel from './P4LocationPanel.vue'
import {useP4Panel} from './p4-panel-state'
import {historyWords} from './p4-weather-history-messages'
import './p4-settings.css'
const props=defineProps<{mode:'weather'|'privacy',token:string,readGeneration:()=>number}>()
const emit=defineEmits<{history:[],lock:[],publishing:[value:boolean]}>()
const devicePublishing=ref(false),providerPublishing=ref(false)
function panelEmit(e:'lock'|'publishing',v?:boolean){
 if(e==='lock')emit('lock')
 else{devicePublishing.value=v===true;emit('publishing',devicePublishing.value||providerPublishing.value)}
}
function providerPublish(v:boolean){providerPublishing.value=v;emit('publishing',v||devicePublishing.value)}
const {t,locale}=useI18n(),{busy,error,saved,needsRead,fresh,run,clearNotice}=useP4Panel(props,panelEmit)
const state=ref<DeviceView|null>(null),source=ref<DeviceView|null>(null),suggestedCity=ref<DeviceView['city']|null>(null)
const same=(a:DeviceView,b:DeviceView)=>a.weatherEnabled===b.weatherEnabled&&a.autoLocate===b.autoLocate&&a.notifyAlerts===b.notifyAlerts&&a.networkPaused===b.networkPaused&&a.city===b.city&&a.refresh===b.refresh&&a.favorites.length===b.favorites.length&&a.favorites.every(c=>b.favorites.includes(c))
const dirty=computed(()=>!!state.value&&!!source.value&&!same(state.value,source.value))
const locationEligible=computed(()=>!!source.value?.locationRuntimeAvailable&&source.value.weatherEnabled&&source.value.autoLocate&&!source.value.networkPaused&&!dirty.value&&!busy.value&&!needsRead.value&&!providerPublishing.value)
function applySuggestion(city:NonNullable<DeviceView['city']>){
 if(!state.value||!locationEligible.value)return
 state.value.city=city;suggestedCity.value=city;clearNotice()
}
function accept(v:DeviceView){suggestedCity.value=null;state.value={...v,favorites:[...v.favorites]};source.value=v}
const readDevice=(raw:unknown)=>readDeviceView(raw,()=>invoke('p4_weather_live_available'),()=>invoke('p4_air_live_available'),()=>invoke('p4_location_available'))
function load(){void run(false,async n=>{const raw=await invoke('p4_device_settings',{token:props.token,change:null});if(!fresh(n))return;const value=await readDevice(raw);if(fresh(n))accept(value)})}
function save(){if(!state.value||!dirty.value||providerPublishing.value)return
 const expected={...state.value,favorites:[...state.value.favorites]}
 void run(true,async n=>{
  const raw=await invoke('p4_device_settings',{token:props.token,change:deviceChange(expected)});if(!fresh(n))return
  const value=await readDevice(raw);if(!fresh(n))return;if(value.revision!==expected.revision+1||!same(value,expected))throw 'app.unexpected'
  accept(value)
 })}
const historyAccess=ref(false)
onMounted(load)
onMounted(async()=>{
 if(props.mode!=='weather')return
 const stamp=props.readGeneration()
 try{
  const cap=await invoke<{read:boolean}>('p4_weather_history_available')
  historyAccess.value=stamp===props.readGeneration()&&cap?.read===true
 }catch{/* unavailable */}
})
</script>
<template>
 <section class="p4-panel" :data-test="'p4-'+mode" :aria-label="t(mode==='weather'?'settingsCenterRow_weather_preferences':'settingsCenterRow_privacy_p4Pause')">
  <p class="p4-note">{{t(mode==='weather'?(state?.locationRuntimeAvailable?'p4LocationWeatherNote':state?.weatherRuntimeAvailable||state?.airRuntimeAvailable?'p4LiveWeatherNote':'p4WeatherNote'):'p4PauseNote')}}</p>
  <button type="button" class="outline" v-if="historyAccess&&state" data-test="w12-settings" :disabled="busy||dirty||providerPublishing" @click="emit('history')">{{historyWords[locale==='zh'?'zh':'en'].history}}</button>
  <form v-if="state" @submit.prevent="save" @change="suggestedCity=null;clearNotice()">
   <fieldset class="p4-fields" :disabled="busy||needsRead||providerPublishing">
    <template v-if="mode==='weather'">
     <label class="p4-toggle"><span>{{t('p4WeatherEnabled')}}</span><input v-model="state.weatherEnabled" type="checkbox" data-test="p4-weather-enabled"></label>
     <label>{{t('p4City')}}<select v-model="state.city" data-test="p4-city"><option :value="null">{{t('p4NoCity')}}</option><option v-for="c in cities" :key="c" :value="c">{{t('p4City_'+c)}}</option></select></label>
     <div class="p4-inline" role="group" :aria-label="t('p4Favorites')"><span>{{t('p4Favorites')}}</span><label v-for="c in cities" :key="c"><input v-model="state.favorites" type="checkbox" :value="c"> {{t('p4City_'+c)}}</label></div>
     <label>{{t('p4Frequency')}}<select v-model="state.refresh"><option v-for="r in refreshes" :key="r" :value="r">{{t('p4Refresh_'+r)}}</option></select></label>
     <label class="p4-toggle"><span>{{t('p4Locate')}}</span><input v-model="state.autoLocate" type="checkbox" data-test="p4-locate-preference"></label>
     <label class="p4-toggle"><span>{{t('p4Alerts')}}</span><input v-model="state.notifyAlerts" type="checkbox"></label>
    </template>
    <label v-else class="p4-toggle"><span>{{t('settingsCenterRow_privacy_p4Pause')}}</span><input v-model="state.networkPaused" data-test="p4-pause" type="checkbox"></label>
   </fieldset>
   <div class="p4-actions"><button class="sc-action" type="submit" data-test="p4-save-device" :disabled="!dirty||busy||needsRead||providerPublishing">{{t('p4SaveLocal')}}</button><button v-if="dirty&&!needsRead" class="sc-action" type="button" :disabled="busy||providerPublishing" @click="source&&accept(source);clearNotice()">{{t('p4Discard')}}</button></div>
  </form>
  <p v-if="busy||saved" role="status">{{t(busy?'p4Busy':'p4Saved')}}</p>
  <p v-if="error" role="alert">{{t(error)}} {{t('p4Reconcile')}}</p>
  <button v-if="needsRead" type="button" class="sc-action" :disabled="busy" data-test="p4-reload" @click="load">{{t('reload')}}</button>
  <p v-if="suggestedCity" role="status" data-test="location-draft">{{t('p4City_'+suggestedCity)}} · {{t(dirty?'p4LocationDraft':'p4LocationAlreadySelected')}}</p>
  <P4LocationPanel v-if="mode==='weather'&&source?.locationRuntimeAvailable" :key="token+':location:'+source.revision" :token="token" :revision="source.revision" :eligible="locationEligible" :read-generation="readGeneration" @lock="emit('lock')" @propose="applySuggestion"/>
  <P4WeatherProviders v-if="mode==='weather'" :token="token" :read-generation="readGeneration" :disabled="busy" @lock="emit('lock')" @publishing="providerPublish"/>
 </section>
</template>
