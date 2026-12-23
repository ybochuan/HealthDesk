import test from 'node:test'
import assert from 'node:assert/strict'
import {sources,defaults,regions} from '../src/body-links.ts'
const date='2026-12-22'
test('Body region IDs keep the original five mappings and do not infer new metrics',()=>{
 assert.equal(regions.length,11)
 assert.deepEqual(defaults().slice(0,5),[['temp'],['pulse'],['bp'],['glucose'],['weight']])
 assert.ok(defaults().slice(5).every(a=>!a.length))
})
test('Body sources use the current confirmed result and exclude void, skipped and future rows',()=>{
 const row={date,metric:'demo',value:'1',unit:'x'}
 const reports=[{id:'r',name:'sample',decisions:[{index:0,row,skip:true},{index:1,row},{index:2,row}],
  revisions:[{change:{index:1,action:'voidResult'}},{change:{index:2,action:'correct',row:{...row,value:'1.30'}}}]}]
 const visits=[{id:'v',row:{date:'2026-12-23'}},{id:'w',row:{date},voided:true}]
 const rows=sources([],visits,reports,date)
 assert.deepEqual(rows.map(r=>r.key),['report:r:2'])
 assert.match(rows[0].name,/1\.30 x/)
})
test('Voiding the course removes its symptom until reinstatement',()=>{
 const events=[{edit:{id:'a',row:{kind:'course',start:date}}},{edit:{id:'b',row:{kind:'symptom',parent:'a',date}}}]
 const keys=()=>sources(events,[],[],date).map(r=>r.key)
 assert.deepEqual(keys(),['episode:a','symptom:b'])
 events.push({edit:{id:'a',action:'voidResult'}})
 assert.deepEqual(keys(),[])
 events.push({edit:{id:'a',action:'reinstate'}})
 assert.deepEqual(keys(),['episode:a','symptom:b'])
})
