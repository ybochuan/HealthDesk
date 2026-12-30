import type {Lap} from './tcx.ts'

export type Sample={time:string,segment:number,metres?:number,hr?:number,speed?:number,cadence?:number,power?:number}
export type Track={format:'FIT'|'GPX',source:string,sessions?:Lap[],laps:Lap[],points:Sample[]}
export function check(valid:unknown):asserts valid{
 if(!valid)throw Error('Invalid activity file')
}

// FIT CRC-16, low nibble first.
const table=[0,0xcc01,0xd801,0x1400,0xf001,0x3c00,0x2800,0xe401,0xa001,0x6c00,0x7800,0xb401,0x5000,0x9c01,0x8801,0x4400]
function crc(bytes:Uint8Array){
 let value=0
 for(const byte of bytes){
  value=(value>>>4)^table[(value^byte)&15]
  value=(value>>>4)^table[(value^(byte>>>4))&15]
 }
 return value
}

type Field={id:number,size:number,type:number}
type Definition={message:number,little:boolean,fields:Field[],extra:number}
const timestamp=(n?:number)=>n===undefined||n<0x10000000?'':new Date(Date.UTC(1989,11,31)+n*1000).toISOString()
const scaled=(n:number|undefined,scale:number)=>n===undefined?'':String(n/scale)

// Single activity file. Skip unrelated messages and developer payloads by declared size.
export function parseFit(buffer:ArrayBuffer):Track{
 const data=new DataView(buffer),bytes=new Uint8Array(buffer)
 const header=bytes[0],end=bytes.length-2
 check((header===12||header===14)&&end>header&&data.getUint32(4,true)===end-header)
 check([1,2].includes(bytes[1]>>4)&&String.fromCharCode(...bytes.slice(8,12))==='.FIT')
 if(header===14&&data.getUint16(12,true))check(crc(bytes.subarray(0,14))===0)
 check(crc(bytes.subarray(0,end))===data.getUint16(end,true))
 const definitions=new Map<number,Definition>()
 const points:Sample[]=[],laps:Lap[]=[],sessions:Lap[]=[]
 let segment=0
 let cursor=header,activity=false,previous:number|undefined,records=0
 const byte=()=>data.getUint8(cursor++)
 while(cursor<end){
  check(++records<=100000)
  const tag=byte()
  check(!(tag&0x90)) // compressed timestamp records unsupported
  const local=tag&15
  if(tag&64){
   check(byte()===0)
   const order=byte()
   check(order<=1)
   const little=order===0,message=data.getUint16(cursor,little)
   cursor+=2
   const fields:Field[]=[],ids=new Set<number>()
   for(let left=byte();left;left--){
    const id=byte(),size=byte(),type=byte()
    check(size&&!ids.has(id))
    ids.add(id)
    fields.push({id,size,type})
   }
   let extra=0
   if(tag&32)for(let left=byte();left;left--){
    byte()
    extra+=byte()
    byte()
   }
   check(fields.length)
   definitions.set(local,{message,little,fields,extra})
   continue
  }
  check(!(tag&48))
  const def=definitions.get(local)
  check(def)
  const {message,little,fields,extra}=def
  const offsets=new Map<number,Field & {at:number}>()
  for(const field of fields){
   offsets.set(field.id,{...field,at:cursor})
   cursor+=field.size
  }
  cursor+=extra
  check(cursor<=end)
  function read(id:number,type:number){
   const field=offsets.get(id)
   if(!field)return
   const size=type===134?4:type===132?2:1
   check(field.type===type&&field.size===size)
   const n=size===4?data.getUint32(field.at,little):size===2?data.getUint16(field.at,little):data.getUint8(field.at)
   return n===2**(size*8)-1?undefined:n
  }
  if(message===0){
   check(!activity&&!points.length&&!laps.length&&!sessions.length&&read(0,0)===4)
   activity=true
  }
  if(message===18||message===19){
   check(laps.length+sessions.length<500)
   segment++ // Inline summary ends the prior run even without a following start.
   const summaries=message===18?sessions:laps
   summaries.push({start:timestamp(read(2,134)),seconds:scaled(read(7,134),1000),metres:scaled(read(9,134),100),steps:''})
  }
  // Timer events delimit runs even when adjacent samples have valid values.
  if(message===21&&read(0,0)===0)segment++
  if(message===20){
   const raw=read(253,134)
   const stamp=raw!==undefined&&raw>=0x10000000?raw:undefined
   check(points.length<50000&&(stamp===undefined||previous===undefined||stamp>=previous))
   if(stamp!==undefined)previous=stamp
   const distance=read(5,134)
   const speed=read(73,134)??read(6,132)
   points.push({time:timestamp(stamp),segment,metres:distance===undefined?undefined:distance/100,hr:read(3,2),cadence:read(4,2),power:read(7,132),
    speed:speed===undefined?undefined:speed/1000})
  }
 }
 check(cursor===end&&activity&&(points.length||laps.length||sessions.length))
 // Summaries may be emitted after all records. Partition by their actual starts.
 const starts=[...sessions,...laps].filter(s=>s.start).map(s=>Date.parse(s.start)).sort((a,b)=>a-b)
 let boundary=0
 for(const point of points){
  if(point.time){
   const time=Date.parse(point.time)
   while(boundary<starts.length&&starts[boundary]<=time)boundary++
  }
  point.segment+=boundary
 }
 return {format:'FIT',source:'',points,laps,sessions}
}

export type Metric='hr'|'speed'|'pace'|'cadence'|'power'
export function readMetric(point:Sample,metric:Metric){
 if(metric==='pace')return point.speed&&point.speed>0?1000/(60*point.speed):undefined
 return point[metric]
}

// XML timestamps are validated before reaching the chart. Subtract in integer
// nanoseconds before converting the relative axis to floating point.
export function sampleTime(iso:string){
 const fraction=/\.(\d{1,9})/.exec(iso)?.[1]??''
 const second=Date.parse(iso.replace(/\.\d+/,''))
 return BigInt(second)*1000000n+BigInt(fraction.padEnd(9,'0'))
}
export function plotMetric(points:Sample[],metric:Metric){
 const times=points.map(p=>p.time?sampleTime(p.time):undefined)
 let first:bigint|undefined,last:bigint|undefined,min=Infinity,max=-Infinity
 for(const time of times)if(time!==undefined){
  if(first===undefined||time<first)first=time
  if(last===undefined||time>last)last=time
 }
 type Dot={x:number,value:number,index:number}
 const runs:Dot[][]=[]
 let run:Dot[]=[]
 points.forEach((point,index)=>{
  const value=readMetric(point,metric),time=times[index]
  if(time===undefined||first===undefined||last===undefined||value===undefined){
   run=[]
   return
  }
  if(!run.length||point.segment!==points[index-1].segment||time<=times[index-1]!){
   run=[]
   runs.push(run)
  }
  min=Math.min(min,value)
  max=Math.max(max,value)
  run.push({x:last===first?0.5:Number(time-first)/Number(last-first),value,index})
 })
 return {runs,min,max}
}
