import test from 'node:test'
import assert from 'node:assert/strict'
import {sleeping,sleepWeek} from '../src/sleep.ts'
import {activities,activityWeek} from '../src/activity.ts'

const moment=(date,time,offset)=>({date,time,offset,zone:'America/New_York'})
const date='2026-11-01'
const events=(ends,sport=false)=>ends.map(([id,end])=>({at:'2026-11-01T12:00:00Z',edit:{id,action:'create',row:{
 kind:sport?'walk':'nap',start:moment(end.date,'00:00',end.offset===840?840:-240),end,note:'',...(sport?{distance:'',steps:'',intensity:'unknown',midnights:[]}:{}),
}}}))
for(const [name,reduce,week,sport] of [['sleep',sleeping,sleepWeek,false],['activity',activities,activityWeek,true]]){
 test(name+' uses recorded date and absolute time within the repeated hour',()=>{
  const ends=[
   ['earlier',moment(date,'01:50',-240)],
   ['later',moment(date,'01:10',-300)],
   ['sameWallEarly',moment(date,'01:30',-240)],
   ['sameWallLate',moment(date,'01:30',-300)],
  ]
  const records=reduce(events(ends,sport))
  assert.deepEqual(records.map(r=>r.id),['sameWallLate','later','earlier','sameWallEarly'])
  const result=week(records,date)
  if(sport)assert.equal(result.days.at(-1).minutes,480)
  else assert.equal(result.at(-1).nap,480)
 })
 test(name+' keeps recorded-day priority and deterministic ties',()=>{
  const laterDay=moment('2026-11-02','00:30',840)
  const ends=[['z',laterDay],['a',laterDay],['y',moment(date,'23:59',-300)]]
  assert.deepEqual(reduce(events(ends,sport)).map(r=>r.id),['a','z','y'])
  assert.deepEqual(reduce(events([...ends].reverse(),sport)).map(r=>r.id),['a','z','y'])
 })
}
