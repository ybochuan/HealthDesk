<script setup lang="ts">
import {computed,nextTick,onBeforeUnmount,ref,shallowRef} from 'vue'
import {invoke} from '@tauri-apps/api/core'
import {useI18n} from 'vue-i18n'
import {Wind} from 'lucide-vue-next'
import {presentError} from './errors'
import type {Forecast} from './p4-forecast'
import {ticketOf} from './p4-weather-live'
import {parseAirPreview,presentAir,type AirPreview,type AirPacket} from './p4-air-live'

const props=defineProps<{city:Forecast['city'],revision:number,token:string,authorized:()=>boolean}>()
const emit=defineEmits<{lock:[]}>()
const {locale,t}=useI18n()
const w=computed(()=>locale.value==='zh'?{
 title:'公共城市空气质量',intro:'仅供非商业开发验证。每次查询单独确认，不随天气或刷新频率自动联网。',
 prepare:'核对空气质量请求',pending:'正在本地准备请求…',review:'确认本次独立空气质量查询',confirm:'确认并查询一次',cancel:'取消',busy:'正在获取空气质量估算…',
 recipient:'接收方',point:'城市公共参考点（取整）',disclosure:'只发送公共城市坐标、所需公共空气质量产品和时区（一次 GET）。供应商可看到所选城市和请求 IP；不发送设备精确位置、成员身份或健康资料。',
 terms:'使用约束',retain:'仅在本页临时展示，不保存、关联档案、备份或自动重试。取消不能撤回已经传出的数据。',path:'查看固定请求路径',again:'请重新核对后再试，未自动重试。',expiredConsent:'确认时限已过，请重新核对本次查询。',
 result:'本次空气质量模型估算',model:'CAMS Global 全球模型估算，非监测站实测',units:'美国 AQI（非中国空气质量标准）',pollen:'草花粉',pollenGap:'当前两座中国城市不支持花粉覆盖',missing:'— 暂无数据',stale:'已过期，请重新确认查询。',received:'本机接收',valid:'模型有效时刻',issue:'发布时间未知',localTime:'城市时间 UTC+8；原单位展示，— 表示缺测',geo:'GeoNames 城市公开参考点（已取整）'
}:{
 title:'Public city air quality',intro:'For noncommercial development only. Confirm each query independently. Forecast settings and intervals do not fetch air data.',
 prepare:'Review air-quality request',pending:'Preparing this request locally…',review:'Review this independent air-quality request',confirm:'Confirm and fetch once',cancel:'Cancel',busy:'Fetching air-quality estimate…',
 recipient:'Recipient',point:'Public city reference point (rounded)',disclosure:'Sends the public city coordinates, selected public air-quality product and time zone (one GET). The provider can see the selected city and request IP, not precise device location, member identity or health data.',
 terms:'Service terms',retain:'Shown temporarily on this page; no persistence, archive association, backup or automatic retry. Cancelling cannot recall data already sent.',path:'Review fixed request path',again:'Review again before retrying. No automatic retry.',expiredConsent:'Review period expired. Review a new request.',
 result:'This air-quality model estimate',model:'CAMS Global model estimate, not a monitoring-station observation',units:'US AQI (not the China AQI standard)',pollen:'Grass pollen',pollenGap:'Pollen coverage is unsupported for these two Chinese cities',missing:'— Unavailable',stale:'Expired. Confirm a new query.',received:'Received locally',valid:'Model valid time',issue:'Issue time unknown',localTime:'City time UTC+8; original units, — means missing',geo:'GeoNames public city reference point (rounded)'
})
const preview=shallowRef<AirPreview|null>(null),result=shallowRef<AirPacket|null>(null)
const stage=ref<'idle'|'prepare'|'review'|'fetch'>('idle'),stale=ref(false),expiredConsent=ref(false),error=ref('')
const prepButton=ref<HTMLButtonElement>(),reviewTitle=ref<HTMLElement>(),resultTitle=ref<HTMLElement>()
const token=props.token,city=props.city,revision=props.revision
let alive=true,seq=0,timer:number|undefined,deadline=0
function owns(id:number){return alive&&seq===id&&props.authorized()&&props.token===token&&props.city===city&&props.revision===revision}
function discard(ticket:string|null){if(ticket)void invoke('cancel_p4_air_live',{token,ticket}).catch(()=>{})}
function reset(){
 ++seq;window.clearTimeout(timer);timer=undefined;deadline=0
 const ticket=preview.value?.ticket??null;preview.value=null;result.value=null;stage.value='idle';error.value='';stale.value=false;expiredConsent.value=false
 discard(ticket)
}
function expire(){reset();expiredConsent.value=true}
async function cancel(){reset();await nextTick();prepButton.value?.focus()}
function fail(e:unknown){
 const p=presentError(e);reset();error.value=p.messageKey
 if(p.ui==='lock')emit('lock')
}
async function prepare(){
 if(stage.value!=='idle'||!owns(seq))return
 reset();const id=seq;stage.value='prepare';deadline=performance.now()+120000
 let issued:string|null=null
 try{
  const raw=await invoke('prepare_p4_air_live',{token,expectedRevision:revision})
  issued=ticketOf(raw)
  if(!owns(id)){discard(issued);return}
  preview.value=parseAirPreview(raw,city,revision)
  const remaining=deadline-performance.now()
  if(remaining<=0){expire();return}
  stage.value='review';timer=window.setTimeout(()=>{if(owns(id))expire()},remaining)
  await nextTick();if(owns(id))reviewTitle.value?.focus()
 }catch(e){discard(issued);if(owns(id))fail(e)}
}
async function fetchOnce(){
 const p=preview.value,id=seq
 if(stage.value!=='review'||!p||!owns(id))return
 if(performance.now()>=deadline){expire();return}
 stage.value='fetch';error.value=''
 try{
  const raw=await invoke('start_p4_air_live',{token,ticket:p.ticket,confirmed:true})
  if(!owns(id))return
  if(performance.now()>=deadline){expire();return}
  const validated=presentAir(raw,city,revision,Date.now())
  preview.value=null;window.clearTimeout(timer)
  result.value=validated;stage.value='idle'
  stale.value=Date.now()>=validated.expiresAt*1000
  if(!stale.value)timer=window.setTimeout(()=>{if(owns(id))stale.value=true},validated.expiresAt*1000-Date.now())
  await nextTick();if(owns(id))resultTitle.value?.focus()
 }catch(e){if(owns(id))fail(e)}
}
const stamp=computed(()=>new Intl.DateTimeFormat(locale.value,{timeZone:'Asia/Shanghai',month:'2-digit',day:'2-digit',hour:'2-digit',minute:'2-digit',hourCycle:'h23'}))
const when=(seconds:number)=>stamp.value.format(seconds*1000)
const reading=(n:number|null,unit='')=>n===null?w.value.missing:n+unit
onBeforeUnmount(()=>{alive=false;reset()})
</script>
<template>
 <section class="p4-air" data-test="air-live" :aria-label="w.title">
  <h3><Wind aria-hidden="true"/>{{w.title}}</h3><p>{{w.intro}}</p>
  <button v-if="stage==='idle'" ref="prepButton" type="button" class="outline" data-test="air-prepare" @click="prepare">{{w.prepare}}</button>
  <p v-if="error" role="alert">{{t(error)}} {{w.again}}</p>
  <p v-if="expiredConsent" role="status">{{w.expiredConsent}}</p>
  <p v-if="stage==='prepare'||stage==='fetch'" role="status">{{stage==='prepare'?w.pending:w.busy}}</p>
  <div v-if="preview&&stage==='review'" class="review" data-test="air-review">
   <h4 ref="reviewTitle" tabindex="-1">{{w.review}} · {{t('p4City_'+city)}}</h4>
   <div>{{w.recipient}}: <b>{{preview.recipient}}</b></div>
   <div>{{w.point}}: {{preview.latitude.toFixed(2)}}, {{preview.longitude.toFixed(2)}}</div>
   <p>{{w.disclosure}}</p><p>{{w.model}} · {{w.units}} · {{w.pollenGap}}</p><p>{{w.retain}}</p>
   <a :href="preview.termsUrl" target="_blank" rel="noopener noreferrer" referrerpolicy="no-referrer">{{w.terms}} · Open-Meteo</a>
   <details><summary>{{w.path}}</summary><code>{{preview.paths[0]}}</code></details>
   <button class="primary" type="button" data-test="air-confirm" @click="fetchOnce">{{w.confirm}}</button>
  </div>
  <button v-if="stage!=='idle'" class="outline" type="button" data-test="air-cancel" @click="cancel">{{w.cancel}}</button>
  <section v-if="result" class="air-product" data-test="air-result">
   <h4 ref="resultTitle" tabindex="-1">{{w.result}} · {{t('p4City_'+city)}}</h4>
   <p>{{w.model}} · {{w.issue}}</p>
   <p>{{w.valid}} {{when(result.air.validAt)}} · {{w.received}} {{when(result.receivedAt)}}</p>
   <strong v-if="stale" role="status" class="expired">{{w.stale}}</strong>
   <dl v-else class="air-values">
    <div><dt>{{w.units}}</dt><dd data-test="air-aqi">{{reading(result.air.usAqi)}}</dd></div>
    <div><dt>PM2.5</dt><dd data-test="air-pm25">{{reading(result.air.pm25UgM3,' μg/m³')}}</dd></div>
    <div><dt>PM10</dt><dd data-test="air-pm10">{{reading(result.air.pm10UgM3,' μg/m³')}}</dd></div>
   </dl>
   <p data-test="air-pollen">{{w.pollen}} · {{w.pollenGap}}</p>
   <small data-test="air-credit">
    <a :href="result.sourceDocs" target="_blank" rel="noopener noreferrer" referrerpolicy="no-referrer">Open-Meteo</a> ·
    <a href="https://creativecommons.org/licenses/by/4.0/" target="_blank" rel="noopener noreferrer" referrerpolicy="no-referrer">CC BY 4.0</a> ·
    <a href="https://atmosphere.copernicus.eu/" target="_blank" rel="noopener noreferrer" referrerpolicy="no-referrer">CAMS</a> ·
    <a :href="city==='shenzhen'?'https://www.geonames.org/1795565':'https://www.geonames.org/1816670'" target="_blank" rel="noopener noreferrer" referrerpolicy="no-referrer">{{w.geo}}</a> ·
    <a :href="result.termsUrl" target="_blank" rel="noopener noreferrer" referrerpolicy="no-referrer">{{w.terms}}</a>
    <br>{{result.attribution}} · {{w.localTime}}
   </small>
  </section>
 </section>
</template>
<style scoped>
.p4-air,.air-product,.review{display:grid;min-width:0;gap:10px;align-content:start;overflow-wrap:anywhere}
.p4-air{border-top:1px solid var(--edge);padding-top:14px}
.p4-air h3,.p4-air h4,.p4-air p{margin:0}
.p4-air h3{display:flex;align-items:center;gap:.5rem}
.p4-air h3 svg{color:var(--main);width:1.2rem}
.review,.air-product{padding:12px;border:1px solid var(--edge);border-radius:10px;background:var(--card)}
.p4-air p,.p4-air small{color:var(--muted);line-height:1.5}
.p4-air button{width:fit-content;max-width:100%;white-space:normal}
.review code{white-space:normal;overflow-wrap:anywhere}
.air-values{margin:0;display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,10rem),1fr));gap:8px}
.air-values>div{background:var(--sub);border-radius:10px;padding:12px}
.air-values dt{font-size:.85em;color:var(--muted)}
.air-values dd{margin:6px 0 0;font-size:1.1rem;font-weight:650;font-variant-numeric:tabular-nums}
.expired{color:var(--amber)}
</style>
