import test from 'node:test'
import assert from 'node:assert/strict'
import { watch } from 'vue'
import { resolveWindowSurface } from '../src/window-surface.ts'
import { planGeometry } from '../src/window-geometry.ts'
import { createWindowController } from '../src/useWindowController.ts'

const monitor = { x: -1920, y: 30, width: 1920, height: 1030, scale: 1.5 }
const normal = {x:-1640,y:135,width:1335,height:723}
const state = {monitor,rect:normal,maximized:false,minimized:false,visible:true,scale:1.5}
const deferred = () => { let resolve; const promise = new Promise(r => {resolve=r}); return {promise,resolve} }
function fake(initial={}, overrides={}) {
  const log=[], value={...state,...initial}; let notify=()=>{}, unlistens=0
  const record = (name, fn=()=>{}) => async (...args) => {log.push([name,...args]); await fn(...args)}
  const adapter = {
    available:true, read: async()=>({...structuredClone(value),inner:{width:value.rect.width,height:value.rect.height}}),
    listen:async(cb)=>{notify=cb; return ()=>{unlistens++}},
    appearance:async s=>{log.push(['appearance',s]);return s==='auth'?'system-rounded':'rectangular'}, setResizable:record('resize'), setMaximizable:record('canMaximize'),
    setMinimum:record('minimum'), setSize:record('size', size=>{value.rect={...value.rect,...size}}),
    setPosition:record('position', pos=>{value.rect={...value.rect,...pos}}),
    unmaximize:record('unmaximize',()=>{value.maximized=false}),
    minimize:record('minimize'), close:record('close'),
    toggleMaximize:record('toggle',()=>{value.maximized=!value.maximized}),
    startDragging:record('drag'), startResizeDragging:record('resizeDrag'), ...overrides
  }
  return {log,value,adapter, emit:()=>notify(),disposed:()=>unlistens}
}
test('surface follows real app branches: auth lock wins over transitions and public dialogs',()=>{
  const idle={locked:false,locking:false,memberOpen:false,familyPanelOpen:false,transitioning:false}
  assert.equal(resolveWindowSurface(idle,'workspace'),'auth')
  for (const property of ['memberOpen','familyPanelOpen'])
    assert.equal(resolveWindowSurface({...idle,[property]:true},'auth'),'workspace')
  assert.equal(resolveWindowSurface({...idle,transitioning:true},'workspace'),'workspace')
  for (const property of ['locked','locking'])
    assert.equal(resolveWindowSurface({...idle,[property]:true,memberOpen:true,transitioning:true},'workspace'),'auth')
})
test('geometry uses physical origin/scale; clamps detached remembered bounds and undersized workspace',()=>{
  const auth=planGeometry('auth',monitor)
  assert.equal(auth.width,1335); assert.equal(auth.height,723)
  assert.ok(auth.x>=-1920 && auth.x+auth.width<=0 && auth.y>=30)
  const tiny={x:0,y:-800,width:650,height:375,scale:1.25}
  const ws=planGeometry('workspace',tiny, {x:5000,y:2000,width:950,height:700})
  assert.ok(ws.x>=0 && ws.x+ws.width<=650 && ws.y>=-800 && ws.y+ws.height<=-425)
  assert.ok(ws.min.width<700 && ws.min.height<400)
})
test('workspace appearance precedes expanding; auth restores before restricting controls and rounds after geometry',async()=>{
  const f=fake(); const c=createWindowController(f.adapter)
  await c.setSurface('workspace')
  assert.deepEqual(f.log[0],['appearance','workspace'])
  assert.ok(f.log.some(([k,v])=>k==='resize'&&v)); assert.equal(c.appliedSurface.value,'workspace')
  f.log.length=0; f.value.maximized=true
  await c.setSurface('auth')
  assert.deepEqual(f.log[0],['unmaximize']); assert.ok(f.log.some(([k,v])=>k==='canMaximize' && !v))
  assert.deepEqual(f.log.at(-1),['appearance','auth']); assert.equal(c.appearanceMode.value,'system-rounded')
  await c.toggleMaximize(); await c.startResizeDragging('East'); await c.close()
  assert.equal(f.log.filter(([k])=>k==='toggle'||k==='resizeDrag').length,0)
  assert.deepEqual(f.log.at(-1),['close']); c.dispose()
})
test('superseded workspace transition cannot enable resize after lock',async()=>{
  const wait=deferred(), started=deferred()
  const f=fake({}, {appearance:async surface=>{f.log.push(['appearance',surface]); if(surface==='workspace'){started.resolve(); await wait.promise}}})
  const c=createWindowController(f.adapter); const w=c.setSurface('workspace'); await started.promise
  const a=c.setSurface('auth'); wait.resolve(); await Promise.all([w,a])
  assert.equal(c.appliedSurface.value,'auth'); assert.equal(f.log.filter(([k,v])=>k==='resize'&&v).length,0)
  c.dispose()
})
test('workspace appearance failure never expands; close remains usable and explicit retry succeeds',async()=>{
  let fail=true; const f=fake({}, {appearance:async surface=>{if(fail&&surface==='workspace')throw new Error('synthetic path')}})
  const c=createWindowController(f.adapter); await c.setSurface('workspace')
  assert.equal(c.appliedSurface.value,null); assert.ok(c.error.value); assert.equal(f.log.length,0)
  await c.close(); assert.deepEqual(f.log,[['close']]); fail=false; await c.retry()
  assert.equal(c.appliedSurface.value,'workspace'); assert.equal(c.error.value,null); c.dispose()
})
test('user drag/resize and OS maximize events update from reality without a setSize feedback loop',async()=>{
  const f=fake(); const c=createWindowController(f.adapter)
  await c.setSurface('workspace'); f.log.length=0
  f.value.rect={x:-1300,y:100,width:1020,height:650}; f.value.maximized=true
  await c.refresh(); assert.equal(c.maximized.value,true); await c.startResizeDragging('West')
  assert.equal(f.log.length,0)
  f.value.maximized=false; await c.refresh(); await c.startResizeDragging('NorthWest')
  await c.toggleMaximize(); assert.equal(c.maximized.value,true)
  assert.deepEqual(f.log,[['resizeDrag','NorthWest'],['toggle']]); c.dispose()
})
test('removing a monitor repairs a stranded window once; normal moves do not recenter',async()=>{
  const f=fake(); const c=createWindowController(f.adapter); await c.setSurface('workspace'); f.log.length=0
  f.value.monitor={x:0,y:0,width:1440,height:900,scale:1}
  await c.refresh(); assert.ok(f.log.some(([k])=>k==='position'))
  f.log.length=0; await c.refresh(); assert.equal(f.log.length,0); c.dispose()
})
test('unmount disposes even late native listener setup; non-native preview does not claim an applied HWND',async()=>{
  const wait=deferred(),started=deferred(); let freed=0
  const f=fake({}, {listen:async()=>{started.resolve();await wait.promise;return ()=>freed++}})
  const c=createWindowController(f.adapter); const mounting=c.mount(); await started.promise; c.dispose()
  wait.resolve(); await mounting; assert.equal(freed,1)
  const b=createWindowController(null); await b.setSurface('workspace'); await b.minimize(); await b.close()
  assert.equal(b.available,false); assert.equal(b.appliedSurface.value,null); b.dispose()
})
test('intrinsic form height can grow Auth within the work area without jumping its position; no repeated writes',async()=>{
  const f=fake(); const c=createWindowController(f.adapter); await c.setSurface('auth')
  const before={...f.value.rect}; f.log.length=0
  await c.setAuthContentHeight(560)
  assert.equal(f.value.rect.height,840); assert.equal(f.value.rect.y,before.y)
  assert.ok(!f.log.some(([k])=>k==='canMaximize'||k==='resize'))
  f.log.length=0; await c.setAuthContentHeight(560.2); assert.equal(f.log.length,0)
  await c.setAuthContentHeight(2000); assert.ok(f.value.rect.height<monitor.height)
  await c.setSurface('workspace'); f.log.length=0; await c.setAuthContentHeight(490)
  assert.equal(f.log.length,0); c.dispose()
})
test('workspace normal bounds survive a lock/reopen; queued double toggles follow consecutive OS replies',async()=>{
  const f=fake(); const c=createWindowController(f.adapter); await c.setSurface('workspace')
  f.value.rect={x:-1500,y:40,width:1100,height:670}; const before={...f.value.rect}; await c.refresh()
  await c.setSurface('auth'); await c.setSurface('workspace'); assert.deepEqual(f.value.rect,before)
  const first=c.toggleMaximize(),second=c.toggleMaximize(); await Promise.all([first,second])
  assert.equal(c.maximized.value,false); assert.equal(f.log.filter(([k])=>k==='toggle').length,2); c.dispose()
})
test('Auth recomputes its native region exactly once per actual scale/size change, never for normal moves',async()=>{
  const f=fake(); const c=createWindowController(f.adapter); await c.setSurface('auth'); f.log.length=0
  f.value.rect.x+=40; await c.refresh(); assert.equal(f.log.length,0)
  f.value.rect.width+=2; await c.refresh(); await c.refresh()
  assert.deepEqual(f.log,[['appearance','auth']]); f.log.length=0
  f.value.monitor={...monitor,scale:1.25}; f.value.scale=1.25
  await c.refresh(); await c.refresh()
  assert.equal(f.log.filter(([k])=>k==='appearance').length,1); c.dispose()
})
test('retry on the current surface reads native state without unmounting Desk or resetting its bounds',async()=>{
  const f=fake({}, {minimize:async()=>{throw new Error('unavailable')}})
  const c=createWindowController(f.adapter); await c.setSurface('workspace')
  const changes=[], stop=watch(c.appliedSurface,v=>changes.push(v),{flush:'sync'})
  const read=f.adapter.read; let fail=true
  f.adapter.read=async()=>{if(fail) throw new Error('read unavailable'); return read()}
  f.log.length=0; await c.minimize(); assert.ok(c.error.value)
  await c.retry(); assert.ok(c.error.value,'a failed read is not recovery')
  fail=false; f.value.maximized=true; await c.retry()
  assert.equal(c.maximized.value,true); assert.equal(c.error.value,null)
  assert.deepEqual(changes,[]); assert.deepEqual(f.log,[])
  stop(); c.dispose()
})
test('failed monitor repair remains pending for explicit retry; no surface remount',async()=>{
  const f=fake(); const c=createWindowController(f.adapter); await c.setSurface('workspace')
  const changes=[], stop=watch(c.appliedSurface,v=>changes.push(v),{flush:'sync'})
  const update=f.adapter.setMinimum; let fail=true
  f.adapter.setMinimum=async s=>{if(fail) throw new Error('temporary rejection'); await update(s)}
  f.value.monitor={x:0,y:0,width:800,height:580,scale:1}
  await c.refresh(); assert.ok(c.error.value); assert.ok(f.value.rect.x<0)
  fail=false; f.log.length=0; await c.retry(); assert.equal(c.error.value,null)
  assert.ok(f.value.rect.x>=0); assert.ok(f.log.some(([k])=>k==='position'))
  assert.ok(!f.log.some(([k])=>k==='appearance'||k==='canMaximize')); assert.deepEqual(changes,[])
  stop(); c.dispose()
})
test('a burst during an in-flight resize query schedules one follow-up, and teardown cancels queued resize',async t=>{
  t.mock.timers.enable({apis:['setTimeout']})
  const f=fake(); const c=createWindowController(f.adapter); await c.mount(); await c.setSurface('workspace')
  const read=f.adapter.read, wait=deferred(), start=deferred();let reads=0
  f.adapter.read=async()=>{++reads;start.resolve(); await wait.promise;return read()}
  f.emit(); f.emit(); t.mock.timers.tick(35); await start.promise
  for(let n=0;n<40;++n)f.emit()
  t.mock.timers.tick(100); assert.equal(reads,1)
  wait.resolve(); await new Promise(r=>setImmediate(r)); t.mock.timers.tick(35); await new Promise(r=>setImmediate(r))
  assert.equal(reads,2); f.emit(); c.dispose(); t.mock.timers.tick(100); await new Promise(r=>setImmediate(r))
  assert.equal(reads,2); assert.equal(f.disposed(),1)
})
test('listener failure survives a successful transition; concurrent retry reconnects once without dropping Desk and OS maximize updates',async t=>{
  t.mock.timers.enable({apis:['setTimeout']})
  let calls=0,freed=0,osEvent=()=>{}
  const waiting=deferred(), started=deferred()
  const f=fake({}, {listen:async cb=>{
    if(++calls===1) throw new Error('OS event subscription refused')
    started.resolve(); await waiting.promise; osEvent=cb
    return ()=>{++freed}
  }})
  const c=createWindowController(f.adapter)
  await c.mount(); assert.ok(c.error.value)
  await c.setSurface('workspace'); assert.ok(c.error.value,'applying geometry did not fix the subscription')
  const changes=[],off=watch(c.appliedSurface,v=>changes.push(v),{flush:'sync'}); f.log.length=0
  const x=c.retry(),y=c.retry(); await started.promise; assert.equal(calls,2); waiting.resolve()
  await Promise.all([x,y]); assert.equal(c.error.value,null)
  assert.deepEqual(changes,[]); assert.deepEqual(f.log,[])
  f.value.maximized=true; osEvent(); t.mock.timers.tick(40); await new Promise(r=>setImmediate(r))
  assert.equal(c.maximized.value,true); await c.mount(); assert.equal(calls,2)
  off(); c.dispose(); assert.equal(freed,1)
})

