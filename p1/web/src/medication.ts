import {encounters,relations,type EncounterEvent,type Relation} from './encounter.ts'
import type {EpisodeEvent} from './episode.ts'
export type Kind='medication'|'reaction'
export type Medication={kind:Kind,name:string,date:string,time:string,zone:string,offset:number,utc:string,dose:string,frequency:string,start:string,end:string,adherence:string,stop:string,note:string,links:string[]}
export type MedicationChange={id:string,operation:string,expected:number,action:'create'|'correct'|'voidResult'|'reinstate',row:Medication|null,reason:string}
export type MedicationEvent={edit:MedicationChange,at:string}
export type MedicationRecord={id:string,row:Medication,voided:boolean,history:MedicationEvent[]}
export type MedLink=Omit<Relation,'kind'>&{kind:'episode'|'symptom'|'encounter'|'medication'}
export function medications(events:MedicationEvent[]){
 const records=new Map<string,MedicationRecord>()
 for(const event of events){
  const {id,action}=event.edit
  const prior=records.get(id)
  const row=event.edit.row??prior?.row
  if(row)records.set(id,{id,row,voided:action==='voidResult',history:[...(prior?.history??[]),event]})
 }
 return [...records.values()].sort((a,b)=>b.row.date.localeCompare(a.row.date)||b.row.utc.localeCompare(a.row.utc))
}
export function medLinks(episodes:EpisodeEvent[],visits:EncounterEvent[],records:MedicationRecord[]){
 const result=new Map<string,MedLink>()
 for(const r of relations(episodes,[],[]).values()){
  if(r.kind==='episode'||r.kind==='symptom')result.set(r.key,{...r,kind:r.kind})
 }
 for(const c of encounters(visits)){
  const versions=c.history.filter(e=>e.edit.row)
  for(const e of versions){
   const row=e.edit.row!
   if(!row.advice.trim())continue
   const key='encounter:'+c.id+'@'+e.edit.operation
   result.set(key,{key,kind:'encounter',date:row.date,label:[row.hospital,row.department,row.advice].filter(Boolean).join(' · '),active:!c.voided&&e===versions.at(-1)})
  }
 }
 for(const c of records)if(c.row.kind==='medication'){
  const key='medication:'+c.id
  result.set(key,{key,kind:'medication',date:c.row.date,label:[c.row.time,c.row.name,c.row.dose].filter(Boolean).join(' · '),active:!c.voided})
 }
 return result
}
export function medBacklinks(records:MedicationRecord[]){
 const index=new Map<string,MedicationRecord[]>()
 for(const r of records)if(!r.voided)for(const k of r.row.links){
  const key=k.split('@')[0]
  if(!index.has(key))index.set(key,[])
  index.get(key)!.push(r)
 }
 return index
}
