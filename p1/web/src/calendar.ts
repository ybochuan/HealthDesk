import {medications,type MedicationRecord,type MedicationEvent} from './medication.ts'
import {encounters,type EncounterRecord,type EncounterEvent} from './encounter.ts'
import {cases,type Case,type EpisodeEvent} from './episode.ts'
import {schedule,type RoutineDay,type RoutineEvent} from './routine.ts'
import {activities,parts,type ActivityRecord,type ActivityEvent} from './activity.ts'
import {dailyState,type Entry,type DailyChange,type Kind} from './model.ts'
import {currentResults,type LabRow,type Report} from './reports.ts'
import {sleeping,type SleepEvent,type SleepRecord} from './sleep.ts'
import {plans,type Plan,type FollowEvent} from './follow.ts'

export type Mode='month'|'week'|'day'
export type Category='all'|Kind|'labs'|'plans'|'sleep'|'activity'|'routine'|'episode'|'encounter'|'medication'|'reaction'
export type Source='all'|'manual'|'CSV'|'XLSX'|'PDF'|'plan'
export type CalendarData={entries:Entry[],changes:DailyChange[],reports:Report[],events:FollowEvent[],medications?:MedicationEvent[],encounters?:EncounterEvent[],episodes?:EpisodeEvent[],routines?:RoutineEvent[],activities?:ActivityEvent[],sleeps?:SleepEvent[]}
export type Item={key:string,source:Source,date:string}&(
 {type:'daily',entry:Entry}|
 {type:'lab',row:LabRow,id:string,index:number,name:string}|
 {type:'plan',plan:Plan}|
 {type:'sleep',record:SleepRecord}|
 {type:'medication'|'reaction',record:MedicationRecord}|
 {type:'encounter',record:EncounterRecord}|
 {type:'episode',course:Case}|
 {type:'routine',day:RoutineDay}|
 {type:'activity',record:ActivityRecord,minutes:number}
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
export function calendarIndex(data:CalendarData,category:Category,source:Source,visible:string[]=[],today='9999-12-31'){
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
 for(const record of activities(data.activities??[])){
  if(!record.voided)for(const part of parts(record.row))add({type:'activity',record,...part,key:record.id,source:'manual'},'activity')
 }
 for(const record of medications(data.medications??[])){
  if(!record.voided)add({type:record.row.kind,record,date:record.row.date,key:record.id,source:'manual'},record.row.kind)
 }
 for(const record of encounters(data.encounters??[])){
  if(!record.voided)add({type:'encounter',record,date:record.row.date,key:record.id,source:'manual'},'encounter')
 }
 for(const course of cases(data.episodes??[])){
  if(course.voided)continue
  const {start,end}=course.row
  const dates=visible.length?visible:[start,...course.points.filter(p=>!p.voided).map(p=>p.row.date),...(end?[end]:[])]
  for(const date of new Set(dates)){
   if(date>=start&&date<=(end??today))add({type:'episode',course,date,key:course.id,source:'manual'},'episode')
  }
 }
 if(data.routines?.length){
  const routine=schedule(data.routines,data.sleeps??[])
  for(const date of new Set([...visible,...routine.nights.keys()])){
   const day=routine.day(date)
   if(day.target)add({type:'routine',day,date,key:'routine-'+date,source:'manual'},'routine')
  }
 }
 for(const record of sleeping(data.sleeps??[])){
  if(!record.voided)add({type:'sleep',record,date:record.row.end.date,key:record.id,source:'manual'},'sleep')
 }
 for(const plan of plans(data.events,active)){
  add({type:'plan',plan,date:plan.due,key:plan.id,source:'plan'},'plans')
 }
 for(const items of index.values())items.sort((a,b)=>a.type==='daily'&&b.type==='daily'?a.entry.time.localeCompare(b.entry.time):0)
 return index
}
