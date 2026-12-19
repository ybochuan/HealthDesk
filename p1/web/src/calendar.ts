import {dailyState,type Entry,type DailyChange,type Kind} from './model.ts'
import {currentResults,type LabRow,type Report} from './reports.ts'
import {plans,type Plan,type FollowEvent} from './follow.ts'

export type Mode='month'|'week'|'day'
export type Category='all'|Kind|'labs'|'plans'
export type Source='all'|'manual'|'CSV'|'XLSX'|'PDF'|'plan'
export type CalendarData={entries:Entry[],changes:DailyChange[],reports:Report[],events:FollowEvent[]}
export type Item={key:string,source:Source,date:string}&(
 {type:'daily',entry:Entry}|
 {type:'lab',row:LabRow,id:string,index:number,name:string}|
 {type:'plan',plan:Plan}
)
// UTC is only used for date arithmetic. Event dates remain the recorded local dates.
const iso=(d:Date)=>d.toISOString().slice(0,10)
export function shift(date:string,mode:Mode,step:number){
 const d=new Date(date+'T00:00:00Z')
 if(mode==='month'){
  const n=d.getUTCDate()
  d.setUTCMonth(d.getUTCMonth()+step+1,0)
  d.setUTCDate(Math.min(n,d.getUTCDate()))
 }else d.setUTCDate(d.getUTCDate()+step*(mode==='week'?7:1))
 return iso(d)
}
export function dates(date:string,mode:Mode){
 if(mode==='day')return [date]
 const first=mode==='month'?date.slice(0,7)+'-01':date
 const offset=(new Date(first+'T00:00:00Z').getUTCDay()+6)%7
 const days=(Date.parse(shift(first,'month',1))-Date.parse(first))/86400000
 const length=mode==='week'?7:Math.ceil((days+offset)/7)*7
 return Array.from({length},(_,i)=>shift(first,'day',i-offset))
}
export function calendarIndex(data:CalendarData,category:Category,source:Source){
 const index=new Map<string,Item[]>()
 const active=new Set<string>()
 function add(item:Item,kind:Category){
  if((category!=='all'&&category!==kind)||(source!=='all'&&source!==item.source))return
  if(!index.has(item.date))index.set(item.date,[])
  index.get(item.date)!.push(item)
 }
 const versions=new Map(data.changes.map(({edit})=>[edit.row.id,edit.expected+1]))
 for(const entry of dailyState(data.entries,data.changes).active){
  const key=entry.id+'@'+(versions.get(entry.id)||1)
  active.add(key)
  const origin=entry.source?.startsWith('CSV · ')?'CSV':entry.source?.startsWith('XLSX · ')?'XLSX':'manual'
  add({key,date:entry.date,type:'daily',entry,source:origin},entry.kind)
 }
 for(const r of data.reports)for(const {row,index:i,version,skip,voided} of currentResults(r)){
  if(skip||voided)continue
  const key=r.id+':'+i+'@'+version
  active.add(key)
  add({key,type:'lab',date:row.date,row,source:'PDF',id:r.id,index:i,name:r.name},'labs')
 }
 for(const plan of plans(data.events,active)){
  add({type:'plan',plan,date:plan.due,key:plan.id,source:'plan'},'plans')
 }
 for(const items of index.values())items.sort((a,b)=>a.type==='daily'&&b.type==='daily'?a.entry.time.localeCompare(b.entry.time):0)
 return index
}
