import {csv} from './sheets.ts'
import {minute,duration,type SleepSource,type Sleep,type Moment} from './sleep.ts'

export const sleepHeader='device,algorithm,id,kind,start,end'
export const zoneHeader='start_zone,end_zone'
export type SleepPreview={source:SleepSource,row:Sleep}|{error:string,index:number}

function endpoint(raw:string,zone:string):Moment{
 const match=/^(\d{4}-\d\d-\d\d)T((?:[01]\d|2[0-3]):[0-5]\d):00(Z|[+-](?:0\d|1[0-4]):[0-5]\d)$/.exec(raw)
 if(!match||!Number.isFinite(Date.parse(raw)))throw Error('import.sleepCsvTimeInvalid')
 const [,date,time,suffix]=match
 const offset=suffix==='Z'?0:(suffix[0]==='-'?-1:1)*(Number(suffix.slice(1,3))*60+Number(suffix.slice(4)))
 if(Math.abs(offset)>840||suffix==='-00:00'||new Date(date).toISOString().slice(0,10)!==date)throw Error('import.sleepCsvTimeInvalid')
 // Validate the explicit instant against local wall time, including DST gaps and folds.
 if(zone){
  if(!/^[A-Za-z0-9_+\/-]{1,80}$/.test(zone))throw Error('import.sleepCsvTimeInvalid')
  const format=new Intl.DateTimeFormat('en-GB',{timeZone:zone,year:'numeric',month:'2-digit',day:'2-digit',hour:'2-digit',minute:'2-digit',hourCycle:'h23'})
  const parts=Object.fromEntries(format.formatToParts(Date.parse(raw)).map(p=>[p.type,p.value]))
  if([parts.year,parts.month,parts.day].join('-')!==date||parts.hour+':'+parts.minute!==time)throw Error('import.sleepCsvTimeInvalid')
 }
 return {date,time,offset,zone:zone?zone+' '+suffix:suffix}
}

export function parseSleepCsv(text:string,file:string):SleepPreview[]{
 const [fields,...data]=csv(text.replace(/^\uFEFF/,'')).rows
 const header=fields?.join(',')
 if(![sleepHeader,sleepHeader+','+zoneHeader].includes(header)||fields.some(f=>f.includes(','))||!data.length||data.length>100)throw Error('import.sleepCsvInvalid')
 return data.map((cells,i)=>{
  const index=i+2
  const [device,algorithm,id,kind,start,end,start_zone='',end_zone='']=cells.map(value=>value.trim())
  if(cells.length!==fields.length||[device,algorithm,id].some(s=>!s||s.length>255||/[\x00-\x1f\x7f]/.test(s))||(kind!=='night'&&kind!=='nap'))return {error:'import.sleepCsvInvalid',index}
  try{
   const row:Sleep={kind,start:endpoint(start,start_zone),end:endpoint(end,end_zone),note:''}
   if(duration(row)<=0)throw Error('import.sleepCsvTimeInvalid')
   return {source:{file,index,device,algorithm,id,kind,start,end,start_zone,end_zone},row}
  }catch{return {error:'import.sleepCsvTimeInvalid',index}}
 })
}

export const overlap=(a:Sleep,b:Sleep)=>minute(a.start)<minute(b.end)&&minute(b.start)<minute(a.end)
export const sourceKey=(s:SleepSource)=>JSON.stringify([s.device,s.algorithm,s.id])
