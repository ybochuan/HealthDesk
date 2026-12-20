import {minute,type Moment} from './sleep.ts'
export const sports=['walk','run','cycle','swim','strength','other'] as const
export const levels=['unknown','light','moderate','vigorous'] as const
export type Activity={kind:typeof sports[number],intensity:typeof levels[number],distance:string,steps:string,midnights:number[],start:Moment,end:Moment,note:string}
export type ActivityChange={id:string,operation:string,expected:number,action:'create'|'correct'|'voidResult'|'reinstate',row:Activity|null,reason:string}
export type TcxSource={hash:string,file:string,index:number,device:string,id:string,sport:string,laps:import('./tcx.ts').Lap[]}
export type ActivityEvent={edit:Omit<ActivityChange,'action'> & {action:ActivityChange['action']|'tcxImport'|'tcxAttach'|'tcxSelect'|'tcxUndo'},at:string,tcx?:TcxSource}
export type ActivityRecord={id:string,row:Activity,voided:boolean,history:ActivityEvent[],primary?:ActivityEvent}
export function activities(events:ActivityEvent[]){
 const records=new Map<string,ActivityRecord>()
 const before=new Map<string,ActivityEvent|undefined>()
 for(const event of events){
  const {edit}=event
  const prior=records.get(edit.id)
  if(edit.action==='tcxUndo'&&!edit.row){records.delete(edit.id);continue}
  const key=edit.id+':'+edit.reason
  if(event.tcx&&!before.has(key))before.set(key,prior?.primary)
  let primary=prior?.primary
  if(edit.action==='tcxUndo')primary=before.get(key)
  else if(edit.action==='tcxSelect')primary=prior?.history.find(e=>e.edit.operation===edit.reason)
  else if(edit.row&&edit.action!=='tcxAttach')primary=event
  const row=primary?.edit.row
  if(!row)continue
  const history=prior?.history??[]
  history.push(event)
  records.set(edit.id,{id:edit.id,row,primary,voided:edit.action==='voidResult',history})
 }
 return [...records.values()].sort((a,b)=>b.row.end.date.localeCompare(a.row.end.date)||b.row.end.time.localeCompare(a.row.end.time))
}

export function sources(record:ActivityRecord){
 const removed=new Set(record.history.filter(e=>e.edit.action==='tcxUndo').map(e=>e.edit.reason))
 const manual=[...record.history].reverse().find(e=>e.edit.action==='create'||e.edit.action==='correct')
 return record.history.filter(e=>e===manual||e.tcx&&!removed.has(e.edit.reason))
}

export function importBatches(events:ActivityEvent[]){
 const batches=new Map<string,ActivityEvent[]>()
 for(const event of events){
  const batch=event.edit.reason
  if(event.edit.action==='tcxUndo')batches.delete(batch)
  if(!event.tcx)continue
  if(!batches.has(batch))batches.set(batch,[])
  batches.get(batch)!.push(event)
 }
 return [...batches].reverse().map(([batch,items])=>{
  const targets=new Set(items.map(e=>e.edit.id))
  const conflicts=events.slice(events.indexOf(items[0])).filter(({edit})=>targets.has(edit.id)&&
   (['correct','voidResult','reinstate'].includes(edit.action)||
   (['tcxAttach','tcxImport'].includes(edit.action)&&batch!==edit.reason&&batches.has(edit.reason))))
  return {batch,items,conflicts}
 })
}

const midnight=(date:string)=>Date.parse(date+'T00:00Z')
const iso=(ms:number)=>new Date(ms).toISOString().slice(0,10)
const day=86400000

// Freeze local midnight offsets when saving so travel cannot regroup historical minutes.
export function boundaries(start:string,end:string,offset:(date:string,time:string)=>number){
 const cuts:number[]=[]
 if(end<start)throw Error('activityTime')
 for(let ms=midnight(start)+day;ms<=midnight(end);ms+=day)cuts.push(offset(iso(ms),'00:00'))
 return cuts
}
export function parts(row:Activity){
 const start=midnight(row.start.date)
 const result:{date:string,minutes:number}[]=[]
 let prior=minute(row.start)
 for(let i=0;i<=row.midnights.length;i++){
  const date=start+i*day
  const cut=i===row.midnights.length?minute(row.end):(date+day)/60000-row.midnights[i]
  if(cut>prior)result.push({date:iso(date),minutes:cut-prior})
  prior=cut
 }
 return result
}

export function activityWeek(records:ActivityRecord[],cutoff:string){
 const end=midnight(cutoff)
 const monday=end-((new Date(end).getUTCDay()+6)%7)*day
 const days=Array.from({length:7},(_,i)=>({date:iso(monday+i*day),minutes:0}))
 let total=0,count=0,metres:number|null=null,steps:number|null=null
 for(const {row,voided} of records){
  if(voided||row.end.date<days[0].date||row.start.date>cutoff)continue
  if(row.start.date>=days[0].date){
   count++
   if(row.distance!=='')metres=(metres??0)+Math.round(Number(row.distance)*1000)
   if(row.steps!=='')steps=(steps??0)+Number(row.steps)
  }
  for(const part of parts(row)){
   const d=days.find(d=>d.date===part.date)
   if(d&&part.date<=cutoff){d.minutes+=part.minutes;total+=part.minutes}
  }
 }
 return {days,total,count,km:metres===null?null:metres/1000,steps}
}
