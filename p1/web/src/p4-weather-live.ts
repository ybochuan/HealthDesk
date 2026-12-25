import type {Forecast} from './p4-forecast.ts'

const origin='https://api.open-meteo.com',points={shenzhen:[22.55,114.07],beijing:[39.91,116.40]} as const
const fields=[
 'current=temperature_2m,relative_humidity_2m,wind_speed_10m,weather_code&temperature_unit=celsius&wind_speed_unit=ms',
 'hourly=temperature_2m,precipitation,weather_code&forecast_hours=24&temperature_unit=celsius&precipitation_unit=mm',
 'daily=temperature_2m_min,temperature_2m_max,precipitation_sum&forecast_days=7&temperature_unit=celsius&precipitation_unit=mm'
] as const
export type Preview={ticket:string,city:Forecast['city'],revision:number,recipient:string,latitude:number,longitude:number,requests:3,paths:string[]}
export function ticketOf(v:unknown):string|null {
 const t=v&&typeof v==='object'&&'ticket' in v?v.ticket:null
 return typeof t==='string'&&/^[a-f0-9]{32}$/.test(t)&&!/^0+$/.test(t)?t:null
}
// Check, never construct or forward an HTTP request. Native only accepts its own single-use ticket.
export function matchPreview(v:unknown,city:Forecast['city'],revision:number):Preview{
 const p=v as Preview
 const [lat,lon]=points[city],prefix='/v1/forecast?latitude='+lat.toFixed(2)+'&longitude='+lon.toFixed(2)+'&timezone=Asia%2FShanghai&timeformat=unixtime&'
 if(!ticketOf(p)||p.city!==city||p.revision!==revision||p.recipient!==origin||p.latitude!==lat||p.longitude!==lon||p.requests!==3||!Array.isArray(p.paths)||p.paths.length!==3||!fields.every((f,i)=>p.paths[i]===prefix+f))throw 'app.unexpected'
 return {ticket:p.ticket,city,revision,recipient:origin,latitude:lat,longitude:lon,requests:3,paths:[...p.paths]}
}