test('opt-in persisted normal workspace bounds restore and clamp, never capture auth or maximized geometry',async()=>{
 let saved={x:8000,y:9000,width:1400,height:1000,scale:1.5},writes=0
 const memory={read:()=>saved,write:value=>{saved={...value};writes++;return true},clear:()=>{saved=null;return true}}
 const f=fake(),c=createWindowController(f.adapter,memory)
 c.setRemembering(true)
 await c.setSurface('auth')
 assert.equal(writes,0)
 await c.setSurface('workspace')
 assert.ok(f.value.rect.x>=monitor.x&&f.value.rect.x+f.value.rect.width<=monitor.x+monitor.width)
 f.value.rect={x:-1500,y:40,width:1000,height:600};await c.refresh()
 await c.setSurface('auth')
 assert.equal(saved.width,1000)
 assert.equal(saved.height,600)
 const before={...saved};await c.refresh();assert.deepEqual(saved,before)
 c.setRemembering(false);assert.equal(saved,null);c.dispose()
})

test('window memory rejects malformed bounds and keeps negative display origins',async()=>{
 const {localWindowMemory,validNormalBounds}=await import('../src/window-memory.ts')
 let raw=null
 const memory=localWindowMemory({getItem:()=>raw,setItem:(_key,s)=>{raw=s},removeItem:()=>{raw=null}})
 assert.equal(memory.read(),null)
 assert.equal(memory.write({x:0,y:0,width:0,height:600,scale:1}),false)
 assert.equal(validNormalBounds({x:0,y:0,width:1200,height:700,scale:Infinity}),null)
 const bounds={x:-1600,y:30,width:1250,height:700,scale:1.5}
 assert(memory.write(bounds));assert.deepEqual(memory.read(),bounds)
 raw='{"x":9}';assert.equal(memory.read(),null);assert(memory.clear())
})
test('public reader fits the current display without touching remembered member bounds; Back restores rounded auth',async()=>{
 const normal={x:5,y:8,width:901,height:599,scale:1},writes=[]
 const f=fake({monitor:{x:0,y:0,width:1920,height:1080,scale:1},scale:1})
 const c=createWindowController(f.adapter,{read:()=>normal,write:r=>{writes.push(r);return true},clear:()=>true})
 c.setRemembering(true)
 await c.setSurface('auth');const auth={...f.value.rect}
 const idle={locked:false,locking:false,memberOpen:false,familyPanelOpen:false,transitioning:false,publicReader:true}
 assert.equal(resolveWindowSurface(idle),'reference')
 assert.equal(resolveWindowSurface({...idle,locked:true}),'reference')
 assert.equal(resolveWindowSurface({...idle,locking:true},'reference'),'auth')
 assert.equal(resolveWindowSurface({...idle,memberOpen:true}),'workspace')
 await c.setSurface('reference');assert.equal(f.value.rect.width,1280);assert.equal(f.value.rect.height,810)
 assert.deepEqual(f.log.filter(([k])=>k==='appearance').at(-1),['appearance','workspace'])
 await c.startResizeDragging('East');await c.toggleMaximize();assert.equal(c.maximized.value,true)
 await c.setSurface('auth');assert.equal(c.maximized.value,false);assert.deepEqual(f.value.rect,auth)
 await c.setSurface('reference'); f.value.monitor={x:-620,y:-400,width:620,height:400,scale:1.25};f.value.scale=1.25
 await c.refresh(); const r=f.value.rect;assert.ok(r.x>=-620&&r.y>=-400&&r.x+r.width<=0&&r.y+r.height<=0)
 f.value.monitor={x:0,y:0,width:1920,height:1080,scale:1};f.value.scale=1
 await c.setSurface('auth');assert.equal(writes.length,0)
 await c.setSurface('workspace');assert.deepEqual(f.value.rect,{x:5,y:8,width:901,height:599})
 c.dispose()
})

