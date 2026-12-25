import {parseAlerts} from './p4-alerts.ts'
import type {DeviceView} from './p4-settings.ts'

type City=NonNullable<DeviceView['city']>
type Reading=number|null
// Condition uses the Rust model's snake_case serialization.
export const conditions=['clear','partly_cloudy','overcast','fog','rain','snow','sleet','thunderstorm','blowing_dust'] as const
type Hour={at:number,temperatureC:Reading,condition:typeof conditions[number]|null}
type Day={at:number,minC:Reading,maxC:Reading,precipitationMm:Reading}
type Product<T>={receivedAt:number,expiresAt:number,data:T}
export type Forecast={
 alerts?:import('./p4-alerts').Feed,
 city:City,revision:number,source:'synthetic'|'open-meteo',issuedAt:null,
 current:Product<Hour & {humidityPct:Reading,windMS:Reading}>|null,
 hourly:Product<(Hour & {precipitationMm:Reading})[]>|null,daily:Product<Day[]>|null
}
// No production reader is registered. Times are epoch milliseconds.
export type ForecastReader=(city:City,revision:number)=>Promise<Forecast>
const hour=3600000, day=24*hour, offset=8*hour
const bounded=(n:Reading,min=-150,max=150)=>n===null||Number.isFinite(n)&&n>=min&&n<=max
const time=(n:number)=>Number.isSafeInteger(n)&&n>=946684800000&&n<4102444800000
const reading=(v:Hour)=>v&&time(v.at)&&bounded(v.temperatureC)&&(v.condition===null||conditions.includes(v.condition))
function valid(p:Product<unknown>,now:number,ttl:number){
 return time(p.receivedAt)&&time(p.expiresAt)&&p.receivedAt<=now&&p.expiresAt>p.receivedAt&&p.expiresAt-p.receivedAt<=ttl
}
function current(p:Forecast['current'],now:number){
 if(!p||!valid(p,now,hour/2))return null
 const v=p.data
 return reading(v)&&v.at===Math.floor(p.receivedAt/900000)*900000&&
  bounded(v.humidityPct,0,100)&&bounded(v.windMS,0,200)?p:null
}
function hourly(p:Forecast['hourly'],now:number){
 if(!p||!valid(p,now,hour)||!Array.isArray(p.data)||p.data.length!==24)return null
 const first=Math.floor(p.receivedAt/hour)*hour
 for(const [i,v] of p.data.entries()){
  if(!reading(v)||v.at!==first+i*hour||!bounded(v.precipitationMm,0,10000))return null
 }
 return p
}
function daily(p:Forecast['daily'],now:number){
 if(!p||!valid(p,now,6*hour)||!Array.isArray(p.data)||p.data.length!==7)return null
 const midnight=Math.floor((p.receivedAt+offset)/day)*day-offset
 for(const [i,v] of p.data.entries()){
  if(!v||v.at!==midnight+i*day||!bounded(v.minC)||!bounded(v.maxC)||!bounded(v.precipitationMm,0,10000)||
    (v.minC!==null&&v.maxC!==null&&v.minC>v.maxC))return null
 }
 return p
}
// Scope errors discard the whole response. A missing or invalid product never
// borrows values from an earlier edition or hides a valid sibling.
export function presentForecast(f:Forecast,city:City,revision:number,now:number,expected:Forecast['source']='synthetic'):Forecast|undefined{
 if(!f||f.source!==expected||(expected==='open-meteo'&&f.alerts!==undefined)||f.issuedAt!==null||f.city!==city||f.revision!==revision)return
 const c=current(f.current,now),h=hourly(f.hourly,now),d=daily(f.daily,now)
 if(!c&&!h&&!d&&!parseAlerts(f.alerts,now))return
 return {city,revision,source:f.source,issuedAt:null,current:c,hourly:h,daily:d}
}
export function checkForecast(f:Forecast,city:City,revision:number,now:number){
 const result=presentForecast(f,city,revision,now)
 return !!(result?.current&&result.hourly&&result.daily)
}
export function staleAt(f:Forecast){
 // Both reviewed cities use UTC+8. A daily series starting yesterday is no longer current.
 return {current:f.current?.expiresAt??Infinity,hourly:f.hourly?.expiresAt??Infinity,
  daily:f.daily?Math.min(f.daily.expiresAt,f.daily.data[1].at):Infinity}
}
