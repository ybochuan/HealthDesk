<script setup lang="ts">
import {computed, onBeforeUnmount, ref, watch} from 'vue'
import {useI18n} from 'vue-i18n'
import {invoke} from '@tauri-apps/api/core'
import {Cloud, MapPin, RefreshCw, Settings2} from 'lucide-vue-next'
import {parseDevice, type DeviceView} from './p4-settings'
import {presentError} from './errors'

const props=defineProps<{token:string,readGeneration:()=>number,visible:boolean}>()
const emit=defineEmits<{configure:[],lock:[]}>()
const {locale,t}=useI18n()
const copy={
 zh:{label:'天气工作台',local:'设备偏好',pending:'正在读取本机偏好…',paused:'P4 联网已暂停',off:'天气偏好未开启',unreleased:'天气数据源尚未开放',explain:'当前没有可展示的预报。城市和刷新频率是本机偏好，不是已获取的天气数据。',city:'所选公共城市',frequency:'期望刷新频率',scope:'定位与预警',scopeNote:'本版本不会获取设备位置、发布天气预警或发送成员健康资料。',retry:'重读本机设置'},
 en:{label:'Weather workbench',local:'Device preferences',pending:'Reading device preferences…',paused:'P4 networking paused',off:'Weather preference is off',unreleased:'Weather source not yet available',explain:'No forecast is available here. The city and refresh interval are local preferences, not retrieved weather data.',city:'Selected public city',frequency:'Preferred refresh interval',scope:'Location and alerts',scopeNote:'This version does not request device location, deliver weather alerts or send member health records.',retry:'Reload device settings'},
}
const words=computed(()=>locale.value==='zh'?copy.zh:copy.en)
const snapshot=ref<DeviceView|null>(null),busy=ref(false),err=ref('')
const state=computed(()=>!snapshot.value?null:snapshot.value.networkPaused?'paused':!snapshot.value.weatherEnabled?'off':'unreleased')
const originalToken=props.token, originalGeneration=props.readGeneration()
let seq=0,alive=true
function authorized(){return alive&&props.visible&&props.token===originalToken&&props.readGeneration()===originalGeneration}
function clear(){++seq;busy.value=false;err.value='';snapshot.value=null}
async function load(){
 if(!authorized()||busy.value)return
 const id=++seq
 const fresh=()=>authorized()&&seq===id
 err.value='';snapshot.value=null;busy.value=true
 try{
  // Read only, no location, weather fetch, network consent, profile or archive access.
  const raw=await invoke('p4_device_settings',{token:originalToken, change:null})
  if(fresh())snapshot.value=parseDevice(raw)
 }catch(e){
  if(!fresh())return
  const info=presentError(e);err.value=info.messageKey
  if(info.ui==='lock')emit('lock')
 }finally{if(fresh())busy.value=false}
}
watch(()=>[props.visible,props.token,props.readGeneration()] as const,()=>{clear();if(authorized())void load()},{immediate:true,flush:'sync'})
onBeforeUnmount(()=>{alive=false;clear()})
</script>
<template>
 <section class="card p4-weather-workbench" data-test="p4-weather-workbench" :aria-label="words.label">
  <div class="weather-kicker"><Cloud aria-hidden="true"/><span>{{words.local}}</span></div>
  <div aria-live="polite" class="weather-summary">
   <p v-if="busy" role="status">{{words.pending}}</p>
   <p v-if="err" role="alert">{{t(err)}}</p>
   <h2 v-if="state" data-test="p4-wb-status" :data-state="state">{{words[state]}}</h2>
   <p v-if="state">{{words.explain}}</p>
  </div>
  <dl v-if="snapshot" class="weather-facts">
   <div><dt><MapPin aria-hidden="true"/>{{words.city}}</dt><dd data-test="p4-wb-city">{{snapshot.city?t('p4City_'+snapshot.city):t('p4NoCity')}}</dd></div>
   <div><dt>{{words.frequency}}</dt><dd>{{t('p4Refresh_'+snapshot.refresh)}}</dd></div>
  </dl>
  <div class="weather-scope"><h3>{{words.scope}}</h3><p>{{words.scopeNote}}</p></div>
  <div class="weather-tools">
   <button class="outline" type="button" data-test="p4-wb-configure" @click="emit('configure')"><Settings2 aria-hidden="true"/>{{t('p4HomeWeather')}}</button>
   <button class="outline" type="button" data-test="p4-wb-reread" @click="load" :disabled="busy"><RefreshCw aria-hidden="true"/>{{words.retry}}</button>
  </div>
 </section>
</template>
<style scoped>
.p4-weather-workbench{margin-block:1rem;padding:clamp(16px,2.4vw,30px);display:grid;gap:18px;max-inline-size:56rem;overflow-wrap:anywhere;align-content:start}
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
