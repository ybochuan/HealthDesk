<script setup lang="ts">
import {computed} from 'vue'
import {useI18n} from 'vue-i18n'
import {conditions} from './p4-forecast'
import type {CommercialResult} from './p4-commercial-weather'
const props=defineProps<{result:CommercialResult,stale:boolean}>()
const {locale}=useI18n()
const w=computed(()=>locale.value==='zh'?{
 received:'本机接收',valid:'来源有效时刻',updated:'来源更新时刻',issued:'发布时间未知',basis:'来源有效时刻，不推断为监测站实测或预报发布时间。',weatherBasis:'WeatherAPI 当前值的观测或模型来源未明确；提供方的更新时刻不是已确认实测时刻。',airBasis:'来源未提供采样、有效或发布时间，不能当作监测站实测或历史记录。',temperature:'温度',feels:'体感',humidity:'湿度',wind:'风速',condition:'天气',precipitation:'降水量',uv:'紫外线指数',hours:'个逐时点',days:'天',returned:'实际返回',missing:'— 缺测',min:'最低',max:'最高',dailyPrecip:'自然日降水量未提供；日夜累计区间不同，不拼接为日总量。',airIndex:'中国 AQI（cn-mee）',airIndex1h:'中国 1 小时 AQI（cn-mee-1h）',airNote:'两种指数口径不同；不替代美国 AQI、QAQI，也不表示花粉检测或医疗风险。',forecastGap:'实际返回日期/小时可能不连续，缺失不补齐、不推算。',threeDays:'免费候选只请求 3 个当地日期；不提供试用高阶功能、空气质量或预警。',oldCurrent:'该来源当前值已超过本候选的 30 分钟有效期，当前值不可用；仍保留有效预报。',sourceCode:'供应商天气编码（未解释）',stale:'本次数据已过期，请重新确认查询。',once:'本次已完成 1 次请求，本页临时显示；不是持续连通性证明。',noAlerts:'本候选未接入官方预警，无法确认当前预警。',geo:'GeoNames 城市公开代表点',terms:'开发者许可',cost:'计费说明',labels:['晴','局部多云','阴','雾','雨','雪','雨夹雪','雷暴','扬沙']
}:{
 received:'Received locally',valid:'Source valid time',updated:'Source update time',issued:'Issue time unknown',basis:'Provider valid time; not inferred as a station observation or forecast issuance.',weatherBasis:'WeatherAPI current values may come from a station or a model; the source is unspecified. Update time is not a confirmed measurement time.',airBasis:'The source does not provide sampling, valid or issue time; not a verified station measurement or historical record.',temperature:'Temperature',feels:'Feels like',humidity:'Humidity',wind:'Wind',condition:'Condition',precipitation:'Precipitation',uv:'UV index',hours:'hourly points',days:'days',returned:'Actually returned',missing:'— Missing',min:'Low',max:'High',dailyPrecip:'Calendar-day precipitation unavailable. Day/night accumulation intervals differ; not combined into a daily total.',airIndex:'China AQI (cn-mee)',airIndex1h:'China 1-hour AQI (cn-mee-1h)',airNote:'These two indexes have distinct definitions; not US AQI or QAQI, pollen detection, or medical risk.',forecastGap:'Returned dates and hours may have gaps. Missing values are not filled or inferred.',threeDays:'This free-tier candidate requests only 3 local dates; excludes advanced-trial products, air quality and alerts.',oldCurrent:'Source current values are older than this candidate’s 30-minute validity limit and unavailable; valid forecasts remain.',sourceCode:'Provider condition code (not interpreted)',stale:'This data expired. Confirm a new request.',once:'One request completed; temporarily shown on this page, not evidence of continuous connectivity.',noAlerts:'Official alerts are not connected in this candidate; current alerts are unknown.',geo:'GeoNames public city reference point',terms:'Developer licence',cost:'Pricing terms',labels:['Clear','Partly cloudy','Overcast','Fog','Rain','Snow','Sleet','Thunderstorm','Blowing dust']
})
const stamp=computed(()=>new Intl.DateTimeFormat(locale.value,{timeZone:'Asia/Shanghai',month:'2-digit',day:'2-digit',hour:'2-digit',minute:'2-digit',hourCycle:'h23'}))
const when=(seconds:number)=>stamp.value.format(seconds*1000)
const reading=(v:number|null,unit='')=>v===null?w.value.missing:v+unit
const description=(c:typeof conditions[number]|null)=>c?w.value.labels[conditions.indexOf(c)]:w.value.missing
</script>
<template>
 <p>{{w.received}} {{when(result.receivedAt)}} · UTC+8</p>
 <strong v-if="stale" class="expired" role="status">{{w.stale}}</strong>
 <template v-else-if="result.product==='current'">
  <p>{{w.basis}} {{w.valid}} {{when(result.validAt)}} · {{w.issued}}</p>
  <dl class="metrics">
   <div><dt>{{w.temperature}}</dt><dd data-test="commercial-temperature">{{reading(result.temperatureC,' °C')}}</dd></div>
   <div><dt>{{w.feels}}</dt><dd>{{reading(result.feelsLikeC,' °C')}}</dd></div>
   <div><dt>{{w.humidity}}</dt><dd data-test="commercial-humidity">{{reading(result.humidityPct,' %')}}</dd></div>
   <div><dt>{{w.wind}}</dt><dd>{{reading(result.windKmh,' km/h')}}</dd></div>
   <div><dt>{{w.condition}}</dt><dd>{{description(result.condition)}}</dd></div>
  </dl>
 </template>
 <template v-else-if="result.product==='hourly24'">
  <p data-test="commercial-coverage">{{w.returned}} {{result.returned}} / {{result.requested}} {{w.hours}} · {{w.issued}}</p>
  <div class="hour-grid" tabindex="0" role="region" :aria-label="w.hours" data-test="commercial-hourly">
   <article v-for="row in result.rows" :key="row.at" class="hour">
    <strong>{{when(row.at)}}</strong><b>{{reading(row.temperatureC,' °C')}}</b><span>{{description(row.condition)}}</span>
    <small>{{w.feels}} {{reading(row.feelsLikeC,' °C')}}</small><small>{{w.humidity}} {{reading(row.humidityPct,' %')}}</small><small>{{w.wind}} {{reading(row.windKmh,' km/h')}}</small><small>{{w.precipitation}} {{reading(row.precipitationMm,' mm')}}</small><small>{{w.uv}} {{reading(row.uvIndex)}}</small>
   </article>
  </div>
 </template>
 <template v-else-if="result.product==='daily7'">
  <p data-test="commercial-coverage">{{w.returned}} {{result.returned}} / {{result.requested}} {{w.days}} · {{w.issued}}</p>
  <p>{{w.dailyPrecip}}</p>
  <div class="daily-grid" data-test="commercial-daily">
   <article v-for="row in result.rows" :key="row.localDay" class="day">
    <strong>{{row.localDay}}</strong><span>{{w.min}} {{reading(row.minC,' °C')}} · {{w.max}} {{reading(row.maxC,' °C')}}</span>
    <small>{{w.precipitation}} {{w.missing}}</small>
   </article>
  </div>
 </template>
 <template v-else-if="result.product==='airCurrent'">
  <p>{{w.airBasis}}</p>
  <dl class="metrics" data-test="commercial-air">
   <div><dt>{{w.airIndex}}</dt><dd data-test="commercial-air-index">{{reading(result.cnMeeAqi)}}</dd></div>
   <div><dt>{{w.airIndex1h}}</dt><dd>{{reading(result.cnMee1hAqi)}}</dd></div>
   <div><dt>PM2.5</dt><dd>{{reading(result.pm25UgM3,' μg/m³')}}</dd></div>
   <div><dt>PM10</dt><dd>{{reading(result.pm10UgM3,' μg/m³')}}</dd></div>
  </dl><p>{{w.airNote}}</p>
 </template>
 <template v-else>
  <p>{{w.threeDays}} {{w.forecastGap}}</p>
  <p>{{w.weatherBasis}} {{w.updated}} {{when(result.currentUpdatedAt)}} · {{w.issued}}</p>
  <p v-if="result.current===null" data-test="commercial-current-unavailable">{{w.oldCurrent}}</p>
  <dl v-else class="metrics" data-test="weatherapi-current">
   <div><dt>{{w.temperature}}</dt><dd>{{reading(result.current.temperatureC,' °C')}}</dd></div>
   <div><dt>{{w.feels}}</dt><dd>{{reading(result.current.feelsLikeC,' °C')}}</dd></div>
   <div><dt>{{w.humidity}}</dt><dd>{{reading(result.current.humidityPct,' %')}}</dd></div>
   <div><dt>{{w.wind}}</dt><dd>{{reading(result.current.windKmh,' km/h')}}</dd></div>
   <div><dt>{{w.sourceCode}}</dt><dd>{{reading(result.current.conditionCode)}}</dd></div>
  </dl>
  <p data-test="commercial-coverage">{{w.returned}} {{result.returned}} / {{result.requested}} {{w.days}}</p>
  <div class="daily-grid" data-test="weatherapi-forecast">
   <article v-for="row in result.days" :key="row.localDay" class="day">
    <strong>{{row.localDay}}</strong><span>{{w.min}} {{reading(row.minC,' °C')}} · {{w.max}} {{reading(row.maxC,' °C')}}</span>
    <small>{{w.precipitation}} {{reading(row.precipitationMm,' mm')}}</small>
    <details>
     <summary>{{w.returned}} {{row.hours.length}} {{w.hours}}</summary>
     <div v-if="row.hours.length" class="hour-grid" tabindex="0" role="region" :aria-label="w.hours">
      <article v-for="h in row.hours" :key="h.at" class="hour">
       <strong>{{when(h.at)}}</strong><b>{{reading(h.temperatureC,' °C')}}</b>
       <small>{{w.feels}} {{reading(h.feelsLikeC,' °C')}}</small><small>{{w.humidity}} {{reading(h.humidityPct,' %')}}</small><small>{{w.wind}} {{reading(h.windKmh,' km/h')}}</small><small>{{w.precipitation}} {{reading(h.precipitationMm,' mm')}}</small><small>{{w.sourceCode}} {{reading(h.conditionCode)}}</small>
      </article>
     </div><p v-else>{{w.missing}}</p>
    </details>
   </article>
  </div>
 </template>
 <p>{{w.once}}</p><p data-test="commercial-no-alerts">{{w.noAlerts}}</p>
 <small v-if="result.provider==='qweather'" class="credit">
  <a href="https://www.qweather.com/" target="_blank" rel="noopener noreferrer" referrerpolicy="no-referrer">QWeather</a> ·
  <a href="https://developer.qweather.com/attribution.html" target="_blank" rel="noopener noreferrer" referrerpolicy="no-referrer" data-test="commercial-attribution">https://developer.qweather.com/attribution.html</a> ·
  <a :href="result.city==='shenzhen'?'https://www.geonames.org/1795565':'https://www.geonames.org/1816670'" target="_blank" rel="noopener noreferrer" referrerpolicy="no-referrer">{{w.geo}}</a> ·
  <a href="https://www.qweather.com/terms/developers-eula" target="_blank" rel="noopener noreferrer" referrerpolicy="no-referrer">{{w.terms}}</a> ·
  <a href="https://dev.qweather.com/docs/finance/pricing/" target="_blank" rel="noopener noreferrer" referrerpolicy="no-referrer">{{w.cost}}</a>
 </small>
 <small v-else class="credit">
  <a href="https://www.weatherapi.com/" target="_blank" rel="noopener noreferrer" referrerpolicy="no-referrer" data-test="commercial-attribution">WeatherAPI.com</a> ·
  <a :href="result.city==='shenzhen'?'https://www.geonames.org/1795565':'https://www.geonames.org/1816670'" target="_blank" rel="noopener noreferrer" referrerpolicy="no-referrer">{{w.geo}}</a> ·
  <a href="https://www.weatherapi.com/terms" target="_blank" rel="noopener noreferrer" referrerpolicy="no-referrer">{{w.terms}}</a> ·
  <a href="https://www.weatherapi.com/pricing" target="_blank" rel="noopener noreferrer" referrerpolicy="no-referrer">{{w.cost}}</a>
 </small>
</template>
<style scoped>
p,small,dt{margin:0;color:var(--muted);line-height:1.5}
dl{display:grid;margin:0;grid-template-columns:repeat(auto-fit,minmax(min(100%,9rem),1fr));gap:8px;font-variant-numeric:tabular-nums}
dl>div,.hour,.day{min-width:0;background:var(--sub);padding:10px;border-radius:10px}
dt{font-size:.85em}dd{font-weight:650;margin:5px 0 0}
.hour-grid{display:flex;min-width:0;overflow-x:auto;gap:8px;font-variant-numeric:tabular-nums;padding:2px 0 8px;scroll-snap-type:x proximity}
.hour{min-width:8.5rem;flex:0 0 8.5rem;display:grid;gap:6px;scroll-snap-align:start}
.hour b{font-size:1.14em;color:var(--main)}
.daily-grid{display:grid;gap:8px;min-width:0}
.day{display:grid;gap:6px;min-width:0}.day details{min-width:0}
summary{cursor:pointer}
.expired{color:var(--amber)}
</style>
