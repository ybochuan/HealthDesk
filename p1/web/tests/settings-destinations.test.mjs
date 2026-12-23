import test from 'node:test'
import assert from 'node:assert/strict'
import {familySettingRoutes,familyDestination} from '../src/settings-destinations.ts'
test('family routes are fixed navigation targets, not permissions or user-provided paths',()=>{
 for(const [id,target] of Object.entries(familySettingRoutes)){
  assert.equal(familyDestination(id,true),target)
  if(id!=='devices.bindings')assert.equal(familyDestination(id,false),target)
 }
 assert.equal(familyDestination('devices.bindings',false),undefined)
 for(const id of ['__proto__','toString','unknown','data.memberBackup','family'])assert.equal(familyDestination(id,true),undefined)
 assert(Object.isFrozen(familySettingRoutes))
})
