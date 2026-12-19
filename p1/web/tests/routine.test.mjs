import test from 'node:test'
import assert from 'node:assert/strict'
import {schedule} from '../src/routine.ts'
import {calendarIndex} from '../src/calendar.ts'
import {facts} from '../src/visit.ts'
const date='2026-12-19'
const weekday={bed:'22:30',wake:'06:30',window:15}
const weekend={bed:'23:50',wake:'08:00',window:20}
const plan=(date,work=weekday,rest=weekend)=>({edit:{date,rule:{kind:'plan',weekday:work,weekend:rest}}})
const plans=[plan('2026-12-16')]
const night=(id,start,time,wake,end=date,kind='night')=>({edit:{id,action:'create',row:{kind,start:{date:start,time},end:{date:end,time:wake}}}})
const a=night('first',date,'00:10','07:40')
const b=night('second',date,'09:00','09:20')
test('wake day chooses weekend, midnight deviations include date and both boundaries',()=>{
 const view=schedule(plans,[a])
 assert.deepEqual(view.day(date).deviation,{bed:20,wake:-20,inside:true})
 const {valid,inside,missing,unplanned}=view.review(date)
 assert.deepEqual([valid,inside,missing,unplanned],[1,1,3,3])
 assert.equal(schedule(plans,[night('late',date,'00:11','08:00')]).day(date).status,'rtOutside')
})
test('effective plan versions cannot change an earlier night, same-date pause is explicit',()=>{
 const fri=night('fri','2026-12-17','22:30','06:30','2026-12-18')
 const changed=[...plans,plan('2026-12-21',{...weekday,bed:'23:00'})]
 const view=schedule(changed,[fri])
 assert.equal(view.day('2026-12-18').deviation.bed,0)
 assert.equal(view.day('2026-12-21').target.bed,'23:00')
 assert.equal(schedule([...changed,plan(date,null,null)],[a]).day(date).status,'rtNoPlan')
})
test('exclude naps and ambiguous nights, replay sleep corrections and voids',()=>{
 const nap=night('nap',date,'14:00','15:00',date,'nap')
 assert.equal(schedule(plans,[nap]).review(date).valid,0)
 assert.equal(schedule(plans,[a,b,nap]).day(date).status,'rtChoose')
 const chosen=[...plans,{edit:{date,rule:{kind:'select',record:'first'}}}]
 assert.equal(schedule(chosen,[a,b]).review(date).inside,1)
 const rows=[a,{edit:{...a.edit,action:'correct',row:{...a.edit.row,end:{date,time:'08:35'}}}}]
 assert.equal(schedule(chosen,rows).review(date).inside,0)
 rows.push({edit:{id:'first',action:'voidResult'}})
 assert.equal(schedule(chosen,rows).review(date).valid,0)
 rows.push({edit:{id:'first',action:'reinstate'}})
 assert.equal(schedule(chosen,rows).day(date).deviation.wake,35)
})
test('calendar shows missing days while opt-in summary includes only valid nights',()=>{
 const data={routines:plans,sleeps:[a],entries:[],changes:[],events:[],reports:[],follows:[]}
 const index=calendarIndex(data,'routine','manual',[date,'2026-12-18'])
 assert.equal(index.get('2026-12-18')[0].day.status,'rtMissing')
 assert.equal(index.get(date)[0].day.source.id,'first')
 assert.equal(facts(data,k=>k).filter(r=>r.category==='routine').length,1)
})
