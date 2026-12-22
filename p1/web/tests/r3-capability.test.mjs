import test from 'node:test'
import assert from 'node:assert/strict'
import {readR3Capability} from '../src/r3-capability.ts'
test('only the native candidate build flag true exposes the mobile review workflow',async()=>{
  for(const v of [false,'true',1,{enabled:true},null,undefined]) {
    assert.equal(await readR3Capability(async()=>v),false)
  }
  assert.equal(await readR3Capability(async(name)=>{assert.equal(name,'device_candidate_enabled');return true}),true)
  assert.equal(await readR3Capability(async()=>{throw new Error('default backend has no candidate plugin')}),false)
})
