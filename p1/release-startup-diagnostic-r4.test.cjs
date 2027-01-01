const {test}=require('node:test')
const assert=require('node:assert/strict')
const fs=require('node:fs'),os=require('node:os'),path=require('node:path')
const smoke=require('./smoke.cjs')
const counts=()=>({stdoutBytes:0,stderrBytes:0,attempts:0,lastProbe:'not-run',elapsedMs:0})
const child={exitCode:null,signalCode:null}
function clock(){let time=0;return {now:()=>time,delay:async ms=>{assert(ms>=0&&ms<=500);time+=ms}}}
function syntheticFailure(code,name='TypeError'){
 return {name,message:'private synthetic placeholder',cause:{code,message:'private synthetic cause'}}
}
test('safe classifier distinguishes transport failures without returning raw data',()=>{
 assert.equal(typeof smoke.classifyReleaseTransportError,'function')
 const examples=[
  [syntheticFailure('ECONNREFUSED'),'refused'],
  [syntheticFailure('ECONNRESET'),'reset'],
  [syntheticFailure('ETIMEDOUT'),'timeout'],
  [syntheticFailure('UND_ERR_CONNECT_TIMEOUT'),'timeout'],
  [syntheticFailure('arbitrary fake code','TimeoutError'),'timeout'],
  [{name:'AbortError',message:'private synthetic'},'aborted'],
  [syntheticFailure('ENETUNREACH'),'unreachable'],
  [{code:'EHOSTUNREACH'},'unreachable'],
  [syntheticFailure('SENSITIVE_CODE'),'other'],
  [null,'other'],
  [{get cause(){throw Error('private synthetic getter')}},'other']
 ]
 for(const [err,expected] of examples)assert.equal(smoke.classifyReleaseTransportError(err),expected)
})
test('failed 80s readiness records only fixed bounded counters and cannot pass',async t=>{
 const state=counts(),c=clock()
 let calls=0
 const ready=await smoke.waitForReleaseStartup({child,state,...c,launchFailed:()=>false,
  probe:async ms=>{
   assert(ms>0&&ms<=1000)
   const sample=[syntheticFailure('ECONNREFUSED'),syntheticFailure('ETIMEDOUT'),
    syntheticFailure('ECONNRESET'),syntheticFailure('private arbitrary')]
   throw sample[calls++%sample.length]
  }})
 assert.equal(ready,false);assert.equal(state.elapsedMs,80000);assert.equal(state.attempts,160)
 assert.equal(state.lastProbe,'transport-error')
 assert.equal(state.lastTransportFailure,'other')
 assert.deepEqual(state.transportFailureCounts,{refused:40,reset:40,timeout:40,aborted:0,unreachable:0,other:40})
 const root=fs.mkdtempSync(path.join(os.tmpdir(),'hd-r4-fixture-'))
 t.after(()=>fs.rmSync(root,{recursive:true,force:true}))
 const evidence=smoke.releaseStartupEvidence(root,child,state)
 assert.equal(evidence.lastTransportFailure,'other')
 assert.deepEqual(evidence.transportFailureCounts,state.transportFailureCounts)
 const safe=JSON.stringify(evidence)
 assert(!safe.includes('private')&&!safe.includes(root)&&!safe.includes('arbitrary'))
})
test('positive readiness remains required and failure counters do not promote HTTP failure',async()=>{
 const state=counts(),c=clock()
 let calls=0
 assert.equal(await smoke.waitForReleaseStartup({child,state,...c,launchFailed:()=>false,probe:async()=>{
  calls++
  if(calls===1)throw syntheticFailure('ECONNREFUSED')
  if(calls===2)return false
  return true
 }}),true)
 assert.equal(state.lastProbe,'ok')
 assert.equal(state.attempts,3)
 assert.equal(state.lastTransportFailure,'refused')
 assert.equal(state.transportFailureCounts.refused,1)
 const failed=counts(),c2=clock()
 assert.equal(await smoke.waitForReleaseStartup({child,state:failed,...c2,launchFailed:()=>false,probe:async()=>false}),false)
 assert.equal(failed.lastProbe,'not-ok');assert.equal(failed.lastTransportFailure,undefined)
})
