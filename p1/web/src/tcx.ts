import {check,sampleTime,type Sample,type Track} from './activity-files.ts'
export {parseFit} from './activity-files.ts'
import {minute} from './sleep.ts'
import type {ActivityRecord} from './activity.ts'

export type Lap = {start:string,seconds:string,metres:string,steps:string}
const day=86400000
function instant(value:string){
 const match=/^(\d{4}-\d\d-\d\d)T([01]\d|2[0-3]):[0-5]\d:[0-5]\d(?:\.\d{1,9})?(Z|[+-](?:0\d|1[0-4]):[0-5]\d)$/.exec(value)
 const ms=Date.parse(value)
 if(!match||!Number.isFinite(ms)||new Date(match[1]).toISOString().slice(0,10)!==match[1])throw Error('import.tcxTimeInvalid')
 const zone=match[3]
 const offset=zone==='Z'?0:(zone[0]==='-'?-1:1)*(Number(zone.slice(1,3))*60+Number(zone.slice(4)))
 if(Math.abs(offset)>840||zone==='-00:00')throw Error('import.tcxTimeInvalid')
 return {ms,zone,offset}
}
function nanos(raw:string){
 if(!/^\d{1,10}(?:\.\d{1,9})?$/.test(raw))throw Error('import.tcxInvalid')
 const [whole,fraction='']=raw.split('.')
 return BigInt(whole+fraction.padEnd(9,'0'))
}
export function summarize(laps:Lap[]){
 if(!laps.length||laps.length>500)throw Error('import.tcxInvalid')
 const {ms:start,zone,offset}=instant(laps[0].start)
 let end=start,active=0,metres=0n,steps=0
 for(const lap of laps){
  const time=instant(lap.start)
  const length=Number((nanos(lap.seconds)+500000n)/1000000n)
  if(time.offset!==offset||time.ms<end||length<=0)throw Error('import.tcxTimeInvalid')
  end=time.ms+length
  if(end-start>7*day)throw Error('import.tcxTimeInvalid')
  active+=length
  if(lap.metres!=='')metres+=nanos(lap.metres)
  if(lap.steps!==''){
   if(!/^\d{1,9}$/.test(lap.steps))throw Error('import.tcxInvalid')
   steps+=Number(lap.steps)
  }
 }
 const local=(ms:number)=>new Date(ms+offset*60000).toISOString()
 const parts:{date:string,seconds:number}[]=[]
 for(let cursor=start;cursor<end;){
  const date=local(cursor).slice(0,10)
  const cut=Math.min(end,Date.parse(date+'T00:00Z')+day-offset*60000)
  parts.push({date,seconds:(cut-cursor)/1000})
  cursor=cut
 }
 return {start,end,finish:local(end).replace(/(\.000)?Z$/,zone),parts,seconds:active/1000,
  metres:laps.every(l=>l.metres!=='')?Number(metres)/1e9:null,
  roundedMetres:laps.every(l=>l.metres!=='')?Number((metres+500000000n)/1000000000n):null,
  steps:laps.every(l=>l.steps!=='')?steps:null}
}

