import test from 'node:test'
import assert from 'node:assert/strict'
import {daily,latest,validNumber} from '../src/model.ts'
const row=(time,context='fasting')=>({date:'2024-02-29',kind:'glucose',time,context,values:['5.30']})
test('leap day, empty days, multiple readings, precision and separate contexts',()=>{
 const result=daily([row('07:03'),row('12:01','after'),row('08:10')],'glucose','fasting','2024-03-01',3)
 assert.deepEqual(result.map(d=>d.records.length),[0,2,0])
 assert.equal(latest(result).time,'08:10')
 assert.equal(latest(result).values[0],'5.30')
 assert.equal(latest(daily([row('07:03')],'glucose','fasting','2024-02-28',7)),undefined)
})
test('exact decimals and zero',()=>{
 for(const s of ['0','0.00','122','5.30'])assert(validNumber(s))
 for(const s of ['','1.','-.5','NaN','1e+3'])assert(!validNumber(s))
})