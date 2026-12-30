import test from 'node:test'
import assert from 'node:assert/strict'
import {activityMomentChoices,chooseActivityMoment} from '../src/activity-time.ts'
import {duration} from '../src/sleep.ts'
import {utcLabel} from '../src/dailyTime.ts'
const ny='America/New_York'
const priorTZ=process.env.TZ
process.env.TZ=ny
test.after(()=>{if(priorTZ===undefined)delete process.env.TZ;else process.env.TZ=priorTZ})
const date='2026-11-01',time='01:30'
const start={date:'2026-10-31',time:'23:30',offset:-240,zone:ny}
test('new repeated New York endpoint must expose both offsets and require an explicit choice',()=>{
 const choices=activityMomentChoices(date,time,undefined)
 assert.deepEqual(choices.map(m=>m.offset),[-240,-300])
 assert.throws(()=>chooseActivityMoment(choices,undefined),/d3Offset/)
 assert.deepEqual(choices.map(m=>duration({start,end:m})),[120,180])
 assert.equal(chooseActivityMoment(choices,-300).offset,-300)
})
test('ordinary local minute uses the unique offset; nonexistent spring minute is rejected',()=>{
 const choices=activityMomentChoices('2026-11-01','03:30',undefined)
 assert.deepEqual(choices.map(m=>m.offset),[-300])
 assert.equal(chooseActivityMoment(choices,undefined).zone,ny)
 assert.deepEqual(activityMomentChoices('2026-02-30','12:00'),[])
 assert.deepEqual(activityMomentChoices('2026-03-08','24:00'),[])
 const gap=activityMomentChoices('2026-03-08','02:30',undefined)
 assert.deepEqual(gap,[])
 assert.throws(()=>chooseActivityMoment(gap,undefined),/activityTime/)
})
test('unchanged historical endpoint keeps exact recorded zone and offset, even in travel or stale zone rules',()=>{
 for(const old of [{date,time,offset:480,zone:'Asia/Shanghai'},{date,time,offset:-420,zone:'local'},{date,time,offset:-360,zone:ny}]){
  const choices=activityMomentChoices(date,time,old)
  assert.deepEqual(choices,[old])
  assert.strictEqual(chooseActivityMoment(choices,undefined,old),old)
 }
})
test('unchanged repeated local clock preserves original occurrence until explicitly edited',()=>{
 const old={date,time,offset:-300,zone:ny}
 const choices=activityMomentChoices(date,time,old)
 assert.deepEqual(choices.map(m=>m.offset),[-240,-300])
 assert.strictEqual(chooseActivityMoment(choices,undefined,old),old)
 assert.deepEqual(chooseActivityMoment(choices,-240,old),{date,time,offset:-240,zone:ny})
 assert.throws(()=>chooseActivityMoment(choices,480,old),/d3Offset/)
})
test('changed historical endpoint resolves in the host zone; old selection cannot leak',()=>{
 const old={date,time,offset:480,zone:'Asia/Shanghai'}
 const choices=activityMomentChoices(date,'01:31',old)
 assert.deepEqual(choices.map(m=>[m.offset,m.zone]),[[-240,ny],[-300,ny]])
 assert.throws(()=>chooseActivityMoment(choices,undefined,old),/d3Offset/)
 assert.throws(()=>chooseActivityMoment(choices,480,old),/d3Offset/)
})
test('recorded offsets format without consulting current TZ',()=>{
 assert.equal(utcLabel(-240),'UTC-04:00')
 assert.equal(utcLabel(-300),'UTC-05:00')
 assert.equal(utcLabel(330),'UTC+05:30')
})
