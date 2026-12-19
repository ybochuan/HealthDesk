import {sleeping,type SleepEvent,type SleepRecord} from './sleep.ts'

export type Target={bed:string,wake:string,window:number}
export type Plan={kind:'plan',weekday:Target|null,weekend:Target|null}
export type Rule=Plan|{kind:'select',record:string}
export type RoutineEvent={edit:{operation:string,expected:number,date:string,rule:Rule},at:string}
const clock=(s:string)=>Number(s.slice(0,2))*60+Number(s.slice(3))
const midnight=(date:string)=>Date.parse(date+'T00:00Z')
export function schedule(events:RoutineEvent[],sleeps:SleepEvent[]){
 const plans:{date:string,rule:Plan}[]=[]
 const picks=new Map<string,string>()
 for(const {edit:{date,rule}} of events){
  if(rule.kind==='plan')plans.push({date,rule})
  else picks.set(date,rule.record)
 }
 // Stable sort retains the last saved version for matching effective dates.
 plans.sort((a,b)=>a.date.localeCompare(b.date))
 const latest=[...plans].reverse()
 const nights=new Map<string,SleepRecord[]>()
 for(const item of sleeping(sleeps)){
  if(item.voided||item.row.kind!=='night')continue
  const d=item.row.end.date
  if(!nights.has(d))nights.set(d,[])
  nights.get(d)!.push(item)
 }
 function day(date:string){
  const dow=new Date(midnight(date)).getUTCDay()
  const group=dow===0||dow===6?'weekend':'weekday'
  const plan=latest.find(p=>p.date<=date)
  const target=plan?.rule[group]
  const options=nights.get(date)??[]
  const source=picks.has(date)?options.find(r=>r.id===picks.get(date)):options.length===1?options[0]:undefined
  let deviation:null|{bed:number,wake:number,inside:boolean}=null
  if(target&&source){
   const {start,end}=source.row
   const previous=clock(target.bed)>clock(target.wake)
   const bed=(midnight(start.date)-midnight(date))/60000+clock(start.time)-clock(target.bed)+(previous?1440:0)
   const wake=clock(end.time)-clock(target.wake)
   deviation={bed,wake,inside:Math.max(Math.abs(bed),Math.abs(wake))<=target.window}
  }
  const status=!target?'rtNoPlan':!options.length?'rtMissing':!source?'rtChoose':deviation?.inside?'rtInside':'rtOutside'
  return {date,group,plan,target,options,source,deviation,status}
 }
 function review(end:string){
  const days=Array.from({length:7},(_,i)=>day(new Date(midnight(end)-(6-i)*86400000).toISOString().slice(0,10)))
  const count=(status:string)=>days.filter(d=>d.status===status).length
  return {days,valid:days.filter(d=>d.deviation).length,inside:count('rtInside'),missing:count('rtMissing'),unplanned:count('rtNoPlan'),choose:count('rtChoose')}
 }
 return {day,review,plans,nights}
}
export type RoutineDay=ReturnType<ReturnType<typeof schedule>['day']>
