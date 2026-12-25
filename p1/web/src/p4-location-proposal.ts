import {ticketOf} from './p4-weather-live.ts'
import {cities,type DeviceView} from './p4-settings.ts'
type City=NonNullable<DeviceView['city']>
export const statuses=['proposed','permissionDenied','unavailable','unsupportedVicinity','timeout'] as const
type Status=typeof statuses[number]
export type LocationPreview={ticket:string,revision:number}
export type LocationProposal={status:Status,city:City|null,revision:number}
function exact(v:unknown,keys:string):v is Record<string,unknown>{
 return typeof v==='object'&&v!==null&&!Array.isArray(v)&&Object.keys(v).length===keys.split(' ').length&&keys.split(' ').every(k=>Object.hasOwn(v,k))
}
function fail():never{throw 'app.unexpected'}
export function parseLocationPreview(v:unknown,revision:number):LocationPreview{
 if(!exact(v,'ticket revision')||v.revision!==revision)return fail()
 const ticket=ticketOf(v);if(!ticket)return fail()
 return {ticket,revision}
}
export function parseLocationProposal(v:unknown,revision:number):LocationProposal{
 if(!exact(v,'status city revision')||v.revision!==revision||typeof v.status!=='string'||!(statuses as readonly string[]).includes(v.status))return fail()
 if(v.status==='proposed'?typeof v.city!=='string'||!(cities as readonly string[]).includes(v.city):v.city!==null)return fail()
 return {status:v.status as Status,city:v.city as City|null,revision}
}
