import {cases,type EpisodeEvent} from './episode.ts'
import {plans,type FollowEvent} from './follow.ts'
import type {Report} from './reports.ts'
export type Encounter={date:string,hospital:string,department:string,doctor:string,reason:string,diagnosis:string,advice:string,revisit:string,note:string,links:string[]}
export type EncounterChange={id:string,operation:string,expected:number,action:'create'|'correct'|'voidResult'|'reinstate',row:Encounter|null,reason:string}
export type EncounterEvent={edit:EncounterChange,at:string}
export type EncounterRecord={id:string,row:Encounter,voided:boolean,history:EncounterEvent[]}
export type Relation={key:string,kind:'episode'|'symptom'|'report'|'plan',label:string,date?:string,parent?:string,active:boolean}
export function encounters(events:EncounterEvent[]){
 const records=new Map<string,EncounterRecord>()
 for(const event of events){
  const {id,action}=event.edit
  const prior=records.get(id)
  const row=event.edit.row??prior?.row
  if(row)records.set(id,{id,row,voided:action==='voidResult',history:[...(prior?.history??[]),event]})
 }
 return [...records.values()].sort((a,b)=>b.row.date.localeCompare(a.row.date))
}
export function relations(episodes:EpisodeEvent[],reports:Report[],follows:FollowEvent[]){
 const result=new Map<string,Relation>()
 function add(item:Relation){result.set(item.key,item)}
 for(const c of cases(episodes)){
  add({key:'episode:'+c.id,kind:'episode',date:c.row.start,label:c.row.name,active:!c.voided})
  for(const p of c.points)add({key:'symptom:'+p.id,kind:'symptom',parent:c.id,date:p.row.date,label:p.row.time+' · '+p.row.name+' · '+c.row.name,active:!p.voided&&!c.voided})
 }
 for(const [i,r] of reports.entries())add({key:'report:'+r.id,kind:'report',label:'#'+(i+1)+' · '+r.name,active:true})
 for(const p of plans(follows,new Set()))add({key:'plan:'+p.id,kind:'plan',date:p.due,label:p.reason,active:true})
 return result
}
export function reverseLinks(records:EncounterRecord[]){
 const index=new Map<string,EncounterRecord[]>()
 for(const c of records)if(!c.voided)for(const link of c.row.links){
  if(!index.has(link))index.set(link,[])
  index.get(link)!.push(c)
 }
 return index
}
