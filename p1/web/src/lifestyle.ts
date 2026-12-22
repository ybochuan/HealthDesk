import Papa from 'papaparse'
export const kinds=['quantity','duration','state','event'] as const
export type Kind=typeof kinds[number]
export type Template={name:string,kind:Kind,unit:string,enabled:boolean}
export type Reading={date:string,time:string,value:string|null,note:string}
export type Entry={metric:string,batch:string|null,reading:Reading,voided:boolean,revisions:number[]}
export type Action='define'|'configure'|'add'|'edit'|'import'|'undo'|'void'|'restore'
export type Change={operation:string,action:Action,expected:number,target:string,rows:Reading[],template:Template|null,reason:string}
export type Book={templates:Record<string,Template>,entries:Record<string,Entry>,events:{life:Change,at:string}[]}
export const presets:Record<Kind,string[]>={
 quantity:['water','coffee','tea','caffeine','alcohol','smoking','supplement'],
 duration:['sitting','standing','screen','outdoor','commute','care','social','alone'],
 state:['mood','stress','fatigue','sun','bowel','sleepEnv','room'],
 event:['travel','shift','exposure','lifeEvent']
}
export const units:Record<string,string>={water:'mL',coffee:'mL',tea:'mL',caffeine:'mg',alcohol:'mL',supplement:'mg'}
export function valid(r:Reading,kind:Kind,now:string){
 const stamp=r.date+'T'+r.time
 const start=Date.parse(stamp+':00Z')
 if(!/^\d{4}-\d\d-\d\dT\d\d:\d\d$/.test(stamp)||stamp.startsWith('0000')||!Number.isFinite(start)||new Date(start).toISOString().slice(0,16)!==stamp||stamp>now)return false
 if([...r.note].length>500||/[\p{Cc}]/u.test(r.note))return false
 const v=r.value
 if(v===null)return true
 if(kind==='quantity')return /^\d{1,12}(\.\d{1,6})?$/.test(v)
 if(kind==='duration')return /^\d{1,4}$/.test(v)&&Number(v)<=1440&&start+Number(v)*60000<=Date.parse(now+':00Z')
 return !!v.trim()&&[...v].length<=100&&!/[\p{Cc}]/u.test(v)
}
export function parseCsv(text:string,kind:Kind,now:string){
 const {data,errors}=Papa.parse<string[]>(text,{delimiter:',',skipEmptyLines:true})
 const header=data.shift()
 if(errors.length||header?.length!==4||header.join('|')!=='date|time|value|note'||!data.length||data.length>500)throw Error('input.invalid')
 return data.map(c=>{
  if(c.length!==4)throw Error('input.invalid')
  const row={date:c[0],time:c[1],value:c[2]==='?'?null:c[2],note:c[3]}
  if(!valid(row,kind,now))throw Error('input.invalid')
  return row
 })
}
export function split(r:Reading,kind:Kind){
 if(kind!=='duration'||r.value===null)return [r]
 const left=1440-Number(r.time.slice(0,2))*60-Number(r.time.slice(3))
 if(Number(r.value)<=left)return [r]
 const next=new Date(Date.parse(r.date+'T00:00:00Z')+86400000).toISOString().slice(0,10)
 return [{...r,value:String(left)},{...r,date:next,time:'00:00',value:String(Number(r.value)-left)}]
}
export function calendarRows(book:Book){
 return Object.entries(book.entries).flatMap(([id,e])=>{
  const template=book.templates[e.metric]
  if(e.voided||!template.enabled)return []
  return split(e.reading,template.kind).map(r=>({...r,id,template,source:e.batch?'CSV' as const:'manual' as const}))
 })
}
export type LifeDay=ReturnType<typeof calendarRows>[number]
function total(values:string[]){
 const sum=values.reduce((n,v)=>{
  const [whole,fraction='']=v.split('.')
  return n+BigInt(whole+fraction.padEnd(6,'0'))
 },0n)
 const frac=String(sum%1000000n).padStart(6,'0').replace(/0+$/,'')
 return String(sum/1000000n)+(frac?'.'+frac:'')
}
export function trend(rows:Reading[],kind:Kind,end:string,days:number){
 const start=Date.parse(end+'T00:00:00Z')-(days-1)*86400000
 const groups=new Map<string,Reading[]>()
 for(const r of rows.flatMap(r=>split(r,kind))){
  if(!groups.has(r.date))groups.set(r.date,[])
  groups.get(r.date)!.push(r)
 }
 return Array.from({length:days},(_,i)=>{
  const date=new Date(start+i*86400000).toISOString().slice(0,10)
  const list=groups.get(date)??[]
  const known=list.flatMap(r=>r.value===null?[]:[r.value])
  const value=!known.length?null:kind==='quantity'||kind==='duration'?total(known):String(known.length)
  return {date,value,unknown:list.length-known.length,values:known}
 })
}
