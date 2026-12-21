import test from 'node:test'
import assert from 'node:assert/strict'
import {cycleStats,duration,covers} from '../src/cycle.ts'
const entry=(start,gap='complete',confirmed=true)=>({period:{start,end:start,confirmed,gap},voided:false})
test('inclusive duration across leap days and years, ongoing bounded by today',()=>{
  assert.equal(duration({start:'2024-02-28',end:'2024-03-01'}),3)
  assert.equal(duration(entry('2024-02-29').period),1)
  const open={start:'2023-12-31',end:null}
  assert.equal(duration(open,'2024-01-02'),3)
  assert.ok(covers(open,'2024-01-02','2024-01-02'))
  assert.ok(!covers(open,'2024-01-03','2024-01-02'))
})
test('sort adjacent starts, exclude both sides of unknown starts and declared gaps, recalculate on edits',()=>{
  const rows=[entry('2024-02-29'),entry('2024-01-30'),entry('2024-03-20','missing'),entry('2024-04-19','uncertain'),entry('2024-05-19')]
  let stats=cycleStats(rows)
  assert.equal(stats.average,30)
  assert.equal(stats.count,2)
  assert.equal(stats.intervals.length,4)
  rows[0].period.confirmed=false
  rows[4].voided=true
  stats=cycleStats(rows)
  assert.equal(stats.average,null)
  assert.deepEqual(stats.intervals.map(x=>x.excluded),['cyUnknown','cyUnknown','cyUncertain'])
})
