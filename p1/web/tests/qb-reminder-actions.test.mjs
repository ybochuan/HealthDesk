import assert from 'node:assert/strict'
import test from 'node:test'
import fs from 'node:fs'
import vm from 'node:vm'
import {stripTypeScriptTypes} from 'node:module'
const src=name=>fs.readFileSync(new URL('../src/'+name,import.meta.url),'utf8')
function actualAppHandlers(context){
 const app=src('App.vue')
 return vm.runInNewContext(stripTypeScriptTypes(app.slice(app.indexOf('async function loadPending(){'),app.indexOf('function alertOpened(){')))+';({loadPending,mutatePending})',context)
}
function harness(invoke){
 const value=v=>({value:v})
 const context={session:value({token:'synthetic'}),generation:value(1),locking:value(false),switching:value(false),pendingAlerts:value([]),locked:value(false),pendingRequest:0,lockedAlerting:value(false),pendingState:value('loading'),pendingLoaded:value(false),pendingMutation:value(false),pendingActionError:value(''),pendingReading:false,isLockedError:()=>false,isErrorCode:()=>false,invoke}
 return {...actualAppHandlers(context),context}
}
test('initial reminder fetch rejection is not a successful empty list',async()=>{
 const {loadPending,context}=harness(async()=>{throw new Error('synthetic rejected read')})
 await loadPending()
 assert.equal(context.pendingState.value,'error')
})
test('single confirmation coalesces duplicate in-flight submissions',async()=>{
 let calls=0,finish
 const wait=new Promise(r=>finish=r)
 const {mutatePending,context}=harness(async(cmd)=>{if(cmd==='pending_alerts')return [];calls++;await wait})
 context.pendingAlerts.value=[{key:'a'}];context.pendingState.value='ready'
 const a=mutatePending('one',['a']),b=mutatePending('one',['a'])
 const observed=calls
 finish();await Promise.all([a,b])
 assert.equal(observed,1)
})
test('in-app mode reminder settings entry still has the same action name',()=>{
 const template=src('NotificationCenter.vue')
 const line=template.split('\n').find(l=>l.includes('data-test="center-settings"'))
 assert.match(line,/t\('alertSettings'\)/)
})
test('overview displays one primary summary route per repeated target',()=>{
 const desk=src('Desk.vue')
 const lines=desk.split('\n').filter(l=>l.includes('pending-review')&&(l.includes('openSleep()')||l.includes('openActivity()')||l.includes("go('reports')")))
 // For the default trend page the recent rows must not repeat targets visible in the Today card.
 const recent=lines.filter(l=>l.includes("page==='overview'"))
 assert.equal(recent.filter(l=>!l.includes("view!=='trend'")).length,0)
})
test('diagnostics action routes a ready preview rather than always rerunning self-test',()=>{
 const desk=src('Desk.vue')
 const body=desk.slice(desk.indexOf('function focusSupport('),desk.indexOf('function settingSectionChanged('))
 const targets=[]
 const preview={focus:()=>targets.push('preview'),scrollIntoView(){}}
 const panel={querySelector:selector=>selector.includes('preview')?preview:{focus:()=>targets.push('self-test')},scrollIntoView(){}}
 const doc={querySelector:selector=>selector.includes('preview')?preview:panel}
 vm.runInNewContext(stripTypeScriptTypes(body)+';focusSupport("about.diagnostics")',{document:doc})
 assert.equal(targets[0],'preview')
})

test('first read, same-session refresh failure and explicit retry distinguish unknown from empty',async()=>{
 let fail=true
 const {loadPending,context}=harness(async()=>{if(fail)throw Error('synthetic');return [{key:'a'}]})
 await loadPending()
 assert.equal(context.pendingLoaded.value,false)
 assert.equal(context.pendingState.value,'error')
 fail=false;await loadPending()
 assert.equal(context.pendingState.value,'ready')
 assert.equal(context.pendingLoaded.value,true)
 fail=true;await loadPending()
 assert.equal(context.pendingState.value,'error')
 assert.equal(context.pendingAlerts.value[0].key,'a')
})
test('row, batch and snooze share one gate; stale reads cannot restore acknowledged rows',async()=>{
 let finishFetch,finishWrite,oldReturned=false,ops=[]
 const {loadPending,mutatePending,context}=harness(async(cmd)=>{
  if(cmd==='pending_alerts'){
   if(oldReturned)return []
   oldReturned=true
   return await new Promise(r=>finishFetch=r)
  }
  ops.push(cmd)
  await new Promise(r=>finishWrite=r)
 })
 context.pendingAlerts.value=[{key:'a'},{key:'b'}];context.pendingState.value='ready'
 const oldRead=loadPending()
 const write=mutatePending('batch',['a','b'])
 assert.equal(await mutatePending('one',['a']),false)
 assert.equal(await mutatePending('snooze',['b'],5),false)
 finishWrite()
 assert.equal(await write,true)
 finishFetch([{key:'a'},{key:'b'}]);await oldRead
 assert.equal(context.pendingAlerts.value.length,0)
 assert.deepEqual(ops,['acknowledge_batch'])
})
test('late rejected read/ack cannot modify new member state or show old error',async()=>{
 let finishFetch,finishWrite
 const {loadPending,mutatePending,context}=harness(async(cmd)=>{
  if(cmd==='pending_alerts')return await new Promise((_,reject)=>finishFetch=reject)
  return await new Promise((_,reject)=>finishWrite=reject)
 })
 context.pendingAlerts.value=[{key:'a'}];context.pendingState.value='ready'
 const read=loadPending(),write=mutatePending('one',['a'])
 context.generation.value++;context.pendingRequest++;context.session.value={token:'new-member'}
 context.pendingAlerts.value=[{key:'other-member'}];context.pendingState.value='ready';context.pendingMutation.value=true
 finishFetch(Error('old read'));finishWrite(Error('old mutation'))
 await read;assert.equal(await write,false)
 assert.equal(context.pendingAlerts.value[0].key,'other-member')
 assert.equal(context.pendingActionError.value,'')
 assert.equal(context.pendingMutation.value,true)
})
test('failed mutation reports safe error and refreshes instead of clearing reminder',async()=>{
 const {mutatePending,context}=harness(async(cmd)=>{if(cmd==='pending_alerts')return [{key:'a'}];throw Error('opaque synthetic error')})
 context.pendingAlerts.value=[{key:'a'}];context.pendingState.value='ready'
 assert.equal(await mutatePending('one',['a']),false)
 assert.equal(context.pendingActionError.value,'batchFailed')
 assert.equal(context.pendingAlerts.value[0].key,'a')
 assert.equal(context.pendingMutation.value,false)
})
