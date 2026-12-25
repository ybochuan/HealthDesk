<script setup lang="ts">
import {computed,nextTick,shallowRef,ref,watch} from 'vue'
import {parseAlerts,alertView} from './p4-alerts'
import {useI18n} from 'vue-i18n'
import {Sun,CloudSun,Cloud,CloudFog,CloudRain,Snowflake,CloudSnow,CloudLightning,Wind} from 'lucide-vue-next'
import {conditions,presentForecast,staleAt,type Forecast,type ForecastReader} from './p4-forecast'
const props=defineProps<{city:Forecast['city'],revision:number,compact?:boolean,source?:Forecast['source'],read:ForecastReader}>()
const {locale,t}=useI18n()
const copy={
 zh:{all:'全部 24 小时',outside:'该日期不在本次逐小时预报范围内。',choose:'选择日期查看逐小时预报',slots:'个时段',day:'日期',missing:'该项预报暂不可用',sample:'合成预览',wait:'正在读取预报…',failed:'预报暂不可用，请重读本机设置。',now:'当前 · 模型估算',humidity:'湿度',wind:'风速',hours:'24 小时预报',days:'7 日预报',rain:'降水量',range:'最低 / 最高',expired:'已过期',received:'接收',source:'合成数据 · Open-Meteo 格式 · 发布时间未知 · 城市时间 UTC+8 · — 表示缺测',conditions:['晴','局部多云','阴','雾','雨','雪','雨夹雪','雷暴','扬沙']},
 en:{all:'All 24 hours',outside:'This date falls outside the hourly forecast window.',choose:'Select a date to view hourly forecasts',slots:'hourly slots',day:'Date',missing:'This forecast is unavailable',sample:'Synthetic preview',wait:'Reading forecast…',failed:'Forecast unavailable. Reload device settings.',now:'Current · Model estimate',humidity:'Humidity',wind:'Wind',hours:'24-hour forecast',days:'7-day forecast',rain:'Precipitation',range:'Low / High',expired:'Expired',received:'Received',source:'Synthetic data · Open-Meteo format · Issue time unknown · Local time UTC+8 · — means missing',conditions:['Clear','Partly cloudy','Overcast','Fog','Rain','Snow','Sleet','Thunderstorm','Blowing dust']}
}
const w=computed(()=>locale.value==='zh'?copy.zh:copy.en)
const live=computed(()=>props.source==='open-meteo')
const legend=computed(()=>locale.value==='zh'?{
 label:'Open-Meteo · 本次预报',geo:'GeoNames 城市公开点（已取整）',changes:'按城市时区 UTC+8 展示，逐时按当地日期分组；发布时间未知，— 表示缺测。',unknown:'未接入官方预警，无法确认当前预警。'
}:{
 label:'Open-Meteo · This request',geo:'GeoNames public city point (rounded)',changes:'Displayed in UTC+8; hourly values grouped by local date. Issue time unknown; — means missing.',unknown:'No official alert source connected. Current alerts unknown.'
})
const icons=[Sun,CloudSun,Cloud,CloudFog,CloudRain,Snowflake,CloudSnow,CloudLightning,Wind]
const forecast=shallowRef<Forecast>(),failed=ref(false),now=ref(Date.now())
const stamp=computed(()=>new Intl.DateTimeFormat(locale.value,{timeZone:'Asia/Shanghai',month:'2-digit',day:'2-digit',hour:'2-digit',minute:'2-digit',hourCycle:'h23'}))
const date=computed(()=>new Intl.DateTimeFormat(locale.value,{timeZone:'Asia/Shanghai',weekday:'short',month:'numeric',day:'numeric'}))
const fmt=(n:number|null,unit:string)=>n===null?'—':n+unit
const condition=(c:NonNullable<Forecast['current']>['data']['condition'])=>c?w.value.conditions[conditions.indexOf(c)]:'—'
const selectedDay=ref<number|null>(null)
const hourlySection=ref<HTMLElement|null>(null)
const rows=computed(()=>{
 const hours=forecast.value?.hourly?.data??[]
 const start=selectedDay.value
 // Both reviewed cities have fixed UTC+8 days validated by the adapter.
 return start===null?hours:hours.filter(v=>v.at>=start&&v.at<start+86400000)
})
async function selectDay(start:number|null){
 selectedDay.value=start
 await nextTick()
 hourlySection.value?.focus({preventScroll:true})
 hourlySection.value?.scrollIntoView({block:'nearest'})
}
function navigateHours(event:KeyboardEvent){
 const list=event.currentTarget as HTMLOListElement
 if(list.children.length<2||event.altKey||event.ctrlKey||event.metaKey||event.shiftKey)return
 const step=(list.children[1] as HTMLElement).offsetLeft-(list.children[0] as HTMLElement).offsetLeft
 switch(event.key){
  case 'Home':list.scrollLeft=0;break
  case 'End':list.scrollLeft=list.scrollWidth;break
  case 'ArrowRight':list.scrollLeft+=step;break
  case 'ArrowLeft':list.scrollLeft-=step;break
  default:return
 }
 event.preventDefault()
}
const feed=shallowRef<ReturnType<typeof parseAlerts>>()
const alerts=computed(()=>alertView(feed.value,now.value))
const labels=computed(()=>locale.value==='zh'?{
 title:'预警演练',scope:'合成来源 · 仅限城市参考点，不代表全市',unknown:'无法确认当前预警',none:'来源明确报告无预警',active:'生效中',ended:'已到期',withdrawn:'已撤销',pending:'尚未生效',issued:'发布',period:'有效期',stale:'预警数据已过期'
}:{
 title:'Alert drill',scope:'Synthetic source · City reference point only, not citywide',unknown:'Current alert status unknown',none:'Source explicitly reports no alerts',active:'Active',ended:'Ended',withdrawn:'Withdrawn',pending:'Not yet active',issued:'Issued',period:'Valid',stale:'Alert data expired'
})
const current=computed(()=>forecast.value?.current?.data)
const stale=computed(()=>forecast.value&&staleAt(forecast.value))
watch(()=>[props.city,props.revision,props.read,props.source] as const,async([city,revision,read],_,cleanup)=>{
 let active=true,timer:number|undefined
 cleanup(()=>{active=false;window.clearTimeout(timer)})
 feed.value=undefined;selectedDay.value=null;forecast.value=undefined;failed.value=false
 try{
  const packet=await read(city,revision)
  if(!active)return
  const result=presentForecast(packet,city,revision,Date.now(),props.source)
  if(!result){failed.value=true;return}
  feed.value=!live.value?parseAlerts(packet.alerts,Date.now()):undefined
  forecast.value=result
  const deadlines=Object.values(staleAt(result))
  if(feed.value){
   deadlines.push(feed.value.expires)
   for(const item of feed.value.items){
    if(item.withdrawn)continue
    // A stale bulletin cannot become active, but its historical end still matters.
    if(item.starts_at*1000<feed.value.expires)deadlines.push(item.starts_at*1000)
    deadlines.push(item.ends_at*1000)
   }
  }
  function refresh(){
   now.value=Date.now()
   const next=Math.min(...deadlines.filter(v=>v>now.value))
   // Browser delays are signed 32-bit milliseconds; re-evaluate a distant boundary in chunks.
   if(Number.isFinite(next))timer=window.setTimeout(refresh,Math.min(next-now.value,0x7fffffff))
  }
  refresh()
 }catch{if(active)failed.value=true}
},{immediate:true,flush:'sync'})
</script>
<template>
 <span v-if="compact" class="brief">
  <strong>{{t('p4City_'+city)}}</strong>
  <b class="sample">{{live?legend.label:w.sample}}</b>
  <span v-if="!forecast">{{failed?w.failed:w.wait}}</span>
  <span v-else-if="!current">{{w.missing}}</span>
  <template v-else-if="stale">
   <b v-if="now>=stale.current" class="expired">{{w.expired}}</b>
   <template v-else>
    <component v-if="current.condition" :is="icons[conditions.indexOf(current.condition)]" aria-hidden="true"/>
    <strong>{{fmt(current.temperatureC,' °C')}}</strong>
    <span>{{condition(current.condition)}}</span>
   </template>
   <span>{{w.now}} · {{stamp.format(current.at)}}</span>
  </template>
 </span>
 <section v-else class="forecast" data-test="forecast" :aria-label="live?legend.label:w.sample">
  <div class="line"><strong>{{t('p4City_'+city)}}</strong><b class="sample">{{live?legend.label:w.sample}}</b></div>
  <p v-if="!forecast" role="status">{{failed?w.failed:w.wait}}</p>
  <template v-else-if="stale">
   <section v-for="key in (['current','hourly','daily'] as const)" :key="key" :data-test="'fc-'+key" class="product">
    <div class="line">
     <h3>{{key==='current'?w.now:key==='hourly'?w.hours:w.days}}</h3>
     <strong v-if="now>=stale[key]" class="expired" role="status">{{w.expired}}</strong>
     <small v-if="forecast[key]">{{w.received}} {{stamp.format(forecast[key].receivedAt)}}</small>
    </div>
    <p v-if="!forecast[key]" role="status">{{w.missing}}</p>
    <div v-else-if="key==='current'&&current" class="line metrics">
     <div><b class="temp">{{fmt(current.temperatureC,' °C')}}</b><div>{{stamp.format(current.at)}}</div></div>
     <div><component v-if="current.condition" :is="icons[conditions.indexOf(current.condition)]" aria-hidden="true"/>{{condition(current.condition)}}</div>
     <div>{{w.humidity}}<strong>{{fmt(current.humidityPct,' %')}}</strong></div>
     <div>{{w.wind}}<strong>{{fmt(current.windMS,' m/s')}}</strong></div>
    </div>
    <div v-else-if="key==='hourly'&&forecast.hourly" :ref="el=>hourlySection=el as HTMLElement|null" class="hour-window" tabindex="-1" role="group" :aria-label="w.hours">
     <div v-if="selectedDay!==null" class="line">
      <strong>{{date.format(selectedDay)}} · {{rows.length}} {{w.slots}}</strong>
      <button type="button" class="outline" data-test="fc-all" @click="selectDay(null)">{{w.all}}</button>
     </div>
     <p v-if="!rows.length" role="status">{{w.outside}}</p>
     <ol v-else :key="selectedDay??'all'" tabindex="0" :aria-label="w.hours" class="hours" @keydown="navigateHours">
     <li v-for="v in rows" :key="v.at">
      <small>{{stamp.format(v.at)}}</small>
      <component v-if="v.condition" :is="icons[conditions.indexOf(v.condition)]" aria-hidden="true"/><span v-else>—</span>
      <span>{{condition(v.condition)}}</span><strong>{{fmt(v.temperatureC,' °C')}}</strong>
      <small>{{w.rain}} {{fmt(v.precipitationMm,' mm')}}</small>
     </li>
     </ol>
    </div>
    <table v-else-if="key==='daily'&&forecast.daily" :aria-label="w.days">
     <caption v-if="forecast.hourly">{{w.choose}}</caption>
     <thead><tr><th>{{w.day}}</th><th>{{w.range}} (°C)</th><th>{{w.rain}} (mm)</th></tr></thead>
     <tbody><tr v-for="v in forecast.daily.data" :key="v.at"><th scope="row">
      <button v-if="forecast.hourly" type="button" class="day-choice" :aria-pressed="selectedDay===v.at" @click="selectDay(v.at)">{{date.format(v.at)}}</button>
      <template v-else>{{date.format(v.at)}}</template>
     </th><td>{{fmt(v.minC,'')}} / {{fmt(v.maxC,'')}}</td><td>{{fmt(v.precipitationMm,'')}}</td></tr></tbody>
    </table>
    <small v-if="live" class="credit" :data-test="'live-credit-'+key">
     <a href="https://open-meteo.com/" target="_blank" rel="noopener noreferrer" referrerpolicy="no-referrer">Open-Meteo</a> ·
     <a href="https://creativecommons.org/licenses/by/4.0/" target="_blank" rel="noopener noreferrer" referrerpolicy="no-referrer">CC BY 4.0</a> ·
     <a :href="city==='shenzhen'?'https://www.geonames.org/1795565':'https://www.geonames.org/1816670'" target="_blank" rel="noopener noreferrer" referrerpolicy="no-referrer">{{legend.geo}}</a> · {{legend.changes}}
    </small>
   </section>
   <p v-if="live" data-test="live-no-alerts">{{legend.unknown}}</p>
   <section v-else class="product" data-test="fc-alerts">
    <div class="line"><h3>{{labels.title}} · {{t('p4City_'+city)}}</h3>
     <strong role="status">{{alerts.stale?labels.stale:alerts.count?labels.active+' · '+alerts.count:alerts.none?labels.none:labels.unknown}}</strong>
    </div>
    <small>{{labels.scope}} · UTC+8</small>
    <small v-if="feed">{{w.received}} {{stamp.format(feed.received)}}</small>
    <article v-for="item in alerts.rows" :key="item.id" class="bulletin" :data-state="item.state">
     <div class="line"><strong>{{item.description}}</strong><b>{{labels[item.state]}}</b></div>
     <p>{{item.issuer}} · {{item.id}} · {{labels.issued}} {{stamp.format(item.issued_at*1000)}}</p>
     <small>{{labels.period}} {{stamp.format(item.starts_at*1000)}} – {{stamp.format(item.ends_at*1000)}}</small>
    </article>
   </section>
   <small v-if="!live">{{w.source}}</small>
  </template>
 </section>
