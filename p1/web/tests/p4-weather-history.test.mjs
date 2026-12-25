import test from 'node:test'
import assert from 'node:assert/strict'
import {pageResult, historyQuery, payload, settings} from '../src/p4-weather-history.ts'
const id='a'.repeat(32)
test('calendar bounds preserve the recorded city day',()=>{
  assert.doesNotThrow(()=>historyQuery('2024-01-01','2024-12-31','','',''))
  for(const day of ['2024-02-30','2023-12-31','2025-01-01'])assert.throws(()=>historyQuery('2024-01-01',day,'','',''))
})
test('opaque page and revision fail closed',()=>{
  const item={Target:{kind:'Measurement',day:'2024-02-29',revision:1,id}}
  assert.deepEqual(pageResult([[item],id],'Target').items,[item])
  for(const v of [[[],42],[[item],null],[[{Snapshot:{id}}],null]])assert.throws(()=>pageResult(v,'Link'))
  assert.throws(()=>settings({enabled:true,revision:0}))
  assert.throws(()=>payload({temperatureC:0,humidityPct:null}))
})
test('health IDs retain exact case',()=>{
 const entry={Target:{id:'B'.repeat(32),kind:'Activity',revision:1,day:'2026-12-24'}}
 assert.deepEqual(pageResult([[entry],null],'Target').items,[entry])
})
