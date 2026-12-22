import test from 'node:test'
import assert from 'node:assert/strict'
import {canRenewFromInput} from '../src/inactivity.ts'
test('only deliberate, trusted foreground input can renew the session',()=>{
 for(const type of ['pointerdown','keydown','wheel']){
  const event={type,isTrusted:true}
  assert.equal(canRenewFromInput(event,true,true),true)
  assert.equal(canRenewFromInput({...event,isTrusted:false},true,true),false)
  assert.equal(canRenewFromInput(event,false,true),false)
  assert.equal(canRenewFromInput(event,true,false),false)
 }
 for(const type of ['pointermove','focus','visibilitychange','hd-alert-open','timer','mousemove','keydown-repeat'])
  assert.equal(canRenewFromInput({type,isTrusted:true},true,true),false)
 assert.equal(canRenewFromInput({type:'keydown',isTrusted:true,repeat:true},true,true),false)
})
