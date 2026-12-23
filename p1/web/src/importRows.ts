import type {Entry,Kind} from './model'
export type Columns={date:number,time:number,first:number,second:number,unit:number,note:number}
export type Format='YMD'|'DMY'|'MDY'|'Excel'
function dateValue(raw:string,format:Format,epoch1904:boolean){
 if(format==='Excel'&&/^\d+(\.\d+)?$/.test(raw)){
  const n=Number(raw)
  if(n>2957000||!Number.isInteger(n)||(!epoch1904&&n<=60))return ''
  return new Date(Date.UTC(epoch1904?1904:1899,epoch1904?0:11,epoch1904?1:30)+86400000*n).toISOString().slice(0,10)
 }
 const parts=raw.split(/[-/.]/)
 if(parts.length!==3||!parts.every(p=>/^\d+$/.test(p)))return ''
 const [y,m,d]=format==='DMY'?[parts[2],parts[1],parts[0]]:format==='MDY'?[parts[2],parts[0],parts[1]]:parts
 if(y.length!==4||m.length>2||d.length>2)return ''
 const value=y+'-'+m.padStart(2,'0')+'-'+d.padStart(2,'0')
 const date=new Date(value+'T00:00Z')
 return Number.isFinite(+date)&&date.toISOString().slice(0,10)===value?value:''
}
export function readingKey(e:Entry){
 return JSON.stringify([e.kind,e.date,e.time,e.zone,e.offset,e.context,...e.values.map(Number)])
}
export function parseRow(line:string[],c:Columns,kind:Kind,context:string,unit:string,format:Format,epoch1904:boolean,resolve?:(date:string,time:string)=>number[]){
 const get=(i:number)=>(line[i]??'').trim()
 const date=dateValue(get(c.date),format,epoch1904)
 let time=get(c.time)
 if(format==='Excel'&&/^(0|0?\.\d+)$/.test(time)){
  const min=Number(time)*1440,n=Math.round(min)
  if(Math.abs(min-n)<1e-6)time=Math.floor(n/60)+':'+String(n%60).padStart(2,'0')
 }
 if(!date||!/^([01]?\d|2[0-3]):[0-5]\d(:00)?$/.test(time))throw Error('badDate')
 time=time.replace(/^(\d?\d:\d\d):00$/,'$1').padStart(5,'0')
 const local=new Date(date+'T'+time+':00')
 const offsets=resolve?resolve(date,time):local.toTimeString().slice(0,5)===time?[-local.getTimezoneOffset()]:[]
 if(!offsets.length)throw Error('badDate')
 if(c.unit>=0&&get(c.unit)!==unit)throw Error('badUnit')
 const values=kind==='bp'?[get(c.first),get(c.second)]:[get(c.first)]
 const note=line[c.note]??''
 if(values.some(v=>!/^\d{1,6}(\.\d{1,4})?$/.test(v))||note.includes('\0')||[...note].length>500)throw Error('input.invalid')
 return {date,time,kind,values,note,context,offset:offsets[0]}
}
