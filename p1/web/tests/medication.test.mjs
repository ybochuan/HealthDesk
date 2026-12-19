import test from 'node:test'
import assert from 'node:assert/strict'
import {medications,medLinks,medBacklinks} from '../src/medication.ts'
import {calendarIndex} from '../src/calendar.ts'
import {facts,scope,numbered} from '../src/visit.ts'
const date='2026-12-19'
const event=(id,row,action='create',operation=id)=>({edit:{id,row,action,operation}})
const dose={kind:'medication',date,time:'08:00',utc:date+'T08:00Z',name:'Sample A',dose:'0.50 unit',frequency:'Private frequency',adherence:'yes',start:'2026-12-15',end:'',stop:'',zone:'UTC',note:'Private',links:['encounter:v@v','episode:e','symptom:s']}
const reaction={kind:'reaction',date,time:'08:30',utc:date+'T08:30Z',name:'Observation',zone:'UTC',note:'Private',links:['medication:d']}
const visit={date,hospital:'Clinic',advice:'Original text',links:[]}
const episodes=[event('e',{kind:'course',start:date,name:'Test',source:'self',end:null,note:''}),event('s',{kind:'symptom',parent:'e',date,time:'07:00',name:'Test',level:'mild',note:''})]
const data={entries:[],reports:[],changes:[],events:[],follows:[],episodes,encounters:[event('v',visit)],medications:[event('d',dose),event('r',reaction)]}
test('actual doses are distinct, frequency and course dates never generate additional doses',()=>{
 const index=calendarIndex({...data,medications:[...data.medications,event('d2',dose)]},'medication','all')
 assert.equal(index.size,1)
 assert.equal(index.get(date).length,2)
 assert.equal(calendarIndex(data,'reaction','manual').get(date)[0].record.id,'r')
 assert.equal(calendarIndex({...data,medications:[]},'medication','all').size,0)
})
test('reaction survives voiding the dose, restoring it recovers the reference',()=>{
 const events=[...data.medications,event('d',null,'voidResult')]
 const read=()=>facts({...data,medications:events},k=>k)
 assert.equal(read().find(r=>r.category==='reaction').links.length,0)
 assert.equal(read().some(r=>r.category==='medication'),false)
 events.push(event('d',null,'reinstate'))
 assert.deepEqual(read().find(r=>r.category==='reaction').links,['d@3'])
 assert.equal(medBacklinks(medications(events)).get('medication:d')[0].id,'r')
})
test('advice revisions preserve original wording and require explicit relinking',()=>{
 const encounters=[...data.encounters,event('v',{...visit,advice:'Revised text'},'correct','second')]
 const targets=medLinks(episodes,encounters,medications(data.medications))
 assert.equal(targets.get('encounter:v@v').active,false)
 assert.match(targets.get('encounter:v@v').label,/Original text/)
 assert.equal(targets.get('encounter:v@second').active,true)
 const med=facts({...data,encounters},k=>k).find(r=>r.category==='medication')
 assert.deepEqual(med.links,['e@1','s@1'])
})
test('separate consent and in-scope links, no private notes or out-of-range dates',()=>{
 const all=facts(data,k=>k,date,date)
 const only=numbered(scope(all,date,date,['reaction']),new Set())
 assert.equal(only[0].related,'')
 assert.doesNotMatch(JSON.stringify(only),/Sample A|Original text|Private/)
 const selected=numbered(all,new Set(['d@1:frequency','d@1:start']))
 const med=selected.find(r=>r.category==='medication')
 assert.equal(med.context,'0.50 unit')
 assert.match(med.note,/Private frequency/)
 assert.doesNotMatch(med.note,/2026-12-15/)
 assert.equal(med.related.match(/#/g).length,3)
})
