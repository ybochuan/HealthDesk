import test from 'node:test'
import assert from 'node:assert/strict'
import * as api from '../src/activity-overview.ts'
import {activities} from '../src/activity.ts'
import {sleeping} from '../src/sleep.ts'

const cutoff='2026-12-16'
const init=()=>api.activityNavigation(cutoff)
test('selecting an earlier day changes detail, not the week cutoff',()=>{
 const picked=api.chooseActivityDay(init(),'2026-12-14',cutoff)
 assert.equal(picked.day,'2026-12-14')
 assert.equal(api.overviewPeriod(picked.day,cutoff).until,cutoff)
 assert.deepEqual(api.chooseActivityDay(picked,'2026-12-17',cutoff),picked)
})
test('old-week navigation uses that week while next week clamps to real cutoff',()=>{
 const previous=api.shiftActivityWeek(init(),-1,cutoff)
 assert.equal(previous.day,'2026-12-09')
 assert.equal(api.overviewPeriod(previous.day,cutoff).until,'2026-12-13')
 assert.deepEqual(api.shiftActivityWeek(previous,1,cutoff),init())
 const monday=api.chooseActivityDay(init(),'2026-12-14',cutoff)
 assert.equal(api.overviewPeriod(monday.day,cutoff).hasNext,false)
 assert.deepEqual(api.shiftActivityWeek(monday,1,cutoff),monday)
})
test('month browsing stays independent until choosing a date, including leap days and year boundaries',()=>{
 const jan='2028-01-31'
 const feb='2028-02-29'
 const dec=api.shiftActivityMonth(api.activityNavigation(jan),-1,jan)
 assert.deepEqual(dec,{day:jan,month:'2027-12'})
 assert.equal(api.monthDays(dec.month).at(-1),'2027-12-31')
 assert.deepEqual(api.chooseActivityDay(dec,'2027-12-31',jan),{day:'2027-12-31',month:'2027-12'})
 assert.equal(api.monthDays('2028-02').at(-1),feb)
 assert.deepEqual(api.shiftActivityMonth(api.activityNavigation(feb),1,feb),api.activityNavigation(feb))
})
const at=(date,time)=>({date,time,offset:480,zone:'Asia/Shanghai'})
const sport=(id,date,start,endDate,end,steps='',distance='',midnights=[])=>({edit:{id,action:'create',
 row:{kind:'walk',intensity:'moderate',date,start:at(date,start),end:at(endDate,end),steps,distance,midnights}}})
const exercise=activities([
 sport('sun','2026-12-13','23:45','2026-12-14','00:30','0','1.2',[480]),
 sport('wed','2026-12-16','14:00','2026-12-16','14:10','0','0'),
 sport('future','2026-12-17','15:00','2026-12-17','15:10','99','9'),
])
const sleep=sleeping([
 {edit:{id:'mon',action:'create',row:{kind:'night',start:at('2026-12-13','23:00'),end:at('2026-12-14','06:00')}}},
 {edit:{id:'wed',action:'create',row:{kind:'nap',start:at('2026-12-16','12:00'),end:at('2026-12-16','13:10')}}},
 {edit:{id:'future',action:'create',row:{kind:'night',start:at('2026-12-16','23:00'),end:at('2026-12-17','06:00')}}},
])
test('week includes all eligible days, not just earlier selected date; starts and duration use their own grouping',()=>{
 const view=api.activityOverviewWeek(exercise,sleep,'2026-12-14',cutoff)
 assert.deepEqual(view.period.days,['2026-12-14','2026-12-15','2026-12-16','2026-12-17','2026-12-18','2026-12-19','2026-12-20'])
 assert.deepEqual([view.activity.total,view.activity.count,view.activity.steps,view.activity.km],[40,1,0,0])
 assert.deepEqual([view.night.night,view.night.count,view.sleepTotal],[420,1,490])
 assert.equal(view.nights[3].count,0)
})
test('daily and weekly zero values stay distinct from unrecorded values',()=>{
 const map=api.activityDailyNumbers(exercise,cutoff)
 assert.deepEqual(map.get('2026-12-14'),{minutes:30,steps:null,metres:null})
 assert.equal(map.get('2026-12-15'),undefined)
 assert.deepEqual(map.get('2026-12-16'),{minutes:10,steps:0,metres:0})
 assert.equal(map.get('2026-12-17'),undefined)
 const empty=api.activityOverviewWeek([],[],'2026-12-14',cutoff)
 assert.equal(empty.sleepTotal,null)
 assert.equal(empty.activity.steps,null)
})
test('activity drilldowns keep the selected calendar day but keep the whole eligible week for logs',()=>{
 const picked=api.chooseActivityDay(api.activityNavigation('2026-12-21'),'2026-12-14','2026-12-21')
 assert.equal(api.activityDrilldownDate('calendar',picked,'2026-12-21'),'2026-12-14')
 assert.equal(api.activityDrilldownDate('activity',picked,'2026-12-21'),'2026-12-20')
 assert.equal(api.activityDrilldownDate('sleep',picked,'2026-12-21'),'2026-12-20')
 assert.equal(api.activityDrilldownDate('sleep',api.activityNavigation('2026-12-14'),cutoff),cutoff)
})
