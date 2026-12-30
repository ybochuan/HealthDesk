import test from 'node:test'
import assert from 'node:assert/strict'
import * as parser from '../src/tcx.ts'

import {fixture} from './fixtures/activity-fit.mjs'
test('FIT records preserve SI scales, timestamp, invalid sentinels and explicit zero',()=>{
 const file=fixture()
 const row=parser.parseFit?.(file.buffer)
 assert.equal(row?.laps[0].metres,'150')
 assert.deepEqual(row.points.map(p=>p.metres),[0,150])
 assert.equal(row.laps[0].seconds,'60')
 assert.equal(row.points[0].time,new Date(Date.UTC(1989,11,31)+1073741824000).toISOString())
 assert.deepEqual(row.points.map(p=>[p.hr,p.speed,p.cadence,p.power]),[[120,2.5,0,200],[undefined,undefined,90,0]])
 assert.deepEqual(parser.parseFit(file.buffer),row)
})
test('FIT rejects truncated or corrupted data',()=>{
 const file=fixture()
 assert.throws(()=>parser.parseFit?.(file.slice(0,-1).buffer))
 file[35]^=1
 assert.throws(()=>parser.parseFit(file.buffer))
})

test('FIT session summary without records stays distinct from laps',()=>{
 const row=parser.parseFit(fixture(true).buffer)
 assert.equal(row.laps.length,0)
 assert.equal(row.sessions[0].seconds,'60')
 assert.equal(row.sessions[0].metres,'150')
})
test('FIT relative timestamps do not claim an absolute start',()=>{
 assert.equal(parser.parseFit(fixture(false,true).buffer).laps[0].start,'')
})
