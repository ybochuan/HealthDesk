import {test} from 'node:test'
import assert from 'node:assert/strict'
import {elapsedSince,idleExpired,IDLE_MS} from '../src/inactivity.ts'

test('moving the system clock backward cannot extend the idle deadline',()=>{
 const last={wall:3_600_000,monotonic:1_000}
 assert.equal(idleExpired(last,{wall:0,monotonic:1_000+IDLE_MS-1}),false)
 assert.equal(idleExpired(last,{wall:0,monotonic:1_000+IDLE_MS}),true)
})

test('elapsed wall time covers suspension when the page timer does not advance',()=>{
 const last={wall:3_600_000,monotonic:1_000}
 assert.equal(idleExpired(last,{wall:last.wall+IDLE_MS,monotonic:1_020}),true)
 assert.equal(idleExpired(last,{wall:last.wall+IDLE_MS-1,monotonic:1_020}),false)
})

test('normal user activity reanchors the idle interval, and elapsed time is never negative',()=>{
 const resumed={wall:100,monotonic:1_000_000}
 assert.equal(idleExpired(resumed,{wall:200,monotonic:1_000_100}),false)
 assert.equal(elapsedSince(resumed,{wall:0,monotonic:999_999}),0)
})
