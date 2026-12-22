import test from 'node:test'
import assert from 'node:assert/strict'
import {calendarRows,parseCsv,presets,split,trend,valid} from '../src/lifestyle.ts'
import messages from '../src/life-messages.ts'
import {calendarIndex} from '../src/calendar.ts'
const now='2026-01-01T00:15'
const row=value=>({date:'2025-12-31',time:'23:45',value,note:''})
test('C1 decimal precision, explicit unknown, zero and absent days',()=>{
 const days=trend([row('0.100'),row('0.20'),row(null),{...row('0'),date:'2025-12-30'}],'quantity','2026-01-01',3)
 assert.deepEqual(days.map(d=>d.value),['0','0.3',null])
 assert.equal(days[1].unknown,1)
 assert.deepEqual(days[1].values,['0.100','0.20'])
 assert.equal(days[2].unknown,0)
 assert.equal(trend([row(null)],'state','2025-12-31',1)[0].unknown,1)
})
test('C1 midnight splits duration once with a half-open end',()=>{
 assert.equal(split(row('15'),'duration').length,1)
 assert.deepEqual(split(row('30'),'duration').map(r=>[r.date,r.value]),[['2025-12-31','15'],['2026-01-01','15']])
 assert.ok(valid(row('30'),'duration',now))
 assert.ok(!valid(row('31'),'duration',now))
 assert.ok(!valid(row('1.5'),'duration',now))
 assert.equal(trend([row('0')],'duration','2025-12-31',1)[0].value,'0')
})
test('C1 CSV exact values, quoted notes and invalid batches',()=>{
 const header='date,time,value,note\n'
 const line='2025-12-31,23:45,0.100,"a,b"\n'
 assert.deepEqual(parseCsv(header+line+'2025-12-31,23:45,?,','quantity',now),[{...row('0.100'),note:'a,b'},row(null)])
 for(const input of [header,header+line.repeat(501),header+line+'2025-02-29,12:00,1,',header+line+'2025-12-31,23:45,,',header+line.replace('0.100','1e2')]){
  assert.throws(()=>parseCsv(input,'quantity',now))
 }
})
test('C1 calendar hides disabled or voided entries and filters by origin',()=>{
 const template={kind:'duration',enabled:true,name:'Time',unit:''}
 const entry={reading:row('20'),metric:'m',batch:'test',voided:false}
 const book={templates:{m:template},entries:{one:entry,two:{...entry,voided:true}}}
 const data={entries:[],changes:[],reports:[],events:[],life:calendarRows(book)}
 assert.equal(calendarIndex(data,'lifestyle','manual').size,0)
 assert.equal(calendarIndex(data,'lifestyle','CSV').get('2026-01-01')[0].life.value,'5')
 template.enabled=false
 assert.equal(calendarRows(book).length,0)
})
test('C1 bilingual preset names',()=>{
 for(const [kind,keys] of Object.entries(presets))for(const k of [kind,...keys])assert.equal(messages['life_'+k].length,2)
})
