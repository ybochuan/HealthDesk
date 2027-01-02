const test=require('node:test')
const assert=require('node:assert/strict')
const {releaseWindowsHostEvidence}=require('./smoke.cjs')

const liveChild={pid:1234,exitCode:null,signalCode:null}
const base={platform:'win32',hosted:true,child:liveChild}
const response=value=>({status:0,stdout:JSON.stringify(value),stderr:'SENSITIVE_PATH'})
const normal={webview2Machine:{status:'registered',version:'159.0.4402.55'},
 webview2User:{status:'not-registered',version:null},
 toolchain:{cl:true,link:true,nmake:true,rc:false},
 childState:'observed',mainWindowHandle:'present'}

test('host diagnostics run only in Windows hosted Release caller and are bounded',()=>{
 let calls=0
 const run=(command,args,options)=>{
  calls++
  assert.equal(command,'pwsh.exe')
  assert.equal(options.timeout,4000)
  assert.equal(options.maxBuffer,4096)
  assert.equal(options.windowsHide,true)
  assert.deepEqual(options.stdio,['ignore','pipe','pipe'])
  assert.equal(options.encoding,'utf8')
  assert.equal(args[0],'-NoLogo')
  assert(args.includes('-NoProfile')&&args.includes('-NonInteractive'))
  return response(normal)
 }
 assert.equal(releaseWindowsHostEvidence({...base,hosted:false,run}).status,'not-observed')
 assert.equal(releaseWindowsHostEvidence({...base,platform:'linux',run}).status,'not-observed')
 assert.equal(calls,0)
 const observed=releaseWindowsHostEvidence({...base,run})
 assert.equal(calls,1)
 assert.deepEqual(observed,{status:'collected',...normal})
 assert(!JSON.stringify(observed).includes('SENSITIVE'))
})

test('malformed values, arbitrary strings, paths, PID, title and fields never leak',()=>{
 const observed=releaseWindowsHostEvidence({...base,run:()=>response({
  webview2Machine:{status:'registered',version:'C:/private/SECRET'},
  webview2User:{status:'SECRET',version:'1.2.3.4'},
  toolchain:{cl:'PRIVATE',link:1234,nmake:null,rc:true,root:'SECRET'},
  childState:'SECRET',mainWindowHandle:'SECRET',pid:1234,title:'SECRET'
 })})
 assert.deepEqual(observed,{status:'collected',
  webview2Machine:{status:'unavailable',version:null},
  webview2User:{status:'unavailable',version:null},
  toolchain:{cl:null,link:null,nmake:null,rc:true},
  childState:'unavailable',mainWindowHandle:'unavailable'})
 const safe=JSON.stringify(observed)
 assert(safe.length<500&&!safe.includes('SECRET')&&!safe.includes('1234')&&!safe.includes('PRIVATE'))
})

test('observer exits, invalid output, missing shell and oversized data remain diagnostic only',()=>{
 for(const run of [
  ()=>({status:1,stdout:JSON.stringify(normal)}),()=>({status:null,signal:'SIGTERM'}),
  ()=>({status:0,stdout:'PRIVATE'}),()=>({status:0,stdout:'x'.repeat(4100)}),
  ()=>({status:0,stdout:'null'}),()=>{throw Error('PRIVATE')}
 ])assert.deepEqual(releaseWindowsHostEvidence({...base,run}),{status:'unavailable'})
})

test('exited or invalid child is not selected and window handle cannot be asserted',()=>{
 for(const child of [{pid:1234,exitCode:1,signalCode:null},{pid:'PRIVATE',exitCode:null,signalCode:null}]){
  let script
  const observed=releaseWindowsHostEvidence({...base,child,run:(_command,args)=>{
   script=args.at(-1)
   return response(normal)
  }})
  assert(!script.includes('PRIVATE')&&!script.includes('1234'))
  assert.equal(observed.childState,'not-observed')
  assert.equal(observed.mainWindowHandle,'not-observed')
 }
})

test('registration versions are strictly bounded and may not contain hidden line breaks or all-zero fields',()=>{
 for(const version of ['1.2.3.4\n','0.0.0.0','000.0.0.0','1234567.2.3.4','1.2.3','1.2.3.4-private']){
  const observed=releaseWindowsHostEvidence({...base,run:()=>response({...normal,
   webview2Machine:{status:'registered',version}})})
  assert.deepEqual(observed.webview2Machine,{status:'unavailable',version:null})
 }
})

test('actual Release observer is only in already-failed evidence, not a readiness predicate',()=>{
 const s=require('node:fs').readFileSync(require('node:path').join(__dirname,'smoke.cjs'),'utf8')
 const flow=s.slice(s.indexOf('async function releaseIsolatedFlow(){'))
 const diagnostic='windowsHost:releaseWindowsHostEvidence({child:processHandle})'
 assert.equal(flow.split(diagnostic).length,2)
 const failStart=flow.indexOf('const failure=()=>{')
 const wait=flow.indexOf('const ready=await waitForReleaseStartup(')
 const gate=flow.indexOf("if(!ready)throw Error('Isolated Desktop startup not ready: '+JSON.stringify(failure()))")
 assert(wait>=0&&wait<failStart&&failStart<flow.indexOf(diagnostic)&&flow.indexOf(diagnostic)<gate)
 const continuation=flow.slice(gate)
 assert(continuation.includes("await page.waitForSelector('.gate')")&&continuation.includes('await assertCompileIsolated(page)'))
 assert(!continuation.includes(diagnostic))
})
