import {test} from 'node:test'
import assert from 'node:assert/strict'
import {elapsedSince,idleExpired,IDLE_MS} from '../src/inactivity.ts'

test('moving the system clock backward cannot extend the idle deadline',()=>{
 const last={wall:3_600_000,monotonic:1_000}
 assert.equal(idleExpired(last,{wall:0,monotonic:1_000+IDLE_MS-1}),false)
 assert.equal(idleExpired(last,{wall:0,monotonic:1_000+IDLE_MS}),true)
})

test('forward wall clock correction is not idle; actual suspend uses the OS lock event',()=>{
 const last={wall:3_600_000,monotonic:1_000}
 assert.equal(idleExpired(last,{wall:last.wall+IDLE_MS,monotonic:1_020}),false)
 assert.equal(idleExpired(last,{wall:last.wall+IDLE_MS-1,monotonic:1_020}),false)
})

test('normal user activity reanchors the idle interval, and elapsed time is never negative',()=>{
 const resumed={wall:100,monotonic:1_000_000}
 assert.equal(idleExpired(resumed,{wall:200,monotonic:1_000_100}),false)
 assert.equal(elapsedSince(resumed,{wall:0,monotonic:999_999}),0)
})

test('input bursts keep one pending update with the true event age and discard stale generations',async()=>{
 const {inputPublisher}=await import('../src/inactivity.ts')
 let now=10,release,live=true
 const ages=[]
 const send=age=>{ages.push(age);return new Promise(r=>{release=r})}
 const notify=inputPublisher(()=>now,send,()=>live,()=>assert.fail())
 notify(10);notify(12);notify(13);assert.deepEqual(ages,[0])
 now=31;release();await Promise.resolve();assert.deepEqual(ages,[0,18])
 notify(32);live=false;release();await Promise.resolve();assert.deepEqual(ages,[0,18])
})

// Fixed private grants are not sliding activity deadlines.
test('fixed grants use monotonic elapsed time in both wall-clock directions',async()=>{
 const {fixedGrantExpired}=await import('../src/inactivity.ts')
 const start={wall:100_000,monotonic:1_000}
 assert.equal(fixedGrantExpired(start,{wall:700_000,monotonic:2_000}),false)
 assert.equal(fixedGrantExpired(start,{wall:50_000,monotonic:300_999}),false)
 assert.equal(fixedGrantExpired(start,{wall:50_000,monotonic:301_000}),true)
})

test('menu handoff retires an in-flight publisher even when the menu command fails without rotating',async()=>{
 const {inputPublisher,menuTouchHandoff}=await import('../src/inactivity.ts')
 const gate=menuTouchHandoff(),prior=gate.revision
 let rejectTouch,locks=0,calls=0
 const input=inputPublisher(()=>0,()=>{++calls;return new Promise((_,no)=>rejectTouch=no)},()=>!gate.held&&gate.revision===prior,()=>{++locks})
 input(0);input(0);assert.equal(calls,1)
 const finish=gate.begin()
 assert.equal(gate.held,true);finish();assert.equal(gate.held,false)
 rejectTouch('session.locked');await Promise.resolve()
 assert.equal(calls,1);assert.equal(locks,0)
 const older=gate.begin(),newer=gate.begin()
 older();assert.equal(gate.held,true);newer();assert.equal(gate.held,false)
})
