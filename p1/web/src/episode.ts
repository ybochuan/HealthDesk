export const levels=['unknown','mild','moderate','severe','gone'] as const
export type Course={kind:'course',name:string,source:'self'|'visit',start:string,end:string|null,note:string}
export type Symptom={kind:'symptom',parent:string,name:string,date:string,time:string,offset:number,zone:string,utc:string,level:typeof levels[number],note:string}
export type EpisodeChange={id:string,operation:string,expected:number,action:'create'|'correct'|'voidResult'|'reinstate',row:Course|Symptom|null,reason:string}
export type EpisodeEvent={edit:EpisodeChange,at:string}
type RecordOf<T>={id:string,row:T,voided:boolean,history:EpisodeEvent[]}
export type Point=RecordOf<Symptom>
export type Case=RecordOf<Course>&{points:Point[]}
export function cases(events:EpisodeEvent[]){
 const courses=new Map<string,Case>(),points=new Map<string,Point>()
 for(const event of events){
  const {id,row,action}=event.edit
  const old=courses.get(id)??points.get(id)
  const data=row??old?.row
  const history=old?.history??[]
  history.push(event)
  const base={id,history,voided:action==='voidResult'}
  if(data?.kind==='course')courses.set(id,{...base,row:data,points:[]})
  if(data?.kind==='symptom')points.set(id,{...base,row:data})
 }
 for(const item of points.values())courses.get(item.row.parent)?.points.push(item)
 // Keep the recorded local day, then order by the validated frozen instant (including repeated DST hours).
 for(const item of courses.values())item.points.sort((a,b)=>a.row.date.localeCompare(b.row.date)||Date.parse(a.row.utc)-Date.parse(b.row.utc)||a.id.localeCompare(b.id))
 return [...courses.values()].sort((a,b)=>b.row.start.localeCompare(a.row.start))
}
export function completedDays(row:Course,until:string){
 return row.end&&row.end<=until?1+(Date.parse(row.end)-Date.parse(row.start))/86400000:null
}
export function summary(records:Case[],until:string){
 const visible=records.filter(c=>!c.voided&&c.row.start<=until)
 const closed=visible.filter(c=>completedDays(c.row,until)!==null)
 return {open:visible.length-closed.length,closed:closed.length,total:visible.length}
}
export function status(row:Course,date:string){
 return row.end===date?'epEnd':row.start===date?'epStart':'epOngoing'
}


export function offsets(date:string,time:string){
 const stamp=Date.parse(date+'T'+time+':00Z')
 if(!Number.isFinite(stamp))return []
 const possible=new Set([-1,0,1].map(step=>-new Date(stamp+step*86400000).getTimezoneOffset()))
 return Array.from(possible).filter(offset=>-new Date(stamp-offset*60000).getTimezoneOffset()===offset)
}
