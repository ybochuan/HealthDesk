import test from 'node:test'
import assert from 'node:assert/strict'
import {validLot} from '../src/cabinet.ts'
const l={name:'Alpha',category:'medicine',owner:'Shared',batch:'A',unit:'mL',balance:'10',location:'Hall',purchased:'2024-01-01',opened:'',expires:'2024-03-01'}
test('shared lot rejects expiry before purchase; same date is allowed',()=>{
 assert.equal(validLot({...l,expires:'2023-12-31'},'2024-01-01'),false)
 assert.equal(validLot({...l,expires:'2024-01-01'},'2024-01-01'),true)
})
test('expiry uses local calendar days inclusive of day 30, and separates expired and voided lots',async()=>{
 const {expiryBand,filterCabinet}=await import('../src/household-cabinet.ts')
 assert.deepEqual(['2023-12-31','2024-01-01','2024-01-31','2024-02-01'].map(d=>expiryBand(d,'2024-01-01')),['expired','soon','soon','later'])
 const lots=[{id:'A',lot:l,voided:false},{id:'B',lot:{...l,expires:'2024-01-31'},voided:false},{id:'C',lot:l,voided:true}]
 const q={search:'alpha',category:'medicine',location:'Hall',owner:'Shared',expiry:'',voided:false,sort:'expiryAsc'}
 assert.deepEqual(filterCabinet(lots,q,'2024-01-01').map(r=>r.id),['B','A'])
 assert.deepEqual(filterCabinet(lots,{...q,expiry:'soon'},'2024-01-01').map(r=>r.id),['B'])
 assert.equal(filterCabinet(lots,{...q,owner:'Someone else'},'2024-01-01').length,0)
})