/** Simulates measured Windows client/outer divergence: DWM auth shadow adds non-client
 * space around the rendered content. A native setSize() writes the *inner* size. */
function framedFake(area=monitor){
 const inset={width:Math.round(22*area.scale/1.5),height:Math.round(13*area.scale/1.5)}
 const desired={width:Math.round(890*area.scale),height:Math.round(482*area.scale)}
 let framed=true
 const f=fake({monitor:area,scale:area.scale,rect:{x:area.x+24,y:area.y+24,width:desired.width+inset.width,height:desired.height+inset.height}})
 const client=()=>({width:f.value.rect.width-(framed?inset.width:0),height:f.value.rect.height-(framed?inset.height:0)})
 f.adapter.read=async()=>({...structuredClone(f.value),inner:client()})
 f.adapter.appearance=async surface=>{f.log.push(['appearance',surface]);framed=surface==='auth';return framed?'system-rounded':'rectangular'}
 f.adapter.setSize=async size=>{f.log.push(['size',size]);f.value.rect={...f.value.rect,width:size.width+(framed?inset.width:0),height:size.height+(framed?inset.height:0)}}
 return {...f,inset,desired,client}
}
test('Q1-04 public reader round-trip keeps the login client size with real non-client insets',async()=>{
 for(const scale of [1,1.25,1.5]){
  const area={...monitor,scale},f=framedFake(area),c=createWindowController(f.adapter)
  await c.setSurface('auth')
  assert.deepEqual(f.client(),f.desired)
  for(let i=0;i<3;i++){
   await c.setSurface('reference')
   await c.setSurface('auth')
   assert.deepEqual(f.client(),f.desired,'return lost '+scale+' client pixels')
   assert.equal(f.value.rect.width,f.desired.width+f.inset.width)
   const before=f.log.length
   await c.refresh();await c.refresh()
   assert.equal(f.log.length,before,'settled shape must not repeat writes')
  }
  c.dispose()
 }
})
test('Q1-04 auth content remeasurement uses measured frame within a narrow monitor work area',async()=>{
 const area={x:-620,y:-900,width:620,height:900,scale:1.5}
 const f=framedFake(area),c=createWindowController(f.adapter),pad=Math.round(area.scale*12)
 await c.setSurface('reference');await c.setSurface('auth')
 await c.setAuthContentHeight(2000)
 const outer=f.value.rect
 assert.equal(outer.width,area.width-2*pad)
 assert.equal(outer.height,area.height-2*pad)
 assert.ok(outer.x>=area.x&&outer.y>=area.y&&outer.x+outer.width<=0&&outer.y+outer.height<=0)
 assert.deepEqual(f.client(),{width:outer.width-f.inset.width,height:outer.height-f.inset.height})
 f.log.length=0;await c.refresh();await c.refresh();assert.equal(f.log.length,0)
 c.dispose()
})
test('Q1-04 auth post-appearance correction cannot publish a superseded epoch',async()=>{
 const f=framedFake(),c=createWindowController(f.adapter)
 await c.setSurface('reference')
 const original=f.adapter.read,appearance=f.adapter.appearance,entered=deferred(),resume=deferred()
 let afterAuth=false
 f.adapter.appearance=async surface=>{const result=await appearance(surface);if(surface==='auth')afterAuth=true;return result}
 f.adapter.read=async()=>{if(afterAuth){afterAuth=false;entered.resolve();await resume.promise}return original()}
 const transitioning=c.setSurface('auth');await entered.promise
 const cutoff=f.log.length,newer=c.setSurface('reference')
 resume.resolve();await Promise.all([transitioning,newer])
 assert.equal(c.appliedSurface.value,'reference')
 assert.deepEqual(f.log[cutoff],['appearance','workspace'],'stale auth wrote geometry before newer transition')
 c.dispose()
})

