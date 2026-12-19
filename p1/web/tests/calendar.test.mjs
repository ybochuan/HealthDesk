import test from 'node:test'
import assert from 'node:assert/strict'
import {shift,dates,calendarIndex} from '../src/calendar.ts'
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