</template>
<style scoped>
.bulletin{display:grid;gap:5px;background:var(--sub);border-radius:10px;padding:10px;overflow-wrap:anywhere}
.bulletin[data-state=active] b{color:var(--amber)}
.brief{display:flex;align-items:center;gap:6px 10px;flex-wrap:wrap;font-variant-numeric:tabular-nums}
.brief strong{font-size:1.1em;color:var(--ink)}
.brief .sample{padding:3px 7px;background:var(--tint)}
.forecast,.product{display:grid;gap:12px;min-width:0;grid-template-columns:minmax(0,1fr);font-variant-numeric:tabular-nums}
.product{background:var(--card);padding:14px;border-radius:10px}
.line{display:flex;align-items:center;gap:8px 16px;flex-wrap:wrap;justify-content:space-between}
h3,p,.hours{margin:0}
small,thead,.metrics{color:var(--muted)}
.sample,.hours li{background:var(--sub);border-radius:10px;padding:8px 12px}
.sample,.temp,svg{color:var(--main)}
.expired{color:var(--amber)}
.temp{font-size:clamp(1.6rem,3vw,2.4rem)}
.metrics>div{display:grid;gap:5px}
.metrics strong{color:var(--ink);font-size:1.1rem}
.hours{overflow-x:auto;display:flex;gap:8px;padding:2px 0 10px;list-style:none;scroll-snap-type:x proximity}
.hours li{flex:none;min-width:7rem;display:grid;justify-items:center;gap:6px;scroll-snap-align:start}
.hour-window{display:grid;grid-template-columns:minmax(0,1fr);gap:10px}
caption{text-align:left;color:var(--muted);padding-bottom:6px}
.day-choice{background:transparent;color:var(--main);border:0;border-radius:10px;min-height:36px;max-width:100%;height:auto;white-space:normal;padding:4px 6px;cursor:pointer}
.day-choice[aria-pressed=true]{background:var(--tint);font-weight:700;text-decoration:underline}
.day-choice:focus-visible,.hour-window:focus-visible,.hours:focus-visible{outline:2px solid var(--main)}
table{border-collapse:collapse;width:100%;table-layout:fixed}
th,td{padding:9px 3px;text-align:right;border-bottom:1px solid var(--edge)}
th:first-child{text-align:left}
</style>
