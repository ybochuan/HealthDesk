const {test}=require('node:test')
const assert=require('node:assert/strict'),fs=require('node:fs'),os=require('node:os'),path=require('node:path')
const {releaseStartupEvidence,waitForReleaseStartup}=require('./smoke.cjs')
const stats=()=>({stdoutBytes:17,stderrBytes:8,attempts:0,lastProbe:'not-run',elapsedMs:0})
function fixture(t){
 const root=fs.mkdtempSync(path.join(os.tmpdir(),'hd-smoke-diag-'))
 t.after(()=>fs.rmSync(root,{force:true,recursive:true}))
 return root
}
test('evidence shows only directory stages and counts, never paths/content',t=>{
 const root=fixture(t);fs.writeFileSync(path.join(root,'.healthdesk-isolated-token'),'synthetic secret')
 fs.mkdirSync(path.join(root,'accounts'))
 const data=releaseStartupEvidence(root,{exitCode:null,signalCode:null},stats())
 assert.deepEqual(data,{childExit:null,childSignal:null,token:'file',accounts:'directory',profile:'missing',stdoutBytes:17,stderrBytes:8,attempts:0,lastProbe:'not-run',elapsedMs:0})
 const serialized=JSON.stringify(data);assert(!serialized.includes(root)&&!serialized.includes('synthetic secret'))
 fs.unlinkSync(path.join(root,'.healthdesk-isolated-token'));fs.mkdirSync(path.join(root,'webview2-profile'))
 assert.equal(releaseStartupEvidence(root,{exitCode:1,signalCode:null},stats()).token,'missing')
 assert.equal(releaseStartupEvidence(root,{exitCode:1,signalCode:null},stats()).profile,'directory')
})
test('evidence distinguishes a link from a directory without following it',t=>{
 const root=fixture(t),target=path.join(root,'separate')
 fs.mkdirSync(target);fs.symlinkSync(target,path.join(root,'accounts'),process.platform==='win32'?'junction':'dir')
 assert.equal(releaseStartupEvidence(root,{exitCode:null,signalCode:null},stats()).accounts,'link')
})
function fakeClock(){
 let time=0;return {now:()=>time,delay:async ms=>{assert(ms>=0&&ms<=500);time+=ms}}
}
test('bounded startup poll succeeds only after probe returns ok',async()=>{
 const child={exitCode:null,signalCode:null},state=stats(),clock=fakeClock()
 let calls=0
 const ready=await waitForReleaseStartup({child,state,...clock,launchFailed:()=>false,probe:async ms=>{assert(ms>0&&ms<=1000);return ++calls===3}})
 assert.equal(ready,true);assert.equal(state.lastProbe,'ok');assert.equal(state.attempts,3);assert.equal(state.elapsedMs,1000)
})
test('bounded startup poll cannot pass on transport errors, non-ok or child exit',async()=>{
 const child={exitCode:null,signalCode:null},state=stats(),clock=fakeClock()
 const failed=await waitForReleaseStartup({child,state,...clock,launchFailed:()=>false,probe:async()=>{throw Error('private output')}})
 assert.equal(failed,false);assert.equal(state.elapsedMs,80000);assert.equal(state.attempts,160);assert.equal(state.lastProbe,'transport-error');assert(!JSON.stringify(state).includes('private output'))
 const state2=stats(),clock2=fakeClock()
 const exited=await waitForReleaseStartup({child:{exitCode:1,signalCode:null},state:state2,...clock2,launchFailed:()=>false,probe:async()=>{throw Error('must not probe')}})
 assert.equal(exited,false);assert.equal(state2.attempts,0)
 const state3=stats(),clock3=fakeClock()
 assert.equal(await waitForReleaseStartup({child,state:state3,...clock3,launchFailed:()=>false,probe:async()=>false}),false)
 assert.equal(state3.lastProbe,'not-ok')
})
test('actual smoke still requires token/release absent commands and positive readiness',()=>{
 const s=fs.readFileSync(path.join(__dirname,'smoke.cjs'),'utf8').split('async function releaseIsolatedFlow(){')[1].split('execute().catch')[0]
 for(const token of ['badExit!==0&&badExit!==null','one-time token consumed','accounts live in isolated root','webview2-profile','assert.deepEqual(flags','assertCompileIsolated(page)','if(!ready)throw Error','waitForReleaseStartup','AbortSignal.timeout'])assert(s.includes(token),token)
})
test('late success, signaled child and spawn failure cannot advance release startup',async()=>{
 let now=0;const child={exitCode:null,signalCode:null},state=stats()
 assert.equal(await waitForReleaseStartup({child,state,now:()=>now,delay:async ms=>{now+=ms},launchFailed:()=>false,probe:async()=>{now=80000;return true}}),false)
 assert.equal(state.elapsedMs,80000)
 for(const [c,launchFailed] of [[{exitCode:null,signalCode:'SIGTERM'},()=>false],[child,()=>true]]){
  const s=stats(),clock=fakeClock()
  assert.equal(await waitForReleaseStartup({child:c,state:s,...clock,launchFailed,probe:async()=>{throw Error('must not probe')}}),false)
  assert.equal(s.attempts,0)
 }
})
