import schema from './b2-schema.json' with {type:'json'}
export type Details=Record<string,string>
export type Row={section:number,date:string,count:number,durationMinutes:string|number,details:Details,protection:string,discomfort:string,testState:string,testedOn:string,medicationNote:string}
export const fields=Object.fromEntries(Object.entries(schema.fields).map(([k,[sections,n]])=>[k,[String(sections),Number(n)] as const]))
export const metrics=schema.metrics as [number,string][]
export const unit=(d:Details)=>metrics[Number(d.metric)-1]?.[1]??['','mm','cm','mL','°'][Number(d.unit)]
export const name=(d:Details,t:(k:string)=>string)=>d.custom||t('b2_m'+d.metric)
export function describe(k:string,d:Details,t:(k:string)=>string){
 if(k==='metric')return name(d,t)
 if(k==='reading')return d[k]+' '+unit(d)
 return fields[k][1]?d[k].split(',').map(v=>t('b2_'+k+v)).join(' · '):d[k]
}
export function stats(rows:Row[],from:string,to:string){
 const selected=rows.filter(r=>r.date>=from&&r.date<=to)
 const life=selected.filter(r=>r.section===1)
 const sum=(list:Row[])=>list.reduce((s,r)=>s+r.count,0)
 const timed=life.filter(r=>r.durationMinutes!=='')
 const minutes=timed.reduce((s,r)=>s+Number(r.durationMinutes),0)
 const yes=sum(life.filter(r=>r.protection==='yes'))
 const no=sum(life.filter(r=>r.protection==='no'))
 const calendar=new Map<string,number>()
 for(const r of life)calendar.set(r.date,(calendar.get(r.date)??0)+r.count)
 const events=rows.flatMap(r=>{
  const out:{date:string,kind:number,value:string}[]=[]
  if(r.section===4||r.testState!=='notTested')out.push({date:r.testedOn||r.date,kind:4,value:r.testState})
  if(r.section===6||r.medicationNote)out.push({date:r.date,kind:6,value:r.medicationNote})
  return out
 }).filter(r=>r.date>=from&&r.date<=to).sort((a,b)=>b.date.localeCompare(a.date))
 return {events,calendar,values:{count:sum(life),total:timed.length?minutes:'—',mean:timed.length?(minutes/sum(timed)).toFixed(1):'—',protected:yes,unprotected:no,coverage:yes+no?(100*yes/(yes+no)).toFixed(1)+'%':'—',discomfort:sum(life.filter(r=>r.discomfort==='yes'))+selected.filter(r=>r.section===2&&(r.discomfort==='yes'||r.details.signs||r.details.comfort==='3')).length}}
}
