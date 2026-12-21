import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {parseSleepCsv,sleepHeader,zoneHeader,overlap,sourceKey} from '../src/sleepCsv.ts'
import {sleeping,sleepWeek,sleepSources,sleepBatches,duration} from '../src/sleep.ts'
import {schedule} from '../src/routine.ts'
import {facts} from '../src/visit.ts'
import {calendarIndex} from '../src/calendar.ts'

const sample=readFileSync(new URL('./fixtures/sleep.csv',import.meta.url),'utf8')
const rows=parseSleepCsv(sample,'sleep.csv')
const parse=(start,end,zone='America/New_York')=>parseSleepCsv(sleepHeader+','+zoneHeader+'\nWatch,v1,a,night,'+start+','+end+','+zone,'sample.csv')[0]
test('sleep devices and algorithm versions stay distinct and a separate nap does not overlap',()=>{
 assert.equal(rows.length,4)
 assert.equal(new Set(rows.map(x=>sourceKey(x.source))).size,4)
 assert.equal(duration(rows[0].row),420)
 assert.equal(duration(rows[1].row),390)
 assert(overlap(rows[0].row,rows[2].row))
 assert(!overlap(rows[1].row,rows[3].row))
 assert.equal(sourceKey(rows[0].source),sourceKey({...rows[0].source,file:'copy.csv',index:8}))
})
test('sleep CSV rejects gaps, unqualified times, invalid dates and invalid structure',()=>{
 const start='2026-03-07T23:00:00-05:00'
 for(const end of ['2026-03-08T02:30:00-05:00','2026-03-08T02:30:00-04:00','2026-03-08T07:00:00','2026-03-08T07:00:03-04:00','2026-02-30T07:00:00-05:00']){
  assert.equal(parse(start,end,'America/New_York,America/New_York').error,'import.sleepCsvTimeInvalid')
 }
 assert.throws(()=>parseSleepCsv('bad,header\na,b','sleep.csv'),/import\.sleepCsvInvalid/)
 assert.throws(()=>parseSleepCsv(sleepHeader+'\n'+'a,b,c,nap,x,y\n'.repeat(101),'sleep.csv'),/import\.sleepCsvInvalid/)
 assert.equal(parseSleepCsv(sleepHeader+'\nA,,s-1,night,x,y','x.csv')[0].error,'import.sleepCsvInvalid')
})
test('fold and travel use actual endpoint instants and the local wake date',()=>{
 const fold=parse('2026-11-01T01:30:00-04:00','2026-11-01T01:30:00-05:00','America/New_York,America/New_York')
 assert.equal(duration(fold.row),60)
 const travel=parse('2026-12-19T23:00:00-08:00','2026-12-20T10:00:00-05:00','America/Los_Angeles,America/New_York')
 assert.equal(duration(travel.row),480)
 assert.equal(travel.row.end.date,'2026-12-20')
})
const event=(action,operation,item,reason='batch',id='night')=>({edit:{id,action,operation,row:item?.row??null,reason},source:item?.source})
const target={bed:'23:00',wake:'07:00',window:10}
const plans=[{edit:{date:'2026-03-01',rule:{kind:'plan',weekday:target,weekend:target}}}]
const date='2026-03-08'
test('changing primary updates review, routine, calendar and summary once, void and restore retain choice',()=>{
 const events=[event('sleepImport','a',rows[0]),event('sleepLink','b',rows[1]),event('sleepLink','c',rows[2]),event('sleepImport','d',rows[3],'batch','nap')]
 const data={sleeps:events,entries:[],changes:[],events:[],reports:[],follows:[],routines:plans}
 const week=()=>sleepWeek(sleeping(events),date).at(-1)
 const review=()=>schedule(plans,events).review(date)
 const summary=()=>facts(data,k=>k).filter(f=>f.category==='sleep')
 assert.deepEqual(week(),{date,night:420,nap:30,count:2})
 assert.equal(review().inside,1)
 events.push(event('sleepSelect','switch',{row:rows[1].row},'b'))
 assert.equal(week().night,390)
 assert.equal(review().inside,0)
 assert.equal(review().valid,1)
 assert.equal(sleepSources(sleeping(events).find(e=>e.id==='night')).length,3)
 assert.equal(calendarIndex(data,'sleep','CSV').get(date).length,2)
 assert.equal(calendarIndex(data,'sleep','manual').size,0)
 assert.equal(summary().find(f=>f.id==='night').value,'390')
 assert.doesNotMatch(JSON.stringify(summary()),/Watch A|sleep.csv/)
 events.push(event('voidResult','void',null,'review'))
 assert.equal(review().valid,0)
 assert.equal(week().night,0)
 assert.equal(summary().length,1)
 events.push(event('reinstate','restore',null,'review'))
 assert.equal(review().valid,1)
 assert.equal(week().night,390)
 assert.equal(sleepBatches(events)[0].conflicts.length,2)
})
test('undo returns linked manual sleep to its original reading and removes independent records',()=>{
 const events=[event('create','manual',{row:rows[0].row},''),event('sleepLink','b',rows[1]),event('sleepImport','d',rows[3],'batch','nap'),event('sleepSelect','switch',{row:rows[1].row},'b')]
 assert.equal(sleepBatches(events)[0].conflicts.length,0)
 events.push(event('sleepUndo','undo',{row:rows[0].row}),event('sleepUndo','undo2',null,'batch','nap'))
 assert.equal(sleepBatches(events).length,0)
 const records=sleeping(events)
 assert.equal(records.length,1)
 assert.equal(records[0].primary.edit.operation,'manual')
 assert.equal(sleepSources(records[0]).length,1)
})
