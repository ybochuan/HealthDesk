<script setup lang="ts">
import {computed,nextTick,onBeforeUnmount,ref,shallowRef} from 'vue'
import {invoke} from '@tauri-apps/api/core'
import {useI18n} from 'vue-i18n'
import {presentError} from './errors'
import {presentForecast,type Forecast,type ForecastReader} from './p4-forecast'
import {matchPreview,ticketOf,type Preview} from './p4-weather-live'
import P4Forecast from './P4Forecast.vue'

const props=defineProps<{city:Forecast['city'],revision:number,token:string,authorized:()=>boolean}>()
const emit=defineEmits<{lock:[]}>()
const {locale,t}=useI18n()
const w=computed(()=>locale.value==='zh'?{
 title:'按需查询公共城市天气',prepare:'查看本次请求',confirm:'确认并查询一次',cancel:'取消',busy:'正在获取本次预报…',
 idle:'仅供非商业开发验证。打开此页或设置刷新频率不会联网；每次查询都需确认。',recipient:'接收方',point:'城市公共参考点',
 disclose:'将请求当前天气模型估算、24 小时和 7 天预报（最多 3 个 GET）。服务商可看到所选城市和请求 IP；不提供设备位置、成员或健康资料。',
 retain:'本次结果只在此页面临时显示，不写入历史或备份。取消可停止后续请求，不能撤回已经传出的数据。',details:'核对请求路径',pending:'正在准备本次请求（不联网）…',new:'请重新核对城市后再发起，未自动重试。'
}:{
 title:'Public city forecast on demand',prepare:'Review this request',confirm:'Confirm and fetch once',cancel:'Cancel',busy:'Fetching this forecast…',
 idle:'For noncommercial development only. Opening this view or choosing a refresh interval does not connect. Confirm each request.',recipient:'Recipient',point:'Public city reference point',
 disclose:'Request a current model estimate, 24-hour and 7-day forecasts (up to 3 GETs). The provider can see the selected city and your request IP, not device location, member details or health records.',
 retain:'Shown temporarily on this page only; not added to history or backups. Cancelling stops further requests but cannot recall data already sent.',details:'Review request paths',pending:'Preparing this request locally…',new:'Review the city before another attempt. Not retried automatically.'
})
const preview=shallowRef<Preview|null>(null),read=shallowRef<ForecastReader>(),stage=ref<'idle'|'prepare'|'review'|'fetch'>('idle')
const error=ref(''),reviewButton=ref<HTMLButtonElement>(),reviewTitle=ref<HTMLElement>()
const token=props.token,city=props.city,rev=props.revision
let seq=0,alive=true
const fresh=(id:number)=>alive&&seq===id&&props.authorized()&&props.token===token&&props.city===city&&props.revision===rev
function discard(ticket:string|null){
 if(ticket)void invoke('cancel_p4_weather_live',{token,ticket}).catch(()=>{})
}
function reset(){
 ++seq;const ticket=preview.value?.ticket??null;preview.value=null;stage.value='idle';read.value=undefined;error.value=''
 discard(ticket)
}
async function cancel(){reset();await nextTick();reviewButton.value?.focus()}
function failed(e:unknown){
 const info=presentError(e)
 error.value=info.messageKey;stage.value='idle';read.value=undefined;preview.value=null
 if(info.ui==='lock')emit('lock')
}
async function prepare(){
 if(stage.value!=='idle'||!fresh(seq))return
 const id=++seq;stage.value='prepare';read.value=undefined;error.value=''
 let issued:string|null=null
 try{
  const raw=await invoke('prepare_p4_weather_live',{token,expectedRevision:rev})
  issued=ticketOf(raw)
  if(!fresh(id)){discard(issued);return}
  preview.value=matchPreview(raw,city,rev);stage.value='review'
  await nextTick()
  if(fresh(id))reviewTitle.value?.focus()
 }catch(e){discard(issued);if(fresh(id))failed(e)}
}
async function fetchOnce(){
 const p=preview.value
 if(stage.value!=='review'||!p||!fresh(seq))return
 const id=++seq;stage.value='fetch';error.value=''
 try{
  const packet=await invoke<Forecast>('start_p4_weather_live',{token,ticket:p.ticket,confirmed:true})
  if(!fresh(id))return
  const result=presentForecast(packet,city,rev,Date.now(),'open-meteo')
  if(!result)throw 'app.unexpected'
  // This reader only projects an already delivered in-memory value; mounting it cannot issue I/O.
  read.value=async()=>result
  preview.value=null;stage.value='idle'
 }catch(e){if(fresh(id)){discard(p.ticket);failed(e)}}
}
onBeforeUnmount(()=>{alive=false;reset()})
</script>
<template>
 <section class="live-weather" data-test="live-weather">
  <h3>{{w.title}}</h3><p>{{w.idle}}</p>
  <button v-if="stage==='idle'" ref="reviewButton" type="button" class="outline" data-test="live-prepare" @click="prepare">{{w.prepare}}</button>
  <p v-if="error" role="alert">{{t(error)}} {{w.new}}</p>
  <p v-if="stage==='prepare'||stage==='fetch'" role="status">{{stage==='fetch'?w.busy:w.pending}}</p>
  <section v-if="preview&&stage==='review'" data-test="live-review" class="review">
   <h4 ref="reviewTitle" tabindex="-1">{{t('p4City_'+city)}} · {{w.prepare}}</h4>
   <div>{{w.recipient}}: <b>{{preview.recipient}}</b></div>
   <div>{{w.point}}: {{preview.latitude.toFixed(2)}}, {{preview.longitude.toFixed(2)}}</div>
   <p>{{w.disclose}}</p><p>{{w.retain}}</p>
   <details><summary>{{w.details}}</summary><ol><li v-for="path in preview.paths" :key="path"><code>{{path}}</code></li></ol></details>
   <button class="primary" type="button" data-test="live-confirm" @click="fetchOnce">{{w.confirm}}</button>
  </section>
  <button v-if="stage!=='idle'" class="outline" type="button" data-test="live-cancel" @click="cancel">{{w.cancel}}</button>
  <P4Forecast v-if="read" :city="city" :revision="rev" source="open-meteo" :read="read"/>
 </section>
</template>
<style scoped>
.live-weather,.review{display:grid;min-width:0;gap:10px;align-content:start;overflow-wrap:anywhere}
.live-weather h3,.review h4,.live-weather p{margin:0}
.review{padding:12px;border:1px solid var(--edge);border-radius:10px}
.live-weather p{color:var(--muted);line-height:1.5}
.live-weather button{width:fit-content;max-width:100%;white-space:normal}
.review code{white-space:normal;overflow-wrap:anywhere}
</style>
