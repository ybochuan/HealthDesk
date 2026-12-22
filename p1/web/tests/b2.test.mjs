import test from 'node:test'
import assert from 'node:assert/strict'
import messages from '../src/b2-messages.ts'
import {fields,metrics,stats,unit} from '../src/b2.ts'
const entry={date:'2026-01-01',count:2,durationMinutes:0,section:1,protection:'yes',testState:'notTested',details:{}}
test('B2 counts activity only, preserving zero and excluding missing protection',()=>{
 const s=stats([entry,{...entry,durationMinutes:'',count:1,protection:'unknown'}, {...entry,section:9},{...entry,section:4,testState:'pending'},{...entry,section:6}],entry.date,entry.date)
 assert.equal(s.values.count,3)
 assert.equal(s.values.coverage,'100.0%')
 assert.equal(s.values.mean,'0.0')
 assert.equal(s.calendar.get(entry.date),3)
 assert.deepEqual(s.events.map(e=>e.kind),[4,6])
})
test('B2 screening follows test date independently and missing stays missing',()=>{
 const s=stats([{...entry,testState:'negative',testedOn:'2026-01-11'}],'2026-01-10','2026-01-11')
 assert.equal(s.values.total,'—')
 assert.equal(s.values.coverage,'—')
 assert.equal(s.events[0].value,'negative')
 assert.equal(unit({metric:'10'}),'mL')
 assert.equal(unit({metric:'15'}),'mm')
 assert.equal(unit({unit:'2'}),'cm')
})

test('B2 bilingual section, field, option and metric labels cover the shared schema',()=>{
 const label=k=>assert.ok(messages['b2_'+k]?.length===2&&messages['b2_'+k].every(x=>x.trim()),k)
 for(let i=1;i<=9;i++)label('tab'+i)
 for(const [key,[sections,n]] of Object.entries(fields)){
  assert.match(sections,/^[1-69]+$/)
  label(key)
  for(let i=1;i<=n;i++)label(key+i)
 }
 assert.equal(metrics.length,29)
 metrics.forEach(([group,u],i)=>{
  assert.ok(group===1||group===2)
  assert.ok(['cm','mm','mL','°'].includes(u))
  label('m'+(i+1))
 })
})
