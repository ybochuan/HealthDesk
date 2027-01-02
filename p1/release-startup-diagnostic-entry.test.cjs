const test=require('node:test')
const assert=require('node:assert/strict')
const fs=require('node:fs'),path=require('node:path')
const {releaseEntryAccessibilityEvidence}=require('./smoke.cjs')
const active={pid:1234,exitCode:null,signalCode:null}
const base={platform:'win32',hosted:true,child:active}

test('entry observer is confined to a Windows hosted release failure and bounded',()=>{
 let calls=0
 const run=(command,args,options)=>{
  calls++
  assert.equal(command,'powershell.exe')
  assert.deepEqual(args.slice(0,4),['-NoLogo','-NoProfile','-NonInteractive','-Command'])
  assert.equal(options.timeout,4000)
  assert.equal(options.maxBuffer,256)
  assert.equal(options.windowsHide,true)
  assert.deepEqual(options.stdio,['ignore','pipe','pipe'])
  assert.equal(options.encoding,'utf8')
  const script=args.at(-1)
  assert(script.includes('Get-Process -Id 1234')&&script.includes('AutomationElement]::FromHandle'))
  assert(script.includes('FindFirst')&&script.includes('TreeScope]::Descendants'))
  assert(!/RootElement|FindAll|ValuePattern|TextPattern|Current\.Name|Screenshot|Capture|InvokePattern|SendKeys/i.test(script))
  return {status:0,stdout:'entry-accessibility-observed\r\n',stderr:'SENSITIVE PLACEHOLDER'}
 }
 assert.equal(releaseEntryAccessibilityEvidence({...base,hosted:false,run}),'not-observed')
 assert.equal(releaseEntryAccessibilityEvidence({...base,platform:'linux',run}),'not-observed')
 assert.equal(releaseEntryAccessibilityEvidence({...base,run}),'entry-accessibility-observed')
 assert.equal(calls,1)
})

test('only fixed results may be emitted; missing, oversized, arbitrary output becomes unknown',()=>{
 for(const value of ['entry-accessibility-observed','window-only','accessibility-unavailable','child-ended'])
  assert.equal(releaseEntryAccessibilityEvidence({...base,run:()=>({status:0,stdout:value+'\r\n'})}),value)
 for(const run of [
  ()=>({status:0,stdout:'SECRET\nentry-accessibility-observed'}),
  ()=>({status:0,stdout:'C:/PRIVATE'}),
  ()=>({status:0,stdout:'entry-accessibility-observed'+' '.repeat(257)}),
  ()=>({status:1,stdout:'entry-accessibility-observed'}),
  ()=>({status:null,signal:'SIGTERM',stderr:'SECRET'}),
  ()=>({status:0,stdout:null}),
  ()=>{throw Error('PRIVATE')}
 ])assert.equal(releaseEntryAccessibilityEvidence({...base,run}),'accessibility-unavailable')
})

test('invalid or ended child is not queried',()=>{
 const run=()=>{assert.fail('observer must not select other processes')}
 for(const child of [undefined,{pid:'PRIVATE',exitCode:null,signalCode:null},{pid:0,exitCode:null,signalCode:null}])
  assert.equal(releaseEntryAccessibilityEvidence({...base,child,run}),'not-observed')
 assert.equal(releaseEntryAccessibilityEvidence({...base,child:{...active,exitCode:1},run}),'child-ended')
})

test('public entry observation is supplementary evidence only; readiness and normal gate remain',()=>{
 const s=fs.readFileSync(path.join(__dirname,'smoke.cjs'),'utf8')
 const flow=s.slice(s.indexOf('async function releaseIsolatedFlow(){'))
 const call='entryAccessibility:releaseEntryAccessibilityEvidence({child:processHandle})'
 const wait=flow.indexOf('const ready=await waitForReleaseStartup(')
 const failure=flow.indexOf('const failure=()=>{')
 const gate=flow.indexOf("if(!ready)throw Error('Isolated Desktop startup not ready: '+JSON.stringify(failure()))")
 assert.equal(flow.split(call).length,2)
 assert(wait>=0&&wait<failure&&failure<flow.indexOf(call)&&flow.indexOf(call)<gate)
 assert(flow.slice(gate).includes("await page.waitForSelector('.gate')"))
 assert(flow.slice(gate).includes('await assertCompileIsolated(page)'))
})

test('entry fingerprints are limited to current public source labels and ordinary control roles',()=>{
 const messages=fs.readFileSync(path.join(__dirname,'web/src/messages.ts'),'utf8')
 const gate=fs.readFileSync(path.join(__dirname,'web/src/Gate.vue'),'utf8')
 let script=''
 releaseEntryAccessibilityEvidence({...base,run:(_c,a)=>{script=a.at(-1);return {status:0,stdout:'window-only'}}})
 for(const [key,labels] of [
  ['login',['登录','Sign in']],['register',['注册','Register']],
  ['welcomeBack',['欢迎使用 HealthDesk','Welcome to HealthDesk']],
  ['signUp',['注册本机账号','Create a local account']]
 ]){
  assert(messages.includes(key+':'+JSON.stringify(labels).replaceAll('"',"'")))
  for(const label of labels)assert(script.includes("'"+label+"'"))
 }
 assert(gate.includes("t(mode==='login'?'welcomeBack':mode==='register'?'signUp':mode)"))
 assert(gate.includes("v-for=\"m in (['login','register'] as const)\""))
})