function children(parent:Element,name:string){
 return Array.from(parent.children).filter(e=>e.localName===name&&e.namespaceURI===parent.namespaceURI)
}
function single(parent:Element,name:string){
 const nodes=children(parent,name)
 if(nodes.length>1)throw Error('import.tcxInvalid')
 return nodes[0] as Element|undefined
}
function field(parent:Element,name:string){
 const el=single(parent,name)
 if(!el)return ''
 const value=el.textContent?.trim()
 if(el.childElementCount||!value||value.length>200)throw Error('import.tcxInvalid')
 return value
}
function extract(activity:Element){
 const sport=activity.getAttribute('Sport')
 if(!sport||!['Running','Biking','Other'].includes(sport))throw Error('import.tcxInvalid')
 const creator=single(activity,'Creator')
 const device=creator?field(creator,'Name'):''
 const id=field(activity,'Id')
 const laps=children(activity,'Lap').map(lap=>({
  start:lap.getAttribute('StartTime')?.trim()??'',seconds:field(lap,'TotalTimeSeconds'),
  metres:field(lap,'DistanceMeters'),steps:field(lap,'Steps')
 }))
 return {sport,device,id,laps,...summarize(laps)}
}
export type Candidate=ReturnType<typeof extract>
export type Preview={index:number,row?:Candidate,error?:string,omitted?:boolean,points?:Sample[]}
export function parseTcx(bytes:ArrayBuffer,remaining=50000):Preview[]{
 const xml=new TextDecoder('utf-8',{fatal:true}).decode(bytes)
 if(/<!DOCTYPE|<!ENTITY|<\?xml-stylesheet/i.test(xml))throw Error('import.tcxInvalid')
 const doc=new DOMParser().parseFromString(xml,'application/xml')
 const root=doc.documentElement
 if(doc.querySelector('parsererror')||root.localName!=='TrainingCenterDatabase'||
    (root.namespaceURI&&root.namespaceURI!=='http://www.garmin.com/xmlschemas/TrainingCenterDatabase/v2'))throw Error('import.tcxInvalid')
 const group=single(root,'Activities')
 const entries=group?children(group,'Activity'):[]
 if(!entries.length||entries.length>100)throw Error('import.tcxInvalid')
 return entries.map((entry,i)=>{
  try{
   const row=extract(entry)
   // Optional telemetry never changes the validated lap or its import identity.
   try{
    const points=tcxSamples(entry,remaining)
    if(!points)return {index:i+1,row,omitted:true}
    remaining-=points.length
    return {index:i+1,row,points}
   }catch{return {index:i+1,row,omitted:true}}
  }
  catch(e){return {index:i+1,error:e instanceof Error&&e.message==='import.tcxTimeInvalid'?'import.tcxTimeInvalid':'import.tcxInvalid'}}
 })
}

type Span={start:number,end:number}
const overlaps=(a:Span,b:Span)=>a.start<b.end&&b.start<a.end
export function compare(a:Candidate,b:Candidate){
 if(a.id&&a.id===b.id&&a.device&&a.device===b.device){
  return a.sport===b.sport&&JSON.stringify(a.laps)===JSON.stringify(b.laps)?'tcxRepeat':'tcxRevision'
 }
 return overlaps(a,b)?'tcxOverlap':null
}
export function matchingRecords(candidate:Candidate,records:ActivityRecord[]){
 return records.filter(({row,voided})=>!voided&&overlaps(candidate,{start:minute(row.start)*60000,end:minute(row.end)*60000}))
}

export function statisticalSpan(row:Candidate){
 const start=Math.floor(row.start/60000)
 const minutes=Math.max(1,Math.round((row.end-row.start)/60000))
 const offset=instant(row.laps[0].start).offset
 const local=(minute:number)=>new Date((minute+offset)*60000).toISOString().slice(0,16).replace('T',' ')
 return {start,end:start+minutes,from:local(start),to:local(start+minutes),minutes}
}

// Match the two uniqueness rules in activity/tcx.rs, ignoring file names
// and the preview's rounded totals or time overlap.
export function batchDuplicateKeys(entries:readonly {key:string,hash:string,index:number,row?:Candidate}[]){
 const duplicates=new Set<string>()
 const slots=new Map<string,string>(),sources=new Map<string,string>()
 function check(seen:Map<string,string>,identity:string,key:string){
  const first=seen.get(identity)
  if(first===undefined)seen.set(identity,key)
  else{duplicates.add(first);duplicates.add(key)}
 }
 for(const {key,hash,index,row} of entries){
  if(!row)continue
  check(slots,JSON.stringify([hash,index]),key)
  check(sources,JSON.stringify([row.device,row.id,row.sport,row.laps.map(l=>[l.start,l.seconds,l.metres,l.steps])]),key)
 }
 return duplicates
}
function tcxSamples(entry:Element,remaining:number){
 const points:Sample[]=[]
 let segment=0
 for(const lap of children(entry,'Lap'))for(const track of children(lap,'Track')){
  segment++
  for(const node of children(track,'Trackpoint')){
   if(points.length>=remaining)return
   const time=field(node,'Time')
   if(time)instant(time)
   const point:Sample={time,segment}
   const heart=single(node,'HeartRateBpm')
   const hr=heart?field(heart,'Value'):''
   if(hr){
    check(/^\d{1,3}$/.test(hr)&&Number(hr)<=255)
    point.hr=Number(hr)
   }
   const cadence=field(node,'Cadence')
   if(cadence){
    check(/^\d{1,3}$/.test(cadence)&&Number(cadence)<=255)
    point.cadence=Number(cadence)
   }
   const ext=single(node,'Extensions')
   if(ext)for(const group of Array.from(ext.children)){
    if(group.localName!=='TPX'||group.namespaceURI!=='http://www.garmin.com/xmlschemas/ActivityExtension/v2')continue
    const speed=field(group,'Speed'),power=field(group,'Watts')
    if(speed){
     check(point.speed===undefined&&/^\d{1,6}(\.\d{1,9})?$/.test(speed))
     point.speed=Number(speed)
    }
    if(power){
     check(point.power===undefined&&/^\d{1,5}$/.test(power))
     point.power=Number(power)
    }
   }
   points.push(point)
  }
 }
 return points
}

