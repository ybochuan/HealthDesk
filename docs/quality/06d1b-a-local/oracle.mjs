import {readFileSync} from 'node:fs'
import {strict as assert} from 'node:assert'
import {encounters,reverseLinks} from '../../../p1/web/src/encounter.ts'
import {plans} from '../../../p1/web/src/follow.ts'
import {calendarIndex} from '../../../p1/web/src/calendar.ts'
const text=x=>Buffer.from(x).toString('hex')
const fields=['date','hospital','department','doctor','reason','diagnosis','advice','revisit','note']
const visits=[],events=[],at='2026-12-29T12:00:00Z'
let n=0
for(const line of readFileSync(new URL('trace.txt',import.meta.url),'utf8').trimEnd().split('\n')){
 const [kind,id,action,prior,reason,...data]=line.split('|').map(s=>s.replaceAll('\\n','\n'))
 const operation=String(++n+100),expected=Number(prior)
 if(kind==='visit'){
  if(data.length)assert.equal(data.length,fields.length)
  const row=data.length?{...Object.fromEntries(fields.map((k,i)=>[k,data[i]])),links:[]}:null
  visits.push({edit:{id,operation,action,expected,reason,row},at})
 }else events.push({edit:{plan:id,operation,action,expected,reason,due:data[0],link:''},at})
 const records=encounters(visits),follow=plans(events,new Set())
 assert.equal(reverseLinks(records).size,0)
 const v=records.map(r=>[r.id,r.voided,...fields.map(f=>text(r.row[f])),...r.history.map(({edit:e})=>[e.operation,e.expected,e.action,text(e.reason)].join(':'))].join(','))
 const f=follow.map(p=>{
  assert.equal(p.source+p.result,'')
  return [p.id,p.state,p.due,text(p.reason),...p.history.map(({edit:e})=>[e.operation,e.expected,e.action,text(e.reason)].join(':'))].join(',')
 })
 const calendar=calendarIndex({entries:[],changes:[],events,reports:[],encounters:visits},'all','all')
 const dates=[...calendar.values()].flat().map(x=>[x.type,x.key,x.date,x.source].join(':')).sort()
 console.log([n,v.join(';'),f.join(';'),dates.join(';')].join('|'))
}
