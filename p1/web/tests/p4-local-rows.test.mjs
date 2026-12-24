import test from 'node:test'
import assert from 'node:assert/strict'
import {lifestyleRows,localRows} from '../src/p4-local-rows.ts'
import {review,sourceOf,visitCategories} from '../src/p4-timeline.ts'

test('local categories retain source and precision without notes, disabled metrics or voids',()=>{
 const entry=(metric,value)=>({metric,reading:{date:'2026-01-31',time:'23:30',value,note:'private note'}})
 const template=(kind,enabled=true)=>({kind,enabled,name:kind,unit:'mL'})
 const lifestyle=lifestyleRows({
  templates:{a:template('quantity'),b:template('duration'),c:template('event',false)},
  entries:{water:{...entry('a','120.50'),batch:'csv'},night:entry('b','60'),empty:entry('a',null),zero:entry('a','0'),disabled:entry('c','hidden'),removed:{...entry('a','bad'),voided:true}}
 })
 assert.equal(lifestyle.length,5)
 assert(!JSON.stringify(lifestyle).includes('private note'))
 const row={date:'2026-01-31',time:'09:00'}
 const data=localRows({lifestyle,meals:[{...row,id:'food',kind:'breakfast'}],oralHealth:[{...row,id:'care',kind:'brush'}]},k=>k)
 assert.equal(data.find(r=>r.id==='water').value,'120.50')
 assert.equal(data.find(r=>r.id==='water').source,'CSV')
 assert.equal(data.find(r=>r.id==='empty').value,'life_unknown')
 assert.equal(data.find(r=>r.id==='zero').value,'0')
 assert.deepEqual(data.filter(r=>r.id==='night').map(r=>[r.date,r.value]),[['2026-01-31','30'],['2026-02-01','30']])
 const categories=['lifestyle','meals','oralHealth']
 const query=review(data,{from:'2026-01-31',to:'2026-02-01',categories},'together')
 assert.equal(query.together,1)
 assert.equal(query.visible.length,6)
 for(const r of data)assert.deepEqual(sourceOf(r),{type:r.category,id:r.id})
 assert.deepEqual(visitCategories([...categories,'bp','labs']),['bp','labs'])
})
