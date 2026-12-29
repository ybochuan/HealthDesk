import {offsetFor} from './model.ts'
import {offsets} from './episode.ts'
export type Moment={date:string,time:string,offset:number,zone:string}
export type Sleep={kind:'night'|'nap',start:Moment,end:Moment,note:string}
export type SleepChange={id:string,operation:string,expected:number,action:'create'|'correct'|'voidResult'|'reinstate',row:Sleep|null,reason:string}
export type SleepSource={file:string,index:number,device:string,algorithm:string,id:string,kind:Sleep['kind'],start:string,end:string,start_zone:string,end_zone:string}
export type SleepEvent={edit:Omit<SleepChange,'action'>&{action:SleepChange['action']|'sleepImport'|'sleepLink'|'sleepSelect'|'sleepUndo'},at:string,source?:SleepSource}
export type SleepRecord={id:string,row:Sleep,voided:boolean,history:SleepEvent[],primary?:SleepEvent}
export function sleeping(events:SleepEvent[]){
 const records=new Map<string,SleepRecord>()
 const before=new Map<string,SleepEvent|undefined>()
 for(const event of events){
  const {edit}=event
  const prior=records.get(edit.id)
  if(edit.action==='sleepUndo'&&!edit.row){records.delete(edit.id);continue}
  const key=edit.id+':'+edit.reason
  if(event.source&&!before.has(key))before.set(key,prior?.primary)
  let primary=prior?.primary
  if(edit.action==='sleepUndo')primary=before.get(key)
  else if(edit.action==='sleepSelect')primary=prior?.history.find(e=>e.edit.operation===edit.reason)
  else if(edit.row&&edit.action!=='sleepLink')primary=event
  const row=primary?.edit.row
  if(!row)continue
  const history=prior?.history??[]
  history.push(event)
  records.set(edit.id,{id:edit.id,row,primary,voided:edit.action==='voidResult',history})
 }
 return [...records.values()].sort(newestEnd)
}
export function sleepSources(record:SleepRecord){
 const removed=new Set(record.history.filter(e=>e.edit.action==='sleepUndo').map(e=>e.edit.reason))
 const manual=[...record.history].reverse().find(e=>e.edit.action==='create'||e.edit.action==='correct')
 return record.history.filter(e=>e===manual||e.source&&!removed.has(e.edit.reason))
}
export function sleepBatches(events:SleepEvent[]){
 const batches=new Map<string,SleepEvent[]>()
 for(const event of events){
  const batch=event.edit.reason
  if(event.edit.action==='sleepUndo')batches.delete(batch)
  if(!event.source)continue
  if(!batches.has(batch))batches.set(batch,[])
  batches.get(batch)!.push(event)
 }
 return [...batches].reverse().map(([batch,items])=>{
  const targets=new Set(items.map(e=>e.edit.id))
  const conflicts=events.slice(events.indexOf(items[0])).filter(({edit})=>targets.has(edit.id)&&
   (['correct','voidResult','reinstate'].includes(edit.action)||
   (edit.action==='sleepLink'&&batch!==edit.reason&&batches.has(edit.reason))))
  return {batch,items,conflicts}
 })
}
export const minute=(m:Moment)=>Date.parse(m.date+'T'+m.time+':00Z')/60000-m.offset
// Preserve the recorded calendar day; within it, distinguish repeated local times by their frozen offsets.
export function newestEnd(a:{id:string,row:{end:Moment}},b:{id:string,row:{end:Moment}}){
 return b.row.end.date.localeCompare(a.row.end.date)||minute(b.row.end)-minute(a.row.end)||a.id.localeCompare(b.id)
}
export const duration=(row:Pick<Sleep,'start'|'end'>)=>minute(row.end)-minute(row.start)
export function sleepWeek(records:SleepRecord[],cutoff:string){
 const days=new Map<string,{night:number,nap:number,count:number}>()
 const end=new Date(cutoff+'T00:00:00Z')
 for(let i=6;i>=0;i--){
  const date=new Date(+end-i*86400000).toISOString().slice(0,10)
  days.set(date,{night:0,nap:0,count:0})
 }
 for(const record of records){
  const day=days.get(record.row.end.date)
  if(record.voided||!day)continue
  day[record.row.kind]+=duration(record.row)
  day.count++
 }
 return [...days].map(([date,values])=>({date,...values}))
}

// Manual edits preserve untouched historical endpoints; folds need explicit offsets.
export function manualMomentChoices(date:string,time:string,old?:Moment):number[]{
 const unchanged=old!==undefined&&old.date===date&&old.time===time
 const zone=Intl.DateTimeFormat().resolvedOptions().timeZone||'local'
 if(unchanged&&old.zone!==zone)return []
 try{offsetFor(date,time);return offsets(date,time)}catch{return []}
}
export function manualSleepMoment(date:string,time:string,old:Moment|undefined,chosen:number|null):Moment{
 const unchanged=old!==undefined&&old.date===date&&old.time===time
 if(unchanged&&(chosen===null||chosen===old.offset))return old
 const choices=manualMomentChoices(date,time,old)
 const offset=unchanged?chosen:choices.length===1?choices[0]:chosen
 if(offset===null||!choices.includes(offset))throw Error('sleepTime')
 return {date,time,offset,zone:Intl.DateTimeFormat().resolvedOptions().timeZone||'local'}
}