function coordinate(el:Element,key:string,limit:number){
 const raw=el.getAttribute(key)?.trim()??''
 check(/^[+-]?\d+(\.\d+)?$/.test(raw)&&Math.abs(Number(raw))<=limit&&(key!=='lon'||Number(raw)<180))
}
function gpxSample(el:Element,segment:number):Sample{
 coordinate(el,'lat',90)
 coordinate(el,'lon',180)
 const time=field(el,'time')
 if(time)instant(time)
 const point:Sample={time,segment}
 const extensions=single(el,'extensions')
 if(!extensions)return point
 for(const group of Array.from(extensions.children)){
  if(group.localName!=='TrackPointExtension'||!/^http:\/\/www\.garmin\.com\/xmlschemas\/TrackPointExtension\/v[12]$/.test(group.namespaceURI??''))continue
  for(const key of ['hr','cad','speed'] as const){
   if(key==='speed'&&!group.namespaceURI?.endsWith('/v2'))continue
   const raw=field(group,key)
   if(!raw)continue
   const name=key==='cad'?'cadence':key
   check(point[name]===undefined&&(key==='speed'?/^\d{1,6}(\.\d{1,9})?$/.test(raw):/^\d{1,3}$/.test(raw)&&Number(raw)<=255))
   point[name]=Number(raw)
  }
 }
 return point
}

function elapsedSeconds(start:string,end:string){
 const ns=sampleTime(end)-sampleTime(start)
 return ((ns/1000000000n)+'.'+String(ns%1000000000n).padStart(9,'0')).replace(/\.?0+$/,'')
}
export function parseGpx(bytes:ArrayBuffer):Track[]{
 const xml=new TextDecoder('utf-8',{fatal:true}).decode(bytes)
 check(!/<!DOCTYPE|<!ENTITY|<\?xml-stylesheet/i.test(xml))
 const doc=new DOMParser().parseFromString(xml,'application/xml')
 const root=doc.documentElement
 check(!doc.querySelector('parsererror')&&root.localName==='gpx'&&root.namespaceURI==='http://www.topografix.com/GPX/1/1'&&root.getAttribute('version')==='1.1')
 const creator=root.getAttribute('creator')?.trim()??''
 check(creator.length<=200)
 const tracks=children(root,'trk')
 check(tracks.length&&tracks.length<=100)
 let count=0
 return tracks.map(track=>{
  const points:Sample[]=[]
  const segments=children(track,'trkseg')
  check(segments.length&&segments.length<=500)
  let previous:bigint|undefined
  const laps=segments.map((seg,segment)=>{
   const nodes=children(seg,'trkpt')
   count+=nodes.length
   check(nodes.length&&count<=50000)
   const startIndex=points.length
   for(const node of nodes){
    const point=gpxSample(node,segment)
    if(point.time){
     const time=sampleTime(point.time)
     check(previous===undefined||time>=previous)
     previous=time
    }
    points.push(point)
   }
   const start=points[startIndex].time,end=points[points.length-1].time
   const seconds=nodes.length>1&&start&&end?elapsedSeconds(start,end):''
   return {start,seconds,metres:'',steps:''}
  })
  return {format:'GPX',source:[creator,field(track,'name')].filter(Boolean).join(' · '),points,laps}
 })
}
