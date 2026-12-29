import test from 'node:test'
import assert from 'node:assert/strict'
import {sleeping,sleepWeek,duration,manualMomentChoices,manualSleepMoment} from '../src/sleep.ts'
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

test('manual sleep independently selects fold offsets, refuses gaps and preserves historical endpoints',()=>{
 const previous=process.env.TZ;process.env.TZ='America/New_York'
 try{
 const d='2026-11-01',time='01:30'
 assert.deepEqual(manualMomentChoices(d,time).sort((a,b)=>a-b),[-300,-240])
 assert.throws(()=>manualSleepMoment(d,time,undefined,null),/sleepTime/)
 assert.throws(()=>manualSleepMoment(d,time,undefined,480),/sleepTime/)
 const early=manualSleepMoment(d,time,undefined,-240),late=manualSleepMoment(d,time,undefined,-300)
 assert.equal(early.offset,-240);assert.equal(late.offset,-300)
 const start=manualSleepMoment('2026-10-31','23:30',undefined,null)
 assert.equal(duration({start,end:early}),120)
 assert.equal(duration({start,end:late}),180)
 assert.equal(duration({start:early,end:late}),60)
 for(const date of ['2026-03-08','2026-02-30']){
  const time=date==='2026-03-08'?'02:30':'01:30'
  assert.deepEqual(manualMomentChoices(date,time),[])
  assert.throws(()=>manualSleepMoment(date,time,undefined,null),/sleepTime/)
 }
 const historical={date:d,time,offset:480,zone:'Asia/Shanghai'}
 assert.deepEqual(manualMomentChoices(d,time,historical),[])
 assert.strictEqual(manualSleepMoment(d,time,historical,null),historical)
 assert.throws(()=>manualSleepMoment(d,time,historical,-240),/sleepTime/)
 assert.equal(manualSleepMoment(d,'02:30',historical,null).offset,-300)
 // A correction in the same local zone may explicitly select the other fold;
 // a note-only edit must preserve the frozen endpoint, even if its offset differs.
 assert.deepEqual(manualMomentChoices(d,time,early).sort((a,b)=>a-b),[-300,-240])
 assert.strictEqual(manualSleepMoment(d,time,early,null),early)
 assert.strictEqual(manualSleepMoment(d,time,early,-240),early)
 assert.deepEqual(manualSleepMoment(d,time,early,-300),late)
 }finally{if(previous===undefined)delete process.env.TZ;else process.env.TZ=previous}
})
