import test from 'node:test'
import assert from 'node:assert/strict'
import {periods,sourceOf,addPrompt,daysInRange,startDate,review} from '../src/p4-timeline.ts'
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

test('calendar pairs exclude the anchor cycle and span leap and year boundaries',()=>{
 const r={from:'2024-02-28',to:'2024-03-01'}
 assert.deepEqual(periods(r,'range'),{previous:{from:'2024-02-25',to:'2024-02-27'},current:r})
 assert.deepEqual(periods(r,'month'),{previous:{from:'2024-01-01',to:'2024-01-31'},current:{from:'2024-02-01',to:'2024-02-29'}})
 assert.deepEqual(periods(r,'quarter'),{previous:{from:'2023-07-01',to:'2023-09-30'},current:{from:'2023-10-01',to:'2023-12-31'}})
 assert.deepEqual(periods(r,'year').current,{from:'2023-01-01',to:'2023-12-31'})
 assert.equal(periods({from:'1000-01-01',to:'1000-01-01'},'range'),null)
 assert.equal(periods({from:r.to,to:r.from},'month'),null)
})
test('source navigation follows exact records and the underlying sleep for routines',()=>{
 const link=(category,id,links=[])=>sourceOf({category,id,links})
 assert.deepEqual(link('labs','abc:7@3'),{type:'labs',id:'abc',index:7})
 assert.deepEqual(link('routine','routine-2024-03-01',['night']),{type:'sleep',id:'night'})
 assert.deepEqual(link('episode','point@1',['parent@2']),{type:'symptom',id:'point'})
 for(const type of ['bp','sleep','reaction','medication','episode','activity','encounter'])
  assert.deepEqual(link(type,'abc@4'),{type,id:'abc'})
})
test('visit prompts preserve edits, reject duplicates and never truncate a question',()=>{
 assert.equal(addPrompt('edited','second'),'edited\nsecond')
 assert.equal(addPrompt('edited\nsecond','second'),'edited\nsecond')
 const text='a'.repeat(239)
 assert.equal(addPrompt(text,'b'),text)
})
