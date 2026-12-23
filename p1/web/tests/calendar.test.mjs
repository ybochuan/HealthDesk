import test from 'node:test'
import assert from 'node:assert/strict'
import {shift,dates,calendarIndex,isPlanned,scheduledRow} from '../src/calendar.ts'
test('Monday weeks, leap dates and month-end clamping are independent of time zones',()=>{
 assert.equal(shift('2024-01-31','month',1),'2024-02-29')
 assert.equal(shift('2025-01-31','month',1),'2025-02-28')
 assert.equal(shift('2026-01-01','day',-1),'2025-12-31')
 assert.equal(shift('2026-03-08','week',1),'2026-03-15')
 const month=dates('2024-02-29','month')
 assert.equal(month.length,35)
 assert.equal(month[0],'2024-01-29')
 assert.equal(month.at(-1),'2024-03-03')
 assert.equal(dates('2026-12-31','week').at(-1),'2027-01-03')
 assert.deepEqual(dates('2026-01-01','day'),['2026-01-01'])
})
const e={id:'a',kind:'weight',date:'2026-01-02',time:'09:45',values:['69.0'],context:'',note:'',zone:'Asia/Shanghai',offset:480}
const lab={date:'2026-01-03',value:'5.20',unit:'mmol/L',metric:'Glucose'}
const report={id:'r',name:'test.pdf',decisions:[{index:0,row:lab},{index:1,row:lab,skip:true}],candidates:[{},{},{}]}
const follow=(action,due,link)=>({edit:{plan:'p',reason:'follow',action,due,link}})
const events=[follow('create','2026-01-02','a@1'),follow('postpone','2026-01-04',''),follow('finish','','r:0@1')]
const time=(day,hour)=>new Date(2026,0,day,hour).getTime()
const reminder={key:'due',kind:'follow',source:'p',at:time(2,8),until:time(2,9),label:'Synthetic'}
const input={entries:[],changes:[],reports:[],events:events.slice(0,1),scheduled:[reminder]}
test('follow-up and delayed reminder count once under both applicable sources',()=>{
 for(const source of ['all','plan','reminder']){
  const rows=calendarIndex(input,'plans',source).get(e.date)
  assert.equal(rows.length,1)
  assert.equal(rows[0].type,'plan')
  assert.equal(scheduledRow(rows[0]).until,time(2,9))
  assert(isPlanned(rows[0],e.date))
 }
 for(const change of [events.slice(0,2),events]){
  const data={...input,events:change}
  assert.equal(calendarIndex(data,'all','reminder').size,0)
  assert.equal(calendarIndex(data,'plans','plan').get('2026-01-04').length,1)
 }
})
test('actual medication stays separate from same-time alerts and delayed order',()=>{
 const med={...reminder,kind:'medication',source:'r',at:time(2,8),until:null,key:'a'}
 const data={...input,scheduled:[reminder,med,{...med,key:'b',source:'s'}],medications:[
  {edit:{id:'actual',action:'create',operation:'actual',row:{kind:'medication',date:e.date,time:'08:00',name:'Synthetic'}}}
 ]}
 const rows=calendarIndex(data,'all','all').get(e.date)
 assert.deepEqual(rows.map(i=>i.type),['reminder','reminder','plan','medication'])
 assert.equal(calendarIndex(data,'medication','reminder').get(e.date).length,2)
 assert.equal(calendarIndex(data,'medication','manual').get(e.date)[0].record.id,'actual')
 assert(!isPlanned(rows[3],e.date))
})
test('overnight bedtime is on the local notification day and retains its wake date',()=>{
 const bed={key:'bed',kind:'bed',at:time(2,23),source:'2026-01-03'}
 const wake={...bed,key:'wake',kind:'wake',at:time(3,6)}
 const rows=calendarIndex({...input,scheduled:[bed,wake]},'routine','reminder')
 assert.equal(rows.get(e.date)[0].reminder.source,wake.source)
 assert.equal(rows.get(wake.source)[0].reminder.kind,'wake')
})
test('same-day readings stay distinct, filters never invalidate an out-of-scope completion',()=>{
 const input={entries:[e,{...e,id:'b',time:'08:05',source:'CSV · demo'}],changes:[],reports:[report],events}
 const all=calendarIndex(input,'all','all')
 assert.deepEqual(all.get(e.date).map(item=>item.entry.id),['b','a'])
 assert.equal(all.get(lab.date).length,1)
 assert.equal(calendarIndex(input,'weight','CSV').get(e.date).length,1)
 assert.equal(calendarIndex(input,'plans','all').get('2026-01-04')[0].plan.state,'finish')
 const revised={...report,revisions:[{change:{index:0,action:'voidResult'}}]}
 const after=calendarIndex({...input,reports:[revised]},'all','all')
 assert(!after.has(lab.date))
 assert.equal(after.get('2026-01-04')[0].plan.state,'review')
})
test('corrected and voided readings do not leave ghost days',()=>{
 const edit={row:{...e,date:'2026-01-09'},expected:1,action:'correct'}
 const input={entries:[e],changes:[{edit}],reports:[],events:[]}
 assert.deepEqual([...calendarIndex(input,'all','all').keys()],['2026-01-09'])
 input.changes.push({edit:{...edit,expected:2,action:'voidResult'}})
 assert.equal(calendarIndex(input,'all','all').size,0)
})

test('daily calendar preserves local date, ordering its readings by instant across a DST fold or travel',()=>{
 const date='2026-11-01',entry=(id,time,offset,zone)=>({...e,id,date,time,offset,zone})
 const rows=[entry('second','01:15',-300,'America/New_York'),entry('first','01:45',-240,'America/New_York'),entry('earliest','07:00',540,'Asia/Tokyo')]
 const byDate=calendarIndex({entries:rows,reports:[],events:[],changes:[]},'weight','all')
 assert.deepEqual([...byDate.keys()],[date]);assert.deepEqual(byDate.get(date).map(row=>row.entry.id),['earliest','first','second'])
})
