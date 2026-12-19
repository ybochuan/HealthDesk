export type Moment={date:string,time:string,offset:number,zone:string}
export type Sleep={kind:'night'|'nap',start:Moment,end:Moment,note:string}
export type SleepChange={id:string,operation:string,expected:number,action:'create'|'correct'|'voidResult'|'reinstate',row:Sleep|null,reason:string}
export type SleepEvent={edit:SleepChange,at:string}
export type SleepRecord={id:string,row:Sleep,voided:boolean,history:SleepEvent[]}
export function sleeping(events:SleepEvent[]){
 const records=new Map<string,SleepRecord>()
 for(const event of events){
  const {edit}=event
  const prior=records.get(edit.id)
  const row=edit.row??prior?.row
  if(!row)continue
  records.set(edit.id,{id:edit.id,row,voided:edit.action==='voidResult',history:[...(prior?.history??[]),event]})
 }
 return [...records.values()].sort((a,b)=>b.row.end.date.localeCompare(a.row.end.date)||b.row.end.time.localeCompare(a.row.end.time))
}
export const minute=(m:Moment)=>Date.parse(m.date+'T'+m.time+':00Z')/60000-m.offset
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
