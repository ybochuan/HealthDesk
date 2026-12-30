import {clock,localZone,utcLabel} from './dailyTime.ts'
import type {Moment} from './sleep.ts'

export function activityRange(row:{start:Moment,end:Moment}){
 const label=(m:Moment)=>[m.date,m.time,utcLabel(m.offset)].join(' ')
 return label(row.start)+' → '+label(row.end)
}

// Only manual activity entry uses this resolver. Unchanged historical civil endpoints
// retain their recorded zone and offset, including legacy/unknown zone rules.
export function activityMomentChoices(date:string,time:string,old?:Moment):Moment[]{
 const unchanged=old?.date===date&&old.time===time
 const zone=unchanged?old.zone:localZone()
 const wall=Date.parse(date+'T'+time+':00Z')
 if(!/^\d{4}-\d{2}-\d{2}$/.test(date)||!/^([01]\d|2[0-3]):[0-5]\d$/.test(time)||!Number.isFinite(wall)||new Date(wall).toISOString().slice(0,16)!==date+'T'+time)
  return unchanged?[old]:[]
 try{
  const offsets=clock(zone)(date,time)
  if(unchanged&&!offsets.includes(old.offset))return [old]
  return offsets.map(offset=>unchanged&&offset===old.offset?old:{date,time,offset,zone})
 }catch{return unchanged?[old]:[]}
}

export function chooseActivityMoment(choices:Moment[],selected?:number,old?:Moment):Moment{
 if(!choices.length)throw Error('activityTime')
 if(selected!==undefined){
  const choice=choices.find(m=>m.offset===selected)
  if(!choice)throw Error('d3Offset')
  return choice
 }
 if(old&&choices.includes(old))return old
 if(choices.length===1)return choices[0]
 throw Error('d3Offset')
}
