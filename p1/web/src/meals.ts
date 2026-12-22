import type {OralDay} from './oral.ts'
export const kinds=['breakfast','lunch','dinner','snack','drink','other'] as const
export type Kind=typeof kinds[number]
export type Food={name:string,drink:boolean,amount:string|null,unit:string}
export type Origin={id:string,revision:number}
export type Timing={start:string,end:string|null,day:string,origin:Origin|null,links:string[]}
export type Row={kind:Kind,foods:Food[],tags:string[],source:string,note:string,name:string|null,meal:Timing|null}
export type Action='create'|'edit'|'void'|'restore'
export type Change={action:Action,id:string,operation:string,expected:number,row:Row|null,reason:string}
export type Revision={food:Change,at:string}
export type Book={events:Revision[],symptoms:Record<string,string>,doses:Record<string,string>,oral:OralDay[]}
export type MealDay={id:string,date:string,time:string,kind:Kind}
export type Item={id:string,row:Row,history:Revision[],voided:boolean}
export function project(events:Revision[]){
 const items=new Map<string,Item>()
 for(const event of events){
  const {id,row,action}=event.food
  const old=items.get(id)
  const current=row??old?.row
  if(!current)continue
  const history=old?.history??[]
  history.push(event)
  items.set(id,{id,row:current,history,voided:action==='void'})
 }
 const stamp=(r:Row)=>r.meal?r.meal.day+r.meal.start:r.name||''
 return [...items.values()].reverse().sort((a,b)=>stamp(b.row).localeCompare(stamp(a.row)))
}
export const blankFood=(drink=false):Food=>({drink,name:'',amount:null,unit:''})
export const timing=(start:string):Timing=>({start,end:null,day:start.slice(0,10),origin:null,links:[]})
export function copyRow(r:Row):Row{
 return {...r,foods:r.foods.map(f=>({...f})),tags:[...r.tags],meal:r.meal?{...r.meal,links:[...r.meal.links]}:null}
}
export function useTemplate(item:Item,start:string):Row{
 return {...copyRow(item.row),name:null,meal:{...timing(start),origin:{id:item.id,revision:item.history.length}}}
}
export function parseTags(raw:string){
 return [...new Set(raw.split(/[,，]/).map(s=>s.trim()).filter(Boolean))]
}
export function validRow(r:Row,now:string){
 const m=r.meal
 if(m&&(!m.start||!m.day||m.start>now||m.day>now.slice(0,10)||m.end&&(m.end<m.start||m.end>now)||m.links.length>30))return false
 if(!m&&!r.name?.trim())return false
 return r.foods.length>0&&r.foods.length<=40&&r.foods.every(f=>f.name.trim()&&
  (f.amount===null?!f.unit:/^\d{1,12}(\.\d{1,6})?$/.test(f.amount)&&!!f.unit.trim()))&&
  r.tags.length<=20&&r.tags.every(tag=>[...tag].length<=32)
}
export function similar(items:Item[],r:Row){
 const names=(row:Row)=>row.foods.map(f=>[Number(f.drink),f.name.trim().toLowerCase()].join(':')).sort()
 return !!r.meal&&items.some(item=>!item.voided&&item.row.meal?.start===r.meal?.start&&item.row.kind===r.kind&&JSON.stringify(names(item.row))===JSON.stringify(names(r)))
}
export function statistics(items:Item[],end:string,span:number){
 const start=Date.parse(end+'T00:00:00Z')-(span-1)*86400000
 const days=Array.from({length:span},(_,i)=>({date:new Date(start+i*86400000).toISOString().slice(0,10),times:[] as string[]}))
 const index=new Map(days.map(d=>[d.date,d]))
 const buckets=new Map<Kind,string[]>(kinds.map(k=>[k,[]]))
 let count=0,drinks=0
 for(const {row:r,voided} of items){
  if(voided||!r.meal)continue
  const day=index.get(r.meal.day)
  if(!day)continue
  const time=r.meal.start.slice(11)
  day.times.push(time)
  buckets.get(r.kind)!.push(time)
  count++
  drinks+=r.foods.filter(f=>f.drink).length
 }
 for(const d of days)d.times.sort()
 const byKind=[...buckets].map(([kind,times])=>{
  times.sort()
  return {kind,count:times.length,first:times[0],last:times.at(-1)}
 })
 return {days,count,drinks,logged:days.filter(d=>d.times.length).length,byKind}
}
