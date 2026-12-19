import test from 'node:test'
import assert from 'node:assert/strict'
import {encounters,relations,reverseLinks} from '../src/encounter.ts'
import {facts,numbered,scope} from '../src/visit.ts'
import {calendarIndex} from '../src/calendar.ts'
const date='2026-12-19'
const event=(id,row,action='create')=>({edit:{id,row,action}})
const row={date,hospital:'Test clinic',department:'Dept',doctor:'Private doctor',reason:'Synthetic',diagnosis:'Private text',advice:'Original advice',revisit:'Later',note:'Personal',links:['report:r','episode:e','symptom:s','plan:p']}
const episodes=[event('e',{kind:'course',start:date,name:'Test',source:'self',end:null,note:''}),event('s',{kind:'symptom',parent:'e',date,time:'08:00',name:'Test',level:'mild',note:''})]
const reports=[{id:'r',name:'sample.pdf',candidates:[],decisions:[]}]
const follows=[{edit:{plan:'p',action:'create',reason:'Review',due:date,link:''}}]
const data={episodes,reports,follows,events:follows,encounters:[event('a',row)],entries:[],changes:[]}
test('many-to-many visit links follow corrections and hide voided visits without changing reports',()=>{
 const events=[event('a',row),event('b',row),event('a',{...row,links:['plan:p']},'correct')]
 assert.equal(reverseLinks(encounters(events)).get('plan:p').length,2)
 assert.equal(reverseLinks(encounters(events)).get('report:r')[0].id,'b')
 events.push(event('b',null,'voidResult'))
 assert.equal(reverseLinks(encounters(events)).has('report:r'),false)
 events.push(event('b',null,'reinstate'))
 assert.equal(reverseLinks(encounters(events)).get('report:r')[0].id,'b')
})
test('episode void invalidates symptom link and restore recovers it, postponed plan keeps identity',()=>{
 const source=[...episodes,event('e',null,'voidResult')]
 const links=relations(source,reports,follows)
 assert.equal(links.get('episode:e').active,false)
 assert.equal(links.get('symptom:s').active,false)
 assert.equal(links.get('report:r').active,true)
 const updated=relations([...source,event('e',null,'reinstate')],reports,[...follows,{edit:{action:'postpone',plan:'p',due:'2027-01-01'}}])
 assert.equal(updated.get('symptom:s').active,true)
 assert.equal(updated.get('plan:p').date,'2027-01-01')
})
test('summary only numbers included facts, no unreviewed lab, private text requires explicit note consent',()=>{
 const all=facts(data,k=>k)
 assert.equal(all.some(r=>r.category==='labs'),false)
 const subset=scope(all,date,date,['encounter'])
 const result=numbered(subset,new Set())[0]
 assert.equal(result.related,'')
 assert.equal(result.note,'')
 const withConsent=numbered(all,new Set([result.id+':diagnosis'])).find(r=>r.category==='encounter')
 assert.match(withConsent.note,/Private text/)
 assert.doesNotMatch(withConsent.note,/Private doctor|Original advice/)
 assert.equal('privateFields' in withConsent,false)
 assert.equal(withConsent.related.match(/#/g).length,3)
 assert.equal(calendarIndex(data,'encounter','manual').get(date)[0].record.id,'a')
})
