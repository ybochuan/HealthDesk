import type {DeviceView} from './p4-settings.ts'

type City=NonNullable<DeviceView['city']>
type Reading=number|null
export const conditions=['Clear','PartlyCloudy','Overcast','Fog','Rain','Snow','Sleet','Thunderstorm','BlowingDust'] as const
type Hour={at:number,temperatureC:Reading,condition:typeof conditions[number]|null}
type Day={at:number,minC:Reading,maxC:Reading,precipitationMm:Reading}
type Product<T>={receivedAt:number,expiresAt:number,data:T}
export type Forecast={
 city:City,revision:number,source:'synthetic',issuedAt:null,
 current:Product<Hour & {humidityPct:Reading,windMS:Reading}>,
 hourly:Product<Hour[]>,daily:Product<Day[]>
}
// View-only adapter. No production reader is registered. Times are epoch milliseconds.
export type ForecastReader=(city:City,revision:number)=>Promise<Forecast>
const hour=3600000, day=24*hour, offset=8*hour
const bounded=(n:Reading,min=-150,max=150)=>n===null||Number.isFinite(n)&&n>=min&&n<=max
const time=(n:number)=>Number.isSafeInteger(n)&&n>0&&n<8.64e15
const reading=(v:Hour)=>time(v.at)&&bounded(v.temperatureC)&&(v.condition===null||conditions.includes(v.condition))
function valid(p:Product<unknown>,now:number,ttl:number){
 return time(p.receivedAt)&&time(p.expiresAt)&&p.receivedAt<=now&&p.expiresAt>p.receivedAt&&p.expiresAt-p.receivedAt<=ttl
}
export function checkForecast(f:Forecast,city:City,revision:number,now:number){
 const {current:c,hourly:h,daily:d}=f
 if(f.source!=='synthetic'||f.issuedAt!==null||f.city!==city||f.revision!==revision||
    !valid(c,now,hour/2)||!valid(h,now,hour)||!valid(d,now,6*hour)||
    !reading(c.data)||Math.abs(c.data.at-c.receivedAt)>hour||
    !bounded(c.data.humidityPct,0,100)||!bounded(c.data.windMS,0,200)||
    !Array.isArray(h.data)||h.data.length!==24||!Array.isArray(d.data)||d.data.length!==7)return false
 const first=h.data[0].at,midnight=Math.floor((d.receivedAt+offset)/day)*day-offset
 if(first%hour!==0||Math.abs(first-h.receivedAt)>=hour)return false
 for(const [i,v] of h.data.entries())if(!reading(v)||v.at!==first+i*hour)return false
 for(const [i,v] of d.data.entries()){
  if(v.at!==midnight+i*day||!bounded(v.minC)||!bounded(v.maxC)||!bounded(v.precipitationMm,0,10000)||
    (v.minC!==null&&v.maxC!==null&&v.minC>v.maxC))return false
 }
 return true
}
export function staleAt(f:Forecast){
 // Both reviewed cities use UTC+8. A daily series starting yesterday is no longer current.
 return {current:f.current.expiresAt,hourly:f.hourly.expiresAt,daily:Math.min(f.daily.expiresAt,f.daily.data[1].at)}
}
