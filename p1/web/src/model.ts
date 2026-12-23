export const kinds=['bp','pulse','weight','glucose','temp'] as const
export type Kind=typeof kinds[number]
export const units:Record<Kind,string>={bp:'mmHg',pulse:'bpm',weight:'kg',glucose:'mmol/L',temp:'°C'}
export type Entry={id:string,kind:Kind,date:string,time:string,values:string[],context:string,note:string,offset:number,zone:string,source?:string,batch?:string}
export type GroupAction={kind:'undo',batch:string}|{kind:'merge'|'split',primary:string,version:number,secondary:string,expected:number}
export type DailyGroup={operation:string,reason:string,action:GroupAction}
export type DailyChange={at:string,group?:DailyGroup,edit:{operation:string,expected:number,action:'correct'|'voidResult'|'reinstate',reason:string,row:Entry}}
export type Session={member?:Member,medications:import('./medication').MedicationEvent[],encounters:import('./encounter').EncounterEvent[],episodes:import('./episode').EpisodeEvent[],routines:import('./routine').RoutineEvent[],activities:import('./activity').ActivityEvent[],sleeps:import('./sleep').SleepEvent[],follows:import('./follow').FollowEvent[],profile:string,token:string,entries:Entry[],changes:DailyChange[],reports:import('./reports').Report[]}
export function dailyState(originals:Entry[],changes:DailyChange[]){
 const latest=new Map(changes.map(c=>[c.edit.row.id,c.edit]))
 const active:Entry[]=[],removed:Entry[]=[]
 for(const row of originals){
  const edit=latest.get(row.id)
  const list=edit?.action==='voidResult'?removed:active
  list.push(edit?.row??row)
 }
 return {active,removed}
}
export type MemberRole='selfRole'|'parent'|'partner'|'child'|'otherRole'|'relative'|'unspecified'
export type CreationOrigin='registration'|'manual'|'legacy'|'oldBackup'|'restore'
export type Member={id:string,name:string,role:MemberRole,label:string,creationOrigin:CreationOrigin,profileAvailable:boolean,state:'active'|'archived',revision:number}
export type Family={token:string,accountId:string,selfMemberId:string,username:string,members:Member[],backups:string[],restoreCleanupPending:boolean}
export type DoseRule={id:string,name:string,time:string,start:string,end:string,enabled:boolean}
export type AlertSettings={inAppOnly:boolean,version:number,enabled:boolean,desktop:boolean,locked:boolean,follow:boolean,medication:boolean,routine:boolean,routineMode:'both'|'bed'|'wake',preview:boolean,clock:string,rules:DoseRule[],marks:Record<string,unknown>}
export type PendingAlert={until?:number|null,key:string,at:number,kind:string,bannerFailed?:boolean,snoozeBlocked?:boolean}
export const localDate=(d:Date)=>[d.getFullYear(),String(d.getMonth()+1).padStart(2,'0'),String(d.getDate()).padStart(2,'0')].join('-')
export const contexts=(kind:Kind)=>kind==='bp'?['unknown','left','right']:kind==='glucose'?['fasting','after','unknown']:['']
export const validNumber=(x:string)=>/^\d{1,6}(\.\d{1,4})?$/.test(x)
export type Point={date:string,records:Entry[]}
// Keep calendar dates as entered. Within one day, a repeated hour needs its UTC offset.
export function newestReading(a:Entry,b:Entry){
 if(a.date!==b.date)return b.date.localeCompare(a.date)
 if(a.offset===b.offset||!Number.isFinite(a.offset)||!Number.isFinite(b.offset))return b.time.localeCompare(a.time)
 const minute=(e:Entry)=>Number(e.time.slice(0,2))*60+Number(e.time.slice(3,5))-e.offset
 return minute(b)-minute(a)
}
// Keep all same-day readings. Most recent measurement wins the point, never the average.
export function daily(entries:Entry[],kind:Kind,context:string,end:string,days:number):Point[]{
 const t=Date.parse(end+'T00:00:00Z')
 const dates=Array.from({length:days},(_,i)=>new Date(t-(days-1-i)*86400000).toISOString().slice(0,10))
 const table=new Map(dates.map(date=>[date,[] as Entry[]]))
 for(const r of entries)if(r.kind===kind&&r.context===context)table.get(r.date)?.push(r)
 return dates.map(date=>({date,records:table.get(date)!.sort(newestReading)}))
}
export function latest(rows:Point[]){return rows.filter(p=>p.records.length).at(-1)?.records[0]}
export const offsetFor=(date:string,time:string)=>{
 const d=new Date(date+'T'+time+':00')
 if(isNaN(+d)||localDate(d)!==date||d.toTimeString().slice(0,5)!==time)throw Error('input.invalid')
 return -d.getTimezoneOffset()
}
