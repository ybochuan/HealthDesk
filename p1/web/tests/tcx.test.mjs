import test from 'node:test'
import * as tcx from '../src/tcx.ts'
import assert from 'node:assert/strict'
import {summarize,compare,matchingRecords,statisticalSpan} from '../src/tcx.ts'
import {activityWeek,activities,importBatches,sources} from '../src/activity.ts'
import {calendarIndex} from '../src/calendar.ts'
import {facts} from '../src/visit.ts'

const lap={start:'2026-12-20T23:50:00+08:00',seconds:'600.000',metres:'1000.050',steps:'1234'}
function candidate(start=lap.start,device='Device A'){
 const laps=[{...lap,start}]
 return {sport:'Running',id:'2026-12-20T15:50:00Z',device,laps,...summarize(laps)}
}
test('TCX preserves raw values and splits at the source midnight, excluding the exact endpoint',()=>{
 const row=candidate()
 assert.deepEqual(row.parts,[{date:'2026-12-20',seconds:600}])
 assert.equal(row.finish,'2026-12-21T00:00:00+08:00')
 assert.equal(row.laps[0].metres,'1000.050')
 const two=summarize([lap,{...lap,start:'2026-12-21T00:01:00+08:00',seconds:'120.125',steps:'',metres:''}])
 assert.equal(two.metres,null)
 assert.equal(two.steps,null)
 assert.equal(two.seconds,720.125)
 assert.equal(two.parts[1].seconds,180.125)
 assert.equal(two.finish,'2026-12-21T00:03:00.125+08:00')
 assert.equal(summarize([{...lap,metres:'0'}]).metres,0)
})
test('TCX rejects ambiguous times, invalid values and inconsistent lap sequences',()=>{
 for(const start of ['','2026-02-30T00:00:00Z','2026-12-20T23:50:00','2026-12-20T23:50:00+14:30']){
  assert.throws(()=>candidate(start),/import\.tcxTimeInvalid/)
 }
 assert.throws(()=>summarize([{...lap,seconds:'0'}]),/import\.tcxTimeInvalid/)
 for(const field of [{seconds:'Infinity'},{steps:'1.2'},{metres:'-1'},{seconds:'1e100'}]){
  assert.throws(()=>summarize([{...lap,...field}]),/import\.tcxInvalid/)
 }
 assert.throws(()=>summarize([lap,lap]),/import\.tcxTimeInvalid/)
 assert.throws(()=>summarize([lap,{...lap,start:'2026-12-21T00:00:00Z'}]),/import\.tcxTimeInvalid/)
})
test('TCX separates repeat, revised, overlapping device and independent equal distance',()=>{
 const row=candidate()
 assert.equal(compare(row,candidate()),'tcxRepeat')
 assert.equal(compare(row,candidate('2026-12-20T15:51:00Z')),'tcxRevision')
 assert.equal(compare(row,candidate('2026-12-20T15:51:00Z','B')),'tcxOverlap')
 assert.equal(compare(row,candidate('2026-12-20T16:00:00Z','B')),null)
})
test('TCX comparison uses saved offsets and ignores voided records without changing totals',()=>{
 const point=time=>({date:'2026-12-20',time,offset:0,zone:'UTC'})
 const row={start:point('15:40'),end:point('15:51'),distance:'1',steps:'',midnights:[]}
 const records=[{row,voided:false},{row,voided:true}]
 const before=activityWeek(records,'2026-12-20')
 assert.deepEqual(matchingRecords(candidate(),records),[records[0]])
 assert.deepEqual(activityWeek(records,'2026-12-20'),before)
})

