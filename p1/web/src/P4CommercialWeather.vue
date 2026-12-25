<script setup lang="ts">
import {computed,nextTick,onBeforeUnmount,onMounted,ref,shallowRef,watch} from 'vue'
import {invoke} from '@tauri-apps/api/core'
import {listen,type UnlistenFn} from '@tauri-apps/api/event'
import {useI18n} from 'vue-i18n'
import {presentError} from './errors'
import {conditions,type Forecast} from './p4-forecast'
import {ticketOf} from './p4-weather-live'
import {readWeatherCredential,type WeatherCredentialProfile} from './p4-weather-credentials'
import {parseQuota,parseQuotaStatus,parseCommercialPreview,parseCommercialResult,quotaHasRoom,type CommercialPreview,type CommercialResult} from './p4-commercial-weather'
const props=defineProps<{city:Forecast['city'],revision:number,providerRevision:number,token:string,authorized:()=>boolean}>()
const emit=defineEmits<{lock:[],configure:[],scopeInvalidated:[]}>()
const {locale,t}=useI18n()
const w=computed(()=>locale.value==='zh'?{
 title:'和风天气 · 单次当前天气候选',intro:'只在本页逐次审核并明确同意后请求所选供应商。没有定时刷新、自动重试、自动切换、天气历史或真实连接承诺。',
 loading:'正在读取本机配置和额度…',listenerUnavailable:'无法监听安全状态变化，本候选已阻断。',scopeChanged:'本机设置或来源已变化，需要重新读取当前设置。',unbound:'尚无可用的本机凭据绑定，或凭据待回收。请前往设置中心核对 Host 与 Key。',configured:'本机凭据已绑定（供应商尚未验证）',settings:'前往设置中心',
 quota:'本机两家商用服务共用的滚动额度',day:'最近 24 小时',month:'最近 31 天',quotaNotice:'每个实际请求先预扣一次；失败、取消或送达不明均不退。本机限额不能覆盖供应商账户其他终端/配额变化，也不是永久免费或零费用保证。实际费用以厂商为准。',
 blocked:'本机额度状态不可用，可能是损坏、时钟异常或既有安装证据不足。不会自动重建；已停止请求。',notActivated:'商用天气本机额度尚未启用。启用不请求天气，也不重置既有账本。',activate:'核对本机额度启用',activateTitle:'确认初始化本机商用天气额度',activateNotice:'仅在原生确认从未启用的安装上建立共享额度账本；这不是授予联网、购买或重置账本。',activateConfirm:'确认启用本机额度',activating:'正在确认本机额度…',full:'本机额度已用满，当前不能发起请求。',
 review:'核对本次当前天气请求',reviewTitle:'确认单次当前天气请求',confirm:'确认并请求一次',cancel:'取消',pending:'正在本地准备请求…',sending:'正在请求当前天气…',recipient:'接收方',point:'城市公开代表点（已取整）',product:'当前天气（1 个 GET）',
 disclose:'供应商会接收所选公共城市代表点、请求 IP 及本次必要认证。不会发送设备精确位置、成员标识或健康资料；Key 不显示。取消不能撤回已传出的数据。',
 fee:'我已核对本项目免费资格及供应商限额，了解本机额度不能保证不产生费用。',retry:'未自动重试；请重新核对本机状态。',reconcile:'重读本机状态',expired:'本次确认已过期，请重新核对。',
 current:'本次供应商返回的当前天气',basis:'来源有效时刻，不推断为监测站实测或预报发布时间。',valid:'来源有效时刻',received:'本机接收',temperature:'温度',feels:'体感',humidity:'湿度',wind:'风速',condition:'天气状况',missing:'— 缺测',stale:'当前数据已过期，请重新确认查询。',once:'本次已完成 1 次请求，本页临时显示；不是持续连通性证明。',noAlerts:'此候选未接入官方预警，无法确认当前预警，也不提供逐时、逐日或空气质量。',geo:'GeoNames 城市公开代表点',terms:'开发者许可',cost:'计费说明',conditions:['晴','局部多云','阴','雾','雨','雪','雨夹雪','雷暴','扬沙']
}:{
 title:'QWeather · On-demand current forecast candidate',intro:'Review each query and consent to the selected provider. No scheduled fetch, automatic retry, fallback, weather history or claim of an established connection.',
 loading:'Reading local configuration and allowance…',listenerUnavailable:'Security-state events are unavailable; this candidate is blocked.',scopeChanged:'Device settings or source changed. Reload current settings.',unbound:'No usable local credential binding, or cleanup is pending. Check the host and key in Settings.',configured:'Local credential bound (provider unverified)',settings:'Open Settings',
 quota:'Installation-wide rolling allowance shared by both commercial providers',day:'Rolling 24 hours',month:'Rolling 31 days',quotaNotice:'Deduct each actual request before sending; failures, cancellations and uncertain delivery are not refunded. Local limits do not cover other terminals, account quota changes or guarantee zero cost. Provider billing controls the actual cost.',
 blocked:'Local allowance is unavailable: possible corruption, clock anomaly or missing installation evidence. It will not be rebuilt automatically; requests are blocked.',notActivated:'The local commercial allowance has not been enabled. Enabling it will not fetch weather or reset an existing ledger.',activate:'Review local allowance activation',activateTitle:'Confirm local commercial allowance initialization',activateNotice:'Establishes a shared allowance ledger only when native code verifies first activation for this installation. It does not authorize networking, purchasing or resetting the ledger.',activateConfirm:'Confirm local allowance activation',activating:'Confirming local allowance…',full:'Local allowance exhausted. No request can be started.',
 review:'Review this current-weather request',reviewTitle:'Confirm one current-weather request',confirm:'Confirm and request once',cancel:'Cancel',pending:'Preparing this request locally…',sending:'Requesting current weather…',recipient:'Recipient',point:'Public city reference point (rounded)',product:'Current weather (1 GET)',
 disclose:'The provider receives the selected public city point, request IP and the necessary authentication. No precise device location, member identity or health data. The key is never displayed. Cancelling cannot recall data already sent.',
 fee:'I checked this project’s free-tier eligibility and provider limits; the local allowance is not a guarantee of zero charges.',retry:'Not retried automatically; reload local status.',reconcile:'Reload local status',expired:'This review expired; review a new request.',
 current:'Current weather returned by the provider this time',basis:'Provider valid time; not inferred as a station observation or forecast issuance.',valid:'Source valid time',received:'Received locally',temperature:'Temperature',feels:'Feels like',humidity:'Humidity',wind:'Wind',condition:'Condition',missing:'— Missing',stale:'Current data expired. Confirm another request.',once:'One request completed; temporarily shown on this page, not evidence of continuous connectivity.',noAlerts:'Official alerts are not connected in this candidate; current alerts are unknown. No hourly, daily or air-quality product.',geo:'GeoNames public city reference point',terms:'Developer licence',cost:'Pricing terms',conditions:['Clear','Partly cloudy','Overcast','Fog','Rain','Snow','Sleet','Thunderstorm','Blowing dust']
})
const profile=shallowRef<WeatherCredentialProfile|null>(null),status=shallowRef<ReturnType<typeof parseQuotaStatus>>(),preview=shallowRef<CommercialPreview|null>(null),result=shallowRef<CommercialResult|null>(null)
const phase=ref<'loading'|'idle'|'activateReview'|'activation'|'prepare'|'review'|'fetch'>('loading'),error=ref(''),errorCode=ref(''),notice=ref(false),riskAccepted=ref(false),stale=ref(false)
const heading=ref<HTMLElement>(),reviewTitle=ref<HTMLElement>(),resultTitle=ref<HTMLElement>()
const token=props.token,city=props.city,revision=props.revision,providerRevision=props.providerRevision
let alive=true,seq=0,timer:number|undefined,deadline=0,subscribing=false
const listenersReady=ref(false),scopeBlocked=ref(false)
const unlisteners:UnlistenFn[]=[]
const ownsScope=(n:number)=>alive&&seq===n&&props.authorized()&&props.token===token&&props.city===city&&props.revision===revision&&props.providerRevision===providerRevision
const owns=(n:number)=>listenersReady.value&&!scopeBlocked.value&&ownsScope(n)
function release(fn:UnlistenFn){try{void Promise.resolve(fn()).catch(()=>{})}catch{/* already detached */}}
function releaseListeners(){listenersReady.value=false;for(const fn of unlisteners.splice(0))release(fn)}

