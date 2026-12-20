import type {PendingAlert} from './model.ts'
import {localDate} from './model.ts'

export type ScheduleItem=PendingAlert & {source:string}
export type AgendaRow=ScheduleItem & {label:string,planDate?:string}
export type Period='today'|'agendaTomorrow'|'agendaWeek'
export const deadline=(item:PendingAlert)=>item.until??item.at
export const reminderTitles:Record<string,string>={bed:'bedPending',wake:'wakePending',medication:'dosePending',follow:'alertFollow'}

// Compare calendar dates rather than elapsed hours across a local clock change.
export function agendaDays(items:AgendaRow[],period:Period,now:number){
 const today=Date.parse(localDate(new Date(now)))
 const groups=new Map<string,AgendaRow[]>()
 for(const row of items){
  const time=deadline(row)
  if(time<=now)continue
  const day=localDate(new Date(time))
  const offset=(Date.parse(day)-today)/86400000
  if(period==='agendaWeek'?offset<0||offset>=7:offset!==(period==='today'?0:1))continue
  if(!groups.has(day))groups.set(day,[])
  groups.get(day)!.push(row)
 }
 return [...groups.entries()]
}

export function nextScheduled(items:AgendaRow[],kind:string,source:string){
 return items.find(row=>row.kind===kind&&
  (kind==='bed'||kind==='wake'?row.planDate:row.source)===source)
}

export function todayAgenda(items:AgendaRow[],now:number):AgendaRow[]{
 const rows=agendaDays(items,'today',now)[0]?.[1]??[]
 return [...rows].sort((a,b)=>deadline(a)-deadline(b)||a.key.localeCompare(b.key))
}
