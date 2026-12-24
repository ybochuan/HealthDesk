import type {Dimension,TimelineRow} from './p4-timeline.ts'

export type MatchMode='every'|'some'
export type Rule={category:Dimension,kind:'include'|'exclude'|'ignore',minimum:number}

// Input is the already scoped timeline. Count rows, including repeated readings,
// but count each recorded local date at most once.
export function queryDays(rows:TimelineRow[],rules:Rule[],mode:MatchMode){
 const active=rules.filter(r=>r.kind!=='ignore')
 const include=active.filter(r=>r.kind==='include')
 const exclude=active.filter(r=>r.kind==='exclude')
 const invalid=!include.length||new Set(active.map(r=>r.category)).size!==active.length||
  include.some(r=>!Number.isSafeInteger(r.minimum)||r.minimum<1)
 const categories=new Set(active.map(r=>r.category))
 const days=new Map<string,Map<Dimension,number>>()
 if(!invalid)for(const row of rows){
  if(!categories.has(row.category))continue
  const counts=days.get(row.date)??new Map<Dimension,number>()
  counts.set(row.category,(counts.get(row.category)??0)+1)
  days.set(row.date,counts)
 }
 const matches=new Map<string,Map<Dimension,number>>()
 for(const [date,counts] of days){
  if(exclude.some(r=>counts.has(r.category)))continue
  const hits=include.filter(r=>(counts.get(r.category)??0)>=r.minimum)
  if(!hits.length||mode==='every'&&hits.length!==include.length)continue
  matches.set(date,new Map(hits.map(r=>[r.category,counts.get(r.category)!])))
 }
 const evidence=rows.filter(r=>matches.get(r.date)?.has(r.category))
 return {invalid,matches,evidence}
}

// Only explicit links between unambiguous results can appear as related records.
// Local calendar IDs are independent of the visit module's link namespace.
export function relatedRows(rows:TimelineRow[]){
 const lookup=new Map<string,TimelineRow|null>()
 for(const row of rows){
  if(['meals','lifestyle','oralHealth'].includes(row.category))continue
  lookup.set(row.id,lookup.has(row.id)?null:row)
 }
 const edges=new Map<TimelineRow,Set<TimelineRow>>()
 function connect(a:TimelineRow,b:TimelineRow){
  const set=edges.get(a)??new Set<TimelineRow>()
  set.add(b);edges.set(a,set)
 }
 for(const row of rows){
  if(lookup.get(row.id)!==row)continue
  for(const key of row.links){
   const target=lookup.get(key)
   if(!target||target===row)continue
   connect(row,target);connect(target,row)
  }
 }
 return edges
}
