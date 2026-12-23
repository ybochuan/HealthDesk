import {readingKey} from './importRows.ts'
import type {Entry,DailyChange} from './model.ts'

export function dailyGroups(originals:Entry[],changes:DailyChange[]){
 const latest=new Map(changes.map(c=>[c.edit.row.id,c.edit]))
 const pairs=new Map<string,string>(),linked=new Set<string>()
 const history=new Map<string,DailyChange>()
 for(const c of changes){
  if(!c.group)continue
  history.set(c.group.operation,c)
  const a=c.group.action
  if(a.kind==='merge'){
   pairs.set(a.primary,a.secondary)
   linked.add(a.primary);linked.add(a.secondary)
  }else if(a.kind==='split'){
   pairs.delete(a.primary)
   linked.delete(a.primary);linked.delete(a.secondary)
  }
 }
 const rows=new Map<string,Entry>(),batches=new Map<string,Entry[]>(),matches=new Map<string,Entry[]>()
 for(const original of originals){
  const edit=latest.get(original.id),row=edit?.row??original
  rows.set(row.id,row)
  if(row.batch){
   if(!batches.has(row.batch))batches.set(row.batch,[])
   batches.get(row.batch)!.push(row)
  }
  if(!linked.has(row.id)&&edit?.action!=='voidResult'){
   const key=readingKey(row)
   if(!matches.has(key))matches.set(key,[])
   matches.get(key)!.push(row)
  }
 }
 const version=(id:string)=>(latest.get(id)?.expected??0)+1
 const blocked=(r:Entry)=>linked.has(r.id)||version(r.id)>1
 return {rows,batches,pairs,linked,version,blocked,latest,history:[...history.values()].reverse(),duplicates:[...matches.values()].filter(r=>r.length>1)}
}
