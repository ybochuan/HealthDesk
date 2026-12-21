export type Period = {
  start:string
  end:string|null
  confirmed:boolean
  gap:'complete'|'missing'|'uncertain'
  notes:string
  summary:string
}

// Calendar dates are independent of daylight saving changes.
const days = (start:string,end:string) => (Date.parse(end+'T00:00:00Z')-Date.parse(start+'T00:00:00Z'))/86400000
export const duration = (period:Period,today:string) => days(period.start,period.end??today)+1
export const covers = (period:Period,date:string,today:string) => period.start<=date && date<=(period.end??today)
export function cycleStats(records:{period?:Period|null;voided:boolean}[]) {
  const active=records.flatMap(r=>r.period&&!r.voided?[r.period]:[]).sort((a,b)=>a.start.localeCompare(b.start))
  const intervals=active.slice(1).map((p,i)=>{
    const previous=active[i]!
    const excluded=!previous.confirmed||!p.confirmed?'cyUnknown':
      p.gap==='missing'?'cyMissing':p.gap==='uncertain'?'cyUncertain':''
    return {from:previous.start,to:p.start,excluded,days:excluded?null:days(previous.start,p.start)}
  })
  const samples=intervals.flatMap(row=>row.days===null?[]:[row.days])
  return {intervals,count:samples.length,average:samples.length?Math.round(10*samples.reduce((a,b)=>a+b,0)/samples.length)/10:null}
}
