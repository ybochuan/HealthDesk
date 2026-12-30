import {activityWeek,parts,type ActivityRecord} from './activity.ts'
import {sleepWeek,type SleepRecord} from './sleep.ts'

const dayMs=86400000
const iso=(value:number|Date)=>new Date(value).toISOString().slice(0,10)
export const shiftDate=(date:string,days:number)=>iso(Date.parse(date+'T00:00:00Z')+days*dayMs)
export const weekdayColumn=(date:string)=>(new Date(date).getUTCDay()+6)%7+1
export type ActivityNavigation={day:string,month:string}
export const activityNavigation=(day:string):ActivityNavigation=>({day,month:day.slice(0,7)})

export function overviewPeriod(day:string,cutoff:string){
 const monday=shiftDate(day,1-weekdayColumn(day)),sunday=shiftDate(monday,6)
 return {monday,sunday,until:sunday<cutoff?sunday:cutoff,hasNext:sunday<cutoff,
  days:Array.from({length:7},(_,i)=>shiftDate(monday,i))}
}
export type ActivityDrilldown='activity'|'sleep'|'calendar'
export function activityDrilldownDate(page:ActivityDrilldown,view:ActivityNavigation,cutoff:string){
 // The calendar locates a day; the record pages use the last eligible date
 // so the other records in the selected week aren't cut off.
 return page==='calendar'?view.day:overviewPeriod(view.day,cutoff).until
}
export function chooseActivityDay(view:ActivityNavigation,day:string,cutoff:string){
 return day>cutoff?view:activityNavigation(day)
}
export function shiftActivityWeek(view:ActivityNavigation,step:-1|1,cutoff:string){
 if(step===1&&!overviewPeriod(view.day,cutoff).hasNext)return view
 const next=shiftDate(view.day,step*7)
 return activityNavigation(next>cutoff?cutoff:next)
}
function monthStart(month:string,step:number){
 const first=new Date(month+'-01T00:00:00Z')
 first.setUTCMonth(first.getUTCMonth()+step)
 return iso(first)
}
export function canAdvanceActivityMonth(view:ActivityNavigation,cutoff:string){
 return monthStart(view.month,1)<=cutoff
}
export function shiftActivityMonth(view:ActivityNavigation,step:-1|1,cutoff:string){
 const first=monthStart(view.month,step)
 return first>cutoff?view:{...view,month:first.slice(0,7)}
}
export function monthDays(month:string){
 const first=month+'-01',count=new Date(shiftDate(monthStart(month,1),-1)).getUTCDate()
 return Array.from({length:count},(_,i)=>shiftDate(first,i))
}

type DailyNumbers={minutes:number;steps:number|null;metres:number|null}
export function activityDailyNumbers(records:ActivityRecord[],cutoff:string){
 const days=new Map<string,DailyNumbers>()
 const ensure=(date:string)=>{
  if(!days.has(date))days.set(date,{minutes:0,steps:null,metres:null})
  return days.get(date)!
 }
 for(const {row,voided} of records){
  if(voided||row.start.date>cutoff)continue
  if(row.steps!==''){const start=ensure(row.start.date);start.steps=(start.steps??0)+Number(row.steps)}
  if(row.distance!==''){const start=ensure(row.start.date);start.metres=(start.metres??0)+Math.round(Number(row.distance)*1000)}
  for(const part of parts(row))if(part.date<=cutoff)ensure(part.date).minutes+=part.minutes
 }
 return days
}

export function activityOverviewWeek(records:ActivityRecord[],sleepRecords:SleepRecord[],day:string,cutoff:string){
 const period=overviewPeriod(day,cutoff)
 const activity=activityWeek(records,period.until)
 // Sleep belongs to the wake date, but is displayed on the same Mon–Sun strip as activity.
 const nights=sleepWeek(sleepRecords.filter(r=>r.row.end.date<=period.until),period.sunday)
 const night=nights.find(d=>d.date===day)
 const slept=nights.filter(d=>d.count)
 return {period,activity,nights,night,sleepTotal:slept.length?slept.reduce((sum,n)=>sum+n.night+n.nap,0):null}
}

/** Display only: unrecorded numbers have no unit; a recorded zero retains its unit. */
export function formatActivityOverviewValue(n:number|null|undefined,locale:string,unit=''){
 if(n==null)return '—'
 return n.toLocaleString(locale,{maximumFractionDigits:3})+(unit?(unit==='步'?'':' ')+unit:'')
}
