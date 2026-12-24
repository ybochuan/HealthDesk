import {kinds} from './model.ts'
import type {Category,Fact} from './visit.ts'

export const localCategories=['meals','lifestyle','oralHealth'] as const
export type LocalCategory=typeof localCategories[number]
export type Dimension=Category|LocalCategory
export type TimelineRow=Pick<Fact,'id'|'date'|'time'|'metric'|'value'|'unit'|'zone'|'context'|'source'|'links'|'offset'>&{category:Dimension}
export function localOnly(k:Dimension):k is LocalCategory{
 return k==='meals'||k==='lifestyle'||k==='oralHealth'
}
export function visitCategories(selected:Dimension[]){
 return selected.filter((k):k is Category=>!localOnly(k))
}
export const dimensions:Dimension[]=[...kinds,'labs','sleep','activity','routine','medication','reaction','encounter','episode',...localCategories]
export type ReviewRange={from:string,to:string,categories:Category[]}
export type Question='all'|'latest'|'together'|'gaps'
export function daysInRange(from:string,to:string){
 const valid=(s:string)=>/^[1-9]\d{3}-\d\d-\d\d$/.test(s)&&Number.isFinite(Date.parse(s))&&new Date(s).toISOString().slice(0,10)===s
 if(!valid(from)||!valid(to)||from>to)return 0
 return 1+(Date.parse(to)-Date.parse(from))/86400000
}
export function startDate(to:string,days:number){
 if(!daysInRange(to,to))return ''
 return new Date(Date.parse(to)-(days-1)*86400000).toISOString().slice(0,10)
}

export type Cycle='range'|'month'|'quarter'|'year'
export type Span=Pick<ReviewRange,'from'|'to'>

// Calendar cycles end before the cycle containing the selected cutoff.
export function periods(range:Span,mode:Cycle):{current:Span,previous:Span}|null{
 const days=daysInRange(range.from,range.to)
 if(!days)return null
 const before=(start:string)=>startDate(start,2)
 if(mode==='range'){
  const to=before(range.from)
  const from=startDate(to,days)
  return daysInRange(from,to)===days?{current:{from:range.from,to:range.to},previous:{from,to}}:null
 }
 const size=mode==='month'?1:mode==='quarter'?3:12
 const anchor=new Date(range.to+'T00:00:00Z')
 const first=anchor.getUTCMonth()-anchor.getUTCMonth()%size
 const boundary=(offset:number)=>new Date(Date.UTC(anchor.getUTCFullYear(),first-offset*size,1)).toISOString().slice(0,10)
 const current={from:boundary(1),to:before(boundary(0))}
 const previous={from:boundary(2),to:before(boundary(1))}
 return daysInRange(previous.from,previous.to)&&daysInRange(current.from,current.to)?{current,previous}:null
}

export function sourceOf(row:Pick<TimelineRow,'id'|'category'|'links'>){
 const [id,index]=row.id.split('@')[0].split(':')
 if(row.category==='labs')return {type:'labs' as const,id,index:Number(index)}
 if(row.category==='routine')return {type:'sleep' as const,id:row.links[0]}
 if(row.category==='episode'&&row.links.length)return {type:'symptom' as const,id}
 return {type:row.category,id}
}

export function addPrompt(text:string,prompt:string){
 if(text.split('\n').includes(prompt))return text
 const next=text?text+'\n'+prompt:prompt
 return next.length<=240?next:text
}

// Fact order is the visit module's recorded local date order. Keep all readings on a date.
export function review(rows:TimelineRow[],range:Span&{categories:Dimension[]},question:Question){
 const {from,to,categories}=range
 const days=daysInRange(from,to)
 const dates=new Map<string,Set<Dimension>>()
 const counts=new Map<Dimension,number>()
 const latest=new Map<Dimension,string>()
 const selected=rows.filter(r=>days&&r.date>=from&&r.date<=to&&dimensions.includes(r.category)&&categories.includes(r.category))
 for(const r of selected){
  const group=dates.get(r.date)??new Set<Dimension>()
  group.add(r.category);dates.set(r.date,group)
  counts.set(r.category,(counts.get(r.category)??0)+1)
  if((latest.get(r.category)??'')<r.date)latest.set(r.category,r.date)
 }
 const together=[...dates.values()].filter(group=>group.size>1).length
 const gaps:{start:string,end:string}[]=[]
 if(days&&categories.length&&question==='gaps'){
  let cursor=from
  for(const date of [...dates.keys()].sort()){
   if(date>cursor)gaps.push({start:cursor,end:startDate(date,2)})
   cursor=startDate(date,0)
  }
  if(cursor<=to)gaps.push({start:cursor,end:to})
 }
 const visible=selected.filter(r=>question==='latest'?latest.get(r.category)===r.date:
   question==='together'?dates.get(r.date)!.size>1:question==='all')
 return {days,covered:dates.size,together,counts,total:selected.length,gaps,visible}
}
