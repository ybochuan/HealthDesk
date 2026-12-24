import test from 'node:test'
import assert from 'node:assert/strict'
import {daysInRange,startDate,review} from '../src/p4-timeline.ts'
import {facts} from '../src/visit.ts'

test('timeline preserves local dates, leap days and inclusive custom ranges',()=>{
 assert.equal(daysInRange('2024-02-28','2024-03-01'),3)
 assert.equal(startDate('2024-03-01',7),'2024-02-24')
 for(const d of ['','2023-02-29','2024-04-31','invalid'])assert.equal(daysInRange(d,'2024-12-31'),0)
 assert.equal(daysInRange('2024-03-01','2024-02-29'),0)
})
test('multi-category queries keep duplicate readings, exclude voids, and distinguish gaps from zero',()=>{
 const row=(id,date,value)=>({id,kind:'weight',date,time:'08:00',offset:480,zone:'Asia/Shanghai',values:[value],context:'',note:''})
 const entries=[row('a','2024-02-28','67.10'),row('b','2024-02-28','67.20'),row('c','2024-02-29','70')]
 const session={entries,changes:[{edit:{row:entries[2],action:'voidResult',expected:1}}],reports:[],follows:[]}
 const rows=facts(session,k=>k)
 rows.push({category:'sleep',date:'2024-02-28',value:'20'},{category:'plans',date:'2024-02-29'},{category:'sleep',date:'2024-03-01',value:'40'})
 const range={from:'2024-02-27',to:'2024-03-03',categories:['weight','sleep','plans']}
 const data=review(rows,range,'latest')
 assert.equal(data.total,4)
 assert.equal(data.together,1)
 assert.equal(data.covered,2)
 assert.deepEqual(data.visible.map(r=>r.value),['67.10','67.20','40'])
 assert.equal(review(rows,range,'together').visible.length,3)
 assert.deepEqual(review(rows,range,'gaps').gaps,[
  {start:'2024-02-27',end:'2024-02-27'},{start:'2024-02-29',end:'2024-02-29'},{start:'2024-03-02',end:'2024-03-03'}])
 assert.deepEqual(review([],range,'gaps').gaps,[{start:range.from,end:range.to}])
 assert.equal(review(rows,{...range,categories:['sleep']},'together').visible.length,0)
})
