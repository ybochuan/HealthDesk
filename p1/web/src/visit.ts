import {dailyState,units,type Session,type Kind} from './model.ts'
import {currentResults} from './reports.ts'
import {plans} from './follow.ts'
export type Category=Kind|'labs'|'plans'
export type Fact={id:string,category:Category,date:string,time:string,metric:string,value:string,unit:string,context:string,source:string,note:string,links:string[],zone:string}
export function facts(s:Session,t:(k:string)=>string){
 const rows:Fact[]=[]
 const versions=new Map(s.changes.map(({edit})=>[edit.row.id,edit.expected+1]))
 for(const e of dailyState(s.entries,s.changes).active){
  rows.push({id:e.id+'@'+(versions.get(e.id)||1),category:e.kind,date:e.date,time:e.time,metric:t(e.kind),value:e.values.join(' / '),unit:units[e.kind],context:e.context?t(e.context):'',source:e.source?.split(' · ')[0]||t('manual'),note:e.note,links:[],zone:e.zone})
 }
 for(const [i,r] of s.reports.entries())for(const {index,row,version,skip,voided} of currentResults(r)){
  if(skip||voided)continue
  rows.push({id:r.id+':'+index+'@'+version,category:'labs',date:row.date,time:'',metric:row.metric,value:row.value,unit:row.unit,context:row.context,source:'PDF '+(i+1)+' · '+t('visitPage')+row.page+' #'+(index+1),note:'',links:[],zone:''})
 }
 for(const p of plans(s.follows,new Set(rows.map(r=>r.id)))){
  const state={open:'followOpen',finish:'followDone',dismiss:'followIgnored',review:'followReview'}[p.state]
  rows.push({id:p.id,category:'plans',date:p.due,time:'',metric:t('followTitle'),value:t(state),unit:'',context:t('followDate'),source:t('visitPlan'),note:p.reason,links:[p.source,p.result].filter(Boolean),zone:''})
 }
 return rows.sort((a,b)=>b.date.localeCompare(a.date)||b.time.localeCompare(a.time))
}
export function scope(rows:Fact[],from:string,to:string,categories:Category[]){
 return rows.filter(r=>r.date>=from&&r.date<=to&&categories.includes(r.category))
}
export function numbered(rows:Fact[],notes:Set<string>){
 const ids=new Map(rows.map((r,i)=>[r.id,'#'+(i+1)]))
 return rows.map((r,i)=>({...r,ref:'#'+(i+1),note:notes.has(r.id)?r.note:'',related:r.links.map(l=>ids.get(l)).filter(Boolean).join(' → ')}))
}
export function comparisons(rows:Fact[]){
 const groups=new Map<string,Fact[]>()
 for(const r of rows){
  if(r.category==='plans')continue
  const k=JSON.stringify([r.category,r.metric,r.unit,r.context])
  if(!groups.has(k))groups.set(k,[])
  groups.get(k)!.push(r)
 }
 return Array.from(groups.values()).filter(g=>g.length>1&&g[0].date+g[0].time!==g.at(-1)!.date+g.at(-1)!.time)
}
