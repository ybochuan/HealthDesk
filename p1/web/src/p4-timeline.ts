import {kinds} from './model.ts'
import type {Category,Fact} from './visit.ts'

export const dimensions:Category[]=[...kinds,'labs','sleep','activity','routine','medication','reaction','encounter','episode']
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

// Fact order is the visit module's recorded local date order. Keep all readings on a date.
export function review(rows:Fact[],range:ReviewRange,question:Question){
 const {from,to,categories}=range
 const days=daysInRange(from,to)
 const dates=new Map<string,Set<Category>>()
 const counts=new Map<Category,number>()
 const latest=new Map<Category,string>()
 const selected=rows.filter(r=>days&&r.date>=from&&r.date<=to&&dimensions.includes(r.category)&&categories.includes(r.category))
 for(const r of selected){
  const group=dates.get(r.date)??new Set<Category>()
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
