import test from 'node:test'
import assert from 'node:assert/strict'
import {dailyGroups} from '../src/dailyGroups.ts'
import {clock,utcLabel} from '../src/dailyTime.ts'
import {daily,dailyState} from '../src/model.ts'
import {parseRow} from '../src/importRows.ts'
const first={id:'a',kind:'weight',date:'2025-11-02',time:'01:30',context:'',zone:'America/New_York',offset:-240,values:['61.00'],batch:'import'}
const other={...first,id:'b',values:['61'],batch:undefined}
test('one civil minute can be missing, repeated or an unambiguous travel reading',()=>{
 const ny=clock(first.zone)
 assert.deepEqual(ny('2025-03-09','02:30'),[])
 assert.deepEqual(ny(first.date,first.time),[-240,-300])
 assert.deepEqual(clock('Asia/Kathmandu')(first.date,first.time),[345])
 assert.equal(utcLabel(-210),'UTC-03:30')
 assert.deepEqual(clock('Pacific/Apia')('2011-12-30','12:00'),[])
 const fields={date:0,time:1,first:2,second:-1,unit:-1,note:-1}
 assert.throws(()=>parseRow(['2025-03-09','02:30','61'],fields,'weight','','kg','YMD',false,ny),/badDate/)
})
test('overlap offsets keep independent readings and order the latest by instant',()=>{
 const later={...other,offset:-300,time:'01:01'}
 assert.deepEqual(daily([first,later],'weight','',first.date,1)[0].records,[later,first])
 assert.equal(dailyGroups([first,{...other,offset:-300}],[]).duplicates.length,0)
})
test('manual matches are independent until explicitly merged, split is a compensating revision',()=>{
 const rows=[first,other], history=[]
 const review=()=>dailyGroups(rows,history)
 assert.equal(review().duplicates.length,1)
 const event=(kind,action,expected)=>({group:{operation:kind,action:{kind,primary:'b',secondary:'a'}},edit:{action,expected,row:first}})
 history.push(event('merge','voidResult',1))
 assert.deepEqual(dailyState(rows,history).active,[other])
 assert.equal(review().pairs.get('b'),'a')
 assert.ok(review().blocked(first))
 history.push(event('split','reinstate',2))
 assert.deepEqual(dailyState(rows,history).active,rows)
 assert.equal(review().pairs.size,0)
 assert.equal(review().version('a'),3)
 assert.ok(review().blocked(first))
 assert.deepEqual(review().batches.get('import'),[first])
})
