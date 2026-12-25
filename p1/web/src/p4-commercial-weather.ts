import {conditions,type Forecast} from './p4-forecast.ts'
import {ticketOf} from './p4-weather-live.ts'
import {validWeatherHost,type WeatherCredentialProfile} from './p4-weather-credentials.ts'
type City=Forecast['city']
const points={shenzhen:[22.55,114.07],beijing:[39.91,116.40]} as const
type Quota={used24h:number,limit24h:120,used31d:number,limit31d:3600}
type QuotaStatus={state:'notActivated'|'blocked',quota:null}|{state:'ready',quota:Quota}
export type CommercialScope={city:City,revision:number,providerRevision:number,credential:WeatherCredentialProfile}
type Identity={provider:'qweather',city:City,revision:number,providerRevision:number,credentialRevision:number,keyRevision:number}
export type CommercialPreview=Identity&{ticket:string,recipient:string,latitude:number,longitude:number,products:['current'],requests:1,quotaState:'ready',quota:Quota,expiresInSeconds:number}
export type CommercialResult=Identity&{product:'current',receivedAt:number,validAt:number,temperatureC:number|null,feelsLikeC:number|null,humidityPct:number|null,windKmh:number|null,condition:typeof conditions[number]|null,attempted:1,quota:Quota}
const record=(v:unknown):v is Record<string,unknown>=>typeof v==='object'&&v!==null&&!Array.isArray(v)
const exact=(v:Record<string,unknown>,keys:string)=>Object.keys(v).length===keys.split(' ').length&&keys.split(' ').every(k=>Object.hasOwn(v,k))
const integer=(v:unknown,min:number,max:number):v is number=>typeof v==='number'&&Number.isSafeInteger(v)&&v>=min&&v<=max
const version=(v:unknown,min=0)=>integer(v,min,Number.MAX_SAFE_INTEGER)
const reading=(v:unknown,min:number,max:number)=>v===null||typeof v==='number'&&Number.isFinite(v)&&v>=min&&v<=max
const time=(v:unknown):v is number=>integer(v,946684800,4102444799)
function fail():never{throw 'app.unexpected'}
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
 const c=scope.credential,[latitude,longitude]=points[scope.city]
 if(c.provider!=='qweather'||!validWeatherHost(c.provider,c.host)||!version(c.revision,1)||!version(c.keyRevision,1)||!c.hasKey||c.cleanupPending||c.needsRevoke)return fail()
 if(!record(raw)||!exact(raw,'ticket provider city revision providerRevision credentialRevision keyRevision recipient latitude longitude products requests quotaState quota expiresInSeconds')||raw.provider!=='qweather'||raw.city!==scope.city||
 raw.revision!==scope.revision||raw.providerRevision!==scope.providerRevision||raw.credentialRevision!==c.revision||raw.keyRevision!==c.keyRevision||raw.recipient!=='https://'+c.host||raw.latitude!==latitude||raw.longitude!==longitude||
 !Array.isArray(raw.products)||raw.products.length!==1||raw.products[0]!=='current'||raw.requests!==1||raw.quotaState!=='ready'||!integer(raw.expiresInSeconds,1,120))return fail()
 const ticket=ticketOf(raw),quota=parseQuota(raw.quota)
 if(!ticket||!quotaHasRoom(quota))return fail()
 return {ticket,provider:'qweather',city:scope.city,revision:scope.revision,providerRevision:scope.providerRevision,credentialRevision:c.revision,keyRevision:c.keyRevision,recipient:'https://'+c.host,latitude,longitude,products:['current'],requests:1,quotaState:'ready',quota,expiresInSeconds:raw.expiresInSeconds}
}
export function parseCommercialResult(raw:unknown,p:CommercialPreview,nowMs:number):CommercialResult{
 if(!record(raw)||!exact(raw,'provider city revision providerRevision credentialRevision keyRevision product receivedAt validAt temperatureC feelsLikeC humidityPct windKmh condition attempted quota')||raw.provider!==p.provider||raw.city!==p.city||raw.revision!==p.revision||raw.providerRevision!==p.providerRevision||raw.credentialRevision!==p.credentialRevision||raw.keyRevision!==p.keyRevision||raw.product!=='current'||raw.attempted!==1||
 !time(raw.receivedAt)||!time(raw.validAt)||raw.receivedAt*1000>nowMs||raw.validAt>raw.receivedAt||raw.receivedAt-raw.validAt>=1800||!reading(raw.temperatureC,-150,150)||!reading(raw.feelsLikeC,-150,150)||!reading(raw.humidityPct,0,100)||!reading(raw.windKmh,0,720)||!(raw.condition===null||typeof raw.condition==='string'&&(conditions as readonly string[]).includes(raw.condition)))return fail()
 const quota=parseQuota(raw.quota)
 if(quota.used24h<1||quota.used31d<1)return fail()
 return {provider:p.provider,city:p.city,revision:p.revision,providerRevision:p.providerRevision,credentialRevision:p.credentialRevision,keyRevision:p.keyRevision,product:'current',receivedAt:raw.receivedAt,validAt:raw.validAt,temperatureC:raw.temperatureC as number|null,feelsLikeC:raw.feelsLikeC as number|null,humidityPct:raw.humidityPct as number|null,windKmh:raw.windKmh as number|null,condition:raw.condition as CommercialResult['condition'],attempted:1,quota}
}
