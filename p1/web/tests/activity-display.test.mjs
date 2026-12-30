import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import * as time from '../src/activity-time.ts'
const template=name=>readFileSync(new URL('../src/'+name+'.vue',import.meta.url),'utf8')
test('both sleep minute labels use the nullable unit formatter',()=>{
 assert.match(template('ActivityOverview'),/fmt\(view.sleepTotal,t\('v2Minutes'\)\)/)
 assert.match(template('ActivityOverview'),/nap:null,t\('v2Minutes'\)\)/)
})
test('history distinguishes equal fall-back clocks from stored offsets',()=>{
 const moment={date:'2026-11-01',time:'01:30',zone:'America/New_York'}
 assert.equal(time.activityRange?.({start:{...moment,offset:-240},end:{...moment,offset:-300}}),'2026-11-01 01:30 UTC-04:00 → 2026-11-01 01:30 UTC-05:00')
 for(const row of ['item.row','edit.row'])assert.ok(template('ActivityPage').includes('activityRange('+row+')'))
})
