export const care=['brush','floss','rinse','otherCare'] as const
export const supplies=['open','replace'] as const
export const clinical=['profile','symptom','cleaning','checkup','treatment','review'] as const
export const kinds=[...care,...supplies,...clinical]
export type Kind=typeof kinds[number]
export type Row={kind:Kind,date:string,time:string,seconds:number|null,teeth:number[],product:string,detail:string,note:string,lot:string|null,visit:string|null,plan:string|null}
export type Action='create'|'edit'|'void'|'restore'
export type Change={action:Action,id:string,operation:string,expected:number,row:Row|null,reason:string}
export type Revision={change:Change,at:string}
export type Book={events:Revision[],lots:Record<string,string>,visits:Record<string,string>}
export type RecordItem={id:string,row:Row,history:Revision[],voided:boolean}
export type OralDay=Pick<Row,'date'|'time'|'kind'>&{id:string}
export const isCare=(k:Kind)=>care.some(v=>v===k)
export const isSupply=(k:Kind)=>supplies.some(v=>v===k)
export function arches(primary:boolean){
 const count=primary?5:8
 const side=(n:number,reverse:boolean)=>Array.from({length:count},(_,i)=>(n+(primary?4:0))*10+(reverse?count-i:i+1))
 return [[...side(1,true),...side(2,false)],[...side(4,true),...side(3,false)]]
}
export function project(events:Revision[]){
 const items=new Map<string,RecordItem>()
 for(const rev of events){
  const {id,row,action}=rev.change
  const old=items.get(id)
  if(row||old){
   const history=old?.history??[]
   history.push(rev)
   items.set(id,{id,history,row:row??old!.row,voided:action==='void'})
  }
 }
 return [...items.values()].reverse().sort((a,b)=>(b.row.date+b.row.time).localeCompare(a.row.date+a.row.time))
}
export function stats(items:RecordItem[],end:string,days:number){
 const start=Date.parse(end+'T00:00:00Z')-(days-1)*86400000
 const dates=Array.from({length:days},(_,i)=>new Date(start+i*86400000).toISOString().slice(0,10))
 const counts=new Map<string,number>()
 let brushes=0,floss=0,timed=0,seconds=0
 for(const {row:r,voided} of items){
  if(voided||r.date>end||r.date<dates[0])continue
  if(r.kind==='floss')floss++
  if(r.kind!=='brush')continue
  brushes++
  if(r.seconds!==null){timed++;seconds+=r.seconds}
  counts.set(r.date,(counts.get(r.date)??0)+1)
 }
 return {brushes,floss,timed,seconds,days:dates.map(date=>({date,count:counts.get(date)}))}
}
