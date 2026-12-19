import test from 'node:test'
import assert from 'node:assert/strict'
import {activities,activityWeek,boundaries,parts} from '../src/activity.ts'
import {calendarIndex} from '../src/calendar.ts'
import {facts} from '../src/visit.ts'
const moment=(date,time,offset=480)=>({date,time,offset,zone:'Asia/Shanghai'})
const row={kind:'run',intensity:'moderate',distance:'3.040',steps:'4200',note:'synthetic',start:moment('2026-12-13','23:45'),end:moment('2026-12-14','00:30'),midnights:[480]}
const events=[{edit:{id:'one',action:'create',row}}]
const data={activities:events,events:[],entries:[],changes:[],reports:[],follows:[]}
test('Sunday session counts once and contributes minutes to both weeks',()=>{
 const records=activities(events)
 const a=activityWeek(records,'2026-12-13'),b=activityWeek(records,'2026-12-14')
 assert.deepEqual([a.total,a.count,a.km,a.steps],[15,1,3.04,4200])
 assert.deepEqual([b.total,b.count,b.km,b.steps],[30,0,null,null])
 assert.equal(b.days[0].minutes,30)
 const exportRows=facts(data,k=>k)
 assert.equal(exportRows.length,1)
 assert.equal(exportRows[0].value,'45')
 assert.match(exportRows[0].context,/3\.040 km/)
})
test('both calendar days link to one record, correction to midnight removes second day, void and restore replay',()=>{
 const rows=[...events]
 const calendar=()=>calendarIndex({...data,activities:rows},'activity','manual')
 assert.deepEqual([...calendar().values()].map(([item])=>[item.key,item.minutes]),[['one',15],['one',30]])
 assert.equal(calendarIndex(data,'activity','PDF').size,0)
 rows.push({edit:{id:'one',action:'correct',row:{...row,end:moment('2026-12-14','00:00')}}})
 assert.equal(calendar().size,1)
 rows.push({edit:{id:'one',action:'voidResult'}})
 assert.equal(calendar().size,0)
 rows.push({edit:{id:'one',action:'reinstate'}})
 assert.equal(calendar().size,1)
})
test('stored midnight offsets preserve a 23 hour spring day',()=>{
 const midnights=boundaries('2026-03-07','2026-03-09',date=>date==='2026-03-08'?-300:-240)
 assert.deepEqual(parts({...row,start:moment('2026-03-07','23:30',-300),end:moment('2026-03-09','00:15',-240),midnights}).map(p=>p.minutes),[30,1380,15])
})
