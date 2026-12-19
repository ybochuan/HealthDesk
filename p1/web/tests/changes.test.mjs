import test from 'node:test'
import assert from 'node:assert/strict'
import {daily,dailyState,latest} from '../src/model.ts'
test('void falls back to earlier same-day reading; restore preserves corrected context and precision',()=>{
 const first={id:'a',kind:'glucose',context:'fasting',date:'2026-12-01',time:'09:00',values:['5.2']}
 const second={...first,id:'b',time:'10:00'}
 const changed={...second,values:['5.30'],context:'after'}
 const edits=[]
 const state=()=>dailyState([second,first],edits)
 const read=ctx=>latest(daily(state().active,'glucose',ctx,first.date,7))
 assert.equal(read('fasting').id,'b')
 edits.push({edit:{action:'correct',row:changed}})
 assert.equal(read('fasting').id,'a')
 assert.equal(read('after').values[0],'5.30')
 edits.push({edit:{action:'voidResult',row:changed}})
 assert.equal(read('after'),undefined)
 assert.deepEqual(state().removed,[changed])
 edits.push({edit:{action:'reinstate',row:changed}})
 assert.equal(read('after').values[0],'5.30')
 assert.deepEqual(state().removed,[])
 assert.equal(second.values[0],'5.2')
})
