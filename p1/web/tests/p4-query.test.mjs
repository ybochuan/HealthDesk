import test from 'node:test'
import assert from 'node:assert/strict'
import {queryDays,relatedRows} from '../src/p4-query.ts'

const row=(category,id,date='2026-12-01',links=[])=>({category,id,date,links})
const a=row('bp','a'),b=row('bp','b'),c=row('meals','c')
const d=row('meals','d','2026-12-02'),e=row('sleep','e','2026-12-02')
const list=[d,e,a,b,c]
const include=(category,minimum=1)=>({category,kind:'include',minimum})
test('every condition matches on the same date and keeps all original readings',()=>{
 const q=queryDays(list,[include('bp',2),include('meals')],'every')
 assert.deepEqual(q.evidence,[a,b,c])
 assert.equal(q.matches.size,1)
 assert.equal(q.matches.get(a.date).get('bp'),2)
 assert.deepEqual(queryDays(list,[include('bp'),include('sleep')],'every').evidence,[])
})
test('any condition shows only matching evidence and exclusion always wins',()=>{
 const rules=[include('bp',3),include('meals')]
 assert.deepEqual(queryDays(list,rules,'some').evidence,[d,c])
 assert.deepEqual(queryDays(list,[...rules,{category:'sleep',kind:'exclude'}],'some').evidence,[c])
 assert.equal(queryDays(list,[{category:'bp',kind:'ignore'}],'every').invalid,true)
 for(const n of [0,-1,1.2,NaN])assert.equal(queryDays(list,[include('bp',n)],'some').invalid,true)
})
test('links are bidirectional, scoped, independent of dates and reject ambiguous identities',()=>{
 const visit=row('encounter','visit@1','2026-12-02',['lab:1@2','absent','lab:1@2'])
 const lab=row('labs','lab:1@2')
 const edges=relatedRows([visit,lab,d])
 assert.deepEqual([...edges.get(lab)],[visit])
 assert.deepEqual([...edges.get(visit)],[lab])
 assert(!edges.has(d))
 assert.equal(relatedRows([visit]).size,0)
 assert.equal(relatedRows([visit,lab,{...lab}]).size,0)
 assert.equal(relatedRows([visit,{...lab,category:'lifestyle'}]).size,0)
})