const point=(date,time,offset)=>({date,time,offset,zone:'UTC'})
const first={kind:'run',intensity:'unknown',steps:'',note:'',distance:'2.200',start:point('2026-12-20','23:50',480),end:point('2026-12-21','00:05',480),midnights:[480]}
const second={...first,distance:'',start:point('2026-12-20','15:51',0),end:point('2026-12-20','16:06',0),midnights:[]}
const event=(operation,action,row,reason,device)=>({edit:{id:'run',operation,action,row,reason},tcx:device?{device,file:'private.tcx'}:undefined})
test('one primary drives weekly totals, calendar, export and undo across midnight',()=>{
 const events=[event('a','tcxImport',first,'batch','A'),event('b','tcxAttach',second,'batch','B')]
 const data={activities:events,events:[],entries:[],changes:[],reports:[],follows:[]}
 const week=date=>activityWeek(activities(events),date)
 const calendar=()=>calendarIndex(data,'activity','TCX')
 assert.equal(week('2026-12-20').total,10)
 assert.equal(week('2026-12-21').total,5)
 assert.equal(calendar().size,2)
 assert.equal(week('2026-12-20').count,1)
 assert.equal(week('2026-12-20').km,2.2)
 events.push(event('c','tcxSelect',second,'b'))
 assert.equal(calendar().size,1)
 assert.equal(week('2026-12-20').total,15)
 assert.equal(week('2026-12-21').total,0)
 assert.equal(week('2026-12-20').km,null)
 const summary=facts(data,k=>k)
 assert.equal(summary.length,1)
 assert.equal(summary[0].source,'TCX')
 assert.equal(summary[0].time,'15:51')
 assert.doesNotMatch(JSON.stringify(summary),/private.tcx/)
 events.push(event('d','tcxUndo',null,'batch'))
 assert.equal(calendar().size,0)
 assert.equal(facts(data,k=>k).length,0)
 assert.equal(week('2026-12-20').count,0)
 assert.equal(importBatches(events).length,0)
})
test('linked manual activity survives undo, later changes block a batch',()=>{
 const events=[event('a','create',first,''),event('b','tcxAttach',second,'batch','B'),event('c','tcxSelect',second,'b')]
 assert.equal(sources(activities(events)[0]).length,2)
 assert.equal(importBatches(events)[0].conflicts.length,0)
 const corrected=event('change','correct',{...second,note:'manual'},'review')
 assert.deepEqual(importBatches([...events,corrected])[0].conflicts,[corrected])
 events.push(event('d','tcxUndo',first,'batch'))
 const [record]=activities(events)
 assert.equal(record.primary.edit.operation,'a')
 assert.equal(sources(record).length,1)
 assert.deepEqual(record.row,first)
})
test('statistical preview uses the file offset and rounds elapsed time, with a minimum minute',()=>{
 const row=candidate('2026-12-20T23:59:59.900-04:00')
 const span=statisticalSpan({...row,end:row.start+1000})
 assert.equal(span.minutes,1)
 assert.equal(span.from,'2026-12-20 23:59')
 assert.equal(span.to,'2026-12-21 00:00')
})

test('TCX batch conflicts match the backend source rules, not display overlap',()=>{
 const repeated=candidate()
 const item=(key,hash,index,row=repeated)=>({key,hash,index,row})
 const keep=item('keep','digest-a',1)
 const copied=item('copy','digest-b',2)
 const slot=item('slot','digest-a',1,candidate(lap.start,'Different device'))
 const variant=item('revised','digest-c',1,{...repeated,laps:[{...lap,seconds:'601'}]})
 assert.deepEqual([...tcx.batchDuplicateKeys([keep,copied,slot,variant])].sort(),['copy','keep','slot'])
 assert.deepEqual([...tcx.batchDuplicateKeys([keep,variant])],[])
 assert.deepEqual([...tcx.batchDuplicateKeys([copied])],[])
})
test('TCX repeats are detected even when device names are missing',()=>{
 const row=candidate(lap.start,'')
 const keys=tcx.batchDuplicateKeys([{key:'a',hash:'a',index:1,row},{key:'b',hash:'a',index:2,row}])
 assert.deepEqual([...keys].sort(),['a','b'])
})
