import test from 'node:test'
import assert from 'node:assert/strict'
import {offsets,cases,completedDays,summary} from '../src/episode.ts'
import {calendarIndex} from '../src/calendar.ts'
import {facts,numbered} from '../src/visit.ts'
const event=(id,row,action='create')=>({edit:{id,row,action}})
const course={kind:'course',name:'Sample',start:'2026-12-30',end:'2027-01-02',source:'self',note:'private'}
const symptom={kind:'symptom',parent:'a',date:'2027-01-01',time:'09:30',level:'mild',name:'Synthetic',note:'private'}
const events=[event('a',course),event('b',{...course,start:'2027-01-05',end:null}),event('p',symptom),event('q',{...symptom,date:'2026-12-31'})]
const data={entries:[],reports:[],changes:[],events:[],follows:[],episodes:events}
test('independent recurrences, confirmed inclusive duration and historical cutoff',()=>{
 const all=cases(events)
 assert.equal(all.length,2)
 assert.equal(completedDays(course,'2027-01-01'),null)
 assert.equal(completedDays(course,'2027-01-02'),4)
 assert.equal(completedDays({...course,end:course.start},course.start),1)
 assert.deepEqual(summary(all,'2027-01-05'),{open:1,closed:1,total:2})
 assert.deepEqual(all.find(c=>c.id==='a').points.map(p=>p.id),['q','p'])
})
test('calendar projects one episode across year boundary and limits ongoing dates',()=>{
 const dates=['2026-12-30','2026-12-31','2027-01-01','2027-01-02','2027-01-03','2027-01-05','2027-01-06']
 const index=calendarIndex(data,'episode','manual',dates,'2027-01-05')
 assert.deepEqual([...index.keys()].sort(),dates.filter(d=>!['2027-01-03','2027-01-06'].includes(d)))
 assert.equal(new Set(dates.slice(0,4).map(d=>index.get(d)[0].key)).size,1)
 assert.equal(calendarIndex(data,'episode','PDF',dates).size,0)
})
test('overlap summary only includes in-range symptoms and links consented items',()=>{
 const rows=facts(data,k=>k,'2027-01-01','2027-01-01')
 assert.equal(rows.length,2)
 assert.equal(rows[1].value,'epOngoing')
 assert.equal(rows[1].context,'epContinued')
 const output=numbered(rows,new Set())
 assert.equal(output[0].related,'#2')
 assert.ok(output.every(r=>!r.note))
 assert.equal(numbered(rows.slice(0,1),new Set())[0].related,'')
})
test('void hides children, restore retains corrected symptoms and respects individually voided points',()=>{
 const edits=[...events,event('p',{...symptom,level:'gone'},'correct'),event('q',null,'voidResult'),event('a',null,'voidResult')]
 const read=()=>facts({...data,episodes:edits},k=>k)
 assert.equal(read().length,1)
 edits.push(event('a',null,'reinstate'))
 assert.equal(read().length,3)
 assert.ok(read().some(r=>r.value==='ep_gone'))
})


test('local symptom times reject skipped clocks and expose both repeated offsets',()=>{
 const original=process.env.TZ
 try{
  process.env.TZ='America/New_York'
  assert.deepEqual(offsets('2026-03-08','02:30'),[])
  assert.deepEqual(offsets('2026-11-01','01:30'),[-240,-300])
  assert.deepEqual(offsets('2026-12-01','09:30'),[-300])
 }finally{
  if(original===undefined)delete process.env.TZ
  else process.env.TZ=original
 }
})