test('Q1-04 hidden non-minimized auth returns at the same client size without showing the window',async()=>{
 const f=framedFake(),c=createWindowController(f.adapter)
 await c.setSurface('reference')
 f.value.visible=false
 await c.setSurface('auth')
 assert.equal(f.value.visible,false)
 assert.deepEqual(f.client(),f.desired)
 c.dispose()
})

function traceSnapshots(f){
 const old=f.adapter.read
 f.adapter.read=async()=>{
  const snapshot=await old()
  f.log.push(['read',snapshot])
  return snapshot
 }
}
test('Q7 auth reuses the rounded snapshot when reconciliation does not write',async()=>{
 // Zero non-client extents case: both initial auth and return from reference
 // have no subsequent move, resize or appearance write after the rounded read.
 const f=fake(),c=createWindowController(f.adapter)
 traceSnapshots(f)
 for(const route of ['auth','reference','auth']){
  f.log.length=0
  await c.setSurface(route)
  const reads=f.log.filter(([kind])=>kind==='read')
  assert.equal(c.appliedSurface.value,route)
  assert.deepEqual(c.actual.value,reads.at(-1)[1])
  if(route==='auth'){
   assert.equal(reads.length,3,'auth repeated the rounded read without a corrective write')
   assert.deepEqual(f.log.at(-2),['appearance','auth'])
  }else assert.equal(reads.length,2,'workspace geometry still needs its final read')
 }
 c.dispose()
})
test('Q7 an auth correction still snapshots the updated client, frame and position',async()=>{
 const f=framedFake(),c=createWindowController(f.adapter)
 traceSnapshots(f)
 await c.setSurface('reference')
 f.log.length=0;await c.setSurface('auth')
 const reads=f.log.filter(([kind])=>kind==='read')
 assert.equal(reads.length,4)
 assert.deepEqual(f.log.at(-2),['appearance','auth'],'rounded mask applied to corrected size')
 assert.deepEqual(c.actual.value,reads.at(-1)[1])
 assert.deepEqual(c.actual.value.inner,f.desired)
 assert.equal(c.actual.value.rect.width,f.desired.width+f.inset.width)
 c.dispose()
})
