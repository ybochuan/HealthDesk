import test from 'node:test'
import assert from 'node:assert/strict'
import {sleeping,sleepWeek,duration} from '../src/sleep.ts'
const start={date:'2026-03-07',time:'23:00',zone:'America/New_York',offset:-300}
const end={...start,date:'2026-03-08',time:'07:00',offset:-240}
const row={kind:'night',start,end,note:'synthetic'}
const e=(id,action,row)=>({at:'2026-03-08T15:00:00Z',edit:{id,action,row}})
test('spring DST uses endpoint offsets and overnight sleep belongs to wake date',()=>{
 assert.equal(duration(row),420)
 const nap={...row,kind:'nap',start:{...end,time:'13:00'},end:{...end,time:'13:25'}}
 const records=sleeping([e('a','create',row),e('b','create',nap)])
 const week=sleepWeek(records,'2026-03-08')
 assert.equal(week.length,7)
 assert.deepEqual(week.at(-2),{date:'2026-03-07',night:0,nap:0,count:0})
 assert.deepEqual(week.at(-1),{date:'2026-03-08',night:420,nap:25,count:2})
 assert.equal(sleepWeek(sleeping([e('a','create',row),e('a','voidResult',null)]),'2026-03-08').at(-1).count,0)
 assert.equal(sleepWeek(sleeping([e('a','create',row),e('a','voidResult',null),e('a','reinstate',null)]),'2026-03-08').at(-1).night,420)
})
