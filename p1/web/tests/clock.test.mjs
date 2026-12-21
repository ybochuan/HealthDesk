import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {runInNewContext} from 'node:vm'
import {isLockedError} from '../src/errors.ts'

test('passive time-zone watch ignores spring and fall offsets, but detects a zone change',()=>{
 const source=readFileSync(new URL('../src/App.vue',import.meta.url),'utf8')
 const expression=source.match(/^const zoneNow=([^\n]+)/m)?.[1]
 assert.ok(expression,'the root must have a zone identity sampler')
 const key=(zone,offset)=>runInNewContext('('+expression+')()',{
  Intl:{DateTimeFormat:()=>({resolvedOptions:()=>({timeZone:zone})})},
  Date:class{getTimezoneOffset(){return offset}},
 })
 assert.equal(key('America/New_York',300),key('America/New_York',240))
 assert.equal(key('America/New_York',240),key('America/New_York',300))
 assert.notEqual(key('America/New_York',300),key('America/Lima',300))
})

async function clockHarness(result='storage.failed'){
 const source=readFileSync(new URL('../src/App.vue',import.meta.url),'utf8')
 const scope=source.slice(source.indexOf("let zone=''"),source.indexOf('watch(locale,'))
 const calls=[],timers=new Map()
 let next=0,retryOnly
 const session={value:{token:'first'}}
 const locked={value:false}
  const context={
   session,locked,isLockedError,loadPending(){},Event:class{},
  Intl:{DateTimeFormat:()=>({resolvedOptions:()=>({timeZone:'Asia/Taipei'})})},
  clearTimeout(id){timers.delete(id)},
  window:{setTimeout(cb,ms){timers.set(++next,{cb,ms});return next},dispatchEvent(){}},
  async invoke(name,payload){calls.push([name,payload?.token]);if(name==='sync_alerts')retryOnly=payload.onlyPending;if(result)throw result},
 }
 const clockChanged=runInNewContext(scope+'\nclockChanged',context)
 async function settle(){await new Promise(setImmediate)}
 async function nextTimer(ms){
  assert.equal(timers.size,1)
  const [id,timer]=timers.entries().next().value
  assert.equal(timer.ms,ms)
  timers.delete(id);timer.cb();await settle()
 }
 return {calls,timers,get retryOnly(){return retryOnly},session,locked,clockChanged,settle,nextTimer,fix(){result=''}}
}

test('an unlocked clock rebuild retries the same day and stops after recovery',async()=>{
 const h=await clockHarness()
 h.clockChanged();await h.settle()
 h.fix();await h.nextTimer(2000)
 assert.deepEqual(h.calls,[['retime_alerts','first'],['sync_alerts','first']])
 assert.equal(h.timers.size,0)
})

test('repeated clock rebuild failures back off and then stop',async()=>{
 const h=await clockHarness()
 h.clockChanged();await h.settle()
 for(const delay of [2000,10000,30000])await h.nextTimer(delay)
 assert.equal(h.calls.length,4)
 assert.equal(h.timers.size,0)
})

test('a queued retry never runs for an expired or replaced session',async()=>{
 const h=await clockHarness()
 h.clockChanged();await h.settle()
 h.session.value={token:'second'}
 await h.nextTimer(2000)
 assert.deepEqual(h.calls,[['retime_alerts','first']])
  const expired=await clockHarness('session.locked')
 expired.clockChanged();await expired.settle()
 assert.equal(expired.timers.size,0)
})

test('a new clock event replaces the previous retry series',async()=>{
 const h=await clockHarness()
 h.clockChanged();await h.settle()
 h.clockChanged();await h.settle()
 h.fix();await h.nextTimer(2000)
 assert.equal(h.calls.length,3)
 assert.equal(h.timers.size,0)
})

test('clock retries must not request an unconditional rebuild after the first attempt',async()=>{
 const h=await clockHarness()
 h.clockChanged();await h.settle()
 h.fix();await h.nextTimer(2000)
 assert.equal(h.retryOnly,true)
})
