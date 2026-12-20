import {test} from 'node:test'
import assert from 'node:assert/strict'
import {agendaDays,nextScheduled,todayAgenda} from '../src/agenda.ts'

const at=(day,hour=10)=>new Date(2026,11,day,hour).getTime()
const row=(key,day,extra={})=>({key,at:at(day),kind:'medication',source:'a',label:'Synthetic',...extra})
test('seven calendar dates include today and cross the year boundary',()=>{
 const now=at(29,9)
 const items=[row('today',29),row('tomorrow',30),row('last',35),row('outside',36)]
 assert.deepEqual(agendaDays(items,'agendaWeek',now).map(([day])=>day),['2026-12-29','2026-12-30','2027-01-04'])
 assert.equal(agendaDays(items,'today',now)[0][1][0].key,'today')
 assert.equal(agendaDays(items,'agendaTomorrow',now)[0][1][0].key,'tomorrow')
})
test('only future effective deadlines appear, including a deferred reminder once',()=>{
 const items=[row('past',10),row('later',10,{until:at(10,11)}),row('same',10,{at:at(10,11)})]
 assert.deepEqual(agendaDays(items,'today',at(10))[0][1].map(p=>p.key),['later','same'])
 assert.deepEqual(agendaDays(items,'today',at(10,11)),[])
})
test('next reminder respects source identity, schedule revision and kind',()=>{
 const items=[row('other',10,{source:'b'}),row('bed',10,{kind:'bed',planDate:'2026-12-01'}),row('a',21)]
 assert.equal(nextScheduled(items,'medication','a').key,'a')
 assert.equal(nextScheduled(items,'bed','2026-12-01').key,'bed')
 assert.equal(nextScheduled(items,'bed','2026-12-09'),undefined)
 assert.equal(nextScheduled(items,'wake','2026-12-01'),undefined)
 assert.equal(nextScheduled(items,'follow','a'),undefined)
})

test('today summary picks first remaining reminder and counts simultaneous items independently',()=>{
 const now=at(20,10)
 const items=[
  row('tomorrow',21),
  row('later',20,{at:at(20,13)}),
  row('elapsed',20,{at:now}),
  row('bed',20,{kind:'bed',at:at(20,12)}),
  row('deferred',20,{at:at(20,9),until:at(20,12)}),
 ]
 const remaining=todayAgenda(items,now)
 assert.deepEqual(remaining.map(item=>item.key),['bed','deferred','later'])
 assert.deepEqual(todayAgenda(items,at(20,13)),[])
 assert.deepEqual(todayAgenda(items,at(21,9)).map(item=>item.key),['tomorrow'])
})
