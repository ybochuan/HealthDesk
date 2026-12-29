import {readFileSync} from 'node:fs'
import {kinds,valid,trend,calendarRows,units} from '../../../p1/web/src/lifestyle.ts'
import assert from 'node:assert/strict'
assert.equal(units.water,'mL')
const lines=readFileSync(new URL('vectors.tsv',import.meta.url),'utf8').trimEnd().split('\n').map(s=>s.split('\t'))
for(const kind of kinds){
 const items=lines.filter(r=>r[0]===kind).map(([,date,time,v])=>({date,time,value:v==='?'?null:v,note:''}))
 assert.ok(items.every(r=>valid(r,kind,'2024-03-01T01:00')))
 const template={kind,enabled:true}
 const book={templates:{x:template},entries:Object.fromEntries(items.map((reading,i)=>['e'+i,{reading,metric:'x',voided:false,batch:null}]))}
 const out=calendarRows(book)
 for(const r of out)console.log([kind,r.id,r.date,r.time,r.value??'?'].join('|'))
 template.enabled=false
 assert.equal(calendarRows(book).length,0)
 const sorted=[...items].reverse().sort((a,b)=>(b.date+b.time).localeCompare(a.date+a.time))
 for(const d of trend(sorted,kind,'2024-03-01',4))
   console.log([kind,d.date,d.value??'?',d.unknown,d.values.join(',')].join('|'))
}
