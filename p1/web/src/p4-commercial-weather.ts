import {conditions,type Forecast} from './p4-forecast.ts'
import {ticketOf} from './p4-weather-live.ts'
import {validWeatherHost,type WeatherCredentialProfile,type WeatherCredentialProvider} from './p4-weather-credentials.ts'
type City=Forecast['city']
export type CommercialProvider=WeatherCredentialProvider
export const qweatherProducts=['current','hourly24','daily7','airCurrent'] as const
export const weatherapiProducts=['forecast3'] as const
export type QWeatherProduct=typeof qweatherProducts[number]
export type WeatherApiProduct=typeof weatherapiProducts[number]
export type CommercialProduct=QWeatherProduct|WeatherApiProduct
export type CommercialProducts={qweather:QWeatherProduct[],weatherapi:WeatherApiProduct[]}
const points={shenzhen:[22.55,114.07],beijing:[39.91,116.40]} as const
type Quota={used24h:number,limit24h:120,used31d:number,limit31d:3600}
type QuotaStatus={state:'notActivated'|'blocked',quota:null}|{state:'ready',quota:Quota}
export type CommercialScope={city:City,revision:number,providerRevision:number,credential:WeatherCredentialProfile,product:CommercialProduct}
type Identity={provider:CommercialProvider,city:City,revision:number,providerRevision:number,credentialRevision:number,keyRevision:number}
export type CommercialPreview=Identity&{ticket:string,recipient:string,latitude:number,longitude:number,products:[CommercialProduct],requests:1,quotaState:'ready',quota:Quota,expiresInSeconds:number}
type BaseResult=Identity&{ticket:string,receivedAt:number,expiresAt:number,attempted:1,quota:Quota}
type Condition=typeof conditions[number]|null
type WeatherValues={temperatureC:number|null,feelsLikeC:number|null,humidityPct:number|null,windKmh:number|null}
export type CurrentResult=BaseResult&WeatherValues&{provider:'qweather',product:'current',validAt:number,condition:Condition}
export type QHour=WeatherValues&{at:number,precipitationMm:number|null,uvIndex:number|null,condition:Condition}
export type QDay={localDay:string,startAt:number,endExclusive:number,minC:number|null,maxC:number|null,precipitationMm:null}
export type HourlyResult=BaseResult&{provider:'qweather',product:'hourly24',requested:24,returned:number,issuedAt:null,rows:QHour[]}
export type DailyResult=BaseResult&{provider:'qweather',product:'daily7',requested:7,returned:number,issuedAt:null,rows:QDay[]}
export type AirResult=BaseResult&{provider:'qweather',product:'airCurrent',validAt:null,issuedAt:null,cnMeeAqi:number|null,cnMee1hAqi:number|null,pm25UgM3:number|null,pm10UgM3:number|null}
type WeatherApiCurrent=WeatherValues&{conditionCode:number|null}
export type WeatherApiHour=WeatherApiCurrent&{at:number,precipitationMm:number|null}
export type WeatherApiDay={localDay:string,dateEpoch:number,minC:number|null,maxC:number|null,precipitationMm:number|null,hours:WeatherApiHour[]}
export type WeatherApiResult=BaseResult&{provider:'weatherapi',product:'forecast3',issuedAt:null,requested:3,returned:number,currentUpdatedAt:number,current:WeatherApiCurrent|null,days:WeatherApiDay[]}
export type CommercialResult=CurrentResult|HourlyResult|DailyResult|AirResult|WeatherApiResult
const record=(v:unknown):v is Record<string,unknown>=>typeof v==='object'&&v!==null&&!Array.isArray(v)
const exact=(v:Record<string,unknown>,keys:string)=>Object.keys(v).length===keys.split(' ').length&&keys.split(' ').every(k=>Object.hasOwn(v,k))
const integer=(v:unknown,min:number,max:number):v is number=>typeof v==='number'&&Number.isSafeInteger(v)&&v>=min&&v<=max
const version=(v:unknown,min=0)=>integer(v,min,Number.MAX_SAFE_INTEGER)
const reading=(v:unknown,min:number,max:number)=>v===null||typeof v==='number'&&Number.isFinite(v)&&v>=min&&v<=max
const time=(v:unknown):v is number=>integer(v,946684800,4102444799)
const condition=(v:unknown):v is Condition=>v===null||typeof v==='string'&&(conditions as readonly string[]).includes(v)
const code=(v:unknown)=>v===null||integer(v,1000,9999)
const day=86400,offset=28800
const midnight=(t:number)=>t-(t+offset)%day
const localDay=(t:number)=>new Date((t+offset)*1000).toISOString().slice(0,10)
const values=(v:Record<string,unknown>,maxWind:number)=>reading(v.temperatureC,-150,150)&&reading(v.feelsLikeC,-150,150)&&reading(v.humidityPct,0,100)&&reading(v.windKmh,0,maxWind)
const minmax=(v:Record<string,unknown>)=>reading(v.minC,-150,150)&&reading(v.maxC,-150,150)&&!(typeof v.minC==='number'&&typeof v.maxC==='number'&&v.minC>v.maxC)
const productSet=(p:CommercialProvider)=>p==='qweather'?qweatherProducts:weatherapiProducts
export function isCommercialProduct(provider:CommercialProvider,v:unknown):v is CommercialProduct{return typeof v==='string'&&(productSet(provider) as readonly string[]).includes(v)}
function fail():never{throw 'app.unexpected'}
export function parseCommercialProducts(raw:unknown):CommercialProducts{
 if(!record(raw)||!exact(raw,'qweather weatherapi'))return fail()
 for(const p of ['qweather','weatherapi'] as const){
  const list=raw[p]
  if(!Array.isArray(list)||list.length>productSet(p).length||!list.every(v=>isCommercialProduct(p,v))||new Set(list).size!==list.length)return fail()
 }
 return {qweather:qweatherProducts.filter(p=>(raw.qweather as unknown[]).includes(p)),weatherapi:weatherapiProducts.filter(p=>(raw.weatherapi as unknown[]).includes(p))}
}
export function parseQuota(raw:unknown):Quota{
 if(!record(raw)||!exact(raw,'used24h limit24h used31d limit31d')||raw.limit24h!==120||raw.limit31d!==3600||!integer(raw.used24h,0,120)||!integer(raw.used31d,0,3600)||raw.used24h>raw.used31d)return fail()
 return {used24h:raw.used24h,limit24h:120,used31d:raw.used31d,limit31d:3600}
}
export function parseQuotaStatus(raw:unknown):QuotaStatus{
 if(!record(raw)||!exact(raw,'state quota'))return fail()
 if(raw.state==='ready')return {state:'ready',quota:parseQuota(raw.quota)}
 if((raw.state==='notActivated'||raw.state==='blocked')&&raw.quota===null)return {state:raw.state,quota:null}
 return fail()
}
export function quotaHasRoom(q:Quota){return q.used24h<q.limit24h&&q.used31d<q.limit31d}
export function parseCommercialPreview(raw:unknown,scope:CommercialScope):CommercialPreview{
 const c=scope.credential,[latitude,longitude]=points[scope.city],product=scope.product
 if(!isCommercialProduct(c.provider,product)||!validWeatherHost(c.provider,c.host)||!version(c.revision,1)||!version(c.keyRevision,1)||!c.hasKey||c.cleanupPending||c.needsRevoke)return fail()
 if(!record(raw)||!exact(raw,'ticket provider city revision providerRevision credentialRevision keyRevision recipient latitude longitude products requests quotaState quota expiresInSeconds')||raw.provider!==c.provider||raw.city!==scope.city||
 raw.revision!==scope.revision||raw.providerRevision!==scope.providerRevision||raw.credentialRevision!==c.revision||raw.keyRevision!==c.keyRevision||raw.recipient!=='https://'+c.host||raw.latitude!==latitude||raw.longitude!==longitude||
 !Array.isArray(raw.products)||raw.products.length!==1||raw.products[0]!==product||raw.requests!==1||raw.quotaState!=='ready'||!integer(raw.expiresInSeconds,1,120))return fail()
 const ticket=ticketOf(raw),quota=parseQuota(raw.quota)
 if(!ticket||!quotaHasRoom(quota))return fail()
 return {ticket,provider:c.provider,city:scope.city,revision:scope.revision,providerRevision:scope.providerRevision,credentialRevision:c.revision,keyRevision:c.keyRevision,recipient:'https://'+c.host,latitude,longitude,products:[product],requests:1,quotaState:'ready',quota,expiresInSeconds:raw.expiresInSeconds}
}
const fields='ticket provider city revision providerRevision credentialRevision keyRevision product receivedAt expiresAt attempted quota'
const metricFields='temperatureC feelsLikeC humidityPct windKmh'
export function parseCommercialResult(raw:unknown,p:CommercialPreview,nowMs:number):CommercialResult{
 if(!record(raw)||raw.ticket!==p.ticket||raw.provider!==p.provider||raw.city!==p.city||raw.revision!==p.revision||raw.providerRevision!==p.providerRevision||raw.credentialRevision!==p.credentialRevision||raw.keyRevision!==p.keyRevision||raw.product!==p.products[0]||!isCommercialProduct(p.provider,raw.product)||raw.attempted!==1||
 !time(raw.receivedAt)||!time(raw.expiresAt)||raw.receivedAt*1000>nowMs||raw.expiresAt<=raw.receivedAt||raw.expiresAt*1000<=nowMs)return fail()
 const quota=parseQuota(raw.quota)
 if(quota.used24h<1||quota.used31d<1)return fail()
 const receipt=raw.receivedAt,expiry=raw.expiresAt
 if(raw.product==='current'){
  if(!exact(raw,fields+' validAt '+metricFields+' condition')||!time(raw.validAt)||raw.validAt>receipt||receipt-raw.validAt>=1800||expiry!==raw.validAt+1800||!values(raw,720)||!condition(raw.condition))return fail()
 }else if(raw.product==='hourly24'){
  if(!exact(raw,fields+' issuedAt requested returned rows')||raw.issuedAt!==null||raw.requested!==24||!integer(raw.returned,1,24)||!Array.isArray(raw.rows)||raw.rows.length!==raw.returned)return fail()
  const first=raw.rows[0]?.at,floor=receipt-receipt%3600
  if(!time(first)||(first!==floor&&first!==floor+3600)||expiry!==Math.min(receipt+3600,first+3600))return fail()
  for(const [i,r] of raw.rows.entries())if(!record(r)||!exact(r,'at '+metricFields+' precipitationMm uvIndex condition')||!time(r.at)||r.at!==first+i*3600||!values(r,720)||!reading(r.precipitationMm,0,10000)||!reading(r.uvIndex,0,15)||!condition(r.condition))return fail()
 }else if(raw.product==='daily7'){
  if(!exact(raw,fields+' issuedAt requested returned rows')||raw.issuedAt!==null||raw.requested!==7||!integer(raw.returned,1,7)||!Array.isArray(raw.rows)||raw.rows.length!==raw.returned)return fail()
  const first=midnight(receipt)
  if(expiry!==Math.min(receipt+21600,first+day))return fail()
  for(const [i,r] of raw.rows.entries())if(!record(r)||!exact(r,'localDay startAt endExclusive minC maxC precipitationMm')||!time(r.startAt)||!time(r.endExclusive)||r.startAt!==first+i*day||r.endExclusive!==r.startAt+day||r.localDay!==localDay(r.startAt)||!minmax(r)||r.precipitationMm!==null)return fail()
 }else if(raw.product==='airCurrent'){
  if(!exact(raw,fields+' validAt issuedAt cnMeeAqi cnMee1hAqi pm25UgM3 pm10UgM3')||raw.validAt!==null||raw.issuedAt!==null||expiry!==receipt+900||!(raw.cnMeeAqi===null||integer(raw.cnMeeAqi,0,500))||!(raw.cnMee1hAqi===null||integer(raw.cnMee1hAqi,0,500))||!reading(raw.pm25UgM3,0,1e6)||!reading(raw.pm10UgM3,0,1e6))return fail()
 }else{
  if(!exact(raw,fields+' issuedAt requested returned currentUpdatedAt current days')||raw.issuedAt!==null||raw.requested!==3||!integer(raw.returned,1,3)||!Array.isArray(raw.days)||raw.days.length!==raw.returned||!time(raw.currentUpdatedAt)||raw.currentUpdatedAt>receipt||receipt-raw.currentUpdatedAt>86400)return fail()
  const fresh=receipt-raw.currentUpdatedAt<1800
  if(fresh?(!record(raw.current)||!exact(raw.current,metricFields+' conditionCode')||!values(raw.current,540)||!code(raw.current.conditionCode)):raw.current!==null)return fail()
  const today=midnight(receipt)
  if(expiry!==Math.min(receipt+900,today+day,fresh?raw.currentUpdatedAt+1800:Infinity))return fail()
  let prior=''
  for(const r of raw.days){
   if(!record(r)||!exact(r,'localDay dateEpoch minC maxC precipitationMm hours')||typeof r.localDay!=='string'||r.localDay!==localDayFromEpoch(r.dateEpoch)||r.localDay<localDay(today)||r.localDay>localDay(today+2*day)||r.localDay<=prior||!minmax(r)||!reading(r.precipitationMm,0,10000)||!Array.isArray(r.hours)||r.hours.length>24)return fail()
   prior=r.localDay;let last=0
   for(const h of r.hours){
    if(!record(h)||!exact(h,'at '+metricFields+' precipitationMm conditionCode')||!time(h.at)||h.at%3600!==0||h.at<=last||localDay(h.at)!==r.localDay||!values(h,540)||!reading(h.precipitationMm,0,10000)||!code(h.conditionCode))return fail()
    last=h.at
   }
  }
 }
 // Strictly validated provider-specific field set, including every nested row.
 return {...raw,quota} as unknown as CommercialResult
}
function localDayFromEpoch(v:unknown):string|undefined{
 return time(v)&&(v%day===0||(v+offset)%day===0)?localDay(v):undefined
}
