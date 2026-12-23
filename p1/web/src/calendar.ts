import type {MealDay} from './meals.ts'
import type {OralDay} from './oral.ts'
import type {LifeDay} from './lifestyle.ts'
import {medications,type MedicationRecord,type MedicationEvent} from './medication.ts'
import {encounters,type EncounterRecord,type EncounterEvent} from './encounter.ts'
import {cases,type Case,type EpisodeEvent} from './episode.ts'
import {schedule,type RoutineDay,type RoutineEvent} from './routine.ts'
import {activities,parts,type ActivityRecord,type ActivityEvent} from './activity.ts'
import {dailyState,newestReading,localDate,type Entry,type DailyChange,type Kind} from './model.ts'
import {currentResults,type LabRow,type Report} from './reports.ts'
import {sleeping,type SleepEvent,type SleepRecord} from './sleep.ts'
import {plans,type Plan,type FollowEvent} from './follow.ts'
import {deadline,type AgendaRow} from './agenda.ts'

export type Mode='month'|'week'|'day'
export type Category='meals'|'oralHealth'|'lifestyle'|'all'|Kind|'labs'|'plans'|'sleep'|'activity'|'routine'|'episode'|'encounter'|'medication'|'reaction'
export type Source='all'|'manual'|'CSV'|'XLSX'|'TCX'|'PDF'|'plan'|'reminder'
export type CalendarData={meals?:MealDay[],oral?:OralDay[],life?:LifeDay[],scheduled?:AgendaRow[],entries:Entry[],changes:DailyChange[],reports:Report[],events:FollowEvent[],medications?:MedicationEvent[],encounters?:EncounterEvent[],episodes?:EpisodeEvent[],routines?:RoutineEvent[],activities?:ActivityEvent[],sleeps?:SleepEvent[]}
export type Item={key:string,source:Source,date:string}&(
 {type:'daily',entry:Entry}|
 {type:'lab',row:LabRow,id:string,index:number,name:string}|
 {type:'plan',plan:Plan,reminder?:AgendaRow}|
 {type:'reminder',reminder:AgendaRow}|
 {type:'sleep',record:SleepRecord}|
 {type:'medication'|'reaction',record:MedicationRecord}|
 {type:'encounter',record:EncounterRecord}|
 {type:'episode',course:Case}|
 {type:'meals',meal:MealDay}|
 {type:'oralHealth',oral:OralDay}|
 {type:'lifestyle',life:LifeDay}|
 {type:'routine',day:RoutineDay}|
 {type:'activity',record:ActivityRecord,minutes:number}
)
export const scheduledRow=(item:Item)=>item.type==='plan'||item.type==='reminder'?item.reminder:undefined
export function isPlanned(item:Item,today:string){
 return item.type==='reminder'||(item.type==='plan'&&item.plan.state==='open')||
  (item.type==='routine'&&!item.day.source&&item.date>=today)
}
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
  if(category!=='all'&&category!==kind)return
  if(source==='reminder'?!scheduledRow(item):source!=='all'&&source!==item.source)return
  if(!index.has(item.date))index.set(item.date,[])
  index.get(item.date)!.push(item)
 }
 for(const meal of data.meals??[])add({type:'meals',meal,key:'meal-'+meal.id,date:meal.date,source:'manual'},'meals')
 for(const oral of data.oral??[])add({type:'oralHealth',oral,key:'oral-'+oral.id,date:oral.date,source:'manual'},'oralHealth')
 for(const life of data.life??[])add({type:'lifestyle',life,key:'life-'+life.id+'-'+life.date,date:life.date,source:life.source},'lifestyle')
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
  if(!record.voided)for(const part of parts(record.row))add({type:'activity',record,...part,key:record.id,source:record.primary?.tcx?'TCX':'manual'},'activity')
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
  if(!record.voided)add({type:'sleep',record,date:record.row.end.date,key:record.id,source:record.primary?.source?'CSV':'manual'},'sleep')
 }
 // Joined follow-ups keep their plan identity even under the reminder filter.
 const followTimes=new Map<string,AgendaRow>()
 for(const reminder of data.scheduled??[]){
  const date=localDate(new Date(deadline(reminder)))
  if(reminder.kind==='follow'){
   followTimes.set(reminder.source,reminder)
   continue
  }
  add({type:'reminder',date,reminder,key:'reminder-'+reminder.key,source:'reminder'},reminder.kind==='medication'?'medication':'routine')
 }
 for(const plan of plans(data.events,active)){
  const row=followTimes.get(plan.id)
  const reminder=row&&plan.state==='open'&&localDate(new Date(deadline(row)))===plan.due?row:undefined
  add({type:'plan',plan,reminder,date:plan.due,key:plan.id,source:'plan'},'plans')
 }
 for(const items of index.values())items.sort((a,b)=>{
  const left=scheduledRow(a),right=scheduledRow(b)
  if(left&&right)return deadline(left)-deadline(right)
  if(left||right)return left?-1:1
  if(isPlanned(a,today)!==isPlanned(b,today))return isPlanned(a,today)?-1:1
  return a.type==='daily'&&b.type==='daily'?newestReading(b.entry,a.entry):0
 })
 return index
}
