import {ticketOf} from './p4-weather-live.ts'
import type {Forecast} from './p4-forecast.ts'
type City=Forecast['city']
const points={shenzhen:[22.55,114.07],beijing:[39.91,116.40]} as const
const attribution='CAMS global atmospheric composition forecasts (Copernicus Atmosphere Monitoring Service), via Open-Meteo; city locations: GeoNames (rounded).'
const sourceDocs='https://open-meteo.com/en/docs/air-quality-api'
const termsUrl='https://open-meteo.com/en/terms'
type Credits={attribution:string,sourceDocs:string,termsUrl:string}
const basis='model_estimate',scale='US-AQI',pollenCoverage='unsupported_region'
type Scope={city:City,revision:number}
type Air={validAt:number,basis:typeof basis,scale:typeof scale,usAqi:number|null,pm25UgM3:number|null,pm10UgM3:number|null,grassPollenGrainsM3:null,pollenCoverage:typeof pollenCoverage}
export type AirPreview=Scope&Credits&{ticket:string,recipient:'https://air-quality-api.open-meteo.com',latitude:number,longitude:number,requests:1,paths:[string],basis:typeof basis,scale:typeof scale,pollenCoverage:typeof pollenCoverage}
export type AirPacket=Scope&Credits&{source:'open-meteo-air',issuedAt:null,receivedAt:number,expiresAt:number,air:Air}
function fail():never{throw 'app.unexpected'}
function record(v:unknown):v is Record<string,unknown>{return typeof v==='object'&&v!==null&&!Array.isArray(v)}
function exact(v:Record<string,unknown>,keys:string){return Object.keys(v).length===keys.split(' ').length&&keys.split(' ').every(x=>Object.hasOwn(v,x))}
function sameCredits(p:Record<string,unknown>){return p.attribution===attribution&&p.sourceDocs===sourceDocs&&p.termsUrl===termsUrl}
function convention(p:Record<string,unknown>){return p.basis===basis&&p.scale===scale&&p.pollenCoverage===pollenCoverage}
export function parseAirPreview(v:unknown,city:City,revision:number):AirPreview{
 const [lat,lon]=points[city]
 const path='/v1/air-quality?latitude='+lat.toFixed(2)+'&longitude='+lon.toFixed(2)+'&domains=cams_global&current=us_aqi,pm2_5,pm10,grass_pollen&timezone=Asia%2FShanghai&timeformat=unixtime'
 if(!record(v)||!exact(v,'ticket city revision recipient latitude longitude requests paths basis scale attribution sourceDocs termsUrl pollenCoverage')||!ticketOf(v)||v.city!==city||v.revision!==revision||
 v.recipient!=='https://air-quality-api.open-meteo.com'||v.latitude!==lat||v.longitude!==lon||v.requests!==1||!Array.isArray(v.paths)||v.paths.length!==1||v.paths[0]!==path||!convention(v)||!sameCredits(v))return fail()
 return {...v,paths:[...v.paths]} as AirPreview
}
const time=(v:unknown):v is number=>typeof v==='number'&&Number.isSafeInteger(v)&&v>=946684800&&v<4102444800
const reading=(v:unknown,max:number)=>v===null||typeof v==='number'&&Number.isFinite(v)&&v>=0&&v<=max
// Native epoch seconds; neither receipt nor validity time is the source issuance time.
export function presentAir(v:unknown,city:City,revision:number,nowMs:number):AirPacket{
 if(!record(v)||!exact(v,'source issuedAt city revision receivedAt expiresAt air attribution sourceDocs termsUrl')||v.source!=='open-meteo-air'||v.issuedAt!==null||v.city!==city||v.revision!==revision||!sameCredits(v)||
 !time(v.receivedAt)||!time(v.expiresAt)||v.receivedAt*1000>nowMs)return fail()
 const a=v.air
 if(!record(a)||!exact(a,'validAt basis scale usAqi pm25UgM3 pm10UgM3 grassPollenGrainsM3 pollenCoverage')||!convention(a)||!time(a.validAt)||a.validAt!==Math.floor(v.receivedAt/3600)*3600||v.expiresAt!==a.validAt+3600||
 !reading(a.usAqi,10000)||!reading(a.pm25UgM3,1e6)||!reading(a.pm10UgM3,1e6)||a.grassPollenGrainsM3!==null)return fail()
 return {...v,air:{...a}} as unknown as AirPacket
}
