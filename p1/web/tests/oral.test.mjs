import test from 'node:test'
import assert from 'node:assert/strict'
import {arches,project,stats,kinds} from '../src/oral.ts'
import {calendarIndex} from '../src/calendar.ts'
import messages from '../src/oral-messages.ts'
test('C2 jaws follow the patient orientation and distinct permanent and primary codes',()=>{
 assert.deepEqual(arches(false)[0],[18,17,16,15,14,13,12,11,21,22,23,24,25,26,27,28])
 assert.deepEqual(arches(true)[1],[85,84,83,82,81,71,72,73,74,75])
 assert.equal(new Set([...arches(true).flat(),...arches(false).flat()]).size,52)
 for(const kind of kinds)assert.equal(messages['oral_'+kind].length,2)
})
const event=(id,action,kind,seconds=null,date='2026-01-01')=>({change:{id,action,row:kind?{kind,seconds,date,time:'12:00'}:null}})
test('C2 latest records, revisions, missing duration and zero stay separate',()=>{
 const events=[event('a','create','brush',120),event('a','edit','brush',0),event('b','create','brush'),event('c','create','floss'),event('d','create','brush',90,'2025-12-25'),event('a','void')]
 const before=stats(project(events),'2026-01-01',7)
 assert.equal(before.timed,0)
 assert.equal(before.brushes,1)
 assert.equal(before.floss,1)
 events.push(event('a','restore'))
 const items=project(events)
 const after=stats(items,'2026-01-01',7)
 assert.equal(after.brushes,2)
 assert.equal(after.seconds,0)
 assert.equal(after.timed,1)
 assert.equal(after.days[0].count,undefined)
 assert.equal(after.days.at(-1).count,2)
 assert.equal(items.find(e=>e.id==='a').history.length,4)
})
test('C2 calendar items respect category and source',()=>{
 const data={entries:[],changes:[],reports:[],events:[],oral:[{id:'a',date:'2026-01-01',kind:'brush',time:'09:00'}]}
 assert.equal(calendarIndex(data,'oralHealth','manual').get('2026-01-01')[0].oral.id,'a')
 assert.equal(calendarIndex(data,'oralHealth','CSV').size,0)
 assert.equal(calendarIndex(data,'lifestyle','manual').size,0)
})