const bound=computed(()=>!!profile.value?.hasKey&&!profile.value.cleanupPending&&!profile.value.needsRevoke&&profile.value.revision>0)
const quota=computed(()=>status.value?.state==='ready'?status.value.quota:null)
const canQuery=computed(()=>listenersReady.value&&!scopeBlocked.value&&phase.value==='idle'&&bound.value&&!!quota.value&&quotaHasRoom(quota.value)&&!error.value)
function retire(ticket:string|null){if(ticket)void invoke('cancel_p4_commercial_weather',{token,ticket}).catch(()=>{})}
function clear(){
 ++seq;window.clearTimeout(timer);timer=undefined;deadline=0
 const ticket=preview.value?.ticket??null
 preview.value=null;result.value=null;stale.value=false;notice.value=false;riskAccepted.value=false;error.value='';errorCode.value='';phase.value='idle';retire(ticket)
}
function failed(e:unknown){
 const info=presentError(e);clear();status.value=undefined;error.value=info.messageKey;errorCode.value=info.code
 if(info.ui==='lock')emit('lock')
}
// Establish both invalidation subscriptions before reading local authority or making
// a preview possible. Every callback retires the previous ticket synchronously.
function credentialsInvalidated(){
 if(!alive)return
 clear();profile.value=null;status.value=undefined
 if(owns(seq))void load()
 else if(subscribing)phase.value='loading'
}
function settingsInvalidated(){
 if(!alive)return
 clear();profile.value=null;status.value=undefined;scopeBlocked.value=true
 if(ownsScope(seq))emit('scopeInvalidated')
}
async function subscribe(){
 if(subscribing||!ownsScope(seq)||scopeBlocked.value)return
 subscribing=true;releaseListeners();clear();profile.value=null;status.value=undefined;phase.value='loading'
 try{
  for(const [name,callback] of [['p4-weather-credential-invalidated',credentialsInvalidated],['p4-probe-invalidated',settingsInvalidated]] as const){
   const fn=await listen(name,callback)
   if(!ownsScope(seq)||scopeBlocked.value){release(fn);releaseListeners();return}
   unlisteners.push(fn)
  }
  listenersReady.value=true;void load()
 }catch(e){
  releaseListeners()
  if(ownsScope(seq)&&!scopeBlocked.value)failed(e)
 }finally{subscribing=false}
}
function reload(){
 if(scopeBlocked.value){if(ownsScope(seq))emit('scopeInvalidated');return}
 if(listenersReady.value)void load()
 else void subscribe()
}
async function load(){
 if(!owns(seq))return
 clear();const n=seq
 profile.value=null;status.value=undefined;phase.value='loading'
 try{
  const c=await readWeatherCredential('qweather',()=>invoke('p4_weather_credentials_available'),()=>invoke('p4_weather_credential',{token,provider:'qweather'}))
  if(!owns(n))return
  profile.value=c
  if(bound.value){
   const raw=await invoke('p4_commercial_weather_quota_status',{token})
   if(!owns(n))return
   status.value=parseQuotaStatus(raw)
  }
  phase.value='idle'
 }catch(e){if(owns(n))failed(e)}
}
function reviewActivation(){
 if(phase.value!=='idle'||!owns(seq)||!bound.value||status.value?.state!=='notActivated')return
 phase.value='activateReview'
}
async function activate(){
 if(phase.value!=='activateReview'||!owns(seq)||!bound.value||status.value?.state!=='notActivated')return
 const n=++seq;phase.value='activation';error.value=''
 try{
  const raw=await invoke('activate_p4_commercial_weather_quota',{token,expectedRevision:revision,expectedProviderRevision:providerRevision,confirmed:true})
  if(!owns(n))return
  status.value={state:'ready',quota:parseQuota(raw)}
  phase.value='idle'
 }catch(e){if(owns(n))failed(e)}
}
async function cancel(){
 const sent=phase.value==='fetch';clear()
 if(sent)await load()
 else await nextTick()
 if(alive&&props.authorized())heading.value?.focus()
}
function expire(n:number){
 if(!owns(n))return
 const sent=phase.value==='fetch';clear();notice.value=true
 // A possible actual send consumed quota. Never continue with its older count.
 if(sent)status.value=undefined
}
async function prepare(){
 if(!canQuery.value||!owns(seq)||!profile.value)return
 const c=profile.value,started=performance.now()
 clear();const n=seq;phase.value='prepare'
 let issued:string|null=null
 try{
  const raw=await invoke('prepare_p4_commercial_weather',{token,expectedRevision:revision,expectedProviderRevision:providerRevision})
  issued=ticketOf(raw)
  if(!owns(n)){retire(issued);return}
  const p=parseCommercialPreview(raw,{city,revision,providerRevision,credential:c})
  preview.value=p;status.value={state:'ready',quota:p.quota}
  deadline=started+p.expiresInSeconds*1000
  const remaining=deadline-performance.now()
  if(remaining<=0){expire(n);return}
  phase.value='review';timer=window.setTimeout(()=>expire(n),remaining)
  await nextTick();if(owns(n))reviewTitle.value?.focus()
 }catch(e){retire(issued);if(owns(n))failed(e)}
}
async function start(){
 const p=preview.value,n=seq
 if(phase.value!=='review'||!p||!owns(n)||!riskAccepted.value)return
 if(performance.now()>=deadline){expire(n);return}
 // Keep the preview deadline for the running request too.
 phase.value='fetch';riskAccepted.value=false
 try{
  const raw=await invoke('start_p4_commercial_weather',{token,ticket:p.ticket,confirmed:true})
  if(!owns(n))return
  if(performance.now()>=deadline){expire(n);return}
  const r=parseCommercialResult(raw,p,Date.now())
  window.clearTimeout(timer);preview.value=null;phase.value='idle';result.value=r
  status.value={state:'ready',quota:r.quota}
  const remaining=(r.validAt+1800)*1000-Date.now()
  stale.value=remaining<=0
  if(remaining>0)timer=window.setTimeout(()=>{if(owns(n))stale.value=true},remaining)
  await nextTick();if(owns(n))resultTitle.value?.focus()
 }catch(e){if(owns(n))failed(e)}
}
const stamp=computed(()=>new Intl.DateTimeFormat(locale.value,{timeZone:'Asia/Shanghai',month:'2-digit',day:'2-digit',hour:'2-digit',minute:'2-digit',hourCycle:'h23'}))
const when=(seconds:number)=>stamp.value.format(seconds*1000)
const reading=(v:number|null,unit:string)=>v===null?w.value.missing:v+unit
watch(()=>[props.token,props.city,props.revision,props.providerRevision,props.authorized()] as const,()=>{clear();profile.value=null;status.value=undefined;scopeBlocked.value=true},{flush:'sync'})
onMounted(()=>void subscribe())
onBeforeUnmount(()=>{alive=false;clear();releaseListeners()})
</script>
<template>
 <section class="commercial-weather" data-test="commercial-weather" :aria-label="w.title">
  <h3 ref="heading" tabindex="-1">{{w.title}}</h3><p>{{w.intro}}</p>
  <p v-if="phase==='loading'" role="status">{{w.loading}}</p>
  <p v-else-if="scopeBlocked" role="status">{{w.scopeChanged}}</p>
  <p v-else-if="!listenersReady" role="status">{{w.listenerUnavailable}}</p>
  <template v-else-if="!bound">
   <p>{{w.unbound}}</p><button type="button" class="outline" data-test="commercial-settings" @click="emit('configure')">{{w.settings}}</button>
  </template>
  <template v-else>
   <p data-test="commercial-credential">{{w.configured}}</p>
   <div class="quota" data-test="commercial-quota">
    <strong>{{w.quota}}</strong>
    <dl v-if="quota"><div><dt>{{w.day}}</dt><dd data-test="commercial-quota-day">{{quota.used24h}} / {{quota.limit24h}}</dd></div><div><dt>{{w.month}}</dt><dd>{{quota.used31d}} / {{quota.limit31d}}</dd></div></dl>
    <p>{{w.quotaNotice}}</p>
    <p v-if="status?.state==='blocked'" role="status">{{w.blocked}}</p>
    <p v-if="status?.state==='notActivated'">{{w.notActivated}}</p>
    <p v-if="quota&&!quotaHasRoom(quota)" role="status">{{w.full}}</p>
   </div>
   <button v-if="phase==='idle'&&status?.state==='notActivated'" class="outline" type="button" data-test="commercial-activate" @click="reviewActivation">{{w.activate}}</button>
   <div v-if="phase==='activateReview'" class="review" data-test="commercial-activation-review">
    <h4>{{w.activateTitle}}</h4><p>{{w.activateNotice}}</p>
    <button class="primary" type="button" data-test="commercial-confirm-activate" @click="activate">{{w.activateConfirm}}</button>
   </div>
   <button v-if="canQuery" class="outline" type="button" data-test="commercial-prepare" @click="prepare">{{w.review}}</button>
   <div v-if="phase==='review'&&preview" class="review" data-test="commercial-review">
    <h4 ref="reviewTitle" tabindex="-1">{{w.reviewTitle}} · {{t('p4City_'+city)}}</h4>
    <div>{{w.recipient}}: <strong>{{preview.recipient}}</strong></div>
    <div>{{w.point}}: {{preview.latitude.toFixed(2)}}, {{preview.longitude.toFixed(2)}}</div>
    <strong>{{w.product}}</strong><p>{{w.disclose}}</p><p>{{w.quotaNotice}}</p>
    <label><input type="checkbox" v-model="riskAccepted" data-test="commercial-cost-ack"/> {{w.fee}}</label>
    <button class="primary" type="button" data-test="commercial-confirm" :disabled="!riskAccepted" @click="start">{{w.confirm}}</button>
   </div>
   <p v-if="phase==='activation'||phase==='prepare'||phase==='fetch'" role="status">{{phase==='activation'?w.activating:phase==='prepare'?w.pending:w.sending}}</p>
   <button v-if="phase==='activateReview'||phase==='prepare'||phase==='review'||phase==='fetch'" class="outline" type="button" data-test="commercial-cancel" @click="cancel">{{w.cancel}}</button>
   <section v-if="result" class="product" data-test="commercial-result">
    <h4 ref="resultTitle" tabindex="-1">{{w.current}} · {{t('p4City_'+city)}}</h4><p>{{w.basis}}</p>
    <p>{{w.valid}} {{when(result.validAt)}} · {{w.received}} {{when(result.receivedAt)}} · UTC+8</p>
    <strong v-if="stale" class="expired" role="status">{{w.stale}}</strong>
    <dl v-else class="metrics">
     <div><dt>{{w.temperature}}</dt><dd data-test="commercial-temperature">{{reading(result.temperatureC,' °C')}}</dd></div>
     <div><dt>{{w.feels}}</dt><dd>{{reading(result.feelsLikeC,' °C')}}</dd></div>
     <div><dt>{{w.humidity}}</dt><dd data-test="commercial-humidity">{{reading(result.humidityPct,' %')}}</dd></div>
     <div><dt>{{w.wind}}</dt><dd>{{reading(result.windKmh,' km/h')}}</dd></div>
     <div><dt>{{w.condition}}</dt><dd>{{result.condition?w.conditions[conditions.indexOf(result.condition)]:w.missing}}</dd></div>
    </dl>
    <p>{{w.once}}</p><p data-test="commercial-no-alerts">{{w.noAlerts}}</p>
    <small class="credit">
     <a href="https://www.qweather.com/" target="_blank" rel="noopener noreferrer" referrerpolicy="no-referrer">QWeather</a> ·
     <a href="https://developer.qweather.com/attribution.html" target="_blank" rel="noopener noreferrer" referrerpolicy="no-referrer" data-test="commercial-attribution">https://developer.qweather.com/attribution.html</a> ·
     <a :href="city==='shenzhen'?'https://www.geonames.org/1795565':'https://www.geonames.org/1816670'" target="_blank" rel="noopener noreferrer" referrerpolicy="no-referrer">{{w.geo}}</a> ·
     <a href="https://www.qweather.com/terms/developers-eula" target="_blank" rel="noopener noreferrer" referrerpolicy="no-referrer">{{w.terms}}</a> ·
     <a href="https://dev.qweather.com/docs/finance/pricing/" target="_blank" rel="noopener noreferrer" referrerpolicy="no-referrer">{{w.cost}}</a>
    </small>
   </section>
  </template>
  <p v-if="notice" role="status">{{w.expired}}</p>
  <p v-if="error" role="alert">{{t(error)}} <code>{{errorCode}}</code> {{w.retry}}</p>
  <button v-if="phase==='idle'" class="outline" type="button" data-test="commercial-reload" @click="reload">{{w.reconcile}}</button>
 </section>
</template>
<style scoped>
.commercial-weather,.quota,.review,.product{min-width:0;display:grid;gap:10px;align-content:start;overflow-wrap:anywhere}
h3,h4,dl,p,dd{margin:0}
.commercial-weather p,small{color:var(--muted);line-height:1.5}
.quota,.review,.product{border:1px solid var(--edge);border-radius:10px;background:var(--card);padding:12px}
dl{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,9rem),1fr));gap:8px;font-variant-numeric:tabular-nums}
dl>div{background:var(--sub);padding:10px;border-radius:10px}
dt{font-size:.85em;color:var(--muted)}
dd{font-weight:650;margin-block-start:5px}
label{display:flex;gap:8px;align-items:start;line-height:1.5}
label input{flex:none;margin-top:4px;accent-color:var(--main)}
button{width:fit-content;max-width:100%;white-space:normal}
.expired{color:var(--amber)}
</style>
