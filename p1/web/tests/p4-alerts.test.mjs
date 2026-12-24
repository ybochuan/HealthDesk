import test from 'node:test'
import assert from 'node:assert/strict'
import {parseAlerts,alertView} from '../src/p4-alerts.ts'
const t=1798041600,now=t*1000
const item={id:'a',issuer:'Demo',description:'Wind',issued_at:t-5,starts_at:t,ends_at:t+60,withdrawn:false,supersedes:null}
const packet=(items=[],status='reported')=>({source:'synthetic',scope:'city-point',receivedAt:now,feed:{status,items}})
const view=(p,offset=0)=>alertView(parseAlerts(p,now),now+offset)
test('only fresh explicit absence is evidence of no alerts',()=>{
 for(const v of [undefined,packet(),packet([],'unavailable'),packet([item],'explicit_none'),{...packet([],'explicit_none'),scope:'citywide'}]){
  assert.equal(view(v).none,false)
  assert.equal(view(v).count,0)
 }
 assert.equal(view(packet([],'explicit_none')).none,true)
 assert.equal(view(packet([],'explicit_none'),900000).none,false)
})
test('validity is start inclusive, end exclusive and never extends feed freshness',()=>{
 const p=packet([{...item,starts_at:t+1}])
 assert.equal(view(p).rows[0].state,'pending')
 assert.equal(view(p,1000).count,1)
 assert.equal(view(p,60000).rows[0].state,'ended')
 assert.equal(view(packet([{...item,ends_at:t+3600}]),900000).count,0)
})
test('withdrawal or replacement suppresses earlier bulletin even in reverse order',()=>{
 const withdrawal={...item,issued_at:t,withdrawn:true}
 for(const latest of [withdrawal,{...withdrawal,id:'b',supersedes:{id:'a',issued_at:t-5}}]){
  const result=view(packet([latest,item]))
  assert.equal(result.count,0)
  assert.equal(result.none,false)
  assert.deepEqual(result.rows.map(v=>v.state),['withdrawn'])
 }
 for(const bad of [{issued_at:t+1},{issuer:''},{withdrawn:0},{ends_at:t},{starts_at:now}]){
  assert.equal(view(packet([{...item,...bad}])).count,0)
 }
 assert.equal(view(packet([item,{...item,withdrawn:true}])).count,0)
})
