import {medications,medLinks} from './medication.ts'
import {encounters} from './encounter.ts'
import {cases} from './episode.ts'
import {schedule} from './routine.ts'
import {activities} from './activity.ts'
import {dailyState,newestReading,recordedInstant,units,type Session,type Kind} from './model.ts'
import {currentResults} from './reports.ts'
import {plans} from './follow.ts'
import {sleeping,duration} from './sleep.ts'
export type Category='medication'|'reaction'|'encounter'|'episode'|'routine'|'activity'|'sleep'|Kind|'labs'|'plans'
export type Fact={offset?:number,privateFields?:{key:string,text:string}[],id:string,category:Category,date:string,time:string,metric:string,value:string,unit:string,context:string,source:string,note:string,links:string[],zone:string}
export type VisitRecords=Pick<Session,'entries'|'changes'|'reports'|'activities'|'sleeps'|'routines'|'episodes'|'encounters'|'medications'|'follows'>
export function facts(s:VisitRecords,t:(k:string)=>string,from='0001-01-01',to='9999-12-31'){
 const rows:Fact[]=[]
 const versions=new Map(s.changes.map(({edit})=>[edit.row.id,edit.expected+1]))
 for(const e of dailyState(s.entries,s.changes).active){
  rows.push({id:e.id+'@'+(versions.get(e.id)||1),category:e.kind,date:e.date,time:e.time,metric:t(e.kind),value:e.values.join(' / '),unit:units[e.kind],context:e.context?t(e.context):'',source:e.source?.split(' · ')[0]||t('manual'),note:e.note,links:[],zone:e.zone,offset:e.offset})
 }
 for(const [i,r] of s.reports.entries())for(const {index,row,version,skip,voided} of currentResults(r)){
  if(skip||voided)continue
  rows.push({id:r.id+':'+index+'@'+version,category:'labs',date:row.date,time:'',metric:row.metric,value:row.value,unit:row.unit,context:row.context,source:'PDF '+(i+1)+' · '+t('visitPage')+row.page+' #'+(index+1),note:'',links:[],zone:''})
 }
 for(const r of activities(s.activities??[])){
  if(r.voided)continue
  const {row}=r
  const context=[row.start.date+' '+row.start.time+' → '+row.end.date+' '+row.end.time,t('level_'+row.intensity),row.distance&&row.distance+' km',row.steps&&row.steps+' '+t('sportSteps')].filter(Boolean).join(' · ')
  rows.push({id:r.id+'@'+r.history.length,category:'activity',date:row.start.date,time:row.start.time,metric:t('sport_'+row.kind),value:String(duration(row)),unit:t('sleepMinutes'),context,source:r.primary?.tcx?'TCX':t('manual'),note:row.note,links:[],zone:row.start.zone,offset:row.start.offset})
 }
 for(const c of cases(s.episodes??[])){
  const {start,end,name,source,note}=c.row
  if(c.voided||start>to||(end&&end<from))continue
  const id=c.id+'@'+c.history.length
  const date=start<from?from:start
  rows.push({id,category:'episode',date,time:'',metric:name,value:end&&end<=to?t('epEnd')+' '+end:t('epOngoing'),unit:'',context:t(start<from?'epContinued':'epStart'),source:t('ep_'+source),note,links:[],zone:''})
  for(const point of c.points){
   const p=point.row
   if(point.voided||p.date<from||p.date>to)continue
   rows.push({id:point.id+'@'+point.history.length,category:'episode',date:p.date,time:p.time,metric:p.name,value:t('ep_'+p.level),unit:'',context:t('epSymptom'),source:t('ep_self'),note:p.note,links:[id],zone:p.zone,offset:p.offset})
  }
 }
 const routine=schedule(s.routines??[],s.sleeps??[])
 for(const date of routine.nights.keys()){
  const {target,source,deviation,status}=routine.day(date)
  if(!target||!source||!deviation)continue
  const context=target.bed+' → '+target.wake+' ±'+target.window+' '+t('sleepMinutes')+' · '+source.row.start.date+' '+source.row.start.time+' → '+date+' '+source.row.end.time
  rows.push({id:'routine-'+date,category:'routine',date,time:source.row.end.time,metric:t('routine'),value:t(status),unit:'',context,source:t('sleep'),note:'',links:[source.id],zone:source.row.end.zone,offset:source.row.end.offset})
 }
 for(const r of sleeping(s.sleeps??[])){
  if(r.voided)continue
  const row=r.row
  rows.push({id:r.id,category:'sleep',date:row.end.date,time:row.end.time,metric:t(row.kind==='night'?'sleepNight':'sleepNap'),value:String(duration(row)),unit:t('sleepMinutes'),context:row.start.date+' '+row.start.time+' → '+row.end.date+' '+row.end.time,source:r.primary?.source?'CSV':t('manual'),note:row.note,links:[],zone:row.end.zone,offset:row.end.offset})
 }
 for(const p of plans(s.follows,new Set(rows.map(r=>r.id)))){
  const state={open:'followOpen',finish:'followDone',dismiss:'followIgnored',review:'followReview'}[p.state]
  rows.push({id:p.id,category:'plans',date:p.due,time:'',metric:t('followTitle'),value:t(state),unit:'',context:t('followDate'),source:t('visitPlan'),note:p.reason,links:[p.source,p.result].filter(Boolean),zone:''})
 }
 for(const c of encounters(s.encounters??[])){
  if(c.voided)continue
  const r=c.row
  const links=rows.filter(f=>r.links.some(k=>{
   const [kind,id]=k.split(':')
   if(kind==='report')return f.category==='labs'&&f.id.startsWith(id+':')
   if(kind==='plan')return f.category==='plans'&&f.id===id
   return f.category==='episode'&&f.id.startsWith(id+'@')
  })).map(f=>f.id)
  const privateFields=(['doctor','diagnosis','advice','revisit','note'] as const).filter(k=>r[k]).map(k=>({key:k,text:t('enc_'+k)+' · '+r[k]}))
  rows.push({id:c.id+'@'+c.history.length,category:'encounter',date:r.date,time:'',metric:r.hospital,value:r.reason,unit:'',context:r.department,source:t('encounter'),note:'',privateFields,links,zone:''})
 }
 const meds=medications(s.medications??[])
 const targets=medLinks(s.episodes??[],s.encounters??[],meds)
 for(const c of meds){
  const r=c.row
  if(c.voided)continue
  const links:string[]=[]
  for(const key of r.links){
   if(!targets.get(key)?.active)continue
   const [kind,ref]=key.split(':')
   const id=ref.split('@')[0]
   const match=kind==='medication'?meds.find(m=>m.id===id):undefined
   const target=match?match.id+'@'+match.history.length:rows.find(f=>f.category===(kind==='symptom'?'episode':kind)&&f.id.startsWith(id+'@'))?.id
   if(target)links.push(target)
  }
  const privateFields=(['frequency','adherence','start','end','stop','note'] as const).filter(k=>{
   if(k==='start'||k==='end')return r[k]>=from&&r[k]<=to
   if(k==='stop'&&(r.end<from||r.end>to))return false
   return r[k]&&!(k==='adherence'&&r[k]==='unknown')
  }).map(k=>({key:k,text:t('med_'+k)+' · '+(k==='adherence'?t('med_'+r[k]):r[k])}))
  rows.push({id:c.id+'@'+c.history.length,category:r.kind,date:r.date,time:r.time,metric:t(r.kind),value:r.name,unit:'',context:r.kind==='medication'?r.dose:t('medNeutral'),source:t('manual'),note:'',privateFields,links,zone:r.zone,offset:r.offset})
 }
 return rows.sort(newestReading)
}
export function scope(rows:Fact[],from:string,to:string,categories:Category[]){
 return rows.filter(r=>r.date>=from&&r.date<=to&&categories.includes(r.category))
}
export function numbered(rows:Fact[],notes:Set<string>){
 const ids=new Map(rows.map((r,i)=>[r.id,'#'+(i+1)]))
 return rows.map(({privateFields,...r},i)=>{
  const note=privateFields?privateFields.filter(f=>notes.has(r.id+':'+f.key)).map(f=>f.text).join('\n'):notes.has(r.id)?r.note:''
  return {...r,ref:'#'+(i+1),note,related:r.links.map(l=>ids.get(l)).filter(Boolean).join(['encounter','medication','reaction'].includes(r.category)?' · ':' → ')}
 })
}
export function comparisons(rows:Fact[]){
 const groups=new Map<string,Fact[]>()
 for(const r of rows){
  if(r.category==='plans'||r.category==='sleep'||r.category==='activity'||r.category==='routine'||r.category==='episode'||r.category==='encounter'||r.category==='medication'||r.category==='reaction')continue
  const k=JSON.stringify([r.category,r.metric,r.unit,r.context])
  if(!groups.has(k))groups.set(k,[])
  groups.get(k)!.push(r)
 }
 return Array.from(groups.values()).filter(group=>{
  if(group.length<2)return false
  // Date grouping is for the list, not a timeline: travel can invert adjacent local days.
  const timed=group.map(row=>({row,instant:recordedInstant(row)}))
  if(timed.every((r):r is {row:Fact,instant:number}=>r.instant!==null)){
   timed.sort((a,b)=>b.instant-a.instant)
   if(timed[0].instant===timed[timed.length-1].instant)return false
   for(const [i,r] of timed.entries())group[i]=r.row
   return true
  }
  // Date-only reports compare across days only; never invent a sampling time.
  const first=group[0],last=group[group.length-1]
  return first.date+first.time!==last.date+last.time
 })
}
