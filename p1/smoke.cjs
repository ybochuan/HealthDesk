// Desktop smoke test. Ordinary flows require a P1 debug build and random synthetic root.
// Release-isolated alone requires an explicit executable and native isolated-root startup.
// Keep dispatch in this self-contained harness: external Windows staging jobs copy this file.
// Validate before loading Playwright, creating test roots or starting any process.
function selectSmokeFlow(mode){
 if(mode===undefined||mode==='')return run
 if(mode==='private-v15')throw Error('The old private-v15 cabinet smoke is retired; use household-cabinet for shared inventory. Private-space v15 isolated core tests remain separate.')
 const flows={'m3-candidate':m3Flow,'m3-default':m3Flow,'q8-default-closure':q8DefaultClosureFlow,'w12-pressure':w12PressureFlow,w12:w12Flow,
  'p4-forecast-smoke':p4ForecastFlow,'p4-local-timeline':p4LocalTimelineFlow,'p4-timeline-candidate':p4TimelineNativeFlow,
  'p4-analysis-transport-candidate':p4AnalysisTransportNativeFlow,'p4-evidence-candidate':p4EvidenceNativeFlow,
  'p4-runtime-candidate':p4RuntimeNativeFlow,'p4-settings-candidate':p4SettingsNativeFlow,'p4-settings-default':p4SettingsNativeFlow,
  'settings-center':settingsCenterNativeFlow,b2:b2Flow,'b-line':bLineFlow,'safety-card':safetyCardFlow,
  'reference-display':referenceDisplayFlow,'conflict-native':conflictNativeFlow,'visit-privacy-native':visitPrivacyFlow,'calendar-legend-native':calendarLegendFlow,v2:v2Flow,'household-cabinet':householdCabinetFlow,'family-backup':familyBackupFlow,
  'r2-family-import':r2FamilyImportFlow,'private-space':privateSpaceFlow,privacy:privacyFlow,'d5-week':d5WeekFlow,'p2-week':weekFlow,
  'routine-alert':routineAlertFlow,'calendar-agenda':doseFlow,center:doseFlow,dose:doseFlow,snooze:doseFlow,
  medication:medicationFlow,encounter:encounterFlow,episode:episodeFlow,routine:routineFlow,activity:activityFlow,tcx:activityFlow,'sd02-native':sd02NativeFlow,
  'sleep-sources':sleepSourcesFlow,sleep:sleepFlow,reminder:reminderFlow,'review-polish':reviewPolishFlow,'ocr-unit':ocrUnitFlow,
  'ocr-coverage':ocrCoverageFlow,'release-isolated':releaseIsolatedFlow,'reduced-motion':reducedMotionFlow,'ui-polish':uiPolishFlow,'keyboard-mark':keyboardMarkFlow,
 }
 if(!Object.hasOwn(flows,mode))throw Error('Unknown HEALTHDESK_SMOKE_MODE; refusing to run the default desktop suite.')
 return flows[mode]
}
// Shared desktop cleanup also runs after a flow has explicitly stopped.
async function stopDesktop(currentBrowser,currentProcess,settleMs){
 if(currentBrowser)await currentBrowser.close().catch(()=>{})
 // A signal-terminated child keeps exitCode=null; its exit event already fired.
 if(currentProcess?.exitCode===null&&currentProcess.signalCode===null){
  const finished=new Promise(r=>currentProcess.once('exit',r))
  currentProcess.kill()
  await finished
 }
 await new Promise(r=>setTimeout(r,settleMs))
}
async function tcxInvalidNotice(lang){
 const {messages}=await import('./web/src/messages.ts')
 return messages[lang].errImportTcxInvalid
}
// GAP-07/01: full compile-isolated list is checked against the native handler
// by gap01-release-gate.test.cjs; additions must update both, not weaken the gate.
function defaultCompileIsolatedCommands(){
 return [
  'b2_status','b2_init','b2_authorize','b2_view',
  'b2_summary','b2_original','b2_prepare_write','b2_confirm_write',
  'b2_revoke','b2_set_enabled','private_exists','private_prepare',
  'private_confirm','private_view','private_original','private_close',
  'private15_status','private15_init','private15_authorize','private15_view',
  'private15_original','private15_prepare_write','private15_confirm_write','private15_prepare_export',
  'private15_confirm_export','private15_revoke','private15_disable','private15_enable',
  'private15_test_barrier','private15_test_status','private15_test_advance','private15_test_hook',
  'p4_forecast_smoke','p4_weather_history','p4_weather_providers','p4_commercial_weather_quota_status',
  'activate_p4_commercial_weather_quota','prepare_p4_commercial_weather','start_p4_commercial_weather','cancel_p4_commercial_weather',
  'p4_weather_credential','p4_save_weather_credential_host','p4_save_weather_credential_key','p4_revoke_weather_credential_key',
  'prepare_p4_weather_live','start_p4_weather_live','cancel_p4_weather_live','prepare_p4_location',
  'start_p4_location','cancel_p4_location','prepare_p4_air_live','start_p4_air_live',
  'cancel_p4_air_live','device_registry','device_pair_begin','device_pair_approve',
  'device_pair_cancel','device_binding_change','r3_local_receipt','r3_inbox_list',
  'r3_inbox_review','r3_inbox_confirm','r3_inbox_reject','r3_inbox_cancel',
 ]
}
function isMissingCommand(command,error){
 return typeof error==='string'&&error==='Command '+command+' not found'
}
function resolveSmokeExecutable(mode,explicit,fallback){
 const path=require('node:path')
 if(mode==='release-isolated'&&(!explicit||!path.isAbsolute(explicit)))throw Error('Release isolated smoke requires an explicit absolute executable path')
 return path.resolve(explicit||fallback)
}
async function assertCompileIsolated(page,token){
 const names=defaultCompileIsolatedCommands()
 const results=await page.evaluate(async({names,token})=>{
  const out=[]
  for(const name of names){
   try{await window.__TAURI_INTERNALS__.invoke(name,token===undefined?{}:{token});out.push('unexpected success')}
   catch(e){out.push(typeof e==='string'?e:'unexpected error shape')}
  }
  return out
 },{names,token})
 assert.equal(results.length,names.length)
 for(const [i,name] of names.entries())assert(isMissingCommand(name,results[i]),name+': '+results[i])
}
// Diagnostic-only fixed categories. Never retain error message, stack, endpoint, or unknown code.
const releaseTransportKinds=['refused','reset','timeout','aborted','unreachable','other']
function classifyReleaseTransportError(error){
 try{
  const name=error?.name,code=error?.cause?.code??error?.code
  if(name==='TimeoutError')return 'timeout'
  if(name==='AbortError'||code==='ABORT_ERR')return 'aborted'
  switch(code){
   case 'ECONNREFUSED':return 'refused'
   case 'ECONNRESET':return 'reset'
   case 'ETIMEDOUT':
   case 'UND_ERR_CONNECT_TIMEOUT':
   case 'UND_ERR_HEADERS_TIMEOUT':
   case 'UND_ERR_BODY_TIMEOUT':return 'timeout'
   case 'ENETUNREACH':
   case 'EHOSTUNREACH':return 'unreachable'
   default:return 'other'
  }
 }catch{return 'other'}
}
function releaseTransportEvidence(stats){
 if(!stats.transportFailureCounts)return {}
 const safeCount=n=>Number.isInteger(n)&&n>=0&&n<=160?n:0
 return {
  lastTransportFailure:releaseTransportKinds.includes(stats.lastTransportFailure)?stats.lastTransportFailure:'other',
  transportFailureCounts:Object.fromEntries(releaseTransportKinds.map(kind=>[kind,safeCount(stats.transportFailureCounts[kind])]))
 }
}
// Only categories and counts: never paths, token bytes, logs or addresses.
function releaseStartupEvidence(root,child,stats){
 const fs=require('node:fs'),path=require('node:path')
 const kind=name=>{
  try{
   const st=fs.lstatSync(path.join(root,name))
   return st.isSymbolicLink()?'link':st.isDirectory()?'directory':st.isFile()?'file':'other'
  }catch(e){return e.code==='ENOENT'?'missing':'unavailable'}
 }
 return {childExit:child.exitCode,childSignal:child.signalCode,
  token:kind('.healthdesk-isolated-token'),accounts:kind('accounts'),profile:kind('webview2-profile'),
  stdoutBytes:stats.stdoutBytes,stderrBytes:stats.stderrBytes,attempts:stats.attempts,
  lastProbe:stats.lastProbe,elapsedMs:Math.round(stats.elapsedMs),...releaseTransportEvidence(stats)}
}
// Classify a single fixed diagnostic statement by exact streamed bytes.
// Retain only bounded match state and byte count; unknown text is never stored.
function createReleaseStderrClassifier(){
 const notice='HealthDesk isolated smoke mode: data root is isolated from the daily profile.'
 const expected=[Buffer.from(notice+'\n'),Buffer.from(notice+'\r\n')]
 let bytes=0,matches=[true,true]
 return {
  push(chunk){
   const start=bytes;bytes+=chunk.length
   for(let i=0;i<matches.length;i++){
    if(!matches[i])continue
    const pattern=expected[i]
    if(bytes>pattern.length){matches[i]=false;continue}
    for(let j=0;j<chunk.length;j++){
     if(chunk[j]!==pattern[start+j]){matches[i]=false;break}
    }
   }
  },
  summary(){
   return {bytes,kind:bytes===0?'none':matches.some((match,i)=>match&&bytes===expected[i].length)?'isolated-startup-notice':'unknown'}
  }
 }
}
// Observed failure stage only, not an inference about the underlying cause.
function releaseFailureStage(launchError,evidence){
 if(launchError)return 'spawn-error'
 if(evidence.childExit!==null||evidence.childSignal!==null)return 'child-exited'
 if(evidence.token!=='missing')return 'isolation-token-not-consumed'
 if(evidence.accounts!=='directory')return 'isolation-accounts-not-directory'
 if(evidence.profile!=='directory')return 'isolation-profile-not-directory'
 if(evidence.lastProbe==='transport-error')return 'readiness-transport-error'
 if(evidence.lastProbe==='not-ok')return 'readiness-http-not-ok'
 return 'readiness-not-confirmed'
}
async function waitForReleaseStartup({child,state,now,delay,launchFailed,probe}){
 const started=now(),deadline=started+80000
 for(let i=0;i<160&&now()<deadline;i++){
  if(launchFailed()||child.exitCode!==null||child.signalCode!==null)break
  state.attempts++
  try{
   const left=Math.max(1,Math.ceil(deadline-now()))
   const ok=await probe(Math.min(left,1000))
   state.lastProbe=ok===true?'ok':'not-ok'
   if(ok===true&&now()<deadline&&!launchFailed()&&child.exitCode===null&&child.signalCode===null){
    state.elapsedMs=now()-started;return true
   }
  }catch(error){
   state.lastProbe='transport-error'
   const category=classifyReleaseTransportError(error)
   state.lastTransportFailure=category
   state.transportFailureCounts??=Object.fromEntries(releaseTransportKinds.map(kind=>[kind,0]))
   state.transportFailureCounts[category]++
  }
  if(now()<deadline)await delay(Math.min(500,deadline-now()))
 }
 state.elapsedMs=now()-started
 return false
}
// Hosted Windows Release failure evidence only. Query documented Runtime
// registrations and the single already-started synthetic child; never print
// paths, process identifiers/titles, raw tool output, or diagnostic errors.
function releaseWindowsHostEvidence({platform=process.platform,hosted=process.env.GITHUB_ACTIONS==='true',child,run}={}){
 if(platform!=='win32'||hosted!==true)return {status:'not-observed'}
 try{
  const ownChild=Number.isSafeInteger(child?.pid)&&child.pid>0&&child.pid<=0x7fffffff&&child.exitCode===null&&child.signalCode===null
  const observedPid=ownChild?child.pid:0
  const script=String.raw`
$ErrorActionPreference='Stop'
function Read-RuntimeRegistration([string]$key){
 try{
  if(!(Test-Path -LiteralPath $key -ErrorAction Stop)){return @{status='not-registered';version=$null}}
  $value=Get-ItemPropertyValue -LiteralPath $key -Name pv -ErrorAction Stop
  if($value -is [string] -and $value -cmatch '^[0-9]{1,6}(\.[0-9]{1,6}){3}$' -and $value -ne '0.0.0.0'){
   return @{status='registered';version=$value}
  }
  if($null -eq $value -or $value -eq '' -or $value -eq '0.0.0.0'){
   return @{status='not-registered';version=$null}
  }
 }catch{}
 return @{status='unavailable';version=$null}
}
function Tool-Available([string]$name){
 try{return [bool](Get-Command -Name $name -CommandType Application -ErrorAction SilentlyContinue)}catch{return $null}
}
$childState='not-observed'
$mainWindowHandle='not-observed'
$observedPid=${observedPid}
if($observedPid -gt 0){
 $childState='unavailable'
 $mainWindowHandle='unavailable'
 try{
  $p=Get-Process -Id $observedPid -ErrorAction Stop
  if($p.ProcessName -ieq 'healthdesk' -and !$p.HasExited){
   $childState='observed'
   if($p.MainWindowHandle -eq [IntPtr]::Zero){$mainWindowHandle='absent'}
   else{$mainWindowHandle='present'}
  }
 }catch{}
}
@{
 webview2Machine=(Read-RuntimeRegistration 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}')
 webview2User=(Read-RuntimeRegistration 'HKCU:\Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}')
 toolchain=@{cl=(Tool-Available 'cl.exe');link=(Tool-Available 'link.exe');nmake=(Tool-Available 'nmake.exe');rc=(Tool-Available 'rc.exe')}
 childState=$childState
 mainWindowHandle=$mainWindowHandle
}|ConvertTo-Json -Compress -Depth 3
`
  const invoke=run??require('node:child_process').spawnSync
  const result=invoke('pwsh.exe',['-NoLogo','-NoProfile','-NonInteractive','-Command',script],
   {timeout:4000,maxBuffer:4096,windowsHide:true,encoding:'utf8',stdio:['ignore','pipe','pipe']})
  if(result?.status!==0||typeof result.stdout!=='string'||Buffer.byteLength(result.stdout)>4096)return {status:'unavailable'}
  const sample=JSON.parse(result.stdout)
  if(!sample||typeof sample!=='object'||Array.isArray(sample))return {status:'unavailable'}
  const registration=value=>{
   if(value?.status==='registered'&&typeof value.version==='string'&&/^[0-9]{1,6}(\.[0-9]{1,6}){3}$/.test(value.version)&&!/[^0-9.]/.test(value.version)&&value.version.split('.').some(part=>Number(part)>0))
    return {status:'registered',version:value.version}
   if(value?.status==='not-registered'&&value.version===null)return {status:'not-registered',version:null}
   return {status:'unavailable',version:null}
  }
  const toolchain=Object.fromEntries(['cl','link','nmake','rc'].map(name=>[name,
   typeof sample.toolchain?.[name]==='boolean'?sample.toolchain[name]:null]))
  const childState=ownChild?(sample.childState==='observed'?'observed':'unavailable'):'not-observed'
  const mainWindowHandle=!ownChild?'not-observed':childState==='observed'&&['present','absent'].includes(sample.mainWindowHandle)?sample.mainWindowHandle:'unavailable'
  return {status:'collected',webview2Machine:registration(sample.webview2Machine),webview2User:registration(sample.webview2User),toolchain,childState,mainWindowHandle}
 }catch{return {status:'unavailable'}}
}
// Ordinary entry UI evidence on the already-started synthetic child only.
// The provider matches fixed public labels/roles in memory; never reads field
// values, emits actual names or walks other windows. No observation can pass
// the existing readiness gate. Unavailable accessibility is inconclusive.
function releaseEntryAccessibilityEvidence({platform=process.platform,hosted=process.env.GITHUB_ACTIONS==='true',child,run}={}){
 if(platform!=='win32'||hosted!==true)return 'not-observed'
 try{
  if(!Number.isSafeInteger(child?.pid)||child.pid<=0||child.pid>0x7fffffff)return 'not-observed'
  if(child.exitCode!==null||child.signalCode!==null)return 'child-ended'
  const script=String.raw`
$ErrorActionPreference='Stop'
try{
 $p=Get-Process -Id ${child.pid} -ErrorAction Stop
 if($p.HasExited){'child-ended';return}
 if($p.ProcessName -ine 'healthdesk' -or $p.MainWindowHandle -eq [IntPtr]::Zero){
  'accessibility-unavailable';return
 }
 Add-Type -AssemblyName UIAutomationClient,UIAutomationTypes
 $root=[System.Windows.Automation.AutomationElement]::FromHandle($p.MainWindowHandle)
 if($null -eq $root -or $root.Current.IsOffscreen){'accessibility-unavailable';return}
 function Has-PublicControl($element,[System.Windows.Automation.ControlType]$role,[string]$publicName){
  $conditions=[System.Windows.Automation.Condition[]]@(
   [System.Windows.Automation.PropertyCondition]::new([System.Windows.Automation.AutomationElement]::ControlTypeProperty,$role),
   [System.Windows.Automation.PropertyCondition]::new([System.Windows.Automation.AutomationElement]::NameProperty,$publicName),
   [System.Windows.Automation.PropertyCondition]::new([System.Windows.Automation.AutomationElement]::IsOffscreenProperty,$false)
  )
  $condition=[System.Windows.Automation.AndCondition]::new($conditions)
  return $null -ne $element.FindFirst([System.Windows.Automation.TreeScope]::Descendants,$condition)
 }
 $button=[System.Windows.Automation.ControlType]::Button
 $text=[System.Windows.Automation.ControlType]::Text
 $zh=(Has-PublicControl $root $button '登录') -and (Has-PublicControl $root $button '注册') -and (
  (Has-PublicControl $root $text '欢迎使用 HealthDesk') -or (Has-PublicControl $root $text '注册本机账号'))
 $en=(Has-PublicControl $root $button 'Sign in') -and (Has-PublicControl $root $button 'Register') -and (
  (Has-PublicControl $root $text 'Welcome to HealthDesk') -or (Has-PublicControl $root $text 'Create a local account'))
 if($zh -or $en){'entry-accessibility-observed'}else{'window-only'}
}catch{'accessibility-unavailable'}
`
  const invoke=run??require('node:child_process').spawnSync
  const result=invoke('powershell.exe',['-NoLogo','-NoProfile','-NonInteractive','-Command',script],
   {timeout:4000,maxBuffer:256,windowsHide:true,encoding:'utf8',stdio:['ignore','pipe','pipe']})
  if(result?.status!==0||typeof result.stdout!=='string'||Buffer.byteLength(result.stdout)>256)return 'accessibility-unavailable'
  const observation=result.stdout.trim()
  return ['entry-accessibility-observed','window-only','accessibility-unavailable','child-ended'].includes(observation)?observation:'accessibility-unavailable'
 }catch{return 'accessibility-unavailable'}
}
module.exports={releaseEntryAccessibilityEvidence,releaseWindowsHostEvidence,selectSmokeFlow,stopDesktop,tcxInvalidNotice,defaultCompileIsolatedCommands,isMissingCommand,resolveSmokeExecutable,releaseStartupEvidence,waitForReleaseStartup,createReleaseStderrClassifier,releaseFailureStage,classifyReleaseTransportError}
if(require.main!==module)return
const mode=process.env.HEALTHDESK_SMOKE_MODE
const execute=selectSmokeFlow(mode)
const {chromium}=require(process.env.HD_PLAYWRIGHT||'playwright-core')
const fs=require('node:fs'),assert=require('node:assert/strict'),{spawn}=require('node:child_process')
const net=require('node:net'),os=require('node:os'),path=require('node:path'),{randomUUID,createHash}=require('node:crypto')
const settingsUi=require('./settings-desktop.cjs')
const delay=ms=>new Promise(resolve=>setTimeout(resolve,ms))
// The browser predicate API can treat the IPC Promise as truthy before it
// resolves. Poll the resolved native boolean in Node, with a hard deadline.
async function waitForLockedAlert(read){
 const deadline=performance.now()+115000
 for(;;){
  const left=deadline-performance.now()
  if(left<=0)throw Error('Timed out waiting for a locked reminder')
  let timer
  try{
   const expired=new Promise((_,reject)=>{timer=setTimeout(()=>reject(Error('Timed out waiting for a locked reminder')),left)})
   if((await Promise.race([read(),expired]))===true)return
  }finally{clearTimeout(timer)}
  await delay(200)
 }
}

const id=randomUUID().replaceAll('-',''),dir=path.join(os.tmpdir(),'healthdesk-e2e-'+id)
const app=resolveSmokeExecutable(mode,process.argv[2],path.join(__dirname,'out','HealthDesk-P1.exe'))
const pass='Demo-only-2026!',backupPass='Test-backup-only-2026!'
let processHandle,browser,page
const errors=[]
async function launch(){
 const server=net.createServer()
 await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve))
 const port=server.address().port
 await new Promise(resolve=>server.close(resolve))
 processHandle=spawn(app,[],{windowsHide:true,env:{...process.env,HEALTHDESK_TEST_ID:id,WEBVIEW2_USER_DATA_FOLDER:dir+'-wv',WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:'--remote-debugging-address=127.0.0.1 --remote-debugging-port='+port+' --disable-background-timer-throttling --disable-renderer-backgrounding'}})
 // Read both child pipes even on GUI-only Windows builds; do not leak their
 // contents. A CDP readiness failure is not an application acceptance pass.
 let launchError=null,stdoutBytes=0,stderrBytes=0
 processHandle.once('error',e=>{launchError=e.code??'spawn-error'})
 processHandle.stdout?.on('data',b=>{stdoutBytes+=b.length})
 processHandle.stderr?.on('data',b=>{stderrBytes+=b.length})
 let address='http://127.0.0.1:'+port,ready=false
 for(let i=0;i<160;i++){
 if(launchError)throw Error('Desktop spawn failed: '+launchError)
 if(processHandle.exitCode!==null)throw Error('Desktop exited '+processHandle.exitCode)
 try{if((await fetch(address+'/json/version')).ok){ready=true;break}}catch{}
 await delay(250)
 }
 if(!ready)throw Error('Desktop CDP not ready in 40s; bounded synthetic startup evidence: '+JSON.stringify({childExit:processHandle.exitCode,isolatedRoot:fs.existsSync(dir),isolatedWebView:fs.existsSync(dir+'-wv'),stdoutBytes,stderrBytes}))
 browser=await chromium.connectOverCDP(address,{timeout:15000})
 for(let i=0;i<100;i++){
 page=browser.contexts()[0]?.pages().find(p=>p.url().startsWith('http://tauri.localhost/')||p.url().startsWith('https://tauri.localhost/'))
 if(page)break;await delay(100)
 }
 if(!page)throw Error('Missing desktop page')
 page.setDefaultTimeout(12000)
 page.on('pageerror',e=>{errors.push(e.message);console.error(e.stack)})
 page.on('console',m=>{if(m.type()==='error')console.error(m.text().slice(0,200))})
 await page.waitForSelector('.gate')
 assert(fs.lstatSync(path.join(dir,'accounts'),{throwIfNoEntry:false})?.isDirectory(),'must be an isolated synthetic account store')
 if(!process.env.HD_REVIEW_DPI&&!(mode==='b2'&&process.env.HEALTHDESK_NATIVE_B2==='1'))await page.setViewportSize({width:1440,height:900})
}
async function stop(){await stopDesktop(browser,processHandle,600)}
const click=selector=>page.locator(selector).first().click()
async function clickChrome(id){
 const target=page.locator('[data-test='+id+']')
 await page.waitForFunction(id=>[document.querySelector('[data-test="'+id+'"]'),document.querySelector('[data-test=chrome-more]')].some(el=>el&&el.getClientRects().length&&getComputedStyle(el).visibility!=='hidden'),id)
 if(!await target.isVisible())await click('[data-test=chrome-more]')
 await target.click()
}
const fill=async(selector,...values)=>{for(let i=0;i<values.length;i++)await page.locator(selector).nth(i).fill(values[i])}
const passwords='.gate input[type=password]'
async function signIn(register=false,username='Lin'){
 assert.equal(await page.locator('.gate select').count(),0)
 if(register)await click('.gate .segment button:nth-child(2)')
 await fill('[data-test=username] input',username)
 await fill(passwords,...(register?[pass,pass]:[pass]))
 if(register&&mode!=='w12'&&mode!=='b2'&&mode!=='private-space'&&mode!=='b-line')await shot('register')
 await click('.gate button[type=submit]')
 await page.waitForSelector('.person')
}
async function chooseMember(n=0){
 await page.locator('.person').nth(n).click()
 await page.waitForSelector('#app')
}
async function shot(name){
 await delay(400)
 await page.screenshot({path:path.join(__dirname,'out',name+'.png')})
}
async function add(){
 await click('[data-test=quick]')
 await fill('.t-drawer input.t-input__inner:not([readonly])','121','77')
 await fill('.t-drawer textarea','Synthetic entry')
 await click('[data-test=save]')
 await page.waitForSelector('.event')
 await page.waitForSelector('.t-drawer textarea',{state:'hidden'})
}
async function checkLayouts(){
 for(const lang of ['zh','en'])for(const theme of ['light','dark']){
  await page.setViewportSize({width:1440,height:900})
  await clickChrome('workspace-settings')
  await settingsUi.appearance(page,lang,theme)
  await settingsUi.closeSettings(page)
  await page.waitForSelector('.t-dialog',{state:'hidden'})
  await page.waitForSelector('html[lang^='+lang+'][theme-mode='+theme+']')
  const date=page.locator('header .date input')
  assert.match(await date.inputValue(),lang==='en'?/^\d{2}\/\d{2}\/\d{4}$/:/年.*月.*日/)
  await date.click()
  const calendar=page.locator('.t-date-picker__panel:visible').first()
  await calendar.waitFor()
  const labels=await calendar.innerText()
  if(lang==='en')assert.doesNotMatch(labels,/[\u4e00-\u9fff]/)
  else assert.match(labels,/[\u4e00-\u9fff]/)
  await calendar.locator('.t-date-picker__cell--now').first().click()
  await calendar.waitFor({state:'hidden'})
  for(const [width,height] of [[1440,900],[853,480]]){
   await page.setViewportSize({width,height})
   for(const mode of ['trend','body']){
    await click(mode==='trend'?'.views button:first-child':'[data-test=body-view]')
    await page.waitForSelector(mode==='trend'?'.metrics':'.atlas')
    await page.waitForSelector('#plot svg')
    await shot([mode,width,lang,theme].join('-'))
    assert.match(await page.locator('.hero .value').innerText(),/121.*77/)
    assert(await page.evaluate(()=>document.body.scrollWidth<=innerWidth&&document.querySelector('main').scrollWidth<=document.querySelector('main').clientWidth+1),[mode,width,lang,theme].join('-'))
   }
   await page.locator('.lab-point').filter({hasText:'5.2 mmol/L'}).click()
   await page.waitForSelector('.paper .anchor')
   assert(await page.evaluate(()=>document.body.scrollWidth<=innerWidth))
   if(width===853)await click('[data-test=check-tab]')
   await page.waitForSelector('.review-row.done')
   await shot(['review',width,lang,theme].join('-'))
   assert.equal(await page.locator('[data-test=value-field] input').inputValue(),'5.2')
   await click('.version-log summary')
   assert.equal(await page.locator('.version-log article').count(),4)
   assert.match(await page.locator('.version-log').innerText(),/Synthetic correction/)
   await page.locator('.version-log').scrollIntoViewIfNeeded()
   await shot(['versions',width,lang,theme].join('-'))
   assert(await page.evaluate(()=>document.body.scrollWidth<=innerWidth))
   await click('header .tools .outline')
   await page.evaluate(()=>window.scrollTo(0,0))
  }
 }
 console.log('PASS: 16 WebView2 overview and 8 restored report layouts')
}
async function reviseResult(action,value,reason){
 await click('[data-test='+action+']')
 if(value)await fill('[data-test=value-field] input',value)
 assert.equal(await page.locator('[data-test=commit-change]').isDisabled(),true)
 await fill('[data-test=reason] input',reason)
 await click('[data-test=commit-change]')
 await page.waitForSelector('[data-test=commit-change]',{state:'detached'})
}
async function reportFlow(){
 await click('[data-test=reports]')
 await page.locator('input[type=file]').setInputFiles(path.resolve(__dirname,'../p0/fixtures/sample.pdf'))
 await click('[data-test=owner]')
 await click('[data-test=import]')
 await page.waitForSelector('.paper canvas',{timeout:120000})
 await page.waitForSelector('.review-row')
 assert.equal(await page.locator('.review-row').count(),3,'text-layer row plus one OCR row for each scanned page')
 assert.equal(await page.locator('.review-row .ocr-tag').count(),2)
 await click('aside nav button:first-child')
 assert.equal(await page.locator('.lab-point').count(),0)
 await click('[data-test=reports]')
 await click('.report-file')
 await page.waitForSelector('.paper .anchor')
 assert.equal(await page.locator('[data-test=value-field] input').inputValue(),'5.2')
 await shot('review')
 await fill('[data-test=value-field] input','5.20')
 await fill('[data-test=range-field] input','Synthetic range')
 await click('.review-row')
 assert.equal(await page.locator('[data-test=range-field] input').inputValue(),'Synthetic range')
 await click('[data-test=confirm]')
 await page.waitForSelector('.review-row.done')
 await reviseResult('correct','5.2','Synthetic correction')
 await click('aside nav button:first-child')
 assert.match(await page.locator('.lab-point').innerText(),/5\.2 mmol/)
 await click('.lab-point')
 await page.waitForSelector('.paper .anchor')
 await reviseResult('voidResult',null,'Synthetic void')
 await click('aside nav button:first-child')
 assert.equal(await page.locator('.lab-point').count(),0)
 await click('[data-test=reports]')
 await click('.report-file')
 await page.waitForSelector('.paper .anchor')
 await click('.review-row')
 await reviseResult('reinstate',null,'Synthetic restore')
 await page.waitForSelector('.review-row.done')
 assert.equal(await page.locator('[data-test=value-field] input').inputValue(),'5.2')
 console.log('PASS: correction, void, removal from trend, restoration')
 await page.setViewportSize({width:853,height:480})
 await page.locator('[data-test=check-tab]').press('Enter')
 await page.locator('.review-row').first().press('Enter')
 await page.waitForSelector('.paper .anchor')
 await page.waitForFunction(()=>document.activeElement===document.querySelector('.pdf-source'))
 await shot('source-compact')
 await page.locator('[data-test=check-tab]').press('Enter')
 await page.waitForSelector('.review-row.done')
 await page.waitForFunction(()=>document.activeElement===document.querySelector('.review-row.chosen'))
 await shot('review-compact')
 await page.setViewportSize({width:1440,height:900})
 await click('.toolbar .row button:last-child')
 await page.waitForSelector('.paper canvas')
 await click('.toolbar .outline')
 const box=await page.locator('.paper').boundingBox()
 await page.mouse.move(box.x+.30*box.width,box.y+.60*box.height)
 await page.mouse.down()
 await page.mouse.move(box.x+.36*box.width,box.y+.66*box.height)
 await page.mouse.up()
 await fill('[data-test=metric-field] input','血糖')
 await fill('[data-test=value-field] input','5.30')
 await fill('[data-test=unit-field] input','mmol/L')
 await click('.pdf-form .t-date-picker input')
 await page.locator('.t-date-picker__cell:not(.t-date-picker__cell--additional)').filter({hasText:/^2$/}).first().click()
 await click('[data-test=confirm]')
 await page.waitForFunction(()=>document.querySelectorAll('.review-row.done').length>=2)
 await shot('scan')
 await click('aside nav button:first-child')
 await page.waitForSelector('.lab-point:nth-child(2)')
 await page.locator('.lab-point').filter({hasText:'5.30'}).click()
 await page.waitForSelector('.paper .anchor')
 assert.match(await page.locator('.toolbar').innerText(),/2 \/ 3/)
 await click('aside nav button:first-child')
 await click('.lab-point')
 await page.waitForSelector('.paper .anchor')
 await click('aside nav button:first-child')
}
async function referenceDisplayFlow(){
 await launch()
 await page.setDefaultTimeout(30000)
 await signIn(true)
 await chooseMember()
 await click('[data-test=reports]')
 await page.locator('input[type=file]').setInputFiles(path.resolve(__dirname,'../p0/fixtures/sample.pdf'))
 await click('[data-test=owner]')
 await click('[data-test=import]')
 await page.waitForFunction(()=>document.querySelector('.report-file')||document.querySelector('.paper canvas'),null,{timeout:120000})
 if(!(await page.locator('.paper canvas').count()))await click('.report-file')
 await page.waitForSelector('.paper canvas',{timeout:120000})
 await page.waitForSelector('.review-row',{timeout:15000})
 const rows=page.locator('.review-row')
 assert((await rows.count())>=1)
 assert.match(await rows.nth(0).locator('[data-test=review-range]').innerText(),/本次报告参考区间[\s\S]*未记录/)
 assert.match(await rows.nth(0).locator('[data-test=review-flag]').innerText(),/原文标记[\s\S]*未记录/)
 await rows.nth(0).click()
 const range=page.locator('[data-test=range-field] input'),flag=page.locator('[data-test=flag-field] input')
 assert.equal(await range.inputValue(),'')
 assert.equal(await range.getAttribute('placeholder'),'未记录')
 assert.equal(await page.locator('[data-test=range-not-provided]').innerText(),'原报告未提供')
 await fill('[data-test=range-field] input','3.9–6.1')
 await fill('[data-test=flag-field] input','↑')
 await click('[data-test=confirm]')
 await page.waitForSelector('.review-row.done')
 assert.match(await rows.nth(0).locator('[data-test=review-range]').innerText(),/3\.9–6\.1/)
 assert.match(await rows.nth(0).locator('[data-test=review-flag]').innerText(),/↑/)
 await click('aside nav button:first-child')
 await page.waitForSelector('.lab-point')
 await page.waitForSelector('[data-test=lab-detail]')
 assert.equal(await page.locator('.lab-point').count(),1)
 assert.equal(await page.locator('[data-test=lab-range]').innerText(),'3.9–6.1')
 assert.equal(await page.locator('[data-test=lab-flag]').innerText(),'↑')
 assert.doesNotMatch((await page.locator('[data-test=lab-range]').getAttribute('class'))||'',/missing/)
 assert.match(await page.locator('[data-test=lab-detail]').innerText(),/读数详情/)
 const pointId=await page.locator('.lab-point').getAttribute('data-lab-id')
 await page.locator('[data-test=lab-report-link]').click()
 await page.waitForSelector('.paper .anchor')
 assert.equal(await page.locator('.review-row.chosen').getAttribute('data-review-index'),'0')
 await click('aside nav button:first-child')
 await page.waitForFunction(id=>document.activeElement?.getAttribute('data-lab-id')===id,pointId)
 assert.equal(await page.evaluate(()=>document.activeElement?.getAttribute('data-lab-index')),'0')
 await click('[data-test=reports]')
 if(await page.locator('.report-file').count())await click('.report-file')
 await page.waitForSelector('.review-row')
 await rows.nth(1).click()
 await page.locator('[data-test=range-not-provided]').click()
 await page.locator('[data-test=flag-not-provided]').click()
 assert.equal(await page.locator('[data-test=range-field] input').inputValue(),'原报告未提供')
 assert.equal(await page.locator('[data-test=flag-field] input').inputValue(),'原报告未提供')
 await click('[data-test=confirm]')
 await page.waitForFunction(()=>document.querySelectorAll('.review-row.done').length>=2)
 assert.match(await rows.nth(1).locator('[data-test=review-range]').innerText(),/原报告未提供/)
 await rows.nth(2).click()
 await fill('[data-test=range-field] input','<5.2')
 await fill('[data-test=flag-field] input','↑')
 await click('[data-test=confirm]')
 await page.waitForFunction(()=>document.querySelectorAll('.review-row.done').length>=3)
 await click('aside nav button:first-child')
 await page.waitForFunction(()=>document.querySelectorAll('.lab-point').length===3)
 assert.equal(await page.locator('[data-test=lab-range]').innerText(),'<5.2')
 assert.match(await page.locator('[data-test=lab-detail]').innerText(),/5\.4/)
 await page.locator('[data-test=lab-detail]').scrollIntoViewIfNeeded()
 await shot('reference-display')
 const plot=page.locator('.labs [aria-label^="左右方向键"]')
 await plot.focus()
 await page.keyboard.press('ArrowLeft')
 assert.equal(await page.locator('[data-test=lab-range]').innerText(),'原报告未提供')
 assert.match((await page.locator('[data-test=lab-range]').getAttribute('class'))||'',/missing/)
 await page.keyboard.press('ArrowLeft')
 assert.equal(await page.locator('[data-test=lab-range]').innerText(),'3.9–6.1')
 assert.equal(await page.locator('[data-test=lab-flag]').innerText(),'↑')
 await page.keyboard.press('ArrowRight')
 assert.equal(await page.locator('[data-test=lab-range]').innerText(),'原报告未提供')
 await page.keyboard.press('ArrowLeft')
 await page.keyboard.press('Enter')
 await page.waitForSelector('.paper .anchor')
 assert.equal(await page.locator('.review-row.chosen').getAttribute('data-review-index'),'0')
 await click('aside nav button:first-child')
 await page.waitForFunction(()=>document.activeElement?.getAttribute('data-lab-index')==='0')
 console.log('PASS: literal range and flag in review list, edit form, trend detail and report focus')
}
async function dailyFlow(){
 async function change(action){
  await click('.event')
  await click('[data-test=daily-'+action+']')
  if(action==='correct')await fill('.daily-edit .pair input','121.0','77')
  await fill('[data-test=daily-reason] input','Synthetic '+action)
  const committed=waitNativeResult('edit_daily')
  await click('[data-test=daily-save]')
  const response=await committed
  assert(response.ok(),'native daily edit response failed')
  const updated=await response.json()
  assert(Array.isArray(updated)&&updated.at(-1).edit.action===action,'daily native action must be committed')
  await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
 }
 await change('correct')
 assert.match(await page.locator('.hero .value').innerText(),/121\.0/)
 assert.match(await page.locator('.event').innerText(),/121\.0/)
 await click('[data-test=body-view]')
 await page.waitForSelector('.atlas')
 assert.match(await page.locator('.atlas').innerText(),/121\.0/)
 await click('.views button:first-child')
 await change('voidResult')
 await page.waitForFunction(()=>document.querySelectorAll('.event').length===0)
 assert.equal(await page.locator('.event').count(),0)
 await page.waitForSelector('#plot .empty')
 await click('aside nav button:nth-child(2)')
 await click('[data-test=removed]')
 await change('reinstate')
 await click('aside nav button:first-child')
 await page.waitForSelector('#plot svg')
 await click('.event')
 await click('.daily-edit summary')
 assert.equal(await page.locator('.daily-edit .version').count(),4)
 await shot('daily-history')
 await page.keyboard.press('Escape')
 await page.waitForSelector('.t-dialog',{state:'hidden'})
 console.log('PASS: corrected BP, trend, feed, body, void and restore, four versions')
}
// RootLease intentionally rejects a second process on the same data root.
// Keep the stale UI draft in the sole legitimate session while a second
// actual native IPC commits a competing revision. No mock or product bypass.
// Observe only the legitimate enter response of this synthetic UI. Token stays
// in the test process memory, never logged, persisted, or synthesized.
async function chooseMemberForConflict(n=0){
 const received=page.waitForResponse(response=>{
  const u=new URL(response.url())
  return (u.hostname==='ipc.localhost'||u.protocol==='ipc:')&&u.pathname==='/enter'&&response.request().method()==='POST'
 },{timeout:15000})
 await chooseMember(n)
 const response=await received
 assert(response.ok(),'synthetic native enter response failed')
 const session=await response.json()
 assert(typeof session.token==='string'&&session.profile&&session.member?.id,'missing legitimate native session response')
 assert.equal(session.profile,session.member.id)
 return {token:session.token,profile:session.profile,memberId:session.member.id,memberName:session.member.name}
}
async function conflictFlow(captured){
 await page.setViewportSize({width:1440,height:900})
 const token=captured.token
 const invoke=(cmd,args={})=>page.evaluate(({cmd,args})=>window.__TAURI_INTERNALS__.invoke(cmd,args),{cmd,args})
 const snapshot=()=>invoke('refresh_session',{token})
 const operation=()=>randomUUID().replaceAll('-','')
 const staleReply=cmd=>page.waitForResponse(r=>{const u=new URL(r.url());return (u.hostname==='ipc.localhost'||u.protocol==='ipc:')&&u.pathname==='/'+cmd&&r.request().method()==='POST'})
 const conflictText=/This record has changed\. Reload and review before trying again\.|记录已更新，请重新加载并核对后再试。/
 const original=await snapshot()
 assert.equal(original.profile,captured.profile)
 assert.equal(original.entries.length,1,'the synthetic conflict fixture must contain exactly one daily row')
 const rowId=original.entries[0].id
 const history=original.changes.filter(c=>c.edit.row.id===rowId)
 assert.equal(history.length,3,'daily fixture starts with v4')
 const current=history.at(-1).edit.row
 assert.deepEqual(current.values,['121.0','77'])
 // Competing native command writes v5 while the legitimate Vue dialog still
 // holds a v4 draft. Its own stale submission must be rejected, then reloaded.
 await click('.event')
 await click('[data-test=daily-correct]')
 await fill('.daily-edit .pair input','122','78')
 await fill('[data-test=daily-reason] input','Synthetic stale draft')
 const edit={operation:operation(),expected:history.length+1,action:'correct',reason:'Synthetic competing change',row:{...current,values:['118','76']}}
 const updated=await invoke('edit_daily',{token,edit})
 const dailyHistory=updated.filter(c=>c.edit.row.id===rowId)
 assert.equal(dailyHistory.length,4)
 assert.deepEqual(dailyHistory.at(-1).edit.row.values,['118','76'])
 const dailyRejected=staleReply('edit_daily')
 await click('[data-test=daily-save]')
 assert.equal((await (await dailyRejected).json()).code,'record.revisionConflict')
 await page.locator('.t-dialog [role=alert]').filter({hasText:conflictText}).waitFor()
 assert.match(await page.locator('.t-dialog .daily-edit').innerText(),/v5\b/)
 assert.match(await page.locator('.t-dialog .num').innerText(),/118.*76/)
 await click('[data-test=daily-correct]')
 assert.deepEqual(await page.locator('.daily-edit .pair input').evaluateAll(nodes=>[nodes[0].value,nodes[1].value]),['118','76'])
 await click('.daily-edit form button[type=button]')
 await page.locator('[data-test=daily-correct]').waitFor()
 await page.keyboard.press('Escape')
 await page.waitForSelector('.t-dialog',{state:'hidden'})
 assert.match(await page.locator('.event').first().innerText(),/118.*76/)
 const afterDaily=await snapshot()
 const persistedDaily=afterDaily.changes.filter(c=>c.edit.row.id===rowId)
 assert.deepEqual(persistedDaily,dailyHistory,'stale draft must not append another native revision')
 console.log('PASS: stale daily revision reloads the latest version after actual native competing write')
 // Same scenario for the first confirmed lab row, with a second native
 // revise command and exact persistent history checks.
 assert.equal(afterDaily.reports.length,1,'conflict fixture has one synthetic report')
 const report=afterDaily.reports[0],decision=report.decisions.find(d=>d.index===0&&!d.skip)
 assert(decision,'confirmed first lab row')
 const revisions=(report.revisions??[]).filter(r=>r.change.index===0)
 assert.equal(revisions.length,3,'lab fixture starts with v4')
 const lab=revisions.reduce((row,r)=>r.change.row??row,decision.row)
 assert.equal(lab.value,'5.2')
 await click('[data-test=reports]')
 await click('.report-file')
 await page.waitForSelector('.paper .anchor')
 await click('.review-row')
 await page.waitForSelector('.review-row.done')
 await click('[data-test=correct]')
 await fill('[data-test=value-field] input','5.25')
 await fill('[data-test=reason] input','Synthetic stale report draft')
 const change={operation:operation(),index:decision.index,expected:revisions.length+1,action:'correct',reason:'Synthetic competing report',row:{...lab,value:'5.15'}}
 const newReport=await invoke('revise',{token,id:report.id,change})
 const newRevisions=newReport.revisions.filter(r=>r.change.index===0)
 assert.equal(newRevisions.length,4)
 assert.equal(newRevisions.at(-1).change.row.value,'5.15')
 const reportRejected=staleReply('revise')
 await click('[data-test=commit-change]')
 assert.equal((await (await reportRejected).json()).code,'record.revisionConflict')
 await page.locator('.pdf-work [role=alert]').filter({hasText:conflictText}).waitFor()
 assert.equal(await page.locator('[data-test=value-field] input').inputValue(),'5.15')
 assert.match(await page.locator('.changes').innerText(),/v5\b/)
 assert.equal(await page.locator('[data-test=commit-change]').count(),0)
 await click('[data-test=correct]')
 assert.equal(await page.locator('[data-test=value-field] input').inputValue(),'5.15')
 await click('.change-box .row.wrap button:first-child')
 await page.locator('[data-test=commit-change]').waitFor({state:'hidden'})
 const persisted=(await snapshot()).reports.find(r=>r.id===report.id)
 assert.deepEqual(persisted.revisions,newReport.revisions,'stale report submission must not append another native revision')
 await shot('conflict-refreshed')
 await click('aside nav button:first-child')
 console.log('PASS: stale report revision reloads the latest version after actual native competing write')
}
async function conflictNativeFlow(){
 await launch()
 await signIn(true)
 const captured=await chooseMemberForConflict()
 await add()
 await dailyFlow()
 await reportFlow()
 await conflictFlow(captured)
 assert.deepEqual(errors,[])
}
async function ocrFlow(){
 await page.setViewportSize({width:1440,height:900})
 const before=await page.locator('.lab-point').count()
 await click('[data-test=reports]')
 await page.locator('input[type=file]').setInputFiles(path.resolve(__dirname,'../p0/fixtures/ocr-table.pdf'))
 await click('[data-test=owner]')
 await click('[data-test=import]')
 await page.waitForSelector('.paper canvas',{timeout:180000})
 await page.waitForSelector('.review-row',{timeout:180000})
 assert((await page.locator('.review-row').count())>=10,'OCR should propose the table rows')
 assert.equal(await page.locator('.review-row.done').count(),0,'OCR candidates stay pending')
 assert((await page.locator('.ocr-tag.low').count())>=1,'low-confidence rows are flagged')
 // Pending OCR candidates do not enter trends before a person confirms them.
 await click('aside nav button:first-child')
 assert.equal(await page.locator('.lab-point').count(),before)
 assert.doesNotMatch(await page.locator('.labs').innerText(),/尿酸/)
 await click('[data-test=reports]')
 await page.locator('.report-file').filter({hasText:'ocr-table.pdf'}).click()
 await page.waitForSelector('.paper canvas')
 await page.waitForSelector('.review-row')
 await page.locator('.review-row:has(.ocr-tag.low)').first().click()
 await page.waitForSelector('.paper .anchor')
 assert.match(await page.locator('[data-test=ocr-note]').innerText(),/confidence is low|low confidence|低置信度/i)
 await shot('ocr-low')
 await page.locator('.review-row').first().click()
 await page.waitForSelector('.paper .anchor')
 assert.match(await page.locator('[data-test=value-field] input').inputValue(),/^\d{1,6}(\.\d{1,4})?$/)
 assert((await page.locator('[data-test=unit-field] input').inputValue()).length>0)
 assert.match(await page.locator('.pdf-form .t-date-picker input').inputValue(),/2026/)
 assert.equal(await page.locator('[data-test=ocr-note]').count(),1)
 await click('[data-test=confirm]')
 await page.waitForSelector('.review-row.done')
 await click('aside nav button:first-child')
 await page.waitForFunction(()=>document.querySelectorAll('.lab-point').length===1)
 assert.match(await page.locator('.lab-point').innerText(),/318/)
 assert.match(await page.locator('.labs').innerText(),/尿酸/)
 await click('[data-test=reports]')
 await page.locator('.report-file').filter({hasText:'ocr-table.pdf'}).click()
 await page.waitForSelector('.paper canvas')
 await page.waitForSelector('.review-row.done')
 await shot('ocr-review')
 await click('aside nav button:first-child')
 console.log('PASS: scanned PDF OCR candidates stay pending until confirmed; low confidence is flagged')
}
async function sheetFlow(){
 const {zipSync,strToU8}=require('./web/node_modules/fflate')
 await click('aside nav button:nth-child(2)')
 const file=page.locator('[data-test=sheet-file]')
 const save=async()=>{
  assert(await page.locator('[data-test=sheet-save]').isDisabled())
  await click('[data-test=sheet-confirm]')
  await click('[data-test=sheet-save]')
  await page.waitForSelector('[data-test=sheet-open]')
 }
 const csv={name:'test.csv',mimeType:'text/csv',buffer:Buffer.from('日期,时间,上压,舒张压,单位,备注\n2025-12-01,11:00,122,72,mmHg,"test, hi"\n2025-12-01,11:00,122,72,mmHg,a\n2025-12-02,11:00,121,75,kPa,b')}
 const loadCSV=async()=>{
  await click('[data-test=sheet-open]')
  await file.setInputFiles(csv)
  await page.waitForSelector('[data-test=map-first] option[value="2"]',{state:'attached'})
  await page.selectOption('[data-test=map-first]','2')
  await page.waitForSelector('[data-status=badUnit]')
 }
 await loadCSV()
 assert.equal(await page.locator('[data-status=rowValid]').count(),1)
 assert.equal(await page.locator('[data-status=duplicateRow]').count(),1)
 for(const lang of ['zh','en'])for(const theme of ['light','dark']){
  await page.setViewportSize({width:1440,height:900})
  await clickChrome('workspace-settings')
  await settingsUi.appearance(page,lang,theme)
  await settingsUi.closeSettings(page)
  await page.waitForSelector('.t-dialog',{state:'hidden'})
  await page.waitForSelector('html[lang^='+lang+'][theme-mode='+theme+']')
  for(const [width,height] of [[853,480],[1440,900]]){
   await page.setViewportSize({width,height})
   await shot(['sheet',width,lang,theme].join('-'))
   assert(await page.evaluate(()=>document.body.scrollWidth<=innerWidth&&document.querySelector('main').scrollWidth<=document.querySelector('main').clientWidth+1))
  }
 }
 await save()
 await page.locator('.event').filter({hasText:'2025-12-01'}).first().click()
 await page.locator('.t-dialog:visible').getByText(/CSV · test.csv/).first().waitFor()
 await page.keyboard.press('Escape')
 await loadCSV()
 assert.equal(await page.locator('[data-status=duplicateRow]').count(),2)
 const buffer=zipSync({
  'xl/workbook.xml':strToU8('<workbook xmlns:r="urn:r"><sheets><sheet name="Info" r:id="a"/><sheet name="BP" r:id="b"/></sheets></workbook>'),
  'xl/_rels/workbook.xml.rels':strToU8('<Relationships><Relationship Id="a" Target="worksheets/a.xml"/><Relationship Id="b" Target="/xl/worksheets/b.xml"/></Relationships>'),
  'xl/worksheets/a.xml':strToU8('<worksheet/>'),
  'xl/worksheets/b.xml':strToU8('<worksheet><sheetData><row>'+['Date','Time','SYS','DIA'].map((s,i)=>'<c r="'+'ABCD'[i]+'2" t="inlineStr"><is><t>'+s+'</t></is></c>').join('')+'</row><row><c r="A3"><v>45658</v></c><c r="B3"><v>0.5</v></c><c r="C3"><v>130</v></c><c r="D3"><v>80</v></c></row><row><c r="A4"><v>45659</v></c><c r="B4"><v>0.5</v></c><c r="C4"><f>100+30</f><v>130</v></c><c r="D4"><v>80</v></c></row></sheetData></worksheet>')
 })
 await file.setInputFiles({name:'bp.xlsx',mimeType:'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet',buffer:Buffer.from(buffer)})
 await page.selectOption('[data-test=sheet-tab]','1')
 await page.selectOption('[data-test=sheet-header]','2')
 await page.waitForSelector('[data-status=rowError]')
 assert.match(await page.locator('[data-status=rowValid]').innerText(),/2025-01-01.*12:00/)
 await save()
 await page.locator('.event').filter({hasText:'2025-01-01'}).first().waitFor()
 console.log('PASS: CSV mapping, duplicates, units, provenance, XLSX worksheet, serial dates, formula exclusion and 8 import layouts')
}
async function followFlow(){
 await click('aside nav button:first-child')
 const save=async()=>{
  await click('[data-test=plan-save]')
  await page.waitForSelector('.follow',{state:'hidden'})
 }
 const selectReading=async date=>{
  const option=page.locator('[data-test=plan-link] option').filter({hasText:date}).first()
  await page.selectOption('[data-test=plan-link]',await option.getAttribute('value'))
 }
 await click('[data-test=new-plan]')
 await fill('[data-test=plan-reason] input','Synthetic follow-up')
 await selectReading(/1\/1\/2025/)
 await save()
 await page.waitForSelector('[data-test=reminder]')
 assert.match(await page.locator('.reminder').innerText(),/Due today/)
 for(const lang of ['zh','en'])for(const theme of ['light','dark']){
  await page.setViewportSize({width:1440,height:900})
  await clickChrome('workspace-settings')
  await settingsUi.appearance(page,lang,theme)
  await settingsUi.closeSettings(page)
  await page.waitForSelector('.t-dialog',{state:'hidden'})
  await page.waitForSelector('html[lang^='+lang+'][theme-mode='+theme+']')
  for(const [width,height] of [[853,480],[1440,900]]){
   await page.setViewportSize({width,height})
   await page.locator('.reminder').scrollIntoViewIfNeeded()
   await shot(['follow',width,lang,theme].join('-'))
   await click('.reminder')
   await page.waitForSelector('[data-test=plan-finish]')
   assert(await page.evaluate(()=>document.body.scrollWidth<=innerWidth&&document.querySelector('.follow').scrollWidth<=document.querySelector('.follow').clientWidth+1))
   if(width===853)await shot(['follow-detail',width,lang,theme].join('-'))
   await page.keyboard.press('Escape')
   await page.waitForSelector('.follow',{state:'hidden'})
  }
 }
 await click('.reminder')
 await click('[data-test=plan-postpone]')
 await fill('[data-test=plan-reason] input','Synthetic delay')
 assert(await page.locator('[data-test=plan-save]').isDisabled())
 await click('.follow .t-date-picker input')
 await click('.t-date-picker__panel:visible button[class*="__next"]')
 await page.locator('.t-date-picker__panel:visible .t-date-picker__cell:not(.t-date-picker__cell--additional)').filter({hasText:/^15$/}).first().click()
 await save()
 assert.match(await page.locator('.reminder').innerText(),/Due in/)
 await click('.reminder')
 await page.getByText(/Synthetic delay/).first().waitFor()
 await click('[data-test=plan-dismiss]')
 await save()
 assert.equal(await page.locator('.reminder').count(),0)
 await click('[data-test=plans]')
 await click('[data-test=plan-history]')
 await click('[data-test=plan-item]')
 await click('[data-test=plan-restore]')
 await save()
 await click('.reminder')
 await click('[data-test=plan-finish]')
 assert(await page.locator('[data-test=plan-save]').isDisabled())
 await selectReading(/12\/1\/2025/)
 await save()
 assert.equal(await page.locator('.reminder').count(),0)
 await click('aside nav button:nth-child(2)')
 await page.locator('.event').filter({hasText:'2025-12-01'}).first().click()
 await click('[data-test=daily-voidResult]')
 await fill('[data-test=daily-reason] input','Synthetic void')
 await click('[data-test=daily-save]')
 await page.waitForSelector('.t-dialog',{state:'hidden'})
 await click('aside nav button:first-child')
 await page.waitForSelector('.reminder[data-state=review]')
 console.log('PASS: follow-up reminder, 8 layouts, dismiss, reopen, link a new reading, void and require review')
}
async function relinkFollowUp(){
 await click('[data-test=body-view]')
 await page.waitForSelector('.atlas')
 await click('.reminder[data-state=review]')
 await click('[data-test=plan-restore]')
 await click('[data-test=plan-save]')
 await page.waitForSelector('.follow',{state:'hidden'})
 await click('.reminder[data-state=open]')
 await click('[data-test=plan-finish]')
 const confirmed=page.locator('[data-test=plan-link] option').filter({hasText:'ocr-table.pdf'})
 assert.equal(await confirmed.count(),1)
 await page.selectOption('[data-test=plan-link]',await confirmed.getAttribute('value'))
 await click('[data-test=plan-save]')
 await page.waitForSelector('.follow',{state:'hidden'})
 assert.equal(await page.locator('.reminder').count(),0)
 await click('[data-test=plans]')
 await click('[data-test=plan-history]')
 await click('[data-test=plan-item]')
 await page.locator('.follow .record').filter({hasText:'ocr-table.pdf'}).click()
 await page.waitForSelector('.paper .anchor')
 assert.equal(await page.locator('[data-test=value-field] input').inputValue(),'318')
 console.log('PASS: body overview reopens stale plan, links only confirmed OCR result and navigates to its source')
}
// The printed/exported scope is anonymous by default; controls and the
// family switcher may show the current member, whose name is obtained from
// a legitimate synthetic native enter response (not styled innerText).
async function anonymousVisit(owner){
 const paper=page.locator('.visit-paper')
 await paper.waitFor()
 assert.equal(await page.locator('[data-test=visit-name]').isChecked(),false)
 assert(!(await paper.textContent()).toLocaleLowerCase().includes(owner.toLocaleLowerCase()),'anonymous paper contains the synthetic member name')
 assert.equal(await page.locator('.visit-paper h1 span').count(),0)
}
async function checkVisitName(owner){
 await anonymousVisit(owner)
 await page.locator('[data-test=visit-name]').check()
 assert.equal((await page.locator('.visit-paper h1 span').textContent()).trim(),'· '+owner)
 await page.locator('[data-test=visit-name]').uncheck()
 await anonymousVisit(owner)
}
function waitNativeResult(cmd){
 return page.waitForResponse(r=>{
  const u=new URL(r.url())
  return (u.hostname==='ipc.localhost'||u.protocol==='ipc:')&&u.pathname==='/'+cmd&&r.request().method()==='POST'
 },{timeout:15000})
}
async function visitPrivacyGuard(captured,index,otherIndex){
 const owner=captured.memberName
 assert(owner)
 await click('[data-test=format-print]')
 await page.locator('.visit-paper tbody tr').first().waitFor()
 await anonymousVisit(owner)
 await page.locator('[data-test=visit-name]').check()
 const prepared=waitNativeResult('prepare_export')
 await click('[data-test=visit-output]')
 await page.locator('[data-test=visit-accept]').waitFor()
 const response=await prepared
 assert(response.ok())
 const ticket=await response.json(),request=response.request().postDataJSON()
 assert(/^[a-f0-9]{32}$/.test(ticket.permit)&&request.token===captured.token&&!('data' in request)&&request.request.selection.includeMemberName)
 assert(ticket.rows.length&&ticket.rows.every(row=>row.at(-1)===owner),'named consent must bind the exact synthetic member')
 const locked=waitNativeResult('lock')
 // Plain test Event goes through App.lock() and actual native lock; not Win+L.
 await page.evaluate(()=>window.dispatchEvent(new Event('hd-session-lock')))
 assert((await locked).ok())
 await page.waitForSelector('[data-test=locked-password] input')
 assert.equal(await page.locator('.visit-paper,[data-test=visit-accept]').count(),0)
 const oldPermit=(token)=>page.evaluate(async({token,request})=>{
  try{await window.__TAURI_INTERNALS__.invoke('commit_export',{token,request});return 'unexpected-success'}
  catch(e){return e?.code}
 },{token,request:{permit:ticket.permit,digest:ticket.digest}})
 assert.equal(await oldPermit(captured.token),'session.locked')
 const resumed=waitNativeResult('resume_locked')
 await fill('[data-test=locked-password] input',pass)
 await click('[data-test=resume-locked]')
 const session=await (await resumed).json()
 assert.equal(session.profile,captured.profile);assert.notEqual(session.token,captured.token)
 await page.waitForSelector('[data-test=family]')
 assert.equal(await oldPermit(session.token),'export.confirmationExpired')
 await click('[data-test=visit]')
 await anonymousVisit(owner)
 assert.equal(await page.locator('[data-test=visit-question]').inputValue(),'')
 await click('[data-test=family]')
 const b=await chooseMemberForConflict(otherIndex)
 assert.notEqual(b.profile,captured.profile)
 assert.equal(await oldPermit(b.token),'export.confirmationExpired')
 await click('[data-test=visit]')
 await anonymousVisit(b.memberName)
 assert(!(await page.locator('.visit-paper').textContent()).toLocaleLowerCase().includes(owner.toLocaleLowerCase()))
 await click('[data-test=family]')
 const a=await chooseMemberForConflict(index)
 assert.equal(a.profile,captured.profile)
 assert.notEqual(a.token,captured.token)
 await click('[data-test=visit]')
 await anonymousVisit(owner)
 console.log('PASS: explicit named visit preview and actual native permit revoked at application lock; reentry/member switch reset to anonymous')
}
async function visitPrivacyFlow(){
 await launch()
 await signIn(true)
 await click('[data-test=add-member]')
 await fill('[data-test=member-name] input','Synthetic Other')
 await page.locator('.gate select').selectOption('child')
 await click('.gate button[type=submit]')
 await page.waitForSelector('.person:nth-child(2)')
 const captured=await chooseMemberForConflict(0)
 await add()
 await click('[data-test=visit]')
 await page.locator('.visit-paper tbody tr').first().waitFor()
 await checkVisitName(captured.memberName)
 await visitPrivacyGuard(captured,0,1)
 assert.deepEqual(errors,[])
}
async function visitFlow(captured){
 await page.setViewportSize({width:1440,height:900})
 await click('[data-test=visit]')
 await page.waitForSelector('.visit-paper tbody tr')
 await fill('[data-test=visit-question]','Synthetic visit question')
 for(const lang of ['zh','en'])for(const theme of ['light','dark']){
  await page.setViewportSize({width:1440,height:900})
  await clickChrome('workspace-settings')
  await settingsUi.appearance(page,lang,theme)
  await settingsUi.closeSettings(page)
  await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
  await page.waitForSelector('html[lang^='+lang+'][theme-mode='+theme+']')
  for(const [width,height] of [[853,480],[1440,900]]){
   await page.setViewportSize({width,height})
   await page.evaluate(()=>window.scrollTo(0,0))
   await shot(['visit',width,lang,theme].join('-'))
   assert(await page.evaluate(()=>document.body.scrollWidth<=innerWidth&&document.querySelector('main').scrollWidth<=document.querySelector('main').clientWidth+1))
  }
 }

 const owner=captured.memberName
 assert(owner)
 assert.doesNotMatch(await page.locator('.visit-paper').innerText(),/Synthetic entry|Synthetic follow-up|\.pdf/)
 await checkVisitName(owner)
 await click('[data-test=scope-bp]')
 assert.equal(await page.locator('.visit-paper tbody').getByText(/Blood pressure/).count(),0)
 await click('[data-test=scope-bp]')
 const approve=async()=>{
  await click('[data-test=visit-output]')
  await click('[data-test=visit-accept]')
  await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
 }
 await page.evaluate(()=>{window.print=()=>{window.printRequested=!!document.querySelector('.visit-paper.armed')}})
 await approve()
 assert(await page.evaluate(()=>window.printRequested))
 await page.emulateMedia({media:'print'})
 const paper=page.locator('.visit-paper')
 assert.equal(await paper.evaluate(el=>getComputedStyle(el).visibility),'hidden')
 await paper.evaluate(el=>el.classList.add('armed'))
 assert.equal(await paper.evaluate(el=>getComputedStyle(el).visibility),'visible')
 const pdf=await page.pdf({preferCSSPageSize:true,printBackground:true})
 assert.equal((pdf.toString('latin1').match(/\/Type\s*\/Page\b/g)||[]).length,1)
 await paper.evaluate(el=>el.classList.remove('armed'))
 await page.emulateMedia({media:'screen'})
 for(const format of ['json','csv']){
  await click('[data-test=format-'+format+']')
  await approve()
  const label=await page.locator('[data-test=exported]').innerText()
  const name=label.match(/HealthDesk-[a-f0-9]+\.(csv|json)/)[0]
  const files=fs.readdirSync(dir,{recursive:true}).filter(f=>f.endsWith(name))
  assert.equal(files.length,1)
  const content=fs.readFileSync(path.join(dir,files[0]),'utf8')
  assert.doesNotMatch(content,/Synthetic entry|Synthetic follow-up|Synthetic visit question|\.pdf|\.csv|Current member/)
   assert(!content.toLocaleLowerCase().includes(owner.toLocaleLowerCase()),'anonymous export contains member name')
  if(format==='json')assert.equal(JSON.parse(content).records.length,await page.locator('.detail-grid tbody tr').count())
  else assert(content.startsWith('\ufeff'))
 }
 console.log('PASS: visit summary, 8 layouts, print request, single A4 page via Chromium, CSV and JSON without private text')
 await visitPrivacyGuard(captured,2,1)
}

async function visitSwapFlow(){
 await click('aside nav button:nth-child(2)')
 await click('[data-test=sheet-open]')
 const today=new Date()
 const date=[today.getFullYear(),String(today.getMonth()+1).padStart(2,'0'),String(today.getDate()).padStart(2,'0')].join('-')
 const csv=['Date,Time,SYS,DIA,Unit,Note',...Array.from({length:12},(_,i)=>date+',08:'+String(i).padStart(2,'0')+','+(130+i)+',75,mmHg,=1+1')].join('\n')
 await page.locator('[data-test=sheet-file]').setInputFiles({name:'rows.csv',mimeType:'text/csv',buffer:Buffer.from(csv)})
 await click('[data-test=sheet-confirm]')
 await click('[data-test=sheet-save]')
 await page.waitForSelector('[data-test=sheet-open]')
 await click('[data-test=visit]')
 await page.waitForSelector('.visit-paper tbody tr')
 const pick=page.locator('.pick>label:first-child input')
 assert((await pick.count())>=12)
 assert.equal(await page.locator('.visit-paper tbody tr').count(),10)
 assert(await pick.nth(10).isDisabled())
 await pick.first().uncheck()
 assert.equal(await page.locator('.visit-paper tbody tr').count(),9)
 await pick.nth(10).check()
 assert.equal(await page.locator('.visit-paper tbody tr').count(),10)
 assert.equal(await page.locator('.pick>label:first-child input:checked').count(),10)
 assert.doesNotMatch(await page.locator('.visit-paper').innerText(),/=1\+1/)
 await page.locator('.pick').filter({hasText:'=1+1'}).locator('label.small input').first().check()
 assert.match(await page.locator('.visit-paper').innerText(),/=1\+1/)
 await shot('visit-swap')
 console.log('PASS: ten-item A4 cap, swap and individual note opt-in')
}

// Current Q1 legend contract: 7/8px border-box geometric marks, including
// the rotated reminder's 8*sqrt(2) visual footprint, and three distinct
// SVG category shapes (12px attributes, global .lucide CSS 18px). Outer legend rows may wrap, not an individual label.
async function assertCalendarLegend(mode,context){
 if(mode==='day'){
  assert.equal(await page.locator('.cal-key').count(),0,'the day agenda has no month/week legend')
  return
 }
 const found=await page.evaluate(()=>{
  const root=document.querySelector('.cal-key')
  if(!root)throw Error('calendar legend missing')
  const rr=root.getBoundingClientRect(),labels={},shapes={},issues=[],visual=[],measured=[]
  const check=(condition,why)=>{if(!condition)issues.push(why)}
  const near=(a,b)=>Math.abs(a-b)<=0.25
  const inside=(r,b,x=0,y=0)=>r.left>=b.left-x-0.25&&r.right<=b.right+x+0.25&&r.top>=b.top-y-0.25&&r.bottom<=b.bottom+y+0.25
  const overlaps=(a,b)=>Math.min(a.right,b.right)-Math.max(a.left,b.left)>0.5&&Math.min(a.bottom,b.bottom)-Math.max(a.top,b.top)>0.5
  const shape=el=>{
   const s=getComputedStyle(el)
   return el.tagName.toLowerCase()==='svg'?[...el.children].map(n=>n.outerHTML.replace(/\s+(data-v-[\w-]+|key)="[^"]*"/g,'')).join(''):[s.width,s.height,s.borderRadius,s.borderStyle,s.borderWidth,s.transform].join('|')
  }
  for(const mark of root.querySelectorAll('[data-mark]')){
   const kind=mark.dataset.mark,style=getComputedStyle(mark),rect=mark.getBoundingClientRect(),row=mark.parentElement,rowRect=row.getBoundingClientRect()
   const svg=mark.tagName.toLowerCase()==='svg',base=svg?18:['activity','plan'].includes(kind)?7:8
   const rotation=['activity','plan','reminder'].includes(kind)
   const projected=rotation?base*Math.SQRT2:base,overhang=(projected-base)/2
   const matrix=style.transform==='none'?new DOMMatrixReadOnly():new DOMMatrixReadOnly(style.transform)
   check(style.boxSizing==='border-box',kind+' base box-sizing')
   check(near(parseFloat(style.width),base)&&near(parseFloat(style.height),base),kind+' exact base '+style.width+'×'+style.height)
   check(near(Math.abs(matrix.a),rotation?Math.SQRT1_2:1)&&near(Math.abs(matrix.b),rotation?Math.SQRT1_2:0),kind+' transform')
   check(near(rect.width,projected)&&near(rect.height,projected),kind+' projected footprint '+rect.width+'×'+rect.height)
   check(['meals','oralHealth','lifestyle'].includes(kind)===svg,kind+' expected marker type')
   if(svg)check(mark.classList.contains('lucide')&&mark.getAttribute('width')==='12'&&mark.getAttribute('height')==='12',kind+' component size/global icon CSS contract')
   check(mark.getAttribute('aria-hidden')==='true',kind+' icon must be decorative beside its accessible label')
   const textNodes=[...row.childNodes].filter(n=>n.nodeType===Node.TEXT_NODE&&n.textContent.trim())
   const label=textNodes.map(n=>n.textContent.trim()).join(' ')
   labels[kind]=label;shapes[kind]=shape(mark)
   check(!!label,kind+' missing visible name')
   if(textNodes.length){
    const range=document.createRange()
    range.setStart(textNodes[0],0);range.setEnd(textNodes.at(-1),textNodes.at(-1).textContent.length)
    const textRect=range.getBoundingClientRect()
    check(range.getClientRects().length===1,kind+' label wraps within its own item')
    check(inside(textRect,rowRect)&&inside(rowRect,rr),kind+' label/item clipped')
    check(!overlaps(rect,textRect),kind+' icon overlaps label')
    check(inside(rect,rowRect,overhang,overhang)&&inside(rect,rr,overhang,overhang),kind+' transformed icon outside its geometrical overhang')
    visual.push({kind,rect:{left:Math.min(rect.left,textRect.left),right:Math.max(rect.right,textRect.right),top:Math.min(rect.top,textRect.top),bottom:Math.max(rect.bottom,textRect.bottom)}})
   }
   measured.push([kind,base,Math.round(rect.width*100)/100,Math.round(rect.height*100)/100])
  }
  for(let i=0;i<visual.length;i++)for(let j=i+1;j<visual.length;j++)check(!overlaps(visual[i].rect,visual[j].rect),visual[i].kind+' overlaps '+visual[j].kind)
  const expected=['meals','oralHealth','lifestyle','reminder','daily','lab','plan','sleep','activity','routine','episode','encounter','medication','reaction']
  check(JSON.stringify(Object.keys(labels))===JSON.stringify(expected),'missing/reordered calendar categories')
  check(new Set(expected.slice(0,3).map(k=>shapes[k])).size===3,'non-color lifecycle markers must remain distinct')
  for(const day of document.querySelectorAll('.grid button[data-date]')){
   const accessible=day.getAttribute('aria-label')||''
   for(const mark of day.querySelectorAll('.marks [data-mark]')){
    const kind=mark.dataset.mark
    check(accessible.includes(labels[kind]),kind+' missing accessible date name')
    check(shape(mark)===shapes[kind],kind+' date and legend geometry differ')
   }
  }
  return {measured,issues}
 })
 assert.deepEqual(found.issues,[],context+' calendar legend visibility/semantics')
 if(context==='853,480,zh,light,week')console.log('CALENDAR_LEGEND_NATIVE '+JSON.stringify(found.measured))
}
async function calendarLegendFlow(){
 await launch()
 await signIn(true)
 await chooseMember()
 await add()
 await calendarFlow()
 assert.deepEqual(errors,[])
}
async function calendarFlow(){
 await page.setViewportSize({width:1440,height:900})
 await click('aside nav button:nth-child(2)')
 await click('[data-test=sheet-open]')
 const date=new Date()
 const fmt=d=>[d.getFullYear(),String(d.getMonth()+1).padStart(2,'0'),String(d.getDate()).padStart(2,'0')].join('-')
 const today=fmt(date)
 const rows=['Date,Time,SYS,DIA,Unit']
 for(let i=0;i<26;i++){
  if(i%5===1)continue
  const day=new Date(date.getFullYear(),date.getMonth(),date.getDate()-i)
  rows.push(fmt(day)+',09:30,'+(118+i%9)+',74,mmHg')
  if(i%3===0)rows.push(fmt(day)+',17:20,123,78,mmHg')
 }
 await page.locator('[data-test=sheet-file]').setInputFiles({name:'calendar.csv',mimeType:'text/csv',buffer:Buffer.from(rows.join('\n'))})
 await click('[data-test=sheet-confirm]')
 await click('[data-test=sheet-save]')
 await page.waitForSelector('[data-test=sheet-open]')
 await click('[data-test=calendar]')
 await page.waitForSelector('.grid .chosen')
 const selected=()=>page.locator('.grid .chosen').getAttribute('data-date')
 assert.equal(await selected(),today)
 await page.locator('.grid .chosen').press('PageDown')
 assert.notEqual((await selected()).slice(0,7),today.slice(0,7))
 await page.keyboard.press('PageUp')
 await page.locator('button[data-date="'+today+'"]').click()
 await page.locator('.grid .chosen').press('ArrowRight')
 assert.notEqual(await selected(),today)
 await page.keyboard.press('ArrowLeft')
 assert.equal(await selected(),today)
 for(const lang of ['zh','en'])for(const theme of ['light','dark']){
  await page.setViewportSize({width:1440,height:900})
  await clickChrome('workspace-settings')
  await settingsUi.appearance(page,lang,theme)
  await settingsUi.closeSettings(page)
  await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
  await page.waitForSelector('html[lang^='+lang+'][theme-mode='+theme+']')
  for(const [width,height] of [[853,480],[1440,900]]){
   await page.setViewportSize({width,height})
   for(const mode of ['week','day','month']){
    await click('[data-test=cal-'+mode+']')
    await page.evaluate(()=>window.scrollTo(0,0))
    await assertCalendarLegend(mode,[width,height,lang,theme,mode].join(','))
    if(mode==='month'||(lang==='zh'&&theme==='light'))await shot(['calendar',mode,width,lang,theme].join('-'))
    assert(await page.evaluate(()=>document.body.scrollWidth<=innerWidth+1&&document.querySelector('main').scrollWidth<=document.querySelector('main').clientWidth+1),[width,lang,theme,mode].join('-'))
   }
  }
 }
 await page.selectOption('[data-test=cal-kind]','bp')
 await page.selectOption('[data-test=cal-source]','CSV')
 const readings=page.locator('.cal-event[data-kind=daily]')
 assert((await readings.count())>=2)
 const n=await readings.count()
 await readings.first().click()
 await page.waitForSelector('.daily-edit')
 await click('[data-test=daily-voidResult]')
 await fill('[data-test=daily-reason] input','Synthetic calendar void')
 const committed=waitNativeResult('edit_daily')
 await click('[data-test=daily-save]')
 const response=await committed
 assert(response.ok())
 const events=await response.json()
 assert(Array.isArray(events)&&events.at(-1).edit.action==='voidResult')
 await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
 await page.waitForFunction(expected=>document.querySelectorAll('.cal-event[data-kind=daily]').length===expected,n-1)
 assert.equal(await readings.count(),n-1)
 await click('[data-test=cal-clear]')
 await click('[data-test=cal-week]')
 await click('[data-test=cal-prev]')
 const earlier=await selected()
 await click('[data-test=cal-overview]')
 await page.waitForSelector('.views')
 await click('[data-test=calendar]')
 await page.waitForSelector('.grid .chosen')
 assert.equal(await selected(),earlier)
 assert.equal(await page.locator('button[data-date]').count(),7)
 await click('[data-test=cal-next]')
 await click('[data-test=cal-month]')
 assert.equal(await selected(),today)
 console.log('PASS: calendar month/week/day, 24 layouts, keyboard, date sync, source filters and immediate void')
}
async function calendarLinks(){
 await click('[data-test=cal-next]')
 await click('button[data-date]:has(i[data-mark=plan])')
 await click('.cal-event[data-kind=plan]')
 await page.waitForSelector('.follow')
 await page.keyboard.press('Escape')
 await page.waitForSelector('.follow',{state:'hidden'})
 await click('[data-test=cal-prev]')
 await page.selectOption('[data-test=cal-source]','PDF')
 let found=false
 for(let i=0;i<14;i++){
  const day=page.locator('button[data-date]:has(i[data-mark=lab])').first()
  if(await day.count()){await day.click();found=true;break}
  await click('[data-test=cal-prev]')
 }
 assert(found)
 const sample=await page.locator('.grid .chosen').getAttribute('data-date')
 await page.locator('.cal-event[data-kind=lab]').first().press('Enter')
 await page.waitForSelector('.paper .anchor')
 await page.locator('[data-test=cal-return]').press('Enter')
 await page.waitForSelector('.grid .chosen')
 assert.equal(await page.locator('.grid .chosen').getAttribute('data-date'),sample)
 assert.equal(await page.locator('[data-test=cal-source]').inputValue(),'PDF')
 await page.waitForFunction(()=>document.activeElement===document.querySelector('.cal-event[data-kind=lab]'),null,{timeout:2500})
 await click('[data-test=cal-overview]')
 await page.waitForSelector('.lab-point')
 await click('[data-test=calendar]')
 await page.locator('.grid .chosen').press('ArrowLeft')
 await click('[data-test=cal-overview]')
 await page.waitForSelector('.labs')
 assert.equal(await page.locator('.lab-point').count(),0)
 console.log('PASS: calendar plan, report anchor, filters and overview cutoff by sample date')
}

async function run(){
 await launch()
 for(const lang of ['en','zh']){
  await click('.gate .spread button')
  for(const colorScheme of ['dark','light']){
   await page.emulateMedia({colorScheme})
   await page.waitForSelector('html[lang^='+lang+'][theme-mode='+colorScheme+']')
   for(const [width,height] of [[853,480],[1440,900]]){
    await page.setViewportSize({width,height})
    for(const mode of ['register','login']){
     await click('.gate .segment button:'+(mode==='register'?'last':'first')+'-child')
     await shot([mode,width,lang,colorScheme].join('-'))
     assert(await page.evaluate(()=>document.body.scrollWidth<=innerWidth),mode)
    }
   }
  }
 }
 console.log('PASS: 16 login and registration layouts')
 await shot('start')
 await signIn(true)
 await chooseMember()
 assert.equal(await page.locator('.event').count(),0)
 await add()
 await dailyFlow()
 await shot('overview')
 assert.match(await page.locator('.hero .value').innerText(),/121.*77/)
 await click('.metrics button:nth-child(2)')
 await page.waitForSelector('#plot .empty')
 await click('.metrics button:first-child')
 await page.waitForSelector('#plot svg')
 await page.locator('#plot').press('Enter')
 await page.getByText('Synthetic entry',{exact:true}).first().waitFor()
 await page.keyboard.press('Escape')
 await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
 await click('.views button:nth-child(2)')
 await page.waitForSelector('.atlas')
 await shot('body')
 await click('.zones button:nth-child(2)')
 await page.waitForSelector('#plot .empty')
 await click('.zones button:nth-child(3)')
 await page.waitForSelector('#plot svg')
 await click('.views button:first-child')
 await reportFlow()
 await click('[data-test=family]')
 await click('[data-test=add-member]')
 await fill('[data-test=member-name] input','小明')
 await page.locator('.gate select').selectOption('child')
 await click('.gate button[type=submit]')
 await page.waitForSelector('.person:nth-child(2)')
 await shot('family')
 await chooseMember(1)
 assert.equal(await page.locator('.event,.lab-point').count(),0)
 assert.match(await page.locator('[data-test=family]').innerText(),/小明/)
 await click('[data-test=family]')
 await chooseMember()
 await page.waitForSelector('.lab-point')
 await clickChrome('workspace-backup')
 await fill('.t-dialog input[type=password]',backupPass,backupPass)
 await click('.t-dialog:visible .primary')
 await page.getByText(/\.hdb$/).first().waitFor()
 await page.keyboard.press('Escape')
 await clickChrome('workspace-lock')
 await page.waitForSelector('.gate')
 assert.equal(await page.locator('.event').count(),0)
 await stop()
 await launch()
 await signIn()
 assert.equal(await page.locator('.person').count(),2)
 await chooseMember()
 assert.match(await page.locator('.event').first().innerText(),/121.*77/)
 await page.waitForSelector('.lab-point')
 await click('.event');await page.getByText('Synthetic entry',{exact:true}).first().waitFor()
 await page.keyboard.press('Escape')
 await click('[data-test=family]')
 await click('[data-test=copies]')
 await fill('[data-test=member-name] input','Lin copy')
 await click('.gate .row button:last-child')
 await page.waitForSelector('.gate .row button:last-child:enabled')
 assert.equal(await page.locator('[data-test=member-name] input').inputValue({timeout:1500}),'Lin copy')
 await fill(passwords,backupPass);await click('.gate button[type=submit]')
 await page.waitForSelector('.person:nth-child(3)')
 assert.equal(await page.locator('.person').count(),3)
 const captured=await chooseMemberForConflict(2)
 await page.setViewportSize({width:853,height:480})
 await click('.event')
 await click('.daily-edit summary')
 assert.equal(await page.locator('.daily-edit .version').count(),4)
 assert.match(await page.locator('.daily-edit').innerText(),/Synthetic reinstate/)
 await shot('daily-restored')
 await page.keyboard.press('Escape')
 await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
 assert.match(await page.locator('.event').first().innerText(),/121.*77/)
 await page.setViewportSize({width:853,height:480})
 await click('.views button:nth-child(2)');await page.waitForSelector('.atlas')
 assert.equal(await page.evaluate(()=>document.body.scrollWidth<=innerWidth),true)
 await shot('compact')
 await checkLayouts()
 await conflictFlow(captured)
 await ocrFlow()
 await sheetFlow()
 await followFlow()
 await relinkFollowUp()
 await visitFlow(captured)
 await visitSwapFlow()
 await calendarFlow()
 await calendarLinks()
 assert.deepEqual(errors,[])
 console.log('PASS: register > self > native save > body map > reports > add child > isolation > switch > backup > lock > restart > login > restore as new member > compact layout')
}

async function routineAlertFlow(){
 await launch()
 await signIn(true)
 await chooseMember()
 const settings=()=>settingsUi.openSettings(page,'notifications')
 const close=()=>settingsUi.closeSettings(page)
 const set=async id=>{
  await page.check('[data-test=alert-'+id+']')
  await page.waitForSelector('[data-test=alert-enabled]:enabled')
  await delay(200)
 }
 await settings()
 await page.waitForSelector('[data-test=alert-routine]')
 assert.equal(await page.isChecked('[data-test=alert-routine]'),false)
 await set('enabled')
 await set('routine')
 await page.waitForSelector('[data-test=routine-no-plan]')
 assert(await page.isChecked('[data-test=alert-routine-both]'))
 await set('routine-bed')
 await close()
 await page.emulateMedia({reducedMotion:'reduce'})
 for(const lang of ['zh','en'])for(const theme of ['light','dark']){
  await page.setViewportSize({width:1440,height:900})
  await settings()
  assert(await page.isChecked('[data-test=alert-routine-bed]'))
  await settingsUi.appearance(page,lang,theme, 'notifications')
  await page.waitForSelector('html[lang^='+lang+'][theme-mode='+theme+']')
  for(const [width,height] of [[853,480],[1440,900]]){
   await page.setViewportSize({width,height})
   await page.locator('[data-test=alert-routine-bed]').scrollIntoViewIfNeeded()
   await shot(['routine-alert',width,lang,theme].join('-'))
   assert(await page.evaluate(()=>{const labels=[...document.querySelectorAll('.settings-workspace [role=radiogroup] label')];return labels.length===3&&labels.every(e=>e.offsetHeight>0&&e.offsetHeight<=36)}))
   assert(await page.evaluate(()=>Array.from(document.querySelectorAll('.settings-workspace [data-test=sc-content],.settings-workspace [role=radiogroup]')).every(e=>e.scrollWidth<=e.clientWidth+1)))
  }
  await close()
 }
 await settings()
 await set('routine-both')
 await close()
 await click('[data-test=routine]')
 const start=Date.now()+90000
 const clock=n=>{const d=new Date(start+n*60000);return [d.getHours(),d.getMinutes()].map(v=>String(v).padStart(2,'0')).join(':')}
 const plan=async bed=>{
  await click('[data-test=routine-edit]')
  await page.check('[data-test=weekend]')
  for(const group of ['weekday','weekend']){
   await fill('[data-test='+group+'-bed]',bed)
   await fill('[data-test='+group+'-wake]',clock(1))
  }
  await click('[data-test=routine-save]')
  await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
 }
 await plan(clock(0))
 await page.waitForSelector('[data-test=next-reminder][data-kind=bed]')
 await page.waitForSelector('[data-test=next-reminder][data-kind=wake]')
 await shot('agenda-routine')
 await page.waitForSelector('[data-test=pending-alert][data-kind=bed]',{timeout:105000})
 await click('[data-test=alert-source][data-kind=bed]')
 await page.waitForSelector('[data-test=routine-located]')
 assert.match(await page.locator('[data-test=routine-located]').innerText(),/Bedtime/)
 await shot('links-bed')
 await click('[data-test=center-toggle]')
 await click('[data-test=snooze-open]')
 assert.equal(await page.locator('[data-test=snooze-30]').count(),0)
 await click('[data-test=snooze-5]')
 await page.waitForSelector('[data-test=snoozed-alert][data-kind=bed]')
 await plan(clock(3))
 await page.waitForSelector('[data-test=snoozed-alert]',{state:'detached'})
 console.log('PASS: changing bedtime cancels the snoozed occurrence')
 await page.waitForSelector('[data-test=pending-alert][data-kind=wake]',{timeout:75000})
 await click('[data-test=snooze-open]')
 await click('[data-test=snooze-5]')
 await page.waitForSelector('[data-test=snoozed-alert][data-kind=wake]')
 await click('[data-test=alert-source][data-kind=wake]')
 await page.waitForSelector('[data-test=routine-located]')
 assert.match(await page.locator('[data-test=routine-located]').innerText(),/Wake-up/)
 await click('[data-test=center-toggle]')
 await page.waitForSelector('[data-test=snoozed-alert][data-kind=wake]')
 await settings()
 await set('routine-bed')
 await page.waitForSelector('[data-test=snoozed-alert]',{state:'detached'})
 await page.uncheck('[data-test=alert-routine]')
 await page.waitForSelector('[data-test=alert-routine-bed]',{state:'hidden'})
 await close()
 await page.waitForSelector('[data-state=rtMissing]')
 assert.equal(await page.locator('[data-test=routine-actual]').count(),0)
 assert.deepEqual(errors,[])
 console.log('PASS: routine defaults, eight layouts, bedtime and wake-up, snooze, mode cancellation and no sleep entry')
}

async function doseFlow(){
 await launch()
 await signIn(true)
 await chooseMember()
 if(mode==='calendar-agenda')await add()
 const settings=()=>settingsUi.openSettings(page,'notifications')
 const close=()=>settingsUi.closeSettings(page)
 const pending=()=>page.locator('.alert-entry').evaluateAll(rows=>rows.map(row=>{
  const source=row.querySelector('[data-test=alert-source]')
  return {key:source.id,kind:source.dataset.kind,until:!!row.querySelector('[data-test=snoozed-alert]')}
 }))
 const lockedAlert=()=>page.evaluate(()=>window.__TAURI_INTERNALS__.invoke('locked_alert_status'))
 await click('[data-test=new-plan]')
 await fill('[data-test=plan-reason] input','Synthetic follow')
 await click('[data-test=plan-save]')
 await page.waitForSelector('[data-test=reminder]')
 await settings()
 await page.waitForSelector('[data-test=alert-medication]')
 for(const id of ['enabled','follow','medication'])assert.equal(await page.isChecked('[data-test=alert-'+id+']'),false)
 const clock=mode==='calendar-agenda'?'23:55':await page.evaluate(()=>{const d=new Date(Date.now()+95000);return String(d.getHours()).padStart(2,'0')+':'+String(d.getMinutes()).padStart(2,'0')})
 const saved=async()=>{await page.waitForSelector('[data-test=alert-enabled]:enabled');await delay(200)}
 await fill('[data-test=alert-clock]',clock)
 await page.locator('[data-test=alert-clock]').dispatchEvent('change')
 await saved()
 for(const id of ['enabled','follow','medication']){
  await page.check('[data-test=alert-'+id+']')
  await saved()
 }
 for(const name of ['Synthetic A','Synthetic B','Remove me']){
  await click('[data-test=dose-add]')
  await fill('[data-test=dose-name]',name)
  await fill('[data-test=dose-time]',clock)
  await click('[data-test=dose-save]')
  await page.waitForSelector('[data-test=dose-name]',{state:'hidden'})
 }
 await page.locator('[data-test=dose-remove]').last().click()
 await click('[data-test=dose-confirm]')
 await saved()
 assert.equal(await page.locator('[data-test=dose-rule]').count(),2)
 await click('[data-test=dose-toggle]')
 await saved()
 assert.equal(await page.locator('[data-test=dose-toggle]').first().isChecked(),false)
 await click('[data-test=dose-edit]')
 await fill('[data-test=dose-name]','Synthetic edited')
 await click('[data-test=dose-save]')
 await page.waitForSelector('[data-test=dose-name]',{state:'hidden'})
 await click('[data-test=dose-toggle]')
 await saved()
 if(mode==='calendar-agenda'){
  await page.check('[data-test=alert-routine]')
  await saved()
  await close()
  await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
  await click('[data-test=routine]')
  await click('[data-test=routine-edit]')
  await page.check('[data-test=weekend]')
  for(const group of ['weekday','weekend']){
   await fill('[data-test='+group+'-bed]','23:35')
   await fill('[data-test='+group+'-wake]','07:00')
  }
  await click('[data-test=routine-save]')
  await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
  await page.locator('aside .nav button').first().click()
  await page.waitForSelector('[data-test=today-next]')
  const today=page.locator('[data-test=today-agenda]')
  const more=today.locator('[data-test=today-toggle]')
  assert.equal(await more.getAttribute('aria-expanded'),'false')
  assert.equal(await today.locator('.next').count(),1)
  await more.click()
  assert.equal(await today.locator('[data-kind=medication]').count(),2)
  assert.equal(await today.locator('[data-kind=follow]').count(),1)
  assert.doesNotMatch(await today.innerText(),/Remove me/)
  const dose=today.locator('.next').filter({hasText:'Synthetic B'})
  await dose.press('Enter')
  await page.waitForSelector('.rule.located')
  assert.match(await page.locator('.rule.located').innerText(),/Synthetic B/)
  await close()
  await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
  await dose.press('Escape')
  assert.equal(await more.getAttribute('aria-expanded'),'false')
  assert(await more.evaluate(e=>e===document.activeElement))
  await page.emulateMedia({reducedMotion:'reduce'})
  for(const lang of ['zh','en'])for(const theme of ['light','dark']){
   await page.setViewportSize({width:1440,height:900})
   await settings()
   await settingsUi.appearance(page,lang,theme, 'notifications')
   await page.waitForSelector('html[lang^='+lang+'][theme-mode='+theme+']')
   await close()
   await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
   for(const [width,height] of [[853,480],[1440,900]]){
    await page.setViewportSize({width,height})
    for(const view of ['trend','body']){
     await click(view==='trend'?'.views button:first-child':'[data-test=body-view]')
     if(view==='body')await page.waitForSelector('.atlas')
     if((await more.getAttribute('aria-expanded')==='true')!==(view==='body'))await more.click()
     await today.evaluate(e=>e.scrollIntoView({block:'center'}))
     assert(await today.evaluate(e=>[e,...e.querySelectorAll('.next,strong')].every(n=>n.scrollWidth<=n.clientWidth+1)))
     if(view==='body')assert.equal(await today.locator('[data-kind=medication]').count(),2)
     else assert.equal(await today.locator('.next').count(),1)
     await shot(['today',view,width,lang,theme].join('-'))
    }
   }
  }
  console.log('PASS: today schedule in both overviews, 16 layouts, same-time rules, keyboard source and collapse')
  await click('[data-test=today-calendar]')
  await page.waitForSelector('.calendar-page.day')
  assert.equal(await page.inputValue('[data-test=cal-source]'),'reminder')
  await click('[data-test=cal-clear]')
  await page.waitForSelector('.cal-event[data-scheduled=follow]')
  assert.equal(await page.locator('.cal-event[data-kind=plan]').count(),1)
  assert.equal(await page.locator('.cal-event[data-scheduled=medication]').count(),2)
  assert.equal(await page.locator('.cal-event[data-kind=daily]:not(.planned)').count(),1)
  await page.emulateMedia({reducedMotion:'reduce'})
  for(const lang of ['zh','en'])for(const theme of ['light','dark']){
   await page.setViewportSize({width:1440,height:900})
   await settings()
   await settingsUi.appearance(page,lang,theme, 'notifications')
   await page.waitForSelector('html[lang^='+lang+'][theme-mode='+theme+']')
   await close()
   await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
   for(const [width,height] of [[853,480],[1440,900]]){
    await page.setViewportSize({width,height})
    for(const view of ['day','week','month']){
     await click('[data-test=cal-'+view+']')
     await page.waitForSelector('.calendar-page.'+view)
     assert(await page.evaluate(()=>Array.from(document.querySelectorAll('main,.calendar-page,.cal-event,.board,.grid button')).every(e=>e.scrollWidth<=e.clientWidth+1)))
     assert(await page.evaluate(()=>Array.from(document.querySelectorAll('.cal-event[data-scheduled] time')).every(e=>e.getClientRects().length===1)))
    }
    await shot(['calendar-agenda',width,lang,theme].join('-'))
   }
  }
  await click('[data-test=cal-day]')
  await page.selectOption('[data-test=cal-source]','reminder')
  assert.equal(await page.locator('.cal-event:not([data-scheduled])').count(),0)
  await page.selectOption('[data-test=cal-kind]','medication')
  await click('[data-test=cal-next]')
  await page.locator('.cal-event').filter({hasText:'Synthetic B'}).click()
  await page.waitForSelector('.rule.located')
  assert.match(await page.locator('.rule.located').innerText(),/Synthetic B/)
  await close()
  await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
  await page.selectOption('[data-test=cal-kind]','routine')
  const bedRow=page.locator('.cal-event[data-scheduled=bed]').first()
  const bedKey=await bedRow.getAttribute('data-reminder-key')
  await bedRow.click()
  await page.waitForSelector('[data-test=routine-located]')
  await click('[data-test=routine-edit]')
  await page.locator('.t-dialog:visible input[type=number]').first().fill('31')
  await click('[data-test=routine-save]')
  await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
  await click('.routine-page button.outline')
  await page.waitForSelector('.cal-event[data-scheduled=bed]')
  await page.waitForFunction(key=>document.activeElement?.getAttribute('data-reminder-key')===key,bedKey)
  assert.equal(await page.inputValue('[data-test=cal-source]'),'reminder')
  await page.selectOption('[data-test=cal-kind]','plans')
  await click('[data-test=cal-prev]')
  await click('.cal-event[data-scheduled=follow]')
  await page.waitForSelector('[data-test=plan-postpone]')
  assert.match(await page.locator('.t-drawer:visible').innerText(),/Synthetic follow/)
  assert.deepEqual(errors,[])
  console.log('PASS: calendar planned and recorded groups, joined follow-up, tomorrow dose, bedtime link, filters and 24 layouts')
  return
 }
 await close()
 await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
 await clickChrome('workspace-lock')
 await page.waitForSelector('[data-test=locked]')
 await waitForLockedAlert(lockedAlert)
 assert.equal(await lockedAlert(),true)
 assert.equal((await pending()).length,0)
 await page.evaluate(()=>window.dispatchEvent(new Event('hd-alert-open')))
 await page.waitForSelector('[data-test=locked-password] input')
 assert.doesNotMatch(await page.locator('body').innerText(),/Synthetic/)
 await fill('[data-test=locked-password] input',pass)
 await click('[data-test=resume-locked]')
 await page.waitForFunction(()=>document.querySelector('[data-test=pending-alerts]')?.textContent.includes('Synthetic edited'))
 assert.match(await page.locator('[data-test=pending-alerts]').innerText(),/Synthetic B/)
 const batch=await pending()
 assert.equal(batch.length,3)
 assert.equal(batch.filter(p=>p.kind==='medication').length,2)
 assert.equal(new Set(batch.map(p=>p.key)).size,3)
 const defer=async(kind,n)=>{
  const row=page.locator('.alert-entry').filter({has:page.locator('[data-test=pending-alert][data-kind='+kind+']')}).first()
  await row.locator('[data-test=snooze-open]').click()
  await row.locator('[data-test=snooze-'+n+']').click()
  await page.waitForSelector('[data-test=snoozed-alert][data-kind='+kind+']')
 }
 if(mode==='center'){
  await click('[data-test=period-agendaTomorrow]')
  await click('[data-test=filter-medication]')
  await page.evaluate(()=>window.dispatchEvent(new Event('hd-alert-open')))
  await page.waitForSelector('[data-test=period-agendaInbox][aria-pressed=true]')
  assert.equal(await page.getAttribute('[data-test=filter-allAlerts]','aria-pressed'),'true')
  const trigger=page.locator('[data-test=snooze-open]').first()
  await trigger.press('Enter')
  await page.waitForSelector('.snooze-options')
  await trigger.press('Escape')
  await page.waitForSelector('.snooze-options',{state:'hidden'})
  assert.equal(await trigger.evaluate(el=>el===document.activeElement),true)
  await trigger.press('Enter')
  await page.locator('.snooze-options button:enabled').first().press('Escape')
  await page.waitForSelector('.snooze-options',{state:'hidden'})
  assert.equal(await trigger.evaluate(el=>el===document.activeElement),true)
  await defer('follow',30)
  await click('[data-test=period-today]')
  await page.waitForSelector('[data-test=agenda-row][data-kind=follow]')
  assert.equal(await page.locator('[data-test=agenda-row]').count(),1)
  await click('[data-test=period-agendaTomorrow]')
  assert.equal(await page.locator('[data-test=agenda-row]').count(),2)
  await page.locator('[data-test=agenda-row]').filter({hasText:'Synthetic B'}).click()
  await page.waitForSelector('.rule.located [data-test=next-reminder]')
  assert.match(await page.locator('.rule.located').innerText(),/Synthetic B/)
  await close()
  await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
  await click('[data-test=period-agendaWeek]')
  assert.equal(await page.locator('[data-test=agenda-day]').count(),7)
  assert.equal(await page.locator('[data-test=agenda-row]').count(),13)
  await click('[data-test=filter-follow]')
  assert.equal(await page.locator('[data-test=agenda-row]').count(),1)
  await click('[data-test=filter-allAlerts]')
  await click('[data-test=period-agendaInbox]')
  await click('[data-test=alert-source][data-kind=follow]')
  await page.waitForSelector('[data-test=plan-postpone]')
  await page.waitForSelector('[data-test=next-reminder][data-kind=follow]')
  assert.match(await page.locator('.t-drawer:visible').innerText(),/Synthetic follow/)
  await shot('links-follow')
  await page.keyboard.press('Escape')
  await page.waitForSelector('[data-test=plan-postpone]',{state:'hidden'})
  await page.waitForFunction(()=>document.activeElement?.matches('[data-test=alert-source][data-kind=follow]'))
  assert.equal((await pending()).filter(p=>p.until).length,1)
  for(const name of ['Synthetic edited','Synthetic B']){
   await page.locator('[data-test=alert-source][data-kind=medication]').filter({hasText:name}).click()
   const rule=page.locator('[data-test=dose-rule].located')
   await rule.waitFor()
   assert((await rule.innerText()).includes(name))
   await delay(500)
   assert(await rule.evaluate(e=>{const r=e.getBoundingClientRect(),d=e.closest('.sc-scroll,.t-dialog__body').getBoundingClientRect();return r.top>=d.top-1&&r.bottom<=d.bottom+1}))
   await shot('links-dose')
   await close()
   await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
  }
  assert.equal((await pending()).length,3)
  console.log('PASS: snoozed follow-up and both same-time dose rules open without acknowledgement')
  await click('[data-test=filter-medication]')
  await page.check('[data-test=select-visible]')
  assert.equal(await page.locator('[data-test=select-alert]:checked').count(),2)
  await click('[data-test=filter-routine]')
  assert.equal(await page.locator('[data-test=pending-alert]').count(),0)
  await click('[data-test=filter-allAlerts]')
  assert.equal(await page.locator('[data-test=select-alert]:checked').count(),0)
  await click('[data-test=center-settings]')
  await page.check('[data-test=alert-private]')
  await saved()
  assert(await page.isDisabled('[data-test=alert-preview]'))
  await close()
  await clickChrome('workspace-lock')
  await page.waitForSelector('[data-test=locked]')
  await delay(2300)
  assert.equal(await lockedAlert(),false)
  assert.deepEqual(await pending(),[])
  assert.equal(await page.locator('[data-test=locked] [role=status]').count(),0)
  await fill('[data-test=locked-password] input',pass)
  await click('[data-test=resume-locked]')
  await page.waitForSelector('[data-test=snoozed-alert]')
  await page.emulateMedia({reducedMotion:'reduce'})
  for(const lang of ['zh','en'])for(const theme of ['light','dark']){
   await page.setViewportSize({width:1440,height:900})
   await settings()
   await page.waitForSelector('[data-test=alert-private]:checked')
   await settingsUi.appearance(page,lang,theme, 'notifications')
   await page.waitForSelector('html[lang^='+lang+'][theme-mode='+theme+']')
   await close()
   await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
   for(const [width,height] of [[853,480],[1440,900]]){
    await page.setViewportSize({width,height})
    await click('[data-test=period-agendaWeek]')
    await page.waitForSelector('[data-test=agenda-row]')
    await shot(['agenda',width,lang,theme].join('-'))
    assert(await page.evaluate(()=>Array.from(document.querySelectorAll('.scheduled,.alert-inbox')).every(e=>e.scrollWidth<=e.clientWidth+1)))
    await click('[data-test=period-agendaInbox]')
    assert(await page.evaluate(()=>Array.from(document.querySelectorAll('main,header,.alert-inbox,.alert-entry')).every(e=>e.scrollWidth<=e.clientWidth+1)))
   }
  }
  await click('[data-test=center-toggle]')
  await page.waitForSelector('[data-test=pending-alerts]',{state:'hidden'})
  await click('[data-test=center-toggle]')
  await click('[data-test=filter-medication]')
  await page.check('[data-test=select-visible]')
  await click('[data-test=batch-ack]')
  await page.waitForSelector('[data-test=pending-alert]',{state:'hidden'})
  await click('[data-test=filter-allAlerts]')
  await page.waitForSelector('[data-test=snoozed-alert][data-kind=follow]')
  assert.equal(await page.locator('[data-test=pending-alert]').count(),0)
  await click('[data-test=snoozed-alert]')
  await page.waitForSelector('[data-test=snoozed-alert]',{state:'detached'})
  await click('[data-test=period-agendaWeek]')
  await page.waitForFunction(()=>document.querySelectorAll('[data-test=agenda-row]').length===12)
  await page.evaluate(()=>new Promise(resolve=>{
   window.addEventListener('hd-agenda-refresh',()=>resolve(true),{once:true})
   window.dispatchEvent(new Event('hd-clock-changed'))
  }))
  await settings()
  await page.uncheck('[data-test=alert-medication]')
  await saved()
  await close()
  await page.waitForSelector('[data-test=agenda-row]',{state:'hidden'})
  console.log('PASS: agenda ranges, locked access, clock refresh, future source and cancellation')
  assert.deepEqual(errors,[])
  console.log('PASS: grouped inbox, scoped selection, privacy after lock, persisted settings, eight layouts and batch preserves snoozed follow-up')
  return
 }
 if(mode==='snooze'){
  await defer('medication',1)
  const rows=await pending()
  assert.equal(rows.filter(p=>p.until).length,1)
  assert.equal(rows.filter(p=>!p.until).length,2)
  assert.equal(rows.find(p=>p.until).kind,'medication')
  await page.waitForSelector('[data-test=snoozed-alert]',{state:'hidden',timeout:72000})
  assert.deepEqual((await pending()).sort((a,b)=>a.key.localeCompare(b.key)),[...batch].sort((a,b)=>a.key.localeCompare(b.key)))
  console.log('PASS: one snoozed medication returned to the same mixed batch after one minute')
 }
 await click('[data-test=pending-alert][data-kind=medication]')
 await page.waitForFunction(()=>document.querySelectorAll('.alert-entry').length===2)
 assert.equal((await pending()).length,2)
 if(mode==='snooze'){
  await defer('medication',5)
  await click('[data-test=snooze-open]')
 }
 await page.emulateMedia({reducedMotion:'reduce'})
 for(const lang of ['zh','en'])for(const theme of ['light','dark']){
  await page.setViewportSize({width:1440,height:900})
  await settings()
  await settingsUi.appearance(page,lang,theme, 'notifications')
  await page.waitForSelector('html[lang^='+lang+'][theme-mode='+theme+']')
  for(const [width,height] of [[853,480],[1440,900]]){
   await page.setViewportSize({width,height})
   await page.locator('[data-test=dose-add]').scrollIntoViewIfNeeded()
   if(mode==='dose')await shot(['dose',width,lang,theme].join('-'))
   assert(await page.evaluate(()=>{const e=document.querySelector('[data-test=sc-content]');return !!e&&e.scrollWidth<=e.clientWidth+1}))
  }
  await close()
  await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
  // The workbench is inert while SettingsCenter is open; verify the inbox only when actually visible.
  for(const [width,height] of [[853,480],[1440,900]]){
   await page.setViewportSize({width,height})
   await page.locator('.alert-inbox').waitFor()
   assert(await page.evaluate(()=>Array.from(document.querySelectorAll('.alert-inbox .ack')).every(e=>e.scrollWidth<=e.clientWidth+1&&e.offsetHeight<36)))
  }
  if(mode==='snooze'){
   for(const [width,height] of [[853,480],[1440,900]]){
    await page.setViewportSize({width,height})
    await page.locator('.alert-inbox').scrollIntoViewIfNeeded()
    await page.waitForSelector('[data-test=snooze-60]')
    assert(await page.evaluate(()=>Array.from(document.querySelectorAll('.alert-inbox,.alert-entry,.snooze-options')).every(e=>e.scrollWidth<=e.clientWidth+1)))
    await shot(['snooze',width,lang,theme].join('-'))
   }
  }
 }
 if(mode==='snooze'){
  await click('[data-test=snooze-30]')
  await page.waitForSelector('[data-test=snoozed-alert][data-kind=follow]')
  assert.equal((await pending()).filter(p=>p.until).length,2)
 }
 await settings()
 await page.uncheck('[data-test=alert-medication]')
 await saved()
 assert.deepEqual((await pending()).map(p=>p.kind),['follow'])
 await page.uncheck('[data-test=alert-enabled]')
 await saved()
 assert.deepEqual(await pending(),[])
 await close()
 await click('[data-test=medLog]')
 await page.waitForSelector('[data-test=med-new]')
 assert.equal(await page.locator('[data-test=item-medication]').count(),0)
 assert.deepEqual(errors,[])
 console.log('PASS: manual dose rules, mixed batch, private unlock, acknowledgement, category cancellation, eight layouts and no dose creation')
}
async function reminderFlow(){
 await launch()
 await signIn(true)
 await chooseMember()
 const pending=()=>page.locator('.alert-entry').evaluateAll(rows=>rows.map(row=>{
  const source=row.querySelector('[data-test=alert-source]')
  return {key:source.id,kind:source.dataset.kind,until:!!row.querySelector('[data-test=snoozed-alert]')}
 }))
 const lockedAlert=()=>page.evaluate(()=>window.__TAURI_INTERNALS__.invoke('locked_alert_status'))
 const nextClock=()=>page.evaluate(()=>{const d=new Date(Date.now()+60000);return String(d.getHours()).padStart(2,'0')+':'+String(d.getMinutes()).padStart(2,'0')})
 const waitPending=async()=>{for(let i=0;i<400;i++){const p=await pending();if(p.length)return p;await delay(300)}throw Error('reminder did not fire')}
 const setClock=async clock=>{
  await settingsUi.openSettings(page,'notifications')
  await page.waitForSelector('[data-test=alert-settings]')
  await page.locator('[data-test=alert-clock]').fill(clock)
  await page.locator('[data-test=alert-clock]').dispatchEvent('change')
  await delay(500)
  await settingsUi.closeSettings(page)
  await page.waitForSelector('[data-test=alert-settings]',{state:'hidden'})
 }
 await settingsUi.openSettings(page,'notifications')
 await page.waitForSelector('[data-test=alert-settings]')
 assert.equal(await page.locator('[data-test=alert-enabled]').isChecked(),false)
 assert.equal(await page.locator('[data-test=alert-follow]').isChecked(),false)
 assert.equal(await page.locator('[data-test=alert-clock]').inputValue(),'09:00')
 await shot('reminder-settings-1440-zh-light')
 let clock=await nextClock()
 await page.locator('[data-test=alert-clock]').fill(clock)
 await page.locator('[data-test=alert-clock]').dispatchEvent('change');await delay(500)
 await page.locator('[data-test=alert-enabled]').check();await delay(500)
 await page.locator('[data-test=alert-follow]').check();await delay(500)
 assert.equal(await page.locator('[data-test=alert-enabled]').isChecked(),true)
 assert.equal(await page.locator('[data-test=alert-follow]').isChecked(),true)
 await settingsUi.closeSettings(page)
 await page.waitForSelector('[data-test=alert-settings]',{state:'hidden'})
 await page.waitForSelector('[data-test=new-plan]')
 await click('[data-test=new-plan]')
 await fill('[data-test=plan-reason] input','Synthetic reminder A')
 await click('[data-test=plan-save]')
 await page.waitForSelector('.follow',{state:'hidden'})
 await page.waitForSelector('[data-test=reminder]')
 const rows=await waitPending()
 assert.equal(rows.length,1);assert.equal(rows[0].kind,'follow')
 await page.waitForSelector('[data-test=pending-alert]')
 assert.equal(await page.locator('[data-test=pending-alert]').count(),1)
 await shot('reminder-pending-1440-zh-light')
 await click('[data-test=pending-alert]');await delay(500)
 assert.deepEqual(await pending(),[])
 clock=await nextClock();await setClock(clock)
 await click('[data-test=new-plan]')
 await fill('[data-test=plan-reason] input','Synthetic reminder B')
 await click('[data-test=plan-save]')
 await page.waitForSelector('.follow',{state:'hidden'})
 assert.deepEqual(await pending(),[])
 await clickChrome('workspace-lock')
 await page.waitForSelector('[data-test=locked]')
 await waitForLockedAlert(lockedAlert)
 assert.equal(await lockedAlert(),true)
 await page.waitForFunction(()=>document.querySelector('[data-test=locked]')?.textContent?.includes('有提醒待查看'))
 assert.match(await page.locator('[data-test=locked]').innerText(),/有提醒待查看/)
 assert.doesNotMatch(await page.locator('[data-test=locked]').innerText(),/Synthetic reminder B/)
 await shot('reminder-locked-1440-zh-light')
 await page.evaluate(()=>window.dispatchEvent(new Event('hd-alert-open')))
 const password=page.locator('[data-test=locked-password] input')
 await page.waitForFunction(()=>document.activeElement?.matches('[data-test=locked-password] input'))
 assert.equal(await page.locator('[data-test=locked]').count(),1)
 assert.equal(await page.locator('[data-test=pending-alert]').count(),0)
 await password.fill('Wrong-demo-password!')
 await click('[data-test=resume-locked]')
 await page.waitForSelector('[data-test=locked] [role=alert]')
 assert.equal(await page.locator('[data-test=pending-alert]').count(),0)
 assert.equal(await lockedAlert(),true)
 await password.fill(pass)
 await click('[data-test=resume-locked]')
 await page.waitForSelector('[data-test=pending-alert]')
 assert.equal((await pending()).length,1)
 await click('[data-test=pending-alert]');await delay(500)
 assert.deepEqual(await pending(),[])
 assert.deepEqual(errors,[])
 console.log('PASS: reminder settings default off, one follow reminder per due date, neutral locked screen, click focuses password, wrong password is rejected, correct password restores pending reminder, acknowledgement is view-only')
 await stop()
}

async function reducedMotionFlow(){
 await launch()
 await page.emulateMedia({reducedMotion:'reduce'})
 await signIn(true)
 await chooseMember()
 assert(await page.evaluate(()=>matchMedia('(prefers-reduced-motion: reduce)').matches))
 const assertStill=async(label,selector)=>{
  const state=await page.locator(selector).first().evaluate(el=>{
   const s=getComputedStyle(el)
   return {animation:s.animationName,transition:s.transitionDuration,active:el.getAnimations({subtree:true}).filter(a=>a.playState==='running').length}
  })
  assert.equal(state.animation,'none',label+' CSS animation')
  assert(state.transition.split(',').every(t=>parseFloat(t)===0),label+' CSS transition')
  assert.equal(state.active,0,label+' running animations')
 }
 const metric=page.locator('.metric').nth(1)
 await metric.press('Enter')
 assert.equal(await metric.getAttribute('aria-pressed'),'true')
 await assertStill('metric switch','main')
 await page.locator('.metric').first().press('Enter')
 await page.locator('[data-test=quick]').press('Enter')
 await page.waitForSelector('.t-drawer:visible')
 await assertStill('quick drawer','.t-drawer:visible')
 await fill('.t-drawer input.t-input__inner:not([readonly])','121','77')
 await fill('.t-drawer textarea','Synthetic reduced motion entry')
 await page.locator('[data-test=save]').press('Enter')
 await page.waitForSelector('#notice[role=status]')
 await assertStill('save feedback','#notice')
 await page.waitForSelector('.t-drawer textarea',{state:'hidden'})
 assert.match(await page.locator('.event').first().innerText(),/121.*77/)
 await click('[data-test=reports]')
 await page.locator('input[type=file]').setInputFiles(path.resolve(__dirname,'../p0/fixtures/sample.pdf'))
 await click('[data-test=owner]')
 await click('[data-test=import]')
 await page.waitForSelector('.review-row')
 await page.setViewportSize({width:853,height:480})
 await page.waitForSelector('[data-test=check-tab]:visible')
 await page.locator('[data-test=check-tab]').press('Enter')
 await page.waitForFunction(()=>document.activeElement===document.querySelector('.review-row.chosen:enabled')).catch(async e=>{console.error('initial chosen focus',await page.evaluate(()=>({active:document.activeElement?.className,chosen:document.querySelector('.review-row.chosen')?.outerHTML.slice(0,180)})));throw e})
 await page.locator('.review-row.chosen:enabled').press('Enter')
 await page.waitForSelector('.paper .anchor')
 await page.waitForFunction(()=>document.activeElement===document.querySelector('.pdf-source')).catch(async e=>{console.error('source focus',await page.evaluate(()=>document.activeElement?.className));throw e})
 await assertStill('PDF source highlight','.paper .anchor')
 assert.equal(await page.locator('.paper .anchor').evaluate(el=>getComputedStyle(el).outlineStyle),'solid')
 await page.emulateMedia({reducedMotion:'no-preference'})
 assert.match(await page.locator('.paper .anchor').evaluate(el=>getComputedStyle(el).animationName),/focus-box/)
 await page.emulateMedia({reducedMotion:'reduce'})
 await page.locator('[data-test=check-tab]').press('Enter')
 await page.waitForFunction(()=>document.activeElement===document.querySelector('.review-row.chosen')).catch(async e=>{console.error('return chosen focus',await page.evaluate(()=>document.activeElement?.className));throw e})
 assert.equal(await page.locator('[data-test=value-field] input').inputValue(),'5.2')
 await page.locator('[data-test=confirm]').press('Enter')
 await page.waitForSelector('.review-row.done')
 assert.deepEqual(errors,[])
 console.log('PASS: reduced motion preserves metric selection, status feedback, PDF anchor and keyboard confirmation')
}


async function uiPolishFlow(){
 await launch()
 await signIn(true)
 await chooseMember()
 await add()
 await click('[data-test=reports]')
 await page.locator('input[type=file]').setInputFiles(path.resolve(__dirname,'../p0/fixtures/sample.pdf'))
 await click('[data-test=owner]')
 await click('[data-test=import]')
 await page.waitForSelector('.review-row')
 await click('[data-test=confirm]')
 await page.waitForSelector('.review-row.done')
 await click('aside nav button:first-child')
 await page.waitForSelector('.lab-point')
 assert.equal(await page.locator('.feed.recent .pending-review.event').count(),0,'review shortcut must not be identified as a measurement row')
 await page.waitForSelector('.feed.recent .pending-review')
 assert(await page.evaluate(()=>Boolean(document.querySelector('.feed.recent').compareDocumentPosition(document.querySelector('.labs')) & Node.DOCUMENT_POSITION_FOLLOWING)),'recent and follow-up must precede lab trends')
 assert(await page.locator('#plot').evaluate(el=>el.offsetHeight<=160),'a one-point plot should use compact vertical space')
 for(const [lang,theme] of [['zh','light'],['en','dark']]){
  await page.setViewportSize({width:1440,height:900})
  await clickChrome('workspace-settings')
  await settingsUi.appearance(page,lang,theme)
  await settingsUi.closeSettings(page)
  await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
  await page.waitForSelector('html[lang^='+lang+'][theme-mode='+theme+']')
  await shot('polish-home-'+lang+'-'+theme)
  await click('.lab-point')
  await page.waitForSelector('.paper .anchor')
  await page.setViewportSize({width:839,height:443})
  await page.waitForSelector('.pdf-tabs:visible')
  assert.equal(await page.locator('.pdf-tabs').evaluate(el=>getComputedStyle(el).position),'sticky')
  await page.evaluate(()=>window.scrollBy(0,500))
  assert(await page.locator('.pdf-tabs').evaluate(el=>el.getBoundingClientRect().top>=-1 && el.getBoundingClientRect().top<=4),'report tabs remain on screen while scrolling')
  await page.locator('[data-test=check-tab]').press('Enter')
  await page.waitForFunction(()=>document.activeElement===document.querySelector('.review-row.chosen'))
  await shot('polish-report-'+lang+'-'+theme)
  await page.locator('main > header .heading > button').first().press('Enter')
  await page.locator('[data-test=calendar-menu]').press('Enter')
  await page.waitForSelector('.grid .chosen')
  assert(await page.locator('.grid .chosen').evaluate(el=>el.offsetHeight>=40&&el.offsetHeight<=48),'short-view calendar cells stay compact but clickable')
  assert(await page.locator('[data-test=cal-source]').evaluate(el=>el.offsetHeight===36),'compact select control uses the 36px token')
  assert(await page.evaluate(()=>document.body.scrollWidth<=innerWidth && document.querySelector('main').scrollWidth<=document.querySelector('main').clientWidth+1),'short view has no horizontal overflow')
  await shot('polish-calendar-'+lang+'-'+theme)
  await click('[data-test=cal-overview]')
 }
 assert.deepEqual(errors,[])
 console.log('PASS: UI polish homepage order, compact real point, sticky report tabs, keyboard focus, calendar and controls across two themes')
}


async function keyboardMarkFlow(){
 await launch()
 await signIn(true)
 await chooseMember()
 await click('[data-test=reports]')
 await page.locator('input[type=file]').setInputFiles(path.resolve(__dirname,'../p0/fixtures/sample.pdf'))
 await click('[data-test=owner]')
 await click('[data-test=import]')
 await page.waitForSelector('.review-row')
 await page.setViewportSize({width:839,height:443})
 await page.locator('.pdf-tabs button:first-child').press('Enter')
 await page.waitForSelector('.paper canvas')
 const count=await page.locator('.review-row.done').count()
 const mark=page.locator('.toolbar button[aria-pressed]')
 const paper=page.locator('.paper')
 const same=()=>paper.evaluate(el=>document.activeElement===el)
 await mark.press('Enter')
 assert(await same(),'keyboard marking moves focus into the PDF')
 await page.keyboard.press('Enter')
 await page.keyboard.press('ArrowRight')
 await page.keyboard.press('Escape')
 assert.equal(await mark.getAttribute('aria-pressed'),'false')
 assert(await mark.evaluate(el=>el===document.activeElement),'cancel restores toolbar focus')
 assert.equal(await page.locator('.review-row.done').count(),count,'cancel did not save')
 await page.locator('.toolbar select').selectOption('150')
 await mark.press('Enter')
 assert(await same())
 for(let i=0;i<4;i++)await page.keyboard.press('Shift+ArrowLeft')
 for(let i=0;i<2;i++)await page.keyboard.press('Shift+ArrowUp')
 await page.keyboard.press('Enter')
 await page.keyboard.press('Enter')
 assert(await same(),'a box with no area cannot create a draft')
 for(let i=0;i<4;i++)await page.keyboard.press('ArrowRight')
 for(let i=0;i<3;i++)await page.keyboard.press('ArrowDown')
 await page.waitForSelector('.keyboard-box')
 await page.keyboard.press('Enter')
 const field=page.locator('[data-test=metric-field] input')
 await field.waitFor()
 assert(await field.evaluate(el=>el===document.activeElement),'selected box focuses the new draft')
 assert.equal(await page.locator('.review-row.done').count(),count,'selection is not an auto-save')
 await field.fill('Synthetic keyboard marker')
 await fill('[data-test=value-field] input','42.10')
 await fill('[data-test=unit-field] input','mmol/L')
 await click('.pdf-form .t-date-picker input')
 const today=new Date().getDate()
 await page.locator('.t-date-picker__cell:not(.t-date-picker__cell--additional)').filter({hasText:new RegExp('^'+today+'$')}).first().click()
 await page.locator('[data-test=confirm]').press('Enter')
 await page.getByText('Synthetic keyboard marker',{exact:true}).first().waitFor()
 await page.locator('main > header .heading > button').first().press('Enter')
 await page.locator('[data-test=calendar-menu]').press('Enter')
 await page.waitForSelector('.cal-event[data-kind=lab]')
 await page.locator('.cal-event[data-kind=lab]').filter({hasText:'Synthetic keyboard marker'}).press('Enter')
 const anchor=page.locator('.paper .anchor')
 await anchor.waitFor()
 const box=await anchor.evaluate(el=>[el.style.left,el.style.top,el.style.width,el.style.height])
 assert.deepEqual(box,['30.8%','40.4%','6.4%','4.8%'],'normalized source box is preserved when reopened at a different zoom')
 assert.deepEqual(errors,[])
 console.log('PASS: keyboard selection, escape, zero-area guard, 150% PDF zoom, explicit save and source round trip')
}

async function ocrCoverageFlow(){
 const fixture=process.env.HD_OCR_MATRIX
 assert(fixture,'HD_OCR_MATRIX must point to the synthetic ten-page raster PDF')
 await launch()
 await signIn(true)
 await chooseMember()
 await click('[data-test=reports]')
 await page.locator('input[type=file]').setInputFiles(fixture)
 await click('[data-test=owner]')
 const started=Date.now()
 await click('[data-test=import]')
 await page.waitForSelector('.pdf-title',{timeout:120000})
 if(process.env.HEALTHDESK_D4==='1')await require('./report-d4.cjs').score(page,fixture,Date.now()-started)
 const alerts=page.locator('[data-test=ocr-page-issue]')
 assert.deepEqual(await alerts.evaluateAll(els=>els.map(el=>[el.dataset.page,el.dataset.status])),[['9','noCandidates']])
 const recovered=page.locator('.review-row').filter({hasText:'2026-11-05'}).filter({hasText:'5.20 mmol/L'})
 await recovered.click()
 await page.waitForSelector('.paper .anchor')
 assert.match(await page.locator('.toolbar').innerText(),/5 \/ 10/)
 assert.equal(await page.locator('[data-test=value-field] input').inputValue(),'5.20')
 await page.setViewportSize({width:853,height:480})
 await page.locator('[data-test=ocr-page-issue]:enabled').first().press('Enter')
 await page.waitForSelector('.paper canvas:visible')
 assert.match(await page.locator('.toolbar').innerText(),/9 \/ 10/)
 await page.locator('.toolbar .outline').press('Enter')
 await page.waitForSelector('.paper.marking')
 await page.keyboard.press('Escape')
 await page.setViewportSize({width:1440,height:900})
 await click('aside nav button:first-child')
 assert.equal(await page.locator('.lab-point').count(),0)
 await stop()
 await launch()
 await signIn()
 await chooseMember()
 await click('[data-test=reports]')
 await click('.report-file')
 await page.locator('[data-test=ocr-page-issue][data-page="9"]').click()
 await page.waitForSelector('.paper canvas:visible')
 assert.match(await page.locator('.toolbar').innerText(),/9 \/ 10/)
 assert.deepEqual(errors,[])
 console.log('PASS: OCR recovers page 5 with original anchor; page 9 warns, supports manual marking and survives restart')
}

async function ocrUnitFlow(){
 const fixture=process.env.HD_OCR_UNIT_FIXTURE
 assert(fixture,'HD_OCR_UNIT_FIXTURE must point to the synthetic unit test PDF')
 await launch()
 await signIn(true)
 await chooseMember()
 await click('[data-test=reports]')
 await page.locator('input[type=file]').setInputFiles(fixture)
 await click('[data-test=owner]')
 await click('[data-test=import]')
 await page.waitForSelector('.pdf-title',{timeout:120000})
 const mismatch=page.locator('.review-row').filter({hasText:'糖化血红蛋白'})
 const badge=mismatch.locator('.ocr-tag')
 await badge.waitFor()
 assert.equal(await badge.getAttribute('data-unit-issue'),'mismatch')
 assert.match(await mismatch.innerText(),/44 mmol\/L/)
 for(const name of ['血红蛋白','总胆固醇','自定义项目']){
  const row=page.locator('.review-row').filter({hasText:name}).filter({hasNotText:name==='血红蛋白'?'糖化':'__unused__'})
  assert.equal(await row.locator('.ocr-tag').getAttribute('data-unit-issue'),null,name)
 }
 await page.setViewportSize({width:853,height:480})
 await mismatch.click()
 await page.waitForSelector('.paper .anchor')
 await page.locator('[data-test=check-tab]').press('Enter')
 const unit=page.locator('[data-test=unit-field] input'),value=page.locator('[data-test=value-field] input')
 assert.equal(await value.inputValue(),'44')
 assert.equal(await unit.inputValue(),'mmol/L')
 await page.locator('[data-test=ocr-unit-source]').press('Enter')
 await page.waitForSelector('.paper .anchor')
 assert.match(await page.locator('.toolbar').innerText(),/1 \/ 1/)
 await page.locator('[data-test=check-tab]').press('Enter')
 await unit.fill('mmol/mol')
 assert.equal(await value.inputValue(),'44','editing unit must not convert value')
 await page.locator('[data-test=ocr-unit-source]').waitFor({state:'detached'})
 await page.setViewportSize({width:1440,height:900})
 await click('aside nav button:first-child')
 assert.equal(await page.locator('.lab-point').count(),0)
 await click('[data-test=reports]')
 await click('.report-file')
 await mismatch.click()
 assert.equal(await unit.inputValue(),'mmol/L','unconfirmed edits must not overwrite original candidate')
 assert.deepEqual(errors,[])
 console.log('PASS: recognized incompatible unit flagged, allowed controls unchanged, source focus and no implicit edits')
}


async function reviewPolishFlow(){
 const fixture=process.env.HD_OCR_UNIT_FIXTURE
 assert(fixture,'HD_OCR_UNIT_FIXTURE must point to the synthetic unit test PDF')
 await launch()
 const probe=process.env.HD_REVIEW_DPI
 if(probe){

  const box=JSON.parse(require('node:child_process').execFileSync('pwsh.exe',['-NoProfile','-File',probe,'-TargetPid',String(processHandle.pid)],{encoding:'utf8',windowsHide:true}))
  assert.equal(box.dpi,144)
  assert.deepEqual(box.outer,[1280,720])
  console.log('NATIVE',JSON.stringify(box))
  await page.waitForFunction(()=>innerWidth<=960&&innerHeight<=520)
 }else await page.setViewportSize({width:853,height:480})
 await signIn(true)
 await chooseMember()
 if(!probe)await page.setViewportSize({width:853,height:480})
 await click('.labs button.link')
 await page.locator('input[type=file]').setInputFiles(fixture)
 await click('[data-test=owner]')
 await click('[data-test=import]')
 await page.waitForSelector('.pdf-title',{timeout:120000})
 const rows=page.locator('.review-row')
 const chosen=rows.filter({hasText:'糖化血红蛋白'})
 const next=rows.filter({hasText:'总胆固醇'})
 await chosen.waitFor()
 const anchor=page.locator('.paper .anchor')
 // The narrow report initially opens in Review, matching the normal keyboard entry point.
 await rows.filter({hasText:'糖化血红蛋白'}).locator('xpath=self::button[not(@disabled)]').press('Enter')
 await anchor.waitFor()
 let anchorBox=await anchor.evaluate(el=>[el.style.left,el.style.top,el.style.width,el.style.height])
 assert.match(await page.locator('.toolbar').innerText(),/1 \/ 1/)
 await page.locator('[data-test=check-tab]').press('Enter')
 await chosen.waitFor()
 assert.equal(await chosen.getAttribute('aria-pressed'),'true')
 const value=page.locator('[data-test=value-field] input')
 assert.equal(await value.inputValue(),'44')
 await page.locator('[data-test=ocr-unit-source]').press('Enter')
 await anchor.waitFor()
 await page.locator('[data-test=check-tab]').press('Enter')
 await page.locator('[data-test=unit-field] input').fill('mmol/mol')
 const review=page.locator('.pdf-review')

 await page.locator('[data-test=confirm]').press('Enter')
 await next.waitFor()
 await page.waitForFunction(()=>document.activeElement?.matches('.review-row[data-state=labPending]')&&document.activeElement.textContent.includes('总胆固醇'))
 assert.equal(await chosen.getAttribute('data-state'),'labDone')
 assert.equal(await chosen.getAttribute('aria-pressed'),'true','focus moves, but the next result must not open or be confirmed')
 assert.equal(await value.inputValue(),'44')
 assert.equal(await review.locator('.review-row.done').count(),1)

 for(const lang of ['zh','en'])for(const theme of ['light','dark']){
  // At narrow size, preferences are behind the titlebar menu.
  await clickChrome('workspace-settings')
  await settingsUi.appearance(page,lang,theme)
  await settingsUi.closeSettings(page)
  await page.waitForSelector('html[lang^='+lang+'][theme-mode='+theme+']')
  await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
  assert.equal(await chosen.getAttribute('aria-pressed'),'true')
  assert.equal(await value.inputValue(),'44')
  assert(await review.evaluate(el=>el.scrollWidth<=el.clientWidth+1))
  if(process.env.HD_REVIEW_SHOTS){
   await review.locator('[data-test=review-progress]').scrollIntoViewIfNeeded()
   await page.screenshot({path:path.join(process.env.HD_REVIEW_SHOTS,'review-'+lang+'-'+theme+'.png')})
  }
 }
 await page.locator('.pdf-tabs button').first().press('Enter')
 await anchor.waitFor()
 assert.deepEqual(await anchor.evaluate(el=>[el.style.left,el.style.top,el.style.width,el.style.height]),anchorBox)
 await page.setViewportSize({width:1440,height:900})
 await next.click()
 assert.equal(await value.inputValue(),'197')
 await page.locator('[data-test=confirm]').press('Enter')
 await page.waitForFunction(()=>document.activeElement?.matches('.review-row[data-state=labPending]')&&document.activeElement.textContent.includes('自定义项目'))
 assert.equal(await review.locator('.review-row.done').count(),2)
 assert.deepEqual(errors,[])
 console.log('PASS: distinct review states, explicit focus-only advance, original anchor, 4 language/theme checks and no overflow')
}


function syntheticEncounterPdf(){
 const body='BT /F1 16 Tf 50 700 Td (Synthetic visit report for association testing) Tj ET'
 const objects=['<< /Type /Catalog /Pages 2 0 R >>','<< /Type /Pages /Count 1 /Kids [3 0 R] >>','<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>','<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>','<< /Length '+body.length+' >>\nstream\n'+body+'\nendstream']
 let pdf='%PDF-1.4\n',xref='xref\n0 6\n0000000000 65535 f \n'
 for(const [i,obj] of objects.entries()){
  xref+=String(pdf.length).padStart(10,'0')+' 00000 n \n'
  pdf+=(i+1)+' 0 obj\n'+obj+'\nendobj\n'
 }
 return Buffer.from(pdf+xref+'trailer\n<< /Root 1 0 R /Size 6 >>\nstartxref\n'+pdf.length+'\n%%EOF\n')
}
async function medicationFlow(){
 await launch()
 await signIn(true)
 await chooseMember()
 await click('[data-test=episode]')
 await click('[data-test=ep-new]')
 await fill('[data-test=ep-name]','Sample episode')
 await click('[data-test=ep-save]')
 await click('[data-test=ep-add]')
 await fill('[data-test=ep-name]','Sample symptom')
 await fill('[data-test=ep-time]','09:45')
 await click('[data-test=ep-save]')
 await page.waitForSelector('[data-test=ep-point]')
 await click('[data-test=encounter]')
 await click('[data-test=enc-new]')
 for(const [k,v] of Object.entries({hospital:'Sample clinic',department:'Clinic A',doctor:'Demo doctor',reason:'Synthetic visit',diagnosis:'Private diagnosis',advice:'Private instructions',revisit:'Synthetic follow-up'}))await fill('[data-test=enc-'+k+']',v)

 await click('[data-test=enc-save]')
 await page.waitForSelector('[data-test=enc-detail]')
 await click('[data-test=medLog]')
 await click('[data-test=med-new]')
 await fill('[data-test=med-name]','Sample A')
 await fill('[data-test=med-time]','00:00')
 await fill('[data-test=med-dose]','0.50 unit')
 await fill('[data-test=med-frequency]','Private frequency')
 await fill('[data-test=med-note]','Private note')
 for(const kind of ['encounter','episode','symptom'])await click('[data-test=med-link-'+kind+']')
 async function save(reason){
  if(reason)await fill('[data-test=med-change]',reason)
  await click('[data-test=med-save]')
  await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
 }
 await save()
 await page.waitForSelector('[data-test=med-detail]')
 await page.emulateMedia({reducedMotion:'reduce'})
 for(const [kind,selector] of [['encounter','[data-test=enc-detail]'],['episode','[data-test=ep-timeline]'],['symptom','.point.highlight']]){
  await click('[data-test=med-open-'+kind+']')
  await page.waitForSelector(selector)
  await click(selector+' [data-test=med-backlink]')
  await page.waitForSelector('[data-test=med-detail]')
 }
 await click('[data-test=med-react]')
 await fill('[data-test=med-name]','Synthetic observation')
 await fill('[data-test=med-time]','00:00')
 await save()
 await click('[data-test=med-open-medication]')
 await page.waitForSelector('[data-test=med-react]')
 for(const lang of ['zh','en'])for(const theme of ['light','dark']){
  await page.setViewportSize({width:1440,height:900})
  await clickChrome('workspace-settings')
  await settingsUi.appearance(page,lang,theme)
  await settingsUi.closeSettings(page)
  await page.waitForSelector('html[lang^='+lang+'][theme-mode='+theme+']')
  await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
  for(const [width,height] of [[853,480],[1440,900]]){
   await page.setViewportSize({width,height})
   await shot(['medication',width,lang,theme].join('-'))
   assert(await page.evaluate(()=>document.querySelector('main').scrollWidth<=document.querySelector('main').clientWidth+1))
  }
 }




 await click('[data-test=med-edit]')
 await fill('[data-test=med-dose]','0.500 unit')
 await save('Correction')
 await click('[data-test=med-void]')
 await save('Void')
 await click('[data-test=calendar]')
 await page.selectOption('[data-test=cal-kind]','reaction')
 await page.locator('.cal-event[data-kind=reaction]').focus()
 await page.keyboard.press('Enter')
 await page.waitForSelector('[data-test=med-open-medication]')
 assert(await page.locator('[data-test=med-open-medication]').isDisabled())
 await click('[data-test=med-archived]')
 await click('[data-test=med-restore]')
 await save('Restore')
 await click('[data-test=visit]')
 await page.waitForFunction(()=>!document.querySelector('.visit-page [role=status]'))
 const paper=page.locator('.visit-paper')
 assert.doesNotMatch(await paper.innerText(),/Sample A|Synthetic observation/)
 await click('[data-test=scope-reaction]')
 assert.match(await paper.innerText(),/Synthetic observation/)
 assert.doesNotMatch(await paper.innerText(),/Sample A|Private instructions/)
 await click('[data-test=scope-medication]')
 assert.match(await paper.innerText(),/0\.500 unit/)
 assert.doesNotMatch(await paper.innerText(),/Private frequency|Private note/)
 await click('[data-test=share-frequency]')
 assert.match(await paper.innerText(),/Private frequency/)
 assert.doesNotMatch(await paper.innerText(),/Private note/)
 await stop()
 await launch()
 await signIn()
 await chooseMember()
 await click('[data-test=medLog]')
 await click('[data-test=item-medication]')
 await page.waitForSelector('[data-test=med-open-encounter]')
 assert.match(await page.locator('[data-test=med-detail]').innerText(),/0\.500 unit/)
 await click('[data-test=med-backlink]')
 await page.waitForSelector('[data-test=med-open-medication]')
 assert.deepEqual(errors,[])
 console.log('PASS: actual medication, reactions, advice, episode and symptom links, 8 layouts, calendar, summary consent, revision, void, restore and restart')
}

async function encounterFlow(){
 await launch()
 await signIn(true)
 await chooseMember()
 await click('[data-test=new-plan]')
 await fill('[data-test=plan-reason] input','Synthetic follow-up')
 await click('[data-test=plan-save]')
 await page.waitForSelector('[data-test=reminder]')
 await click('[data-test=reports]')
 await page.locator('input[type=file]').setInputFiles({name:'clinic.pdf',mimeType:'application/pdf',buffer:syntheticEncounterPdf()})
 await click('[data-test=owner]')
 await click('[data-test=import]')
 await page.waitForSelector('.paper canvas')
 await click('[data-test=episode]')
 await click('[data-test=ep-new]')
 await fill('[data-test=ep-name]','Sample episode')
 await click('[data-test=ep-save]')
 await click('[data-test=ep-add]')
 await fill('[data-test=ep-name]','Sample symptom')
 await fill('[data-test=ep-time]','09:45')
 await click('[data-test=ep-save]')
 await page.waitForSelector('[data-test=ep-point]')
 await click('[data-test=encounter]')
 await click('[data-test=enc-new]')
 for(const [k,v] of Object.entries({hospital:'Sample clinic',department:'Clinic A',doctor:'Demo doctor',reason:'Synthetic visit',diagnosis:'Private diagnosis',advice:'Private instructions',revisit:'Synthetic follow-up'}))await fill('[data-test=enc-'+k+']',v)
 for(const kind of ['episode','symptom','report','plan'])await click('[data-test=enc-link-'+kind+']')
 await click('[data-test=enc-save]')
 await page.waitForSelector('[data-test=enc-detail]')
 for(const lang of ['zh','en'])for(const theme of ['light','dark']){
  await page.setViewportSize({width:1440,height:900})
  await clickChrome('workspace-settings')
  await settingsUi.appearance(page,lang,theme)
  await settingsUi.closeSettings(page)
  await page.waitForSelector('html[lang^='+lang+'][theme-mode='+theme+']')
  await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
  for(const [width,height] of [[853,480],[1440,900]]){
   await page.setViewportSize({width,height})
   await shot(['encounter',width,lang,theme].join('-'))
   assert(await page.evaluate(()=>document.querySelector('main').scrollWidth<=document.querySelector('main').clientWidth+1))
  }
 }



 await page.emulateMedia({reducedMotion:'reduce'})
 for(const [kind,selector] of [['episode','.headline'],['symptom','.point.highlight'],['report','.pdf-title'],['plan','.item-plan']]){
  await click('[data-test=enc-open-'+kind+']')
  await page.waitForSelector(selector)
  if(kind==='report')await page.waitForSelector('.paper canvas')
  if(kind==='plan')await page.waitForSelector('[data-test=plan-finish]')
  await click((kind==='symptom'?'.point.highlight ':'')+'[data-test=enc-backlink]')
  await page.waitForSelector('[data-test=enc-detail]')
 }
 await click('[data-test=enc-edit]')
 await fill('[data-test=enc-department]','Clinic B')
 await fill('[data-test=enc-change]','Correction')
 await click('[data-test=enc-save]')
 await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
 await click('[data-test=enc-void]')
 await fill('[data-test=enc-change]','Void')
 await click('[data-test=enc-save]')
 await page.waitForSelector('[data-test=enc-restore]')
 await click('[data-test=enc-restore]')
 await fill('[data-test=enc-change]','Restore')
 await click('[data-test=enc-save]')
 await page.waitForSelector('[data-test=enc-edit]')
 await click('aside nav button:first-child')
 await click('[data-test=enc-overview]')
 await page.waitForSelector('[data-test=enc-detail]')
 await click('[data-test=calendar]')
 await page.selectOption('[data-test=cal-kind]','encounter')
 await click('.cal-event[data-kind=encounter]')
 await page.waitForSelector('[data-test=enc-detail]')
 await click('[data-test=visit]')
 await page.waitForFunction(()=>!document.querySelector('.visit-page [role=status]'))
 assert.doesNotMatch(await page.locator('.visit-paper').innerText(),/Sample clinic/)
 await click('[data-test=scope-encounter]')
 await page.locator('.visit-paper').getByText('Sample clinic',{exact:false}).first().waitFor()
 assert.doesNotMatch(await page.locator('.visit-paper').innerText(),/Private diagnosis|Demo doctor/)
 await click('[data-test=share-diagnosis]')
 assert.match(await page.locator('.visit-paper').innerText(),/Private diagnosis/)
 assert.doesNotMatch(await page.locator('.visit-paper').innerText(),/Private instructions|Demo doctor/)
 await stop()
 await launch()
 await signIn()
 await chooseMember()
 await click('[data-test=encounter]')
 await page.waitForSelector('[data-test=enc-open-report]')
 assert.match(await page.locator('[data-test=enc-detail]').innerText(),/Clinic B/)
 assert.equal(await page.locator('[data-test=enc-detail] .linked button').count(),4)
 assert.deepEqual(errors,[])
 console.log('PASS: encounter and four reverse links, revision, void, restore, summary privacy, calendar, overview, 8 layouts and restart')
}

async function episodeFlow(){
 await launch()
 await signIn(true)
 await chooseMember()
 await click('[data-test=episode]')
 async function save(reason){
  if(reason)await fill('[data-test=ep-reason]',reason)
  await click('[data-test=ep-save]')
  await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
 }
 await click('[data-test=ep-new]')
 await fill('[data-test=ep-name]','Sample A')
 await fill('[data-test=ep-note]','Private test note')
 await save()
 for(const [time,level] of [['16:20','gone'],['08:10','mild']]){
  await click('[data-test=ep-add]')
  await fill('[data-test=ep-name]','Synthetic symptom')
  await fill('[data-test=ep-time]',time)
  await page.selectOption('[data-test=ep-level]',level)
  await save()
 }
 assert.match(await page.locator('[data-test=ep-point]').first().innerText(),/08:10/)
 await click('[data-test=ep-point-edit]')
 await fill('[data-test=ep-time]','08:30')
 await save('Synthetic correction')
 await click('[data-test=ep-point-void]')
 await save('Synthetic void')
 assert.equal(await page.locator('[data-test=ep-point]').count(),1)
 await click('[data-test=ep-point-restore]')
 await save('Synthetic restore')
 await click('[data-test=ep-finish]')
 await save('Confirmed end')
 for(const lang of ['zh','en'])for(const theme of ['light','dark']){
  await page.setViewportSize({width:1440,height:900})
  await clickChrome('workspace-settings')
  await settingsUi.appearance(page,lang,theme)
  await settingsUi.closeSettings(page)
  await page.waitForSelector('html[lang^='+lang+'][theme-mode='+theme+']')
  await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
  for(const [width,height] of [[853,480],[1440,900]]){
   await page.setViewportSize({width,height})
   await shot(['episode',width,lang,theme].join('-'))
   assert(await page.evaluate(()=>document.querySelector('main').scrollWidth<=document.querySelector('main').clientWidth+1))
  }
 }


 await click('aside nav button:first-child')
 await page.waitForSelector('[data-test=episode-overview]')
 assert.match(await page.locator('[data-test=episode-overview]').innerText(),/Ended 1/)
 await click('[data-test=episode-overview]')
 await page.waitForSelector('[data-test=ep-timeline]')
 await click('[data-test=calendar]')
 await page.selectOption('[data-test=cal-kind]','episode')
 await page.emulateMedia({reducedMotion:'reduce'})
 await page.locator('.cal-event[data-kind=episode]').focus()
 await page.keyboard.press('Enter')
 await page.waitForSelector('[data-test=ep-void]')
 await click('[data-test=ep-void]')
 await save('Hide episode')
 await click('[data-test=ep-calendar]')
 await page.waitForSelector('[data-test=cal-kind]')
 assert.equal(await page.locator('.cal-event[data-kind=episode]').count(),0)
 await click('[data-test=episode]')
 await click('[data-test=ep-archived]')
 await click('[data-test=ep-restore]')
 await save('Restore episode')
 await click('[data-test=visit]')
 await page.waitForFunction(()=>!document.querySelector('.visit-page [role=status]'))
 assert.equal(await page.locator('.visit-paper tbody tr').count(),0)
 await click('[data-test=scope-episode]')
 await page.waitForSelector('.visit-paper tbody tr')
 assert.equal(await page.locator('.visit-paper tbody tr').count(),3)
 assert.doesNotMatch(await page.locator('.visit-paper tbody').innerText(),/Private test note/)
 await stop()
 await launch()
 await signIn()
 await chooseMember()
 await click('[data-test=episode]')
 await page.waitForSelector('[data-test=ep-point]')
 assert.match(await page.locator('[data-test=ep-point]').first().innerText(),/08:30/)
 assert.deepEqual(errors,[])
 console.log('PASS: episode, timeline, correction, void, restore, 8 layouts, calendar, overview, opt-in summary and restart')
}

async function routineFlow(){
 await launch()
 await signIn(true)
 await chooseMember()
 await click('[data-test=routine]')
 await click('[data-test=routine-edit]')
 await click('[data-test=weekend]')
 for(const group of ['weekday','weekend']){
  await fill('[data-test='+group+'-bed]','23:30')
  await fill('[data-test='+group+'-wake]','07:00')
 }
 await click('[data-test=routine-save]')
 await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
 await page.waitForSelector('[data-state=rtMissing]')
 await click('[data-test=routine-source]')
 await fill('[data-test=sleep-start]','23:45')
 await fill('[data-test=sleep-end]','06:55')
 await click('[data-test=sleep-save]')
 await page.waitForSelector('[data-test=sleep-item]')
 await click('[data-test=sleep-routine]')
 await page.waitForSelector('[data-state=rtInside]')
 assert.match(await page.locator('[data-test=routine-summary]').innerText(),/1 \/ 1/)
 assert.match(await page.locator('[data-test=routine-actual]').innerText(),/15/)
 for(const lang of ['zh','en'])for(const theme of ['light','dark']){
  await page.setViewportSize({width:1440,height:900})
  await clickChrome('workspace-settings')
  await settingsUi.appearance(page,lang,theme)
  await settingsUi.closeSettings(page)
  await page.waitForSelector('html[lang^='+lang+'][theme-mode='+theme+']')
  await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
  for(const [width,height] of [[853,480],[1440,900]]){
   await page.setViewportSize({width,height})
   await shot(['routine',width,lang,theme].join('-'))
   assert(await page.evaluate(()=>document.querySelector('main').scrollWidth<=document.querySelector('main').clientWidth+1))
  }
 }

 await click('aside nav button:first-child')
 await page.waitForSelector('[data-test=routine-overview]')
 assert.match(await page.locator('[data-test=routine-overview]').innerText(),/1 \/ 1/)
 await click('[data-test=routine-overview]')
 await page.waitForSelector('[data-state=rtInside]')
 await click('[data-test=calendar]')
 await page.selectOption('[data-test=cal-kind]','routine')
 await click('.cal-event[data-kind=routine]')
 await page.emulateMedia({reducedMotion:'reduce'})
 await page.locator('[data-test=routine-source]').focus()
 await page.keyboard.press('Enter')
 await click('[data-test=sleep-correct]')
 await fill('[data-test=sleep-end]','08:00')
 await fill('[data-test=sleep-reason]','Synthetic correction')
 await click('[data-test=sleep-save]')
 await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
 await click('[data-test=sleep-routine]')
 await page.waitForSelector('[data-state=rtOutside]')
 await click('[data-test=visit]')
 await page.waitForFunction(()=>!document.querySelector('.visit-page [role=status]'))
 assert.equal(await page.locator('.visit-paper tbody tr').count(),0)
 await click('[data-test=scope-routine]')
 await page.waitForSelector('.visit-paper tbody tr')
 assert.match(await page.locator('.visit-paper tbody').innerText(),/Outside window/)
 await click('[data-test=sleep]')
 await click('[data-test=sleep-new]')
 await click('.part-sleep .t-date-picker input')
 const picker=page.locator('.t-date-picker__panel:visible').first()
 await picker.locator('.t-date-picker__cell').first().waitFor()
 if(!await picker.locator('.t-date-picker__cell--now').count())await picker.locator('button[class*="__next"]').first().click()
 await picker.locator('.t-date-picker__cell--now').first().click()
 await fill('[data-test=sleep-start]','09:00')
 await fill('[data-test=sleep-end]','10:00')
 await click('[data-test=sleep-save]')
 await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
 await click('[data-test=sleep-routine]')
 await page.waitForSelector('[data-state=rtChoose]')
 await page.selectOption('[data-test=routine-pick]',{index:1})
 await page.waitForSelector('[data-state=rtOutside]')
 assert.match(await page.locator('[data-test=routine-actual]').innerText(),/10:00/)
 await stop()
 await launch()
 await signIn()
 await chooseMember()
 await click('[data-test=routine]')
 await page.waitForSelector('[data-state=rtOutside]')
 assert.match(await page.locator('[data-test=routine-actual]').innerText(),/10:00/)
 assert.deepEqual(errors,[])
 console.log('PASS: routine schedule, sleep entry and correction, calendar, overview, 8 layouts, keyboard, opt-in export and restart')
}

async function sd02NativeFlow(){
 const runNative=require('./sd02-native.cjs')
 const enter=async register=>{
  await launch()
  assert(fs.statSync(dir+'-wv').isDirectory())
  assert.match(page.url(),/^https?:\/\/tauri\.localhost\//)
  console.log('SD02 isolated WebView2',browser.version())
  await signIn(register)
  await chooseMember()
  await click('[data-test=activity]')
  await page.locator('[data-test=tcx-open]').waitFor()
  return page
 }
 await runNative({enter,stop,shot,settingsUi})
 assert.deepEqual(errors,[])
}

async function tcxReview(){
 const wrap=body=>'<TrainingCenterDatabase xmlns="http://www.garmin.com/xmlschemas/TrainingCenterDatabase/v2"><Activities>'+body+'</Activities></TrainingCenterDatabase>'
 const entry=start=>'<Activity Sport="Other"><Id>'+start+'</Id><Lap StartTime="'+start+'"><TotalTimeSeconds>900</TotalTimeSeconds></Lap></Activity>'
 const xml=fs.readFileSync(path.join(__dirname,'web/tests/fixtures/week.tcx'))
 const upload=(body,name='week.tcx')=>page.locator('[data-test=tcx-file]').setInputFiles({name,mimeType:'application/xml',buffer:Buffer.from(body)})
 const rows=page.locator('[data-test=tcx-row]')
 const opener=page.locator('[data-test=tcx-open]')
 await page.emulateMedia({reducedMotion:'reduce'})
 for(const lang of ['zh','en'])for(const theme of ['light','dark']){
  await page.setViewportSize({width:1440,height:900})
  await clickChrome('workspace-settings')
  await settingsUi.appearance(page,lang,theme)
  await settingsUi.closeSettings(page)
  await page.waitForSelector('html[lang^='+lang+'][theme-mode='+theme+']')
  await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
  const before=await page.locator('[data-test=activity-week]').innerText()
  await opener.focus()
  await page.keyboard.press('Enter')
  await page.waitForSelector('[data-test=tcx-file]',{state:'attached'})
  assert.equal(await rows.count(),0)
  await upload(xml)
  await rows.nth(3).waitFor()
  assert.equal(await page.locator('[data-test=tcx-match]').count(),2)
  assert.equal(await rows.nth(3).locator('[role=alert]').count(),1)
  assert.match(await rows.first().innerText(),/2026-12-21T00:05:00\+08:00/)
  assert.match(await rows.first().textContent(),/1000\.030/)
  assert.match(await rows.first().innerText(),/2200\.03 m/)
  assert.match(await rows.nth(1).locator('[data-test=tcx-total]').innerText(),/^900 s · — · /)
  assert.doesNotMatch(await page.locator('body').textContent(),/10\.1234567/)
  await rows.first().locator('[data-test=tcx-decision]').selectOption('keep')
  await rows.nth(1).locator('[data-test=tcx-decision]').selectOption('skip')
  for(const [width,height] of [[853,480],[1440,900]]){
   await page.setViewportSize({width,height})
   await shot(['tcx',width,lang,theme].join('-'))
   assert(await page.evaluate(()=>[document.documentElement,document.querySelector('.tcx'),document.querySelector('.tcx').parentElement].every(el=>el.scrollWidth<=el.clientWidth+1)))
  }
  await upload(xml,'renamed.tcx')
  await page.waitForFunction(()=>document.querySelector('.tcx > [role=alert]')?.textContent.includes('week.tcx'))
  assert.equal(await rows.count(),4)
  await upload('<broken>')
  await page.waitForFunction(expected=>document.querySelector('.tcx > [role=alert]')?.textContent===expected,await tcxInvalidNotice(lang))
  assert.equal(await rows.count(),4)
  const local=await page.evaluate(()=>{const d=new Date();d.setHours(6,15,0,0);return d.toISOString()})
  await upload(wrap(entry(local)),'today.tcx')
  await rows.nth(4).locator('[data-test=tcx-match]').waitFor()
  assert.equal(await rows.first().locator('[data-test=tcx-decision]').inputValue(),'keep')
  await page.keyboard.press('Escape')
  await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
  await page.waitForFunction(()=>document.activeElement?.matches('[data-test=tcx-open]'))
  assert.equal(await page.locator('[data-test=activity-week]').innerText(),before)
  assert.equal(await page.locator('[data-test=activity-item]').count(),1)
  if(lang==='en'&&theme==='dark'){
   await opener.click()
   await upload(xml)
   await rows.nth(3).waitFor()
   const confirm=page.locator('[data-test=tcx-confirm]')
   assert(await confirm.isDisabled())
   await rows.first().locator('[data-test=tcx-decision]').selectOption('keep')
   await rows.nth(1).locator('[data-test=tcx-decision]').selectOption('keep')
   await rows.nth(2).locator('[data-test=tcx-decision]').selectOption('keep')
   assert(await confirm.isDisabled())
   await rows.nth(1).locator('[data-test=tcx-decision]').selectOption({index:2})
   await confirm.click()
   await page.waitForSelector('[data-test=tcx-batch]')
   assert.match(await page.locator('[data-test=tcx-current]').locator('..').innerText(),/Watch A/)
   await click('[data-test=tcx-select]')
   await page.waitForFunction(()=>document.querySelector('[data-test=tcx-current]')?.parentElement.textContent.includes('Watch B'))
   await page.setViewportSize({width:853,height:480})
   await shot('tcx-primary-853-en-dark')
   await page.setViewportSize({width:1440,height:900})
   await upload(xml,'copy.tcx')
   await rows.nth(3).waitFor()
   assert.equal(await page.locator('[data-test=tcx-duplicate]').count(),3)
   assert(await confirm.isDisabled())
   await page.keyboard.press('Escape')
   await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
   await opener.click()
   await click('[data-test=tcx-undo]')
   await click('[data-test=tcx-undo-confirm]')
   await page.waitForSelector('[data-test=tcx-batch]',{state:'detached'})
   await page.waitForSelector('[data-test=tcx-audit]')
   assert.match(await page.locator('[data-test=tcx-audit]').textContent(),/Undo batch/)
   await upload(wrap(entry(local)+entry(local)),'linked.tcx')
   await rows.nth(1).waitFor()
   await rows.first().locator('[data-test=tcx-decision]').selectOption({index:2})
   await rows.nth(1).locator('[data-test=tcx-decision]').selectOption({index:2})
   await page.locator('[data-test=tcx-batch-duplicate]').waitFor()
   assert.equal(await page.locator('[data-test=tcx-batch-duplicate-row]').count(),2)
   assert(await confirm.isDisabled())
   await rows.nth(1).locator('[data-test=tcx-decision]').selectOption('skip')
   await page.locator('[data-test=tcx-batch-duplicate]').waitFor({state:'hidden'})
   assert(!(await confirm.isDisabled()))
   await confirm.click()
   await page.waitForSelector('[data-test=tcx-current]')
   assert.match(await page.locator('[data-test=tcx-current]').locator('..').innerText(),/Manual/i)
   await click('[data-test=tcx-select]')
   await page.waitForFunction(()=>document.querySelector('[data-test=tcx-current]')?.parentElement.textContent.includes('linked.tcx'))
   await click('[data-test=tcx-undo]')
   await click('[data-test=tcx-undo-confirm]')
   await page.waitForSelector('[data-test=tcx-batch]',{state:'detached'})
   await page.keyboard.press('Escape')
   await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
   assert.equal(await page.locator('[data-test=activity-week]').innerText(),before)
   assert.equal(await page.locator('[data-test=activity-item]').count(),1)
  }
 }
 await opener.click()
 await upload(xml)
 await rows.first().waitFor()
 await page.locator('[data-test=family]').evaluate(button=>button.click())
 await click('[data-test=add-member]')
 await fill('[data-test=member-name] input','TCX Test')
 await page.locator('.gate select').selectOption('child')
 await click('.gate button[type=submit]')
 await page.waitForSelector('.person:nth-child(2)')
 await chooseMember(1)
 await click('[data-test=activity]')
 await opener.click()
 await page.waitForSelector('[data-test=tcx-file]',{state:'attached'})
 assert.equal(await rows.count(),0)
 assert.equal(await page.locator('[data-test=activity-item]').count(),0)
 await upload(xml)
 await rows.first().waitFor()
 // Member actions sit under the modal. A plain request invokes the native lock
 // through App.vue. Check the actual title-bar action separately after resume.
 await page.evaluate(()=>window.dispatchEvent(new Event('hd-session-lock')))
 await page.waitForSelector('[data-test=locked-password] input')
 assert.equal(await rows.count(),0)
 assert.doesNotMatch(await page.locator('body').textContent(),/Watch A|week\.tcx/)
 await fill('[data-test=locked-password] input',pass)
 await click('[data-test=resume-locked]')
 await page.waitForSelector('#app')
 await click('[data-test=activity]')
 await opener.click()
 await page.waitForSelector('[data-test=tcx-file]',{state:'attached'})
 assert.equal(await rows.count(),0)
 await page.keyboard.press('Escape')
 await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
 await clickChrome('workspace-lock')
 await page.waitForSelector('[data-test=locked-password] input')
 assert.deepEqual(errors,[])
 console.log('PASS: TCX preview, import, primary switch, duplicate block, undo, overlap, repeated files, invalid dates/XML, source privacy, review, keyboard, 8 layouts, lock and unchanged week')
}

async function activityFlow(){
 await launch()
 await signIn(true)
 await chooseMember()
 await click('[data-test=activity]')
 await click('[data-test=activity-new]')
 await fill('[data-test=activity-start]','06:00')
 await fill('[data-test=activity-end]','06:45')
 await fill('[data-test=distance]','3.040')
 await fill('[data-test=steps]','4200')
 await click('[data-test=activity-save]')
 await page.waitForSelector('[data-test=activity-item]')
 assert.match(await page.locator('[data-test=activity-item]').innerText(),/45/)
 if(mode==='tcx')return tcxReview()
 await click('[data-test=activity-new]')
 await fill('[data-test=activity-start]','06:15')
 await fill('[data-test=activity-end]','06:30')
 await click('[data-test=activity-save]')
 await page.waitForSelector('.part-activity [role=alert]')
 await page.keyboard.press('Escape')
 await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
 assert.equal(await page.locator('[data-test=activity-item]').count(),1)
 for(const lang of ['zh','en'])for(const theme of ['light','dark']){
  await page.setViewportSize({width:1440,height:900})
  await clickChrome('workspace-settings')
  await settingsUi.appearance(page,lang,theme)
  await settingsUi.closeSettings(page)
  await page.waitForSelector('html[lang^='+lang+'][theme-mode='+theme+']')
  await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
  for(const [width,height] of [[853,480],[1440,900]]){
   await page.setViewportSize({width,height})
   await shot(['activity',width,lang,theme].join('-'))
   assert(await page.evaluate(()=>document.querySelector('main').scrollWidth<=document.querySelector('main').clientWidth+1))
  }
 }
 await click('aside nav button:first-child')
 await page.waitForSelector('[data-test=activity-overview]')
 assert.match(await page.locator('[data-test=activity-overview]').innerText(),/45 min/)
 await click('[data-test=activity-overview]')
 await page.waitForSelector('[data-test=activity-item]')
 await page.emulateMedia({reducedMotion:'reduce'})
 await page.locator('.activity-day:enabled').focus()
 await page.keyboard.press('Enter')
 await page.waitForSelector('[data-test=cal-kind]')
 assert.equal(await page.inputValue('[data-test=cal-kind]'),'activity')
 await click('.cal-event[data-kind=activity]')
 await page.waitForSelector('[data-test=activity-correct]')
 await click('[data-test=activity-correct]')
 await fill('[data-test=activity-end]','07:15')
 await fill('[data-test=activity-reason]','Synthetic correction')
 await click('[data-test=activity-save]')
 await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
 assert.match(await page.locator('[data-test=activity-item]').innerText(),/1 h 15 min/)
 await click('[data-test=activity-item]')
 await click('[data-test=activity-void]')
 await fill('[data-test=activity-reason]','Synthetic void')
 await click('[data-test=activity-save]')
 await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
 await click('[data-test=activity-calendar]')
 assert.equal(await page.locator('.cal-event[data-kind=activity]').count(),0)
 await click('[data-test=activity]')
 await click('[data-test=activity-archived]')
 await click('[data-test=activity-item]')
 await click('[data-test=activity-restore]')
 await fill('[data-test=activity-reason]','Synthetic restore')
 await click('[data-test=activity-save]')
 await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
 await click('[data-test=visit]')
 await page.waitForFunction(()=>!document.querySelector('.visit-page [role=status]'))
 assert.equal(await page.locator('.visit-paper tbody tr').count(),0)
 await click('[data-test=scope-activity]')
 await page.waitForSelector('.visit-paper tbody tr')
 assert.match(await page.locator('.visit-paper tbody').innerText(),/75 min/)
 await stop()
 await launch()
 await signIn()
 await chooseMember()
 await click('[data-test=activity]')
 await page.waitForSelector('[data-test=activity-item]')
 assert.match(await page.locator('[data-test=activity-item]').innerText(),/1 h 15 min/)
 assert.deepEqual(errors,[])
 console.log('PASS: activity overview, overlap rejection, 8 layouts, calendar, edit, void, restore, export opt-in and restart')
}

async function sleepSourcesFlow(){
 await launch()
 await signIn(true)
 await chooseMember()
 await click('[data-test=sleep]')
 await page.emulateMedia({reducedMotion:'reduce'})
 const sample=fs.readFileSync(path.join(__dirname,'web/tests/fixtures/sleep.csv'))
 const open=page.locator('[data-test=sleep-import]')
 const rows=page.locator('[data-test=sleep-candidate]')
 const upload=async(buffer=sample,name='sleep.csv')=>{
  await page.locator('[data-test=sleep-file]').setInputFiles({name,mimeType:'text/csv',buffer})
 }
 const confirm=page.locator('[data-test=sleep-confirm]')
 const close=async()=>{
  await page.keyboard.press('Escape')
  await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
  await page.waitForFunction(()=>document.activeElement?.matches('[data-test=sleep-import]'))
 }
 for(const lang of ['zh','en'])for(const theme of ['light','dark']){
  await page.setViewportSize({width:1440,height:900})
  await clickChrome('workspace-settings')
  await settingsUi.appearance(page,lang,theme)
  await settingsUi.closeSettings(page)
  await page.waitForSelector('html[lang^='+lang+'][theme-mode='+theme+']')
  await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
  await open.focus()
  await page.keyboard.press('Enter')
  await upload()
  await rows.nth(3).waitFor()
  assert.equal(await rows.count(),4)
  assert.match(await rows.first().innerText(),/420/)
  assert.match(await rows.nth(1).innerText(),/390/)
  assert(await confirm.isDisabled())
  await rows.first().locator('select').selectOption('keep')
  await rows.nth(1).locator('select').selectOption('keep')
  await rows.nth(2).locator('select').selectOption('skip')
  await rows.nth(3).locator('select').selectOption('keep')
  assert(await confirm.isDisabled())
  await rows.nth(1).locator('select').selectOption({index:2})
  await rows.nth(2).locator('select').selectOption({index:2})
  assert(await confirm.isEnabled())
  for(const [width,height] of [[853,480],[1440,900]]){
   await page.setViewportSize({width,height})
   await shot(['sleep-import',width,lang,theme].join('-'))
   assert(await page.evaluate(()=>[document.documentElement,document.querySelector('.sleep-import'),document.querySelector('.sleep-import').parentElement].every(el=>el.scrollWidth<=el.clientWidth+1)))
  }
  assert.equal(await page.locator('[data-test=sleep-item]').count(),0)
  if(lang!=='en'||theme!=='dark'){await close();continue}
  await confirm.click()
  await page.waitForSelector('[data-test=sleep-primary]')
  assert.equal(await page.locator('[data-test=sleep-item]').count(),2)
  assert.equal(await page.locator('[data-test=sleep-select]').count(),2)
  await page.locator('[data-test=sleep-select]').first().click()
  await page.waitForFunction(()=>document.querySelector('[data-test=sleep-primary]')?.parentElement.textContent.includes('v2'))
  await shot('sleep-primary-1440-en-dark')
  await upload(sample,'renamed.csv')
  await rows.nth(3).waitFor()
  assert.equal(await page.locator('[data-test=sleep-duplicate]').count(),4)
  assert(await confirm.isDisabled())
  await close()
  assert.match(await page.locator('[data-test=sleep-item]').last().innerText(),/6 h 30 min/)
 }
 await stop()
 await launch()
 await signIn()
 await chooseMember()
 await click('[data-test=sleep]')
 await click('[data-test=sleep-import]')
 await page.waitForSelector('[data-test=sleep-primary]')
 assert.match(await page.locator('[data-test=sleep-primary]').locator('..').innerText(),/v2/)
 await click('[data-test=sleep-undo]')
 await click('[data-test=sleep-undo-confirm]')
 await page.waitForSelector('[data-test=sleep-batch]',{state:'detached'})
 assert.equal(await page.locator('[data-test=sleep-item]').count(),0)
 await upload()
 await page.locator('[data-test=sleep-candidate]').nth(3).waitFor()
 await page.locator('[data-test=family]').evaluate(b=>b.click())
 await click('[data-test=add-member]')
 await fill('[data-test=member-name] input','Sleep Test')
 await page.locator('.gate select').selectOption('child')
 await click('.gate button[type=submit]')
 await page.waitForSelector('.person:nth-child(2)')
 await chooseMember(1)
 await click('[data-test=sleep]')
 await click('[data-test=sleep-import]')
 await page.waitForSelector('[data-test=sleep-file]',{state:'attached'})
 assert.equal(await page.locator('[data-test=sleep-candidate],[data-test=sleep-batch],.sleep-import details:not(:first-of-type)').count(),0)
 await upload()
 await page.locator('[data-test=sleep-candidate]').nth(3).waitFor()
 await clickChrome('workspace-lock')
 await page.waitForSelector('[data-test=locked-password] input')
 assert.equal(await page.locator('[data-test=sleep-candidate]').count(),0)
 assert.doesNotMatch(await page.locator('body').textContent(),/Watch A|sleep.csv/)
 assert.deepEqual(errors,[])
 console.log('PASS: sleep CSV, 8 layouts, keyboard, overlap, algorithms, nap, primary switch, dedup, restart, undo, member isolation and lock')
}

async function sleepFlow(){
 await launch()
 await signIn(true)
 await chooseMember()
 await click('[data-test=sleep]')
 await click('[data-test=sleep-new]')
 await fill('[data-test=sleep-start]','23:30')
 await fill('[data-test=sleep-end]','06:45')
 await click('[data-test=sleep-save]')
 await page.waitForSelector('[data-test=sleep-item]')
 assert.match(await page.locator('[data-test=sleep-item]').innerText(),/7.*15/)
 await click('[data-test=sleep-new]')
 await fill('[data-test=sleep-start]','23:45')
 await fill('[data-test=sleep-end]','06:30')
 await click('[data-test=sleep-save]')
 await page.waitForSelector('.part-sleep [role=alert]')
 await page.keyboard.press('Escape')
 await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
 assert.equal(await page.locator('[data-test=sleep-item]').count(),1)
 for(const lang of ['zh','en'])for(const theme of ['light','dark']){
  await page.setViewportSize({width:1440,height:900})
  await clickChrome('workspace-settings')
  await settingsUi.appearance(page,lang,theme)
  await settingsUi.closeSettings(page)
  await page.waitForSelector('html[lang^='+lang+'][theme-mode='+theme+']')
  await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
  for(const [width,height] of [[853,480],[1440,900]]){
   await page.setViewportSize({width,height})
   await shot(['sleep',width,lang,theme].join('-'))
   assert(await page.evaluate(()=>document.querySelector('main').scrollWidth<=document.querySelector('main').clientWidth+1))
  }
 }
 await click('[data-test=calendar]')
 await page.selectOption('[data-test=cal-kind]','sleep')
 await click('.cal-event[data-kind=sleep]')
 await page.waitForSelector('[data-test=sleep-correct]')
 await click('[data-test=sleep-correct]')
 await fill('[data-test=sleep-end]','07:15')
 await fill('[data-test=sleep-reason]','Synthetic correction')
 await click('[data-test=sleep-save]')
 await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
 assert.match(await page.locator('[data-test=sleep-item]').innerText(),/7 h 45 min/)
 await click('[data-test=sleep-item]')
 await click('[data-test=sleep-void]')
 await fill('[data-test=sleep-reason]','Synthetic void')
 await click('[data-test=sleep-save]')
 await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
 await click('[data-test=sleep-calendar]')
 assert.equal(await page.locator('.cal-event[data-kind=sleep]').count(),0)
 await click('[data-test=sleep]')
 await click('[data-test=sleep-archived]')
 await click('[data-test=sleep-item]')
 await click('[data-test=sleep-restore]')
 await fill('[data-test=sleep-reason]','Synthetic restore')
 await click('[data-test=sleep-save]')
 await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
 await click('[data-test=visit]')
 await page.waitForFunction(()=>!document.querySelector('.visit-page [role=status]'))
 assert.equal(await page.locator('.visit-paper tbody tr').count(),0)
 await click('[data-test=scope-sleep]')
 await page.waitForSelector('.visit-paper tbody tr')
 assert.match(await page.locator('.visit-paper tbody').innerText(),/465 min/)
 await stop()
 await launch()
 await signIn()
 await chooseMember()
 await click('[data-test=sleep]')
 await page.waitForSelector('[data-test=sleep-item]')
 assert.match(await page.locator('[data-test=sleep-item]').innerText(),/7 h 45 min/)
 assert.deepEqual(errors,[])
 console.log('PASS: sleep cross-night, overlap rejection, 8 layouts, calendar, edit, void, restore, export opt-in and restart')
}

async function todayReturn(){
 await page.emulateMedia({reducedMotion:'reduce'})
 const header=page.locator('header .date input')
 const today=await header.inputValue()
 await click('[data-test=calendar]')
 await click('[data-test=cal-week]')
 await click('[data-test=cal-prev]')
 await page.selectOption('[data-test=cal-kind]','sleep')
 await page.selectOption('[data-test=cal-source]','CSV')
 await click('[data-test=cal-overview]')
 await page.waitForSelector('[data-test=today-calendar]')
 const historical=await header.inputValue()
 assert.notEqual(historical,today)
 for(const [width,height] of [[853,480],[1440,900]]){
  await page.setViewportSize({width,height})
  for(const view of ['trend','body']){
   const toggle=page.locator(view==='trend'?'.views button:first-child':'[data-test=body-view]')
   await toggle.click()
   await page.locator('[data-test=today-calendar]').press('Enter')
   await page.waitForSelector('.calendar-page.day')
   assert.equal(await header.inputValue(),today)
   assert.equal(await page.inputValue('[data-test=cal-kind]'),'all')
   await page.locator('[data-test=back-overview]').press('Enter')
   await page.waitForSelector('[data-test=today-calendar]')
   assert.equal(await header.inputValue(),historical,'Back must restore the historical overview cutoff')
   await page.waitForFunction(()=>document.activeElement?.matches('[data-test=today-calendar]'))
   assert.equal(await toggle.getAttribute('aria-pressed'),'true')
   assert(await page.evaluate(()=>document.querySelector('main').scrollWidth<=document.querySelector('main').clientWidth+1))
   if(view==='body'&&width===853)await shot('p2-return-'+await page.locator('html').getAttribute('lang')+'-'+await page.locator('html').getAttribute('theme-mode'))
  }
 }
 await click('[data-test=calendar]')
 await page.waitForSelector('.calendar-page.week')
 assert.equal(await page.inputValue('[data-test=cal-kind]'),'sleep')
 assert.equal(await page.inputValue('[data-test=cal-source]'),'CSV')
 await click('[data-test=cal-overview]')
 await click('[data-test=today-calendar]')
 await page.waitForSelector('.calendar-page.day')
 await click('[data-test=cal-overview]')
 assert.equal(await header.inputValue(),today,'View overview for date must keep the selected date')
}

async function privateSpaceFlow(){
 await launch()
 if(await page.evaluate(()=>window.__TAURI_INTERNALS__.invoke('preview_enabled').catch(()=>false))!==true)
  throw Error('private-space smoke requires an isolated candidate EXE built with --features private-space-candidate; the default build keeps the private preview compile-isolated (GAP-02). Refusing to silently skip.')
 const marker='HD-PRIVATE-'+randomUUID(),secret='Secret-'+randomUUID()
 const extra='HD-SECOND-'+randomUUID(),revised='HD-EDIT-'+randomUUID(),reason='HD-REASON-'+randomUUID()
 let code='',logged=false,external=false
 const filename='HD-EVIDENCE-'+randomUUID()+'.png'
 const original=fs.readFileSync(path.join(__dirname,'../p0/fixtures/ocr-table.png'))
 const sensitive=()=>[marker,secret,code,extra,revised,reason,filename,original.toString('base64').slice(1000,1200)].filter(Boolean)
 const watch=()=>{
   page.on('console',msg=>{if(sensitive().some(s=>msg.text().includes(s)))logged=true})
  page.on('request',req=>{
   const url=new URL(req.url())
   if(['http:','https:','ws:','wss:'].includes(url.protocol)&&!['tauri.localhost','ipc.localhost'].includes(url.hostname))external=true
  })
 }
 watch()
 const field=name=>'[data-test=ps-'+name+']'
 const submit=()=>click(field('submit'))
 const open=async(lang='zh',theme='light')=>{
  await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
  await clickChrome('workspace-settings')
  await settingsUi.appearance(page,lang,theme, 'privacy')
  await click('[data-test=private-open]')
  await page.waitForSelector('[data-test=private-panel]')
 }
 const clean=async()=>{
  await page.waitForSelector('[data-test=private-panel]',{state:'detached'})
  assert(await page.evaluate(async secrets=>{
   const values=[document.body.innerHTML,...Array.from(document.querySelectorAll('input,textarea,select'),e=>e.value),JSON.stringify([localStorage,sessionStorage,document.cookie])]
   return !(await indexedDB.databases()).length&&!(await caches.keys()).length&&secrets.every(s=>values.every(v=>!v.includes(s)))
  },sensitive()),'private content outside viewer')
 }
 const read=async(key=false)=>{
  if(key)await click(field('toggle'))
  await fill(field('secret'),key?code:secret)
  await submit()
  await page.waitForSelector(field('reading'))
  assert(await page.locator(field('reading')).evaluate((el,s)=>el.textContent===s,marker))
 }
 // Same member, date and public fact. A private entry must not even change counts.
 const ordinary=async(exportFiles=false)=>{
  await page.waitForSelector('.event')
  await clean()
  const events=await page.locator('.event').allTextContents()
  assert.equal(events.length,1)
  await click('[data-test=center-toggle]')
  await page.waitForSelector('#notification-center')
  await clean()
  const notifications=await page.locator('#notification-center [data-test^=filter-]').allTextContents()
  await click('[data-test=center-toggle]')
  await click('aside nav button:nth-child(2)')
  await page.waitForSelector('.event')
  await clean()
  assert.equal(await page.locator('.event').count(),1)
  await click('[data-test=calendar]')
  await click('[data-test=cal-day]')
  await page.waitForSelector('.calendar-page.day .cal-event')
  await clean()
  assert.equal(await page.locator('.cal-event').count(),1)
  const calendar=await page.locator('.calendar-page select option,.calendar-page .cal-event,.calendar-page .cal-key').allTextContents()
  await click('[data-test=visit]')
  await page.waitForSelector('.visit-paper tbody tr')
  await clean()
  const summary=await page.locator('.visit-paper tbody').innerText()
  assert(summary.includes('121')&&!summary.includes('Synthetic entry'))
  if(exportFiles){
   for(const format of ['json','csv']){
    await click('[data-test=format-'+format+']')
    const consent=page.locator('.pick-list label').filter({hasText:'Synthetic entry'}).locator('input')
    if(!await consent.isChecked())await consent.check()
    await page.waitForSelector('.detail-grid tbody tr')
    assert.equal(await page.locator('.detail-grid tbody tr').count(),1)
    await click('[data-test=visit-output]')
    await page.waitForSelector('[data-test=visit-accept]')
    await clean()
    await click('[data-test=visit-accept]')
    await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
    const label=await page.locator('[data-test=exported]').innerText()
    const name=label.match(/HealthDesk-[a-f0-9]+\.(csv|json)/)?.[0]
    assert(name?.endsWith('.'+format))
    const paths=fs.readdirSync(dir,{recursive:true}).filter(f=>path.basename(f)===name)
    assert.equal(paths.length,1)
    const content=fs.readFileSync(path.join(dir,paths[0]),'utf8')
    assert(content.includes('Synthetic entry')&&content.includes('121'),'missing consented ordinary note')
    assert(!sensitive().some(s=>content.includes(s)))
    if(format==='json')assert.equal(JSON.parse(content).records.length,1)
    else assert.equal(content.trim().split('\r\n').length,2)
   }
  }
  await click('aside nav button:first-child')
  await page.waitForSelector('.event')
  return JSON.stringify({events,notifications,calendar,summary})
 }
 await signIn(true)
 await chooseMember()
 await add()
 const baseline=await ordinary()
 await open()
 await fill(field('pass'),secret)
 await fill(field('again'),secret)
 await fill(field('note'),marker)
 await submit()
 code=await page.locator(field('code')).innerText()
 assert.equal(code.length,43)
 await submit()
 await fill(field('confirm'),code)
 await submit()
 console.log('Checking private passphrase')
 await fill(field('secret'),pass)
 await submit()
 await page.waitForSelector('[data-test=private-panel] [role=alert]')
 await read()
 const change=async(kind,text)=>{
  await click(field(kind))
  if(text)await fill(field('text'),text)
  if(kind!=='add')await fill(field('reason'),reason)
  if(kind==='edit'){
   await fill(field('secret'),pass)
   await submit()
   await page.waitForSelector('[data-test=private-panel] [role=alert]')
   assert(await page.locator(field('text')).evaluate((el,s)=>el.value===s,text))
  }
  await click(field('toggle'))
  await fill(field('secret'),code)
  await submit()
  await page.waitForSelector(field('select'))
 }
 const history=async()=>{
  assert.equal(await page.locator(field('select')+' option').count(),2)
  await page.selectOption(field('select'),'1')
  assert(await page.locator(field('reading')).evaluate((el,s)=>el.textContent===s,revised))
  await click(field('history')+' summary')
  const rows=page.locator(field('history')+' article')
  assert.equal(await rows.count(),4)
  assert(await rows.evaluateAll((els,[a,b,r])=>els.every((el,i)=>
   el.querySelector('p').textContent===(i===3?a:b)&&(i===3||el.textContent.includes(r))),[extra,revised,reason]))
  await page.selectOption(field('select'),'0')
  assert(await page.locator(field('reading')).evaluate((el,s)=>el.textContent===s,marker))
 }
 await change('add',extra)
 await change('edit',revised)
 await change('void')
 assert.equal(await page.locator(field('reading')).count(),0)
 await change('restore')
 await history()
 console.log('PASS: two private notes, rejected wrong edit credential, edit, void, restore and history')
 const confirmEvidence=async()=>{
  await fill(field('reason'),reason)
  await click(field('toggle'))
  await fill(field('secret'),code)
  await submit()
  await page.waitForSelector(field('select'))
 }
 const upload=async()=>{
  await click(field('attach'))
  const [chooser]=await Promise.all([page.waitForEvent('filechooser'),click(field('file'))])
  await page.evaluate(()=>window.dispatchEvent(new Event('blur')))
  assert(await page.evaluate(s=>!document.body.innerHTML.includes(s),marker))
  await chooser.setFiles({name:filename,mimeType:'image/png',buffer:original})
 }
 const verifyEvidence=async()=>{
  assert.equal(await page.locator(field('forward')).count(),2)
  await click(field('forward'))
  await page.waitForSelector(field('backlink'))
  await page.selectOption(field('select'),'1')
  await click(field('backlink'))
  assert.equal(await page.locator(field('select')).inputValue(),'0')
  await page.locator(field('forward')).nth(1).click()
  assert.equal(await page.locator(field('select')).inputValue(),'1')
  await page.selectOption(field('select'),'0')
  await click(field('preview'))
  await fill(field('secret'),backupPass)
  await submit()
  await page.waitForSelector('[data-test=private-panel] [role=alert]')
  assert.equal(await page.locator(field('image')).count(),0)
  await fill(field('secret'),secret)
  await submit()
  const image=page.locator(field('image'))
  await image.waitFor()
  await image.evaluate(el=>el.decode())
  assert(await image.evaluate(el=>el.getBoundingClientRect().width<=innerWidth&&el.getBoundingClientRect().height<=innerHeight))
  assert(Buffer.from((await image.getAttribute('src')).split(',')[1],'base64').equals(original))
  await click(field('lock'))
  await clean()
 }
 await upload()
 await page.keyboard.press('Escape')
 await clean()
 await open()
 await read()
 assert.equal(await page.locator(field('preview')).count(),0)
 await upload()
 await confirmEvidence()
 for(const prefix of ['daily:','private:']){
  await click(field('link'))
  const value=await page.locator(field('target')+' option[value^="'+prefix+'"]').first().getAttribute('value')
  await page.selectOption(field('target'),value)
  await confirmEvidence()
 }
 await verifyEvidence()
 console.log('PASS: cancelled selection, protected PNG and bidirectional links')
 await clean()
 assert(await ordinary(true)===baseline,'public data changed after private creation')
 await clickChrome('workspace-backup')
 await fill('.t-dialog:visible input[type=password]',backupPass,backupPass)
 await click('.t-dialog:visible .primary')
 const archive=await page.getByText(/\.hdb$/).first().innerText()
 assert(/^[0-9a-f]{32}\.hdb$/.test(archive))
 await clean()
 await page.keyboard.press('Escape')
 console.log('PASS: unchanged public views, consented JSON and CSV, opaque backup name')
 await stop()
 await launch()
 watch()
 await signIn()
 await chooseMember()
 for(const [width,height] of [[1440,900],[853,480]])for(const lang of ['zh','en'])for(const theme of ['light','dark']){
  console.log('Checking private layout',width,lang,theme)
  await page.setViewportSize({width,height})
  await open(lang,theme)
  await read(theme==='dark')
  assert.equal(await page.locator(field('preview')).count(),1)
  assert.equal(await page.locator(field('forward')).count(),2)
  await delay(300)
  assert(await page.locator('[data-test=private-panel]').evaluate(el=>{
   const rect=el.closest('.t-dialog').getBoundingClientRect()
   return rect.left>=0&&rect.right<=innerWidth+1&&rect.top>=0&&rect.bottom<=innerHeight+1&&el.scrollWidth<=el.clientWidth+1
  }),'private layout overflow')
  if(width===1440&&lang==='zh'&&theme==='light'){
   await page.evaluate(()=>{const original=Date.now;Date.now=()=>original()+301000})
  }else if(lang==='en'&&theme==='dark'){
   await page.evaluate(()=>window.dispatchEvent(new Event('blur')))
  }else if(theme==='dark')await page.keyboard.press('Escape')
  else {await page.locator(field('submit')).focus();await page.keyboard.press('Enter')}
  await clean()
 }
 await page.setViewportSize({width:1440,height:900})
 await open()
 // Dismiss in the same task, before the asynchronous native answer can arrive.
 await fill(field('secret'),secret)
 await page.locator(field('submit')).evaluate(button=>{
  button.click()
  window.dispatchEvent(new Event('blur'))
 })
 await clean()
 await delay(800)
 await clean()
 await open()
 await read()
 await page.evaluate(()=>window.dispatchEvent(new Event('hd-session-lock')))
 await page.waitForSelector('[data-test=locked-password] input')
 await clean()
 await fill('[data-test=locked-password] input',pass)
 await click('[data-test=resume-locked]')
 await open()
 await page.waitForSelector(field('secret'))
 await page.keyboard.press('Escape')
 await clean()
 await click('[data-test=family]')
 await click('[data-test=add-member]')
 await fill('[data-test=member-name] input','Other')
 await page.locator('.gate select').selectOption('child')
 await click('.gate button[type=submit]')
 await page.waitForSelector('.person:nth-child(2)')
 await chooseMember(1)
 await open()
 await page.waitForSelector(field('pass'))
 await page.keyboard.press('Escape')
 await clean()
 await click('[data-test=family]')
 await click('[data-test=copies]')
 await page.waitForSelector('.gate select')
 await clean()
 await page.waitForFunction(a=>Array.from(document.querySelectorAll('.gate select option')).some(o=>o.textContent===a),archive); assert.deepEqual(await page.locator('.gate select').first().locator('option').allTextContents(),[archive])
 await fill('[data-test=member-name] input','Restored')
 await fill(passwords,'Wrong-backup-only-2026!')
 await click('.gate button[type=submit]')
 await page.waitForSelector('.gate [role=alert]')
 await clean()
 await fill(passwords,backupPass)
 await click('.gate button[type=submit]')
 await page.waitForSelector('.person:nth-child(3)')
 assert.equal(await page.locator('.person').count(),3)
 await chooseMember(2)
 await page.waitForSelector('.event')
 assert(await ordinary(true)===baseline,'restored public data mismatch')
 await open()
 await page.waitForSelector(field('secret'))
 assert.equal(await page.locator(field('reading')).count(),0)
 await fill(field('secret'),backupPass)
 await submit()
 await page.waitForSelector('[data-test=private-panel] [role=alert]')
 await read(true)
 await history()
 await verifyEvidence()
 await clean()
 await open()
 await read()
 await history()
 await submit()
 await clean()
 console.log('PASS: restored member locked, independent key and passphrase work, public exports isolated')
 await stop()
 assert(!logged&&!external&&!errors.length)
 const patterns=sensitive().flatMap(s=>['utf8','utf16le'].map(enc=>Buffer.from(s,enc)))
 patterns.push(original.subarray(1000,1200))
 let files=0
 function scan(root){
  for(const e of fs.readdirSync(root,{withFileTypes:true})){
   const file=path.join(root,e.name)
   if(e.isDirectory())scan(file)
   if(!e.isFile())continue
   const bytes=fs.readFileSync(file)
   assert(!patterns.some(p=>bytes.includes(p)),'Private marker found in '+path.relative(dir+'-wv',file))
   files++
  }
 }
 scan(dir);scan(dir+'-wv')
 console.log('PASS: private setup, unlock, restart, recovery, 8 layouts, timeout, focus, lock event, second member, files',files)
}

// IA-3a replaces the historical private-v15 cabinet fixture. Exercise the
// actual native IPC on an isolated synthetic desktop (no renderer mock).
async function householdCabinetFlow(){
 await launch()
 const invoke=(cmd,args={})=>page.evaluate(({cmd,args})=>window.__TAURI_INTERNALS__.invoke(cmd,args),{cmd,args})
 const key=()=>randomUUID().replaceAll('-','')
 const refuse=async(cmd,args)=>assert.rejects(()=>invoke(cmd,args))
 let family=await invoke('authenticate',{username:'CabinetAlice',pass,register:true})
 const read=token=>invoke('read_household_cabinet',{token})
 const save=(token,change,data)=>invoke('save_household_cabinet',{token,change,data})
 assert.equal((await read(family.token)).items.length,0)
 const oldMenu=family.token
 const lotId=key(),operation=key()
 const lot={category:'medicine',name:'SyntheticSharedLot',owner:'All',batch:'A1',
  purchased:'2001-01-01',opened:'',expires:'2099-01-01',location:'SyntheticShelf',unit:'tablet',balance:'4.5'}
 const create={operation,id:lotId,expected:0,action:'create',reason:'',lot}
 let book=await save(family.token,create)
 assert.equal(book.items.length,1)
 assert.equal((await save(family.token,create)).items[0].history.length,1)
 family=await invoke('add_member',{token:family.token,name:'Synthetic Child',role:'child',source:'',pass:'',label:'S'})
 await refuse('read_household_cabinet',{token:oldMenu})
 let member=await invoke('enter',{token:family.token,member:family.selfMemberId})
 assert.equal((await read(member.token)).items[0].id,lotId)
 const oldMember=member.token
 family=await invoke('leave',{token:member.token})
 const child=family.members.find(m=>m.id!==family.selfMemberId)
 assert(child)
 member=await invoke('enter',{token:family.token,member:child.id})
 await refuse('read_household_cabinet',{token:oldMember})
 const movement={operation:key(),id:lotId,expected:1,action:'stock',reason:'Synthetic stock check',
  movement:{direction:'issue',amount:'1.25',date:'2001-01-02'}}
 book=await save(member.token,movement)
 assert.equal(book.items[0].lot.balance,'3.25')
 const last=book.items[0].history.at(-1)
 assert.equal(last.before,'4.5')
 assert.equal(last.after,'3.25')
 assert.equal(last.delta,'-1.25')
 assert.equal(last.actor.memberContextId,child.id)
 assert.equal((await save(member.token,movement)).items[0].history.length,2)
 await refuse('save_household_cabinet',{token:member.token,change:{...movement,operation:key(),movement:{...movement.movement,amount:'0.1'}}})
 const preLock=member.token
 await invoke('lock')
 await refuse('read_household_cabinet',{token:preLock})
 member=await invoke('resume_locked',{pass})
 assert.equal((await read(member.token)).items[0].lot.balance,'3.25')
 const backupId=await invoke('backup_household_cabinet',{token:member.token,pass:backupPass})
 assert.match(backupId,/^[0-9a-f]{32}$/)
 assert.deepEqual(await invoke('list_household_cabinet_backups',{token:member.token}),[backupId])
 await invoke('logout')
 family=await invoke('authenticate',{username:'CabinetBob',pass,register:true})
 assert.equal((await read(family.token)).items.length,0)
 await refuse('read_household_cabinet',{token:member.token})
 await refuse('member_book',{token:family.token,kind:'cabinet'})
 assert.deepEqual(await invoke('list_household_cabinet_backups',{token:family.token}),[])
 // Simulate a user's explicit portable file transfer, inside this synthetic
 // root only. No other account's backup is ever automatically enumerated.
 const cabinetDir=name=>path.join(dir,'accounts',createHash('sha256').update(name.toLowerCase()).digest('hex'),'household-cabinet-backups')
 const source=path.join(cabinetDir('CabinetAlice'),backupId+'.hdcab')
 const dest=path.join(cabinetDir('CabinetBob'),backupId+'.hdcab')
 fs.mkdirSync(path.dirname(dest),{recursive:true})
 fs.copyFileSync(source,dest,fs.constants.COPYFILE_EXCL)
 await refuse('restore_household_cabinet',{token:family.token,id:backupId,pass:'Wrong-synthetic-pass!'})
 assert.equal((await read(family.token)).items.length,0)
 const restored=await invoke('restore_household_cabinet',{token:family.token,id:backupId,pass:backupPass})
 assert.equal(restored.items[0].lot.balance,'3.25')
 assert.equal(restored.items[0].history.at(-1).actor.principalId,last.actor.principalId)
 await refuse('restore_household_cabinet',{token:family.token,id:backupId,pass:backupPass})
 await invoke('logout')
 family=await invoke('authenticate',{username:'CabinetAlice',pass,register:false})
 assert.equal((await read(family.token)).items[0].lot.balance,'3.25')
 await invoke('logout')
 assert.deepEqual(errors,[])
 console.log('PASS IA-3a: real native shared inventory/menu/member tokens, revision and replay, precise movement, actor context, lock, cross-account isolation and explicit portable empty-cabinet restore')
}

// IA-5: real Windows IPC using only an isolated synthetic test namespace.
// File bytes mirror the standalone R2 generator; no external device or vendor claim.
async function r2FamilyImportFlow(){
 await launch()
 const invoke=(cmd,args={})=>page.evaluate(({cmd,args})=>window.__TAURI_INTERNALS__.invoke(cmd,args),{cmd,args})
 const refuse=(cmd,args)=>assert.rejects(()=>invoke(cmd,args))
 const fixture=JSON.parse(fs.readFileSync(path.join(__dirname,'..','p0','fixtures','mobile-ingest-r0','golden.json'),'utf8')).find(x=>x.id==='weight').batch
 const groups=['Synthetic delegate A','Synthetic delegate B','Synthetic own A'].map((alias,i)=>{
  const batch=structuredClone(fixture);batch.batch_id=`r2-family-${i}`;batch.source.instance=`r2-distinct-source-${i}`;batch.source.channel='file'
  batch.events[0].identity.external_id=`synthetic-observation-${i}`
  const raw=Buffer.from(JSON.stringify(batch),'utf8')
  return {local_slot_id:(i+1).toString(16).padStart(32,'0'),alias_hint:alias,claimed_mode:i===2?'self':'delegate',batches:[{sha256:createHash('sha256').update(raw).digest('hex'),r0_base64:raw.toString('base64')}]}
 })
 const envelope={envelope_version:1,package_id:randomUUID().replaceAll('-',''),groups}
 const bytes=Array.from(Buffer.from(JSON.stringify(envelope),'utf8'))
 let f=await invoke('authenticate',{username:'SyntheticR2Family',pass,register:true})
 for(const label of ['A','B'])f=await invoke('add_member',{token:f.token,name:'Same Name',role:'child',source:'',pass:'',label})
 const childA=f.members.find(m=>m.label==='A'),childB=f.members.find(m=>m.label==='B')
 assert(childA&&childB&&childA.id!==childB.id)
 const preview=()=>page.evaluate(({token,bytes})=>window.__TAURI_INTERNALS__.invoke('ingest_package_preview',new Uint8Array(bytes),{headers:{'x-healthdesk-token':token}}),{token:f.token,bytes})
 await refuse('ingest_package_preview',{token:f.token,bytes}) // JSON arrays are not accepted by the binary IPC.
 let p=await preview();assert.equal(p.groups.length,3)
 const prepare=(row,m)=>invoke('ingest_group_prepare',{token:f.token,ticket:p.ticket,groupId:row.groupId,memberId:m.id,expectedRevision:m.revision})
 const commit=r=>invoke('ingest_group_commit',{token:f.token,ticket:p.ticket,reviewTicket:r.reviewTicket})
 const cancelled=await prepare(p.groups[0],childA)
 await invoke('cancel_ingest_package',{token:f.token,ticket:p.ticket})
 await refuse('ingest_group_commit',{token:f.token,ticket:p.ticket,reviewTicket:cancelled.reviewTicket})
 p=await preview()
 const first=await prepare(p.groups[0],childA)
 assert.equal(first.memberId,childA.id);assert.equal(first.submitterVerified,false)
 await refuse('ingest_history',{token:f.token,limit:20})
 await refuse('ingest_receipts',{token:f.token,limit:20})
 await commit(first)
 await commit(await prepare(p.groups[1],childB))
 await commit(await prepare(p.groups[2],childA))
 p=await preview();await refuse('ingest_group_prepare',{token:f.token,ticket:p.ticket,groupId:p.groups[0].groupId,memberId:childB.id,expectedRevision:childB.revision})
 await commit(await prepare(p.groups[0],childA))
 for(const [target,count] of [[f.selfMemberId,0],[childA.id,2],[childB.id,1]]){
  const member=await invoke('enter',{token:f.token,member:target})
  const rows=await invoke('ingest_history',{token:member.token,limit:20});assert.equal(rows.length,count)
  assert.equal((await invoke('ingest_receipts',{token:member.token,limit:20})).length,count)
  await assert.rejects(()=>page.evaluate(({token,bytes})=>window.__TAURI_INTERNALS__.invoke('ingest_package_preview',new Uint8Array(bytes),{headers:{'x-healthdesk-token':token}}),{token:member.token,bytes}))
  f=await invoke('leave',{token:member.token})
  await refuse('ingest_history',{token:member.token,limit:20})
 }
 await invoke('logout');f=await invoke('authenticate',{username:'SyntheticR2Other',pass,register:true})
 const other=await invoke('enter',{token:f.token,member:f.selfMemberId})
 assert.deepEqual(await invoke('ingest_history',{token:other.token,limit:20}),[])
 await invoke('logout')
 assert.deepEqual(errors,[])
 console.log('PASS IA-5 native R2 three-slot receipt/replay, same-name explicit target, cancel, cross-account history isolation')
}

// IA-4 actual native smoke, isolated from real archives. Build the explicit
// safety-card-candidate feature to additionally exercise the safety-card L/U path.
async function familyBackupFlow(){
 await launch()
 const invoke=(cmd,args={})=>page.evaluate(({cmd,args})=>window.__TAURI_INTERNALS__.invoke(cmd,args),{cmd,args})
 const key=()=>randomUUID().replaceAll('-','')
 const refuse=async(cmd,args)=>assert.rejects(()=>invoke(cmd,args))
 let f=await invoke('authenticate',{username:'SyntheticFamilySource',pass,register:true})
 f=await invoke('add_member',{token:f.token,name:'Selected child',role:'child',source:'',pass:'',label:'B'})
 f=await invoke('add_member',{token:f.token,name:'Not selected',role:'relative',source:'',pass:'',label:'C'})
 const child=f.members.find(m=>m.name==='Selected child')
 assert(child)
 const source=f.accountId,selected=[f.selfMemberId,child.id],lotId=key(),doseId=key()
 const lot={category:'medicine',name:'Synthetic family lot',owner:'All',batch:'A2',
  purchased:'2001-01-01',opened:'',expires:'2099-01-01',location:'Synthetic drawer',unit:'box',balance:'3.5'}
 await invoke('save_household_cabinet',{token:f.token,change:{operation:key(),id:lotId,expected:0,action:'create',reason:'',lot}})
 await refuse('cabinet_links',{token:f.token})
 let member=await invoke('enter',{token:f.token,member:f.selfMemberId})
 const row={kind:'medication',name:'Individual synthetic dose',date:'2024-01-05',time:'12:00',zone:'UTC',offset:0,
  utc:'2024-01-05T12:00:00Z',dose:'0.5',frequency:'',start:'',end:'',adherence:'unknown',stop:'',note:'',links:[]}
 await invoke('save_medication',{token:member.token,change:{id:doseId,operation:key(),expected:0,action:'create',reason:'',row}})
 const link={operation:key(),doseId,lotId,expected:0,linked:true,reason:'Synthetic reference only'}
 let linked=await invoke('save_cabinet_link',{token:member.token,change:link})
 assert.equal(linked.links.filter(v=>v.linked).length,1)
 assert.equal((await invoke('save_cabinet_link',{token:member.token,change:link})).links.filter(v=>v.linked).length,1)
 assert.equal((await invoke('read_household_cabinet',{token:member.token})).items[0].lot.balance,'3.5')
 const independent='Synthetic-private-card-secret!'
 const candidate=await invoke('safety_candidate_enabled')
 if(process.env.HEALTHDESK_EXPECT_SAFETY_CANDIDATE==='1')assert.equal(candidate,true)
 if(process.env.HEALTHDESK_EXPECT_SAFETY_CANDIDATE==='0')assert.equal(candidate,false)
 let recovery='',oldNonce=''
 const card={contacts:[],allergies:[],notes:'Synthetic private card restore comparison'}
 if(candidate){
  recovery=await invoke('safety_init',{token:member.token,pass:independent})
  await refuse('safety_authorize',{token:member.token,secret:pass,recovery:false})
  oldNonce=await invoke('safety_authorize',{token:member.token,secret:independent,recovery:false})
  const b=await invoke('safety_view',{token:member.token,nonce:oldNonce})
  const change={stamp:b.stamp,action:'create',id:'',text:'',card,reason:''}
  const ticket=await invoke('safety_prepare_write',{token:member.token,nonce:oldNonce,operation:key(),change,secret:independent,recovery:false})
  await refuse('safety_confirm_write',{token:member.token,ticket,change:{...change,card:{...card,notes:'Tampered synthetic card'}}})
  await refuse('safety_confirm_write',{token:member.token,ticket,change})
  const fresh=await invoke('safety_prepare_write',{token:member.token,nonce:oldNonce,operation:key(),change,secret:independent,recovery:false})
  await invoke('safety_confirm_write',{token:member.token,ticket:fresh,change})
  await invoke('safety_revoke',{token:member.token,nonce:oldNonce})
  await refuse('safety_view',{token:member.token,nonce:oldNonce})
 }else await refuse('safety_status',{token:member.token})
 f=await invoke('leave',{token:member.token})
 member=await invoke('enter',{token:f.token,member:child.id})
 assert.equal((await invoke('cabinet_links',{token:member.token})).links.length,0)
 f=await invoke('leave',{token:member.token})
 const backupId=await invoke('backup_family',{token:f.token,memberIds:selected,omittedUnavailable:[],pass:backupPass})
 assert.match(backupId,/^[0-9a-f]{32}$/)
 assert((await invoke('list_family_backups',{token:f.token})).includes(backupId))
 await refuse('preview_family_backup',{token:f.token,id:backupId,pass:'Wrong-synthetic-123!'})
 const scope=await invoke('preview_family_backup',{token:f.token,id:backupId,pass:backupPass})
 assert.equal(scope.members.length,2)
 assert.equal(scope.includesHouseholdCabinet,true)
 assert(!JSON.stringify(scope).includes('Not selected')&&!JSON.stringify(scope).includes('Synthetic private card restore comparison'))
 const newPass='Synthetic-restored-login-123!'
 const args={token:f.token,id:backupId,pass:backupPass,newUsername:'SyntheticFamilyRestored',newPass,expectedDigest:scope.digest}
 await refuse('restore_family',{...args,expectedDigest:'0'.repeat(64)})
 const receipt=await invoke('restore_family',args)
 assert.notEqual(receipt.accountId,source)
 assert.equal(receipt.members.length,2)
 assert(receipt.members.every(m=>m.sourceMemberId!==m.targetMemberId))
 await refuse('restore_family',args)
 assert.equal((await invoke('read_household_cabinet',{token:f.token})).items[0].id,lotId)
 await invoke('logout')
 f=await invoke('authenticate',{username:args.newUsername,pass:newPass,register:false})
 assert.equal(f.accountId,receipt.accountId)
 assert.equal(f.members.length,2)
 const restoredLot=(await invoke('read_household_cabinet',{token:f.token})).items[0]
 assert.notEqual(restoredLot.id,lotId);assert.equal(restoredLot.lot.balance,'3.5')
 member=await invoke('enter',{token:f.token,member:f.selfMemberId})
 assert(member.medications.some(v=>v.edit.id===doseId))
 assert.equal((await invoke('cabinet_links',{token:member.token})).links.length,0)
 if(candidate){
  await refuse('safety_view',{token:member.token,nonce:oldNonce})
  await refuse('safety_authorize',{token:member.token,secret:newPass,recovery:false})
  const nonce=await invoke('safety_authorize',{token:member.token,secret:recovery,recovery:true})
  const b=await invoke('safety_view',{token:member.token,nonce})
  assert.equal(b.records.length,1)
  assert.deepEqual(b.records[0].revisions.map(r=>r.card),[card])
  await invoke('safety_revoke',{token:member.token,nonce})
 }
 await invoke('logout')
 assert.deepEqual(errors,[])
 console.log('PASS IA-4 real native family backup/explicit isolated restore, per-member cabinet links, preserved stock and new IDs; safety candidate L/U tested:',candidate)
}

async function privacyFlow(){
 await launch()
 assert.equal(await page.evaluate(()=>window.__TAURI_INTERNALS__.invoke('preview_enabled')),false)
 const marker='HD-SYNTHETIC-'+randomUUID()
 let logged=false,external=false
 page.on('console',msg=>{if(msg.text().includes(marker))logged=true})
 page.on('request',request=>{
  const url=new URL(request.url())
  if(['http:','https:','ws:','wss:'].includes(url.protocol)&&!['tauri.localhost','ipc.localhost'].includes(url.hostname))external=true
 })
 const check=async hidden=>{
  const result=await page.evaluate(async marker=>({
   stored:JSON.stringify([localStorage,sessionStorage,document.cookie]).includes(marker),
   databases:(await indexedDB.databases()).length,
   caches:(await caches.keys()).length,
   visible:document.body.textContent.includes(marker)||[...document.querySelectorAll('input,textarea')].some(e=>e.value.includes(marker))
  }),marker)
  assert.deepEqual(result,{stored:false,databases:0,caches:0,visible:!hidden})
 }
 await signIn(true)
 await chooseMember()
 await click('[data-test=quick]')
 await fill('.t-drawer input.t-input__inner:not([readonly])','121','77')
 await fill('.t-drawer textarea',marker)
 await click('[data-test=save]')
 await page.waitForSelector('.event')
 await click('.event')
 await page.getByText(marker,{exact:true}).first().waitFor()
 await check(false)
 await page.keyboard.press('Escape')
 await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
 await clickChrome('workspace-lock')
 await page.waitForSelector('[data-test=locked-password] input')
 await check(true)
 await fill('[data-test=locked-password] input',pass)
 await click('[data-test=resume-locked]')
 await page.waitForSelector('.event')
 await click('[data-test=family]')
 await click('[data-test=add-member]')
 await fill('[data-test=member-name] input','Other')
 await page.locator('.gate select').selectOption('child')
 await click('.gate button[type=submit]')
 await page.waitForSelector('.person:nth-child(2)')
 await chooseMember(1)
 await check(true)
 assert.equal(await page.locator('.event').count(),0)
 assert(!logged&&!external&&!errors.length)
 await stop()
 const patterns=['utf8','utf16le'].map(encoding=>Buffer.from(marker,encoding))
 let files=0
 function scan(root){
  for(const e of fs.readdirSync(root,{withFileTypes:true})){
   const file=path.join(root,e.name)
   if(e.isDirectory())scan(file)
   if(!e.isFile())continue
   const data=fs.readFileSync(file)
   assert(!patterns.some(pattern=>data.includes(pattern)),'Synthetic note found in '+path.relative(dir+'-wv',file))
   files++
  }
 }
 scan(dir)
 scan(dir+'-wv')
 console.log('PASS: synthetic note absent after lock and switch, no storage or console hit, no external page requests, scanned files',files)
}

async function d5WeekFlow(){
 await launch()
 await require('./d5-week.cjs')(page,pass,backupPass)
 await signIn(false,'D5 synthetic household')
 await chooseMember()
 await require('./d5-desktop.cjs').verifyBusinessCalendar(page)
 assert.deepEqual(errors,[])
}
async function weekFlow(){
 await launch()
 await require('./p2-week.cjs')(page,pass,backupPass)
 await signIn()
 await chooseMember()
 if(process.env.HEALTHDESK_D5==='1')await require('./d5-desktop.cjs')(page)
 for(const lang of ['zh','en'])for(const theme of ['light','dark']){
  await clickChrome('workspace-settings')
  await settingsUi.appearance(page,lang,theme)
  await settingsUi.closeSettings(page)
  await page.waitForSelector('html[lang^='+lang+'][theme-mode='+theme+']')
  await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
  await todayReturn()
 }
 console.log('PASS: 16 today-calendar returns, historical cutoff, filters, focus and explicit selected date')
 assert.deepEqual(errors,[])
}

// Candidate only. Keep the recovery code inside the isolated WebView.
async function safetyCardFlow(){
 await launch()
 const by=name=>page.locator('[data-test="'+name+'"]')
 const push=name=>by(name).click()
 const independent='Synthetic-independent-card-2026!'
 const note='Synthetic WebView2 safety note'
 await click('.gate .segment button:nth-child(2)')
 await fill('[data-test=username] input','SyntheticSafety')
 await fill(passwords,pass,pass)
 await click('.gate button[type=submit]')
 await chooseMember()
 await push('workspace-settings')
 await settingsUi.category(page,'privacy')
 await push('safety-candidate-open')
 await by('safety-secret').fill(independent)
 await by('safety-again').fill(independent)
 await push('safety-init')
 await by('safety-recovery-code').waitFor()
 await page.evaluate(()=>{
  const field=document.querySelector('[data-test=safety-secret]')
  field.value=document.querySelector('[data-test=safety-recovery-code]').textContent
  field.dispatchEvent(new Event('input',{bubbles:true}))
 })
 await push('safety-unlock')
 await push('safety-edit')
 assert.equal(await by('safety-recovery-code').count(),0)
 await by('sc-notes').fill(note)
 await push('sc-save')
 await by('safety-proof').fill(pass)
 await push('safety-prepare')
 await by('safety-candidate').getByRole('alert').waitFor()
 assert.equal(await by('safety-confirm').count(),0)
 await by('safety-proof').fill(independent)
 await push('safety-prepare')
 await push('safety-confirm')
 const card=by('safety-candidate')
 const original=fs.readFileSync(path.join(__dirname,'../p0/fixtures/ocr-table.png'))
 const name='SyntheticEvidence.png'
 const approve=async()=>{
  await by('safety-proof').fill(independent)
  await push('safety-prepare')
  await push('safety-confirm')
 }
 await card.getByRole('button',{name:/PNG/}).click()
 await by('safety-file').setInputFiles({name,mimeType:'image/png',buffer:original})
 await by('safety-reason').fill('Synthetic attachment')
 await card.locator('form button[type=submit]').click()
 const preview=card.locator('img[src^="blob:"]')
 await preview.waitFor()
 await approve()
 await push('safety-preview')
 await preview.waitFor()
 assert(await preview.evaluate(async img=>{await img.decode();return img.naturalWidth>0}))
 const outputs=()=>fs.readdirSync(dir,{recursive:true}).filter(f=>f.split(path.sep).includes('exports')&&f.endsWith('.json'))
 for(const fileOnly of [false,true]){
  const before=outputs()
  await push('safety-export')
  if(fileOnly)await card.getByRole('checkbox',{name:/SyntheticEvidence/}).check()
  else await by('safety-export-body').check()
  await by('safety-export-reviewed').check()
  await push('safety-export-review')
  await by('safety-proof').fill(independent)
  await push('safety-prepare')
  await by('safety-confirm').waitFor()
  assert.deepEqual(outputs(),before)
  await push('safety-confirm')
  await card.getByRole('status').filter({hasText:'.json'}).waitFor()
  const added=outputs().filter(f=>!before.includes(f))
  assert.equal(added.length,1)
  const raw=fs.readFileSync(path.join(dir,added[0]),'utf8')
  const result=JSON.parse(raw)
  assert.equal(result.format,'healthdesk-private-export-v1')
  assert.equal(raw.includes(note),!fileOnly)
  assert.equal(raw.includes(name),fileOnly)
  assert.equal(result.entries.length,fileOnly?1:0)
  if(fileOnly)assert(Buffer.from(result.entries[0].data,'base64').equals(original))
 }
 const verifyAndRevoke=async()=>{
  await by('sc-view').getByText(note).first().waitFor()
  await push('safety-revoke')
  await by('safety-secret').waitFor()
  assert.equal(await by('sc-view').count(),0)
  assert.equal(await preview.count(),0)
 }
 await verifyAndRevoke()
 await page.setViewportSize({width:853,height:480})
 await by('safety-secret').fill(independent)
 await push('safety-unlock')
 await verifyAndRevoke()
 assert.deepEqual(errors,[])
 console.log('PASS native safety card setup, independent proof, write, revoke and narrow-window reauthorization')
}
async function w12PressureFlow(){
 // A separate test-only executable seeds a new random namespace, never a renderer command.
 const seed=require('node:child_process').spawnSync('cargo',['test','--offline','--locked','--manifest-path',path.join(__dirname,'core','Cargo.toml'),'--features','p4-w12-history-candidate','--lib','--','w12_capacity_pressure','--ignored'],{windowsHide:true,encoding:'utf8',env:{...process.env,HD_W12_PRESSURE_SEED:id}})
 assert.equal(seed.status,0,seed.stderr?.slice(-300))
 assert.match(seed.stdout,/1 passed/)
 const at=name=>page.locator('[data-test="'+name+'"]')
 async function enter(){
  await launch();await signIn(false,'W12 capacity');await chooseMember()
  await at('p4-weather-launch').click()
  await at('w12-history').waitFor()
 }
 async function measure(button,visible){
  return page.evaluate(async([button,visible])=>{
   const find=id=>document.querySelector('[data-test="'+id+'"]')
   const start=performance.now()
   find(button).click()
   do{
    await new Promise(ok=>requestAnimationFrame(ok))
    const el=find(visible)
    if(el&&el.getClientRects().length&&el.closest('fieldset')?.disabled===false){
     el.scrollIntoView({block:'nearest',behavior:'instant'})
     await new Promise(ok=>requestAnimationFrame(ok))
     const r=el.getBoundingClientRect()
     if(r.top>=innerHeight||r.bottom<=0)throw Error('offscreen')
     return Math.round(performance.now()-start)
    }
   }while(performance.now()-start<10000)
   throw Error('missing '+visible)
  },[button,visible])
 }
 for(const cold of [false,true]){
  const rows=[],details=[]
  for(let i=0;i<30;i++){
   if(cold||i===0)await enter()
   rows.push(await measure('w12-history','w12-row'))
   details.push(await measure('w12-row','w12-fact'))
   console.log('w12-screen',cold,i,rows.at(-1),details.at(-1))
   if(cold||i===29){await stop();browser=undefined;processHandle=undefined;page=undefined}
   else await at('w12-now').click()
  }
  for(const [query,values] of Object.entries({rows,details})){
   values.sort((a,b)=>a-b)
   console.log(JSON.stringify({cold,query,p50:values[14],p95:values[28],max:values[29]}))
   assert(values[28]<=300)
  }
 }
 assert.deepEqual(errors,[])
}
async function w12Flow(){
 await launch()
 await signIn(true,'W12 Synthetic')
 const {token}=await chooseMemberForConflict()
 const closed=await page.evaluate(async token=>{
  const invoke=window.__TAURI_INTERNALS__.invoke
  const cap=await invoke('p4_weather_service_capabilities')
  const retired=await Promise.all(['p4_weather_credentials_available','p4_commercial_weather_available','p4_weather_live_available','p4_air_live_available'].map(k=>invoke(k)))
  const deny=async(command,request)=>{try{await invoke(command,{token,request});return 'unexpected-success'}catch(e){return e?.code}}
  return {cap,retired,prepare:await deny('p4_weather_service_prepare',{providerId:'qweather',cityId:'shenzhen',product:'current'}),start:await deny('p4_weather_service_start',{ticket:'synthetic-unissued',confirmed:true})}
 },token)
 assert.equal(closed.cap.mode,'disabled')
 for(const name of ['runtimeAvailable','actualAuthorization','display','operationalCache','archiveNew','privateBackup','authorizedFamilyRestore','derivedExport'])assert.equal(closed.cap[name],false)
 for(const name of ['allowedProviders','allowedCities','allowedProducts'])assert.deepEqual(closed.cap[name],[])
 assert.deepEqual(closed.retired,[false,false,false,false])
 assert.equal(closed.prepare,'internal.unavailable')
 assert.equal(closed.start,'internal.unavailable')
 console.log('PASS application weather default deny and retired direct transports')
 await add()
 const at=id=>page.locator('[data-test="'+id+'"]')
 await at('p4-open-weather').click()
 await at('p4-city').selectOption('shenzhen')
 await at('p4-weather-enabled').check()
 await at('p4-save-device').click()
 await page.waitForFunction(()=>document.querySelector('[data-test=p4-weather] [role=status]')?.textContent.match(/已确认|Saved/))
 await settingsUi.closeSettings(page)
 await at('p4-weather-launch').click()
 await at('p4-wb-city').waitFor()
 await at('w12-history').click()
 await at('w12-empty').waitFor()
 await at('w12-toggle').click()
 await at('w12-receive').click()
 await at('w12-pick').click()
 await at('w12-panel').locator('input[type=checkbox]').first().check()
 await at('w12-prepare').click()
 await at('w12-cancel').click()
 await at('w12-prepare').click()
 await at('w12-confirm').click()
 await at('w12-result').waitFor()
 assert.match(await at('w12-fact').innerText(),/0 °C/)
 // H41: synthetic history must not leak through normal member summary or outputs.
 const factText=await at('w12-fact').innerText()
 const marker=factText.match(/fixture-\d+/)?.[0]
 assert(marker,'Expected unique native source revision')
 const forbid=text=>{assert(!text.includes(marker),'Weather source revision leaked');assert(!text.includes('healthdesk-owned-fixture'),'Weather provider leaked')}
 await click('[data-test=visit]')
 await page.waitForSelector('.visit-paper tbody tr')
 forbid(await page.locator('.visit-paper').innerText())
 await page.evaluate(()=>{window.print=()=>{window.printRequested=!!document.querySelector('.visit-paper.armed');window.printedText=document.querySelector('.visit-paper')?.textContent??''}})
 const approve=async()=>{await click('[data-test=visit-output]');await click('[data-test=visit-accept]');await page.waitForSelector('.t-dialog:visible',{state:'hidden'})}
 await approve()
 assert(await page.evaluate(()=>window.printRequested))
 forbid(await page.evaluate(()=>window.printedText))
 for(const format of ['json','csv']){
  await click('[data-test=format-'+format+']')
  await approve()
  const label=await at('exported').innerText()
  const name=label.match(/HealthDesk-[a-f0-9]+\.(csv|json)/)?.[0]
  assert(name,'Expected normal export filename')
  const files=fs.readdirSync(dir,{recursive:true}).filter(f=>f.endsWith(name))
  assert.equal(files.length,1)
  const content=fs.readFileSync(path.join(dir,files[0]),'utf8')
  forbid(content)
  if(format==='json')assert(JSON.parse(content).records.length>=1)
  else assert(content.startsWith('\ufeff')&&content.length>40)
 }
 console.log('W12 H41 partial: actual visit summary, print output, CSV and JSON omit native weather source marker; normal records present')
 await click('aside nav button:first-child')
 await at('p4-weather-launch').click()
 await at('p4-wb-city').waitFor()
 await at('w12-history').click()
 await at('w12-row').click()
 assert((await at('w12-fact').innerText()).includes(marker))
 await clickChrome('workspace-lock')
 await page.waitForSelector('[data-test=locked-password] input')
 assert.equal(await at('w12-panel').count(),0)
 forbid(await page.locator('body').innerText())
 const persisted=await page.evaluate(()=>JSON.stringify([localStorage,sessionStorage,document.cookie]));forbid(persisted)
 await fill('[data-test=locked-password] input',pass)
 await click('[data-test=resume-locked]')
 await page.waitForSelector('#app')
 await at('p4-weather-launch').click()
 await at('p4-wb-city').waitFor()
 await at('w12-history').click()
 await at('w12-row').click()
 assert((await at('w12-fact').innerText()).includes(marker))
 console.log('W12 app lock/unlock: old history DOM absent while locked and committed history retained on reopen')
 // W12 targeted physical Windows A/B/A isolation regression, synthetic members only.
 await click('[data-test=family]')
 await click('[data-test=add-member]')
 await fill('[data-test=member-name] input','W12 Isolated B')
 await page.locator('.gate select').selectOption('child')
 await click('.gate button[type=submit]')
 await page.waitForSelector('.person:nth-child(2)')
 await chooseMember(1)
 await at('p4-weather-launch').click()
 await at('p4-wb-city').waitFor()
 await at('w12-history').click()
 await at('w12-empty').waitFor()
 assert.equal(await at('w12-row').count(),0,'B must not see A history')
 assert.equal(await at('w12-receive').count(),0,'B must not inherit A enablement')
 await click('[data-test=family]')
 await chooseMember()
 await at('p4-weather-launch').click()
 await at('p4-wb-city').waitFor()
 await at('w12-history').click()
 await at('w12-row').waitFor()
 assert.equal(await at('w12-row').count(),1,'A must retain exactly its own history')
 await at('w12-row').click()
 await at('w12-fact').waitFor()
 assert.match(await at('w12-fact').innerText(),/55 %/)
 console.log('W12 REAL_WINDOWS A/B/A member history and enablement isolation passed')
 await at('w12-now').click()
 await at('w12-history').click()
 await at('w12-toggle').click()
 await at('w12-row').click()
 assert.match(await at('w12-fact').innerText(),/55 %/)
 await at('w12-links').click()
 await at('w12-resolve').waitFor()
 await at('w12-unlink').click()
 await at('w12-confirm').click()
 await at('w12-state').waitFor()
 await at('w12-state').click()
 await at('w12-confirm').click()
 await at('w12-result').waitFor()
 assert.equal(await at('w12-state').count(),0)
 console.log('W12 synthetic registration, cancel, confirm, reopen, disable and void passed')
}
async function v2Flow(){
 await launch()
 const out=fs.mkdtempSync(path.join(os.tmpdir(),'hd-v2-review-'))
 console.log(out)
 const capture=async name=>{
  await delay(380)
  await page.screenshot({path:path.join(out,name+'.png')})
  assert(await page.evaluate(()=>[document.body,document.querySelector('main')].every(n=>n.scrollWidth<=n.clientWidth+1)),name)
 }
 await capture('login')
 await page.setViewportSize({width:853,height:480})
 await click('.gate .link')
 await capture('login-compact-en')
 await click('.gate .link')
 await page.setViewportSize({width:1440,height:900})
 await click('.gate .segment button:nth-child(2)')
 await capture('register')
 await click('.gate .segment button:first-child')
 await signIn(true)
 await chooseMember()
 await add()
 await click('[data-test=body-view]')
 await click('[data-test=body-edit]')
 await page.locator('.body-panel dialog select').selectOption('female')
 await fill('.body-panel dialog input','86','68.2','92','165')
 await click('.body-panel dialog .primary')
 await page.waitForSelector('.body-panel dialog',{state:'hidden'})
 await click('[data-test=activity]')
 await click('[data-test=activity-new]')
 await fill('[data-test=activity-start]','06:00')
 await fill('[data-test=activity-end]','06:45')
 await fill('[data-test=steps]','4200')
 await fill('[data-test=distance]','3.040')
 await click('[data-test=activity-save]')
 await page.waitForSelector('[data-test=activity-item]')
 await click('aside nav button:first-child')
 for(const lang of ['zh','en'])for(const theme of ['light','dark']){
  await page.setViewportSize({width:1440,height:900})
  await clickChrome('workspace-settings')
  await settingsUi.appearance(page,lang,theme)
  await settingsUi.closeSettings(page)
  await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
  for(const [width,height] of [[1440,900],[853,480]]){
   await page.setViewportSize({width,height})
   const suffix='-'+width+'-'+lang+'-'+theme
   await click('.views button:first-child')
   await page.waitForSelector('#plot svg')
   await capture('trend'+suffix)
   await click('[data-test=body-view]')
   await page.waitForSelector('.body-panel [data-test=body-edit]:enabled')
   await click('.body-panel .segment button:nth-child(2)')
   const labels=page.locator('[data-test^=atlas-mark-]')
   await labels.first().waitFor()
   assert(await labels.evaluateAll(nodes=>{
    const boxes=nodes.map(el=>el.getBoundingClientRect())
    return boxes.length===11&&boxes.every((a,i)=>boxes.slice(i+1).every(b=>
     a.right<=b.left||b.right<=a.left||a.bottom<=b.top||b.bottom<=a.top))
   }),'Overlapping body labels '+suffix)
   await capture('regions'+suffix)
   await click('.body-panel .segment button:first-child')
   await page.waitForFunction(()=>document.querySelector('.atlas').innerText.includes('68.2'))
   await capture('body'+suffix)
   await click('[data-test=activity-view]')
   await capture('activity'+suffix)
   const brand=page.locator('[data-test=window-chrome] .brand-mark img:visible')
   assert.equal(await brand.count(),1,'Window brand '+suffix)
   assert(await brand.evaluate(img=>img.complete&&img.naturalWidth>0),'Loaded brand '+suffix)
   assert(await page.evaluate(()=>{
    const tracks=[...document.querySelectorAll('.activity-grid .track')]
    return tracks.length===7&&tracks.some(t=>t.querySelector('.fill').offsetHeight>0)&&tracks.every(t=>t.clientWidth===t.querySelector('.fill').offsetWidth)
   }))
  }
 }
 await page.setViewportSize({width:1440,height:900})
 for(let i=2;i<=11;i++){
  await click('aside nav button:nth-child('+i+')')
  await capture('module-'+i)
 }
 assert.deepEqual(errors,[])
 console.log('PASS V2 gate, registration, encrypted dimensions, active step tracks, modules and layouts')
}
// Real Windows WebView2 smoke, with a fresh synthetic account only.
async function settingsCenterNativeFlow(){
 fs.mkdirSync(path.join(__dirname,'out'),{recursive:true})
 await launch();await signIn(true,'S4 Synthetic');await chooseMember()
 const at=id=>page.locator('[data-test="'+id+'"]')
 const category=id=>settingsUi.category(page,id)
 await settingsUi.openSettings(page,'general')
 assert.equal(await at('sc-start-page').inputValue(),'overview')
 assert.equal(await at('sc-restore-window').isChecked(),false)
 await category('privacy');await at('sc-network-summary').waitFor()
 await category('appearance');await at('sc-member-view').waitFor()
 await at('sc-density').selectOption('compact')
 await at('sc-back').click();await at('settings-center').waitFor({state:'hidden'})
 await settingsUi.openSettings(page,'appearance')
 assert.equal(await at('sc-density').inputValue(),'compact')
 await at('sc-reset-device').click();await at('sc-reset-confirm').click()
 await page.waitForFunction(()=>document.querySelector('[data-test=sc-density]')?.value==='standard')
 await category('devices');await at('sc-ocr-cpu').waitFor()
 await category('data');await at('sc-last-backup').waitFor()
 await category('update');await at('sc-update-status').waitFor()
 await at('sc-program-reload').click()
 assert.equal(await at('sc-update-status').getAttribute('data-enabled'),'false')
 assert.equal(await at('sc-row-update.install').count(),0)
 await category('about');await at('sc-section-about').waitFor()
 await shot('settings-center-native')
 await at('sc-back').click();await at('settings-center').waitFor({state:'hidden'})
 assert.deepEqual(errors,[])
 console.log('PASS S4 isolated native WebView2 settings: default scope, preference persistence/reset, privacy, OCR, backup and disabled updater')
}

// P4 local configuration only. The actual debug binary uses a random isolated account/root;
// no real provider, Key, GPS or health records are read/sent in this smoke.
async function assertArchiveUnavailable(){
 const blocked=await page.evaluate(async()=>{
  const token='synthetic-invalid-token'
  const commands=[
   ['save_p4_analysis',{token,taskId:'0'.repeat(32)}],
   ['p4_analysis_history',{token,before:0}],
   ['p4_analysis_detail',{token,seq:1,nonce:null}],
   ['p4_analysis_detail',{token,seq:1,nonce:'0'.repeat(32)}],
   ['delete_p4_analysis',{token,seq:1,deleteTicket:'0'.repeat(32)}]
  ]
  return Promise.all(commands.map(async([cmd,args])=>{
   try{await window.__TAURI_INTERNALS__.invoke(cmd,args);return 'unexpected-success'}catch(e){return e?.code}
  }))
 })
 assert.deepEqual(blocked,Array(5).fill('ai.permissionDenied'))
}
async function p4ForecastFlow(){
 await launch()
 await signIn(true,'Forecast Synthetic')
 await chooseMember()
 const at=id=>page.locator('[data-test="'+id+'"]')
 const card=at('forecast')
 const external=[]
 page.on('request',request=>{
  const url=new URL(request.url())
  if(['https:','http:'].includes(url.protocol)&&!['tauri.localhost','ipc.localhost'].includes(url.hostname))external.push(url.hostname)
 })
 const denied=await page.evaluate(async()=>{
  try{await window.__TAURI_INTERNALS__.invoke('p4_forecast_smoke',{token:'invalid'});return false}
  catch(e){return e?.code==='session.locked'}
 })
 assert.equal(denied,true)
 await at('p4-open-weather').click()
 await at('p4-city').selectOption('shenzhen')
 await at('p4-weather-enabled').check()
 await at('p4-save-device').click()
 await page.waitForFunction(()=>document.querySelector('[data-test=p4-weather] [role=status]')?.textContent.match(/已确认|Saved/))
 await settingsUi.closeSettings(page)
 const summary=at('forecast-summary')
 async function checkHome(pattern){
  await summary.filter({hasText:pattern}).waitFor()
  assert.equal(await card.count(),0)
  assert(await summary.evaluate(e=>e.getBoundingClientRect().right<=innerWidth+1&&e.scrollWidth<=e.clientWidth+1))
  await at('p4-weather-launch').press('Enter')
  await summary.waitFor({state:'detached'})
 }
 await checkHome(/23 °C/)
 for(const [lang,theme,width,height] of [['zh','light',1440,900],['en','dark',853,480]]){
  await clickChrome('workspace-settings')
  await settingsUi.appearance(page,lang,theme)
  assert.equal(await card.count(),0)
  await settingsUi.closeSettings(page)
  await page.setViewportSize({width,height})
  await at('fc-current').waitFor()
  assert.match(await card.innerText(),lang==='zh'?/合成预览/:/Synthetic preview/)
  assert.match(await at('fc-current').innerText(),/23 °C/)
  assert.equal(await card.locator('li').count(),24)
  assert.match(await card.locator('li').first().innerText(),/0\.125 mm/)
  assert.match(await card.locator('li').nth(1).innerText(),/—/)
  assert.equal(await card.locator('tbody tr').count(),7)
  assert(await card.evaluate(e=>e.scrollWidth<=e.clientWidth+1&&e.getBoundingClientRect().right<=innerWidth+1))
  await card.locator('ol').press('End')
  await page.waitForFunction(()=>document.querySelector('.forecast ol').scrollLeft>0)
  const days=card.locator('.day-choice')
  await days.last().press('Enter')
  await at('fc-hourly').getByRole('status').filter({hasText:/范围内|outside/}).waitFor()
  assert.equal(await card.locator('li').count(),0)
  await days.first().click()
  await card.locator('li').first().waitFor()
  assert.equal(await days.first().getAttribute('aria-pressed'),'true')
  await at('fc-all').click()
  assert.equal(await card.locator('li').count(),24)
  const alerts=at('fc-alerts')
  for(const state of ['active','withdrawn','ended'])assert.equal(await alerts.locator('[data-state='+state+']').count(),1)
  assert.match(await alerts.innerText(),/Demo weather office/)
  assert.match(await alerts.innerText(),/仅限城市参考点|City reference point only/)
  console.log('PASS WebView2 forecast',lang,theme,width,height)
 }
 await at('wb-edit').click()
 await at('wb-city-beijing').check()
 await at('wb-star-shenzhen').check()
 assert.match(await card.innerText(),/Shenzhen/)
 await at('wb-save').click()
 await at('fc-hourly').getByRole('status').filter({hasText:/unavailable/}).waitFor()
 assert.match(await card.innerText(),/Beijing/)
 assert.match(await at('fc-current').innerText(),/-4 °C/)
 assert.equal(await card.locator('.day-choice').count(),0)
 assert.match(await at('fc-alerts').innerText(),/status unknown/)
 assert.equal(await at('fc-alerts').locator('article').count(),0)
 assert.equal(await card.locator('li').count(),0)
 assert.equal(await card.locator('tbody tr').count(),7)
 await at('back-overview').click()
 await checkHome(/Beijing.*-4 °C/)
 await at('wb-quick-shenzhen').click()
 await at('wb-save').click()
 await card.locator('li').first().waitFor()
 for(const paused of [true,false]){
  await at('p4-wb-configure').click()
  await settingsUi.category(page,'privacy')
  await at('p4-pause').setChecked(paused)
  await at('p4-save-device').click()
  await page.waitForFunction(()=>document.querySelector('[data-test=p4-privacy] [role=status]')?.textContent.match(/已确认|Saved/))
  await settingsUi.closeSettings(page)
  if(paused){
   await page.waitForSelector('[data-test=p4-wb-status][data-state=paused]')
   assert.equal(await card.count(),0)
   await at('back-overview').click()
   await checkHome(/paused/)
  }else{
   await card.locator('li').first().waitFor()
   await at('back-overview').click()
   await checkHome(/Shenzhen.*23 °C/)
   await at('fc-current').waitFor()
  }
 }
 // Delay only delivery of the real native result, never replace the command or its input.
 await page.evaluate(()=>{
  document.documentElement.setAttribute('data-hold-forecast','')
  window.addEventListener('forecast-held',()=>window.forecastHeld=true,{once:true})
 })
 await at('p4-wb-reread').click()
 await page.waitForFunction(()=>window.forecastHeld===true)
 await clickChrome('workspace-lock')
 await page.waitForSelector('.gate')
 await page.evaluate(async()=>{
  window.dispatchEvent(new Event('forecast-release'))
  await new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)))
 })
 assert.equal(await card.count(),0)
 assert.equal(await at('p4-wb-city').count(),0)
 assert.deepEqual(external,[])
 assert.deepEqual(errors,[])
 console.log('PASS real forecast IPC, draft and favorites, partial response, pause, lock and late delivery')
}

// M3: run on explicitly built debug default/candidate EXE with an isolated synthetic member.
async function m3Flow(){
 const candidate=mode==='m3-candidate'
 fs.mkdirSync(path.join(__dirname,'out'),{recursive:true})
 const seed=require('node:child_process').spawnSync('cargo',['test','--locked','--manifest-path',path.join(__dirname,'core','Cargo.toml'),'--features','mobile-r3-candidate','--lib','m3_synthetic_desktop_seed'],{
  env:{...process.env,HD_M3_NEW_TEST_ID:id},windowsHide:true,timeout:180000
 })
 assert.equal(seed.status,0,'Fresh synthetic account creation failed')
 const query=JSON.parse(fs.readFileSync(path.join(dir,'m3-synthetic.json'),'utf8'))
 await launch()
 await signIn(false,'M3 synthetic')
 const by=k=>page.locator('[data-test="'+k+'"]')
 if(candidate){
  await by('r3-family-menu').press('Enter')
  await by('r3-pause').waitFor()
  assert(await by('r3-new').isDisabled())
  assert(!(await by('r3-family').innerText()).includes('62.4007'))
  await by('r3-family-back').click()
 }else assert.equal(await by('r3-family-menu').count(),0)
 const {token}=await chooseMemberForConflict()
 if(candidate){
  await by('r3Inbox').press('Enter')
  await by('r3-member-inbox').waitFor()
  assert.equal(await by('r3-inbox-row').count(),0)
 }else{
  assert.equal(await by('r3Inbox').count(),0)
  const absent=await page.evaluate(async args=>{
   try{await window.__TAURI_INTERNALS__.invoke('r3_local_receipt',args);return false}
   catch(e){return e==='Command r3_local_receipt not found'}
  },{token,query})
  assert(absent,'default must not register local comparison')
 }
 await by('externalHistory').press('Enter')
 await by('external-history-row').first().waitFor()
 assert.equal(await by('external-history-row').count(),2)
 await by('external-history-row').first().locator('summary').first().click()
 await page.getByText('62700.1',{exact:true}).first().waitFor()
 await by('external-history-receipts').press('Enter')
 await by('external-receipt-row').waitFor()
 if(candidate){
  const panel=by('local-check')
  await panel.locator('summary').press('Enter')
  for(const [key,value] of Object.entries(query))await by('check-'+key).fill(String(value))
  const submit=panel.getByRole('button'),status=panel.getByRole('status')
  await submit.press('Enter')
  await status.filter({hasText:/本机已入账|Recorded on this computer/}).waitFor()
  assert((await status.innerText()).includes('2'))
  await page.setViewportSize({width:853,height:480})
  await by('check-generation').fill('2')
  await submit.press('Enter')
  await status.filter({hasText:/无法确认|Unable to confirm/}).waitFor()
  assert(await panel.evaluate(el=>el.scrollWidth<=el.clientWidth+1))
 }else assert.equal(await by('local-check').count(),0)
 assert.deepEqual(errors,[])
}
async function q8DefaultClosureFlow(){
 fs.mkdirSync(path.join(__dirname,'out'),{recursive:true})
 await launch();await signIn(true,'Q8 Synthetic Member')
 const session=await chooseMemberForConflict(0)
 const call=(command,args={})=>page.evaluate(([name,params])=>window.__TAURI_INTERNALS__.invoke(name,params),[command,args])
 for(const command of ['device_candidate_enabled','safety_candidate_enabled','b2_candidate_enabled','p4_settings_available','p4_probe_available','p4_analysis_available','p4_analysis_send_available'])
  assert.equal(await call(command),false,command)
 assert.deepEqual(await call('p4_weather_history_available'),{read:false,saveCandidate:false})
 // The merged first-party service is registered for discovery, but actual actions
 // remain unavailable even for a valid synthetic member. Check closure before probes.
 assert.deepEqual(await call('p4_weather_service_capabilities'),{
  schemaVersion:1,mode:'disabled',runtimeAvailable:false,actualAuthorization:false,policyRevision:null,
  allowedProviders:[],allowedCities:[],allowedProducts:[],display:false,operationalCache:false,
  archiveNew:false,privateBackup:false,authorizedFamilyRestore:false,derivedExport:false,reason:'not-connected'
 })
 for(const command of ['p4_weather_providers_available','p4_weather_credentials_available','p4_commercial_weather_available',
  'p4_weather_live_available','p4_air_live_available','p4_location_available'])assert.equal(await call(command),false,command)
 assert.deepEqual(await call('p4_commercial_weather_products'),{qweather:[],weatherapi:[]})
 // A default build has no W12 command registration. Match the locked Tauri
 // response exactly: a timeout, invalid session or malformed request is not a pass.
 const historyResult=await page.evaluate(async token=>{
  try{await window.__TAURI_INTERNALS__.invoke('p4_weather_history',{token,view:null,request:'Open'});return 'unexpected success'}
  catch(e){return typeof e==='string'?e:'unexpected error shape'}
 },session.token)
 assert.equal(historyResult,'Command p4_weather_history not found')
 const updater=await call('app_update_info');assert.equal(updater.enabled,false);assert.equal(updater.lastAttempt,null)
 // GAP-02/M3: these 64 entries are absent at compile time, not runtime-denied.
 // A valid synthetic member token is forwarded; match the native not-found string exactly.
 await assertCompileIsolated(page,session.token)
 // Runtime-gated entries remain registered and must still return exact business denial codes.
 for(const [cmd,args,code] of [
  ['safety_status',{token:session.token},'private.previewUnavailable'],
  ['p4_device_settings',{token:session.token,change:null},'ai.permissionDenied'],
  ['app_update_transfer_status',{},'appUpdate.disabled'],
  ['p4_weather_service_prepare',{token:session.token,request:{providerId:'visual-crossing',cityId:'shenzhen',product:'current'}},'internal.unavailable'],
  ['p4_weather_service_start',{token:session.token,request:{ticket:'Q8-synthetic',confirmed:true}},'internal.unavailable'],
  ['p4_weather_service_cancel',{token:session.token,request:{ticket:'Q8-synthetic'}},'internal.unavailable']
 ]){
  const result=await page.evaluate(async([name,params])=>{
   try{await window.__TAURI_INTERNALS__.invoke(name,params);return 'unexpected success'}
   catch(e){return e?.code??'unexpected error shape'}
  },[cmd,args]);assert.equal(result,code,cmd)
 }
 assert.deepEqual(errors,[])
 console.log('PASS default member login, R3, private preview, safety card, P4, W12, shared weather service and updater native closure; no external requests initiated by this test')
}

async function p4SettingsNativeFlow(){
 fs.mkdirSync(path.join(__dirname,'out'),{recursive:true})
 const candidate=mode==='p4-settings-candidate'
 await launch();await signIn(true,'P4 Synthetic Config');await chooseMember()
 const at=id=>page.locator('[data-test="'+id+'"]')
 const open=async id=>settingsUi.openSettings(page,id)
 assert.equal(await page.evaluate(()=>window.__TAURI_INTERNALS__.invoke('p4_settings_available')),candidate)
 assert.equal(await page.evaluate(()=>window.__TAURI_INTERNALS__.invoke('p4_probe_available')),false)
 assert.equal(await page.evaluate(()=>window.__TAURI_INTERNALS__.invoke('p4_analysis_available')),false)
 assert.equal(await page.evaluate(()=>window.__TAURI_INTERNALS__.invoke('p4_analysis_send_available')),false)
 await assertArchiveUnavailable()
 const deniedAnalysis=await page.evaluate(async()=>{try{await window.__TAURI_INTERNALS__.invoke('p4_analysis_cancel',{token:'synthetic-invalid-token',previewId:'0'.repeat(32)});return 'unexpected-success'}catch(e){return e?.code}})
 assert.equal(deniedAnalysis,'ai.permissionDenied')
 const deniedProbe=await page.evaluate(async()=>{try{await window.__TAURI_INTERNALS__.invoke('p4_probe_status',{token:'synthetic-invalid-token',id:'0'.repeat(32),expectedRevision:1});return 'unexpected-success'}catch(e){return e?.code}})
 assert.equal(deniedProbe,'ai.permissionDenied')
 const blocked=await page.evaluate(async()=>{try{await window.__TAURI_INTERNALS__.invoke('p4_device_settings',{token:'synthetic-invalid-token',change:null});return 'unexpected-success'}catch(e){return e?.code}})
 assert.equal(blocked,candidate?'session.locked':'ai.permissionDenied')
 if(!candidate){
  await open('general')
  assert.equal(await at('sc-mobile-category').locator('option').count(),10)
  await settingsUi.category(page,'privacy')
  assert.equal(await at('sc-row-privacy.p4Pause').count(),0)
  assert.equal(await at('p4-pause').count(),0)
  assert.equal(await at('sc-nav-weather').count(),0)
  assert.equal(await at('sc-nav-ai').count(),0)
  await settingsUi.closeSettings(page)
  assert.equal(await at('p4-open-weather').count(),0)
  assert.equal(await at('p4-open-services').count(),0)
  console.log('PASS default P4 capability hidden')
  assert.deepEqual(errors,[]);return
 }
 await at('p4-open-weather').click()
 await at('p4-city').waitFor();await at('p4-city').selectOption('shenzhen')
 await at('p4-weather-enabled').check()
 await at('p4-save-device').click()
 await page.waitForFunction(()=>document.querySelector('[data-test=p4-weather] [role=status]')?.textContent.match(/已确认|Saved/))
 // Reopen after native write: control must read persisted value rather than merely
 // retaining the unsaved local draft. Backend unit coverage tests restart/CAS independently.
 await settingsUi.closeSettings(page)
 await at('p4-open-weather').click();await at('p4-city').waitFor()
 assert.equal(await at('p4-city').inputValue(),'shenzhen')
 assert.equal(await at('p4-weather-enabled').isChecked(),true)
 await settingsUi.category(page,'privacy')
 await at('p4-pause').check();await at('p4-save-device').click()
 await page.waitForFunction(()=>document.querySelector('[data-test=p4-privacy] [role=status]')?.textContent.match(/已确认|Saved/))
 await settingsUi.closeSettings(page)
 await at('p4-open-services').click();await at('p4-picker').waitFor()
 await at('p4-picker').selectOption('');await at('p4-preset').selectOption('ollama')
 await at('p4-model').fill('synthetic.v1');await at('p4-save-service').click()
 await at('p4-saved-target').waitFor()
 const profile=await at('p4-picker').inputValue()
 assert.match(profile,/^[a-f0-9]{32}$/)
 await settingsUi.closeSettings(page)
 await stop();await launch();await signIn(false,'P4 Synthetic Config');await chooseMember()
 await at('p4-open-weather').click();await at('p4-city').waitFor()
 assert.equal(await at('p4-city').inputValue(),'shenzhen')
 assert.equal(await at('p4-weather-enabled').isChecked(),true)
 await settingsUi.category(page,'privacy');await at('p4-pause').waitFor()
 assert.equal(await at('p4-pause').isChecked(),true)
 await settingsUi.closeSettings(page)
 await at('p4-weather-launch').click()
 await at('wb-edit').click()
 await at('wb-city-beijing').check()
 await at('wb-star-shenzhen').check()
 await at('wb-save').click()
 await at('p4-wb-saved').waitFor()
 assert.equal(await at('p4-wb-status').getAttribute('data-state'),'paused')
 await at('p4-wb-reread').click()
 await at('wb-quick-shenzhen').click()
 assert(await at('wb-city-shenzhen').isChecked())
 await at('wb-discard').click()
 await at('p4-wb-configure').click()
 assert.equal(await at('p4-city').inputValue(),'beijing')
 await settingsUi.closeSettings(page)
 await at('back-overview').click()
 await at('p4-open-services').click()
 await at('p4-picker').waitFor()
 await at('p4-picker').selectOption(profile)
 assert.equal(await at('p4-model').inputValue(),'synthetic.v1')
 assert.deepEqual(errors,[])
 console.log('PASS P4 local device preferences, P4 pause, synthetic no-key profile, restart retention')
}

// Actual Tauri commands in an isolated debug account. Only a local synthetic
// provider is used; the transport must send nothing before an explicit action.
async function p4RuntimeNativeFlow(){
 fs.mkdirSync(path.join(__dirname,'out'),{recursive:true})
 const http=require('node:http'),requests=[],sockets=new Set()
 const model='fixture-model'
 const server=http.createServer((req,res)=>{
  const pieces=[]
  req.on('data',v=>pieces.push(v))
  req.on('end',()=>{
   const body=Buffer.concat(pieces).toString('utf8')
   requests.push({method:req.method,url:req.url,body,authorization:req.headers.authorization,apiKey:req.headers['x-api-key']})
   const list={object:'list',data:[{object:'model',id:model}]}
   const reply={object:'chat.completion',model,choices:[{index:0,finish_reason:'stop',message:{role:'assistant',content:'TEST_OK'}}]}
   const out=JSON.stringify(req.method==='GET'?list:reply)
   res.writeHead(200,{'Content-Type':'application/json','Content-Length':Buffer.byteLength(out),'Connection':'close'})
   res.end(out)
  })
 })
 server.on('connection',s=>{sockets.add(s);s.on('close',()=>sockets.delete(s))})
 await new Promise((resolve,reject)=>{server.once('error',reject);server.listen(0,'127.0.0.1',resolve)})
 try{
  await launch()
  const invoke=(cmd,args={})=>page.evaluate(({cmd,args})=>window.__TAURI_INTERNALS__.invoke(cmd,args),{cmd,args})
  assert.equal(await invoke('p4_probe_available'),true)
  await assertArchiveUnavailable()
  assert.equal(await invoke('p4_analysis_available'),false)
  assert.equal(await invoke('p4_analysis_send_available'),false)
  const f=await invoke('authenticate',{username:'P4RuntimeSynthetic',pass,register:true})
  const token=f.token
  const draft={catalogVersion:1,presetId:'custom',protocol:'chatCompletions',authKind:'noKey',modelId:model,
   destination:{kind:'custom',origin:'http://127.0.0.1:'+server.address().port,prefix:'/v1',networkClass:'loopbackHttp'}}
  const profile=await invoke('p4_save_ai_profile',{token,id:null,expectedRevision:0,draft})
  const args={token,id:profile.id,expectedRevision:profile.revision}
  const prepare=stage=>invoke('p4_probe_prepare',{...args,stage})
  const start=(p,action)=>invoke('p4_probe_start',{token,taskId:p.taskId,action})
  const stageRow=(s,name)=>s.stages.find(r=>r.stage===name)
  assert.deepEqual(requests,[])
  const cancelled=await prepare('syntheticInference')
  assert.equal(cancelled.mayCharge,true);assert.equal(cancelled.usesKey,false)
  assert.match(cancelled.taskId,/^[0-9a-f]{32}$/)
  await invoke('p4_probe_cancel',{token,taskId:cancelled.taskId})
  await assert.rejects(()=>start(cancelled,'confirmPotentiallyBillableInference'))
  assert.deepEqual(requests,[])
  const reachable=await prepare('reachability')
  assert.equal(reachable.mayCharge,false);assert.equal(reachable.usesKey,false)
  const reach=stageRow(await start(reachable,'checkTransport'),'reachability')
  assert.equal(reach.state,'passed');assert.equal(reach.evidence,'transportReached')
  assert.deepEqual(requests,[],'reachability must send zero HTTP requests')
  const list=stageRow(await start(await prepare('listModels'),'checkModels'),'listModels')
  assert.equal(list.state,'passed');assert.equal(list.evidence,'selectedOnPage')
  assert.deepEqual(requests,[{method:'GET',url:'/v1/models',body:'',authorization:undefined,apiKey:undefined}])
  const inference=await prepare('syntheticInference')
  assert.equal(inference.mayCharge,true);assert.equal(inference.usesKey,false)
  const result=stageRow(await start(inference,'confirmPotentiallyBillableInference'),'syntheticInference')
  assert.equal(result.state,'passed');assert.equal(result.evidence,'exactSyntheticReply')
  assert.equal(requests.length,2);assert.equal(requests[1].method,'POST');assert.equal(requests[1].url,'/v1/chat/completions')
  assert.equal(requests[1].authorization,undefined);assert.equal(requests[1].apiKey,undefined)
  assert.deepEqual(JSON.parse(requests[1].body),{model,max_tokens:8,messages:[{role:'user',content:'Reply only TEST_OK.'}]})
  const old=await prepare('reachability')
  const preferences=await invoke('p4_device_settings',{token,change:null})
  const change={expectedRevision:preferences.revision,weatherEnabled:preferences.weatherEnabled,autoLocate:preferences.autoLocate,notifyAlerts:preferences.notifyAlerts,networkPaused:true,city:preferences.city,favorites:preferences.favorites,refresh:preferences.refresh}
  const paused=await invoke('p4_device_settings',{token,change})
  await assert.rejects(()=>start(old,'checkTransport'))
  await assert.rejects(()=>prepare('reachability'))
  await invoke('p4_device_settings',{token,change:{...change,expectedRevision:paused.revision,networkPaused:false}})
  await assert.rejects(()=>start(old,'checkTransport'))
  const late=await prepare('reachability')
  await invoke('logout')
  await assert.rejects(()=>start(late,'checkTransport'))
  assert.equal(requests.length,2)
  assert.deepEqual(errors,[])
  console.log('PASS P4 runtime real isolated IPC: explicit confirmation, transport zero HTTP, bounded GET/TEST_OK, pause and logout rejection')
 }finally{
  for(const socket of sockets)socket.destroy()
  await new Promise(resolve=>server.close(resolve))
 }
}

// E3b-1 actual native local preview only. A synthetic loopback listener
// detects any unintended attempt to contact a provider; it must see zero.
async function p4LocalTimelineFlow(){
 fs.mkdirSync(path.join(__dirname,'out'),{recursive:true})
 await launch();await signIn(true,'P4 Local Records');await chooseMember()
 await page.setViewportSize({width:1440,height:900})
 const at=k=>page.locator('[data-test="'+k+'"]').first()
 const tap=k=>at(k).click({timeout:6000})
 const ready=k=>at(k).waitFor({timeout:6000})
 await tap('meals');await tap('meal-add')
 await at('meal-name').fill('Synthetic food')
 await tap('meal-save');await ready('meal-row')
 await tap('oralHealth');await tap('oral-add');await tap('oral-save');await ready('oral-row')
 await tap('lifestyle');await tap('life-define');await tap('preset-water');await tap('life-save')
 await tap('life-add');await at('life-value').fill('120.50');await tap('life-save');await ready('life-entry')
 for(const [category,target] of [['lifestyle','life-entry'],['meals','meal-row'],['oralHealth','oral-row']]){
  await tap('overview');await tap('p4-analysis-launch');await tap('open-timeline')
  await tap('timeline-'+category);await ready('timeline-source')
  assert.equal(await at('timeline-count').innerText(),'1')
  if(category==='lifestyle')assert.match(await at('timeline').innerText(),/120\.50/)
  assert.equal(await at('timeline-visit').count(),0)
  await tap('timeline-source');await ready(target)
 }
 await tap('overview');await tap('p4-analysis-launch');await tap('open-timeline')
 for(const k of ['bp','weight','pulse','temp','glucose','labs','meals','lifestyle','oralHealth'])await tap('timeline-'+k)
 await tap('query-combined')
 await ready('day-evidence')
 assert.equal(await page.locator('[data-test=timeline] article').count(),3)
 await at('minimum-meals').fill('2')
 assert.equal(await page.locator('[data-test=timeline] article').count(),0)
 await tap('match-some')
 assert.equal(await page.locator('[data-test=timeline] article').count(),2)
 await at('rule-meals').selectOption('exclude')
 assert.equal(await page.locator('[data-test=timeline] article').count(),0)
 await tap('reset-rules');await ready('day-evidence')
 assert.equal(await at('timeline-visit').count(),0)
 console.log('PASS E3c-3 local source navigation and E3c-4 same-day rules, thresholds and exclusions')
}
async function p4TimelineNativeFlow(){
 fs.mkdirSync(path.join(__dirname,'out'),{recursive:true})
 await launch();await signIn(true,'P4 Synthetic Timeline');await chooseMember()
 await add()
 await click('[data-test=p4-analysis-launch]')
 await click('[data-test=open-timeline]')
 await page.waitForSelector('[data-test=timeline] article')
 const timeline=page.locator('[data-test=timeline]')
 assert.match(await timeline.innerText(),/121 \/ 77/)
 assert(!(await timeline.innerText()).includes('Synthetic entry'))
 for(const width of [853,1440]){
  await page.setViewportSize({width,height:width===853?480:900})
  assert(await timeline.evaluate(el=>el.scrollWidth<=el.clientWidth+1))
 }
 const end=await page.locator('[data-test=timeline-to]').inputValue()
 await page.locator('[data-test=timeline-from]').fill(end)
 await click('[data-test=compare-toggle]')
 await page.waitForSelector('[data-test=period-current]')
 await click('[data-test=timeline-source]')
 await page.waitForSelector('.t-dialog .daily-edit')
 assert.match(await page.locator('.t-dialog:visible .record').innerText(),/Synthetic entry/)
 await page.keyboard.press('Escape')
 await page.waitForSelector('.t-dialog:visible',{state:'hidden'})
 assert(await page.locator('[data-test=period-current]').isVisible())
 await page.locator('[data-test=timeline-labs]').uncheck()
 await page.locator('[data-test=timeline-sleep]').check()
 await click('[data-test=timeline-visit]')
 await page.waitForSelector('.visit-paper tbody tr')
 assert(await page.locator('[data-test=scope-sleep]').isChecked())
 assert(!(await page.locator('[data-test=scope-labs]').isChecked()))
 assert(!(await page.locator('[data-test=scope-plans]').isChecked()))
 assert(!(await page.locator('[data-test=visit-name]').isChecked()))
 assert.match(await page.locator('.visit-paper tbody').innerText(),/121 \/ 77/)
 const dates=await page.locator('.visit-page .dates input').evaluateAll(inputs=>inputs.map(i=>i.value))
 assert(dates.length===2&&dates[0]&&dates[0]===dates[1])
 await click('[data-test=visit-prompts] summary')
 const prompt=page.locator('[data-test=visit-prompts] button').first()
 await prompt.click()
 assert.equal(await page.locator('[data-test=visit-question]').inputValue(),await prompt.innerText())
 assert(await prompt.isDisabled())
 await click('[data-test=format-json]')
 assert.equal(await page.locator('[data-test=visit-prompts]').count(),0)
 console.log('PASS E3c timeline, comparison, exact source, scope, date and print questions')
}
async function p4EvidenceNativeFlow(){
 fs.mkdirSync(path.join(__dirname,'out'),{recursive:true})
 let connections=0
 const provider=net.createServer(s=>{connections++;s.destroy()})
 await new Promise((resolve,reject)=>{provider.once('error',reject);provider.listen(0,'127.0.0.1',resolve)})
 try{
  await launch()
  const invoke=(cmd,args={})=>page.evaluate(({cmd,args})=>window.__TAURI_INTERNALS__.invoke(cmd,args),{cmd,args})
  await assertArchiveUnavailable()
  assert.equal(await invoke('p4_analysis_available'),true)
  assert.equal(await invoke('p4_analysis_send_available'),false)
  assert.equal(await invoke('p4_probe_available'),false)
  let family=await invoke('authenticate',{username:'P4EvidenceSynthetic',pass,register:true})
  family=await invoke('add_member',{token:family.token,name:'Synthetic Child',role:'child',source:'',pass:'',label:'Synthetic B'})
  const child=family.members.find(m=>m.id!==family.selfMemberId)
  const member=await invoke('enter',{token:family.token,member:family.selfMemberId}),token=member.token
  const draft={catalogVersion:1,presetId:'custom',protocol:'chatCompletions',authKind:'noKey',modelId:'synthetic.v1',
   destination:{kind:'custom',origin:'http://127.0.0.1:'+provider.address().port,prefix:'/v1',networkClass:'loopbackHttp'}}
  const profile=await invoke('p4_save_ai_profile',{token,id:null,expectedRevision:0,draft})
  const row={page:1,rect:[12,23,34,45],metric:'LDL-C',date:'2025-12-01',value:'3.40',unit:'mmol/L',context:'RAW_PRIVATE_SYNTHETIC',range:'RAW_RANGE_SYNTHETIC',flag:'RAW_FLAG_SYNTHETIC',confidence:0.93}
  const excluded={...row,metric:'RAW_UNKNOWN_SYNTHETIC',value:'9.1234'}
  const data=Buffer.from('%PDF-1.4\nRAW_PDF_SYNTHETIC '+randomUUID()+'\n%%EOF','utf8').toString('base64')
  const report=await invoke('import_pdf',{token,name:'RAW_FILE_SYNTHETIC.pdf',pages:1,data,candidates:[row,excluded],ocrIssues:null})
  await invoke('review',{token,id:report.id,decision:{index:0,row,skip:false}})
  await invoke('review',{token,id:report.id,decision:{index:1,row:excluded,skip:false}})
  const selection={scope:'singleReport',rows:[{reportId:report.id,index:0,expectedRevision:1},{reportId:report.id,index:1,expectedRevision:1}]}
  const args={token,serviceId:profile.id,expectedRevision:profile.revision,selection}
  const prepare=()=>invoke('p4_analysis_prepare',args)
  const confirm=(p,overrides={})=>invoke('p4_analysis_confirm',{...args,previewId:p.previewId,digest:p.digest,...overrides})
  const preview=await prepare()
  assert.equal(preview.canConfirm,true);assert.equal(typeof preview.referenceVersion,'number')
  assert.match(preview.digest,/^[a-f0-9]{64}$/)
  const payload=JSON.parse(preview.payloadJson)
  assert.equal(payload.facts.length,1);assert.equal(payload.facts[0].value,'3.40')
  assert.deepEqual(payload.comparisons,[])
  for(const leak of ['RAW_',report.id,token,'9.1234','rect','range','flag','context','reportId','memberId'])assert(!preview.payloadJson.includes(leak),'forbidden preview field')
  assert.equal(preview.origins[0].reportId,report.id)
  assert.equal(preview.omitted[0].reason,'unsupportedMetric')
  const local=await confirm(preview)
  assert.deepEqual(local,{state:'verifiedLocally',networkUsed:false})
  await assert.rejects(()=>confirm(preview))
  const pending=await prepare()
  await invoke('revise',{token,id:report.id,change:{operation:randomUUID().replaceAll('-',''),index:0,expected:1,action:'correct',row:{...row,value:'3.50'},reason:'synthetic revision'}})
  await assert.rejects(()=>confirm(pending))
  const nextArgs={...args,selection:{scope:'singleReport',rows:[{reportId:report.id,index:0,expectedRevision:2}]}}
  const next=await invoke('p4_analysis_prepare',nextArgs)
  family=await invoke('leave',{token})
  const other=await invoke('enter',{token:family.token,member:child.id})
  await assert.rejects(()=>invoke('p4_analysis_prepare',{...nextArgs,token:other.token}))
  await assert.rejects(()=>invoke('p4_analysis_confirm',{...nextArgs,token:other.token,previewId:next.previewId,digest:next.digest}))
  assert.equal(connections,0);assert.deepEqual(errors,[])
  console.log('PASS E3b local-only real IPC: confirmed evidence, payload exclusion, one-shot, revision/member fence, zero provider connections')
 }finally{await new Promise(resolve=>provider.close(resolve))}
}

// E3b-2 actual isolated IPC with a single synthetic loopback model. No real
// provider, credential or health archive is involved. Exact preview bytes and
// explicit consent are checked independently from the renderer mock suite.
async function p4AnalysisTransportNativeFlow(){
 fs.mkdirSync(path.join(__dirname,'out'),{recursive:true})
 const http=require('node:http'),requests=[],sockets=new Set(),model='fixture-model'
 const provider=http.createServer((req,res)=>{
  const pieces=[];req.on('data',b=>pieces.push(b))
  req.on('end',()=>{
   const body=Buffer.concat(pieces).toString('utf8'),parsed=JSON.parse(body)
   requests.push({method:req.method,url:req.url,body,auth:req.headers.authorization})
   let content='TEST_OK'
   if(parsed.messages[0].content!=='Reply only TEST_OK.'){
    const facts=JSON.parse(parsed.messages[1].content)
    content=JSON.stringify({schema:'analysisObservationsV1',observations:[{template:'reportedValue',evidenceId:facts.facts[0].evidenceId}],comparisons:[],limitations:[],clinicianQuestions:['measurementConditions']})
   }
   const reply=JSON.stringify({object:'chat.completion',model,choices:[{index:0,finish_reason:'stop',message:{role:'assistant',content}}]})
   res.writeHead(200,{'Content-Type':'application/json','Content-Length':Buffer.byteLength(reply),'Connection':'close'});res.end(reply)
  })
 })
 provider.on('connection',s=>{sockets.add(s);s.on('close',()=>sockets.delete(s))})
 await new Promise((resolve,reject)=>{provider.once('error',reject);provider.listen(0,'127.0.0.1',resolve)})
 try{
  await launch()
  const invoke=(cmd,args={})=>page.evaluate(({cmd,args})=>window.__TAURI_INTERNALS__.invoke(cmd,args),{cmd,args})
  assert.equal(await invoke('p4_analysis_send_available'),true)
  assert.equal(await invoke('p4_analysis_available'),true)
  assert.equal(await invoke('p4_probe_available'),true)
  const family=await invoke('authenticate',{username:'P4AnalysisSynthetic',pass,register:true})
  const member=await invoke('enter',{token:family.token,member:family.selfMemberId}),token=member.token
  const draft={catalogVersion:1,presetId:'custom',protocol:'chatCompletions',authKind:'noKey',modelId:model,
   destination:{kind:'custom',origin:'http://127.0.0.1:'+provider.address().port,prefix:'/v1',networkClass:'loopbackHttp'}}
  const profile=await invoke('p4_save_ai_profile',{token,id:null,expectedRevision:0,draft})
  const row={page:1,rect:[12,23,34,45],metric:'LDL-C',date:'2025-12-01',value:'3.40',unit:'mmol/L',context:'RAW_CONTEXT_SYNTHETIC',range:'RAW_RANGE_SYNTHETIC',flag:'',confidence:0.92}
  const report=await invoke('import_pdf',{token,name:'RAW_FILE_SYNTHETIC.pdf',pages:1,data:Buffer.from('%PDF-1.4\nRAW_PDF_SYNTHETIC '+randomUUID()+'\n%%EOF','utf8').toString('base64'),candidates:[row],ocrIssues:null})
  await invoke('review',{token,id:report.id,decision:{index:0,row,skip:false}})
  const selection={scope:'singleReport',rows:[{reportId:report.id,index:0,expectedRevision:1}]}
  const args={token,serviceId:profile.id,expectedRevision:profile.revision,selection}
  const prepare=()=>invoke('prepare_p4_analysis_send',args)
  const start=(p,consent)=>invoke('start_p4_analysis_send',{...args,taskId:p.taskId,digest:p.digest,consent})
  await assert.rejects(prepare);assert.equal(requests.length,0)
  const probe=await invoke('p4_probe_prepare',{token,id:profile.id,expectedRevision:profile.revision,stage:'syntheticInference'})
  const verified=await invoke('p4_probe_start',{token,taskId:probe.taskId,action:'confirmPotentiallyBillableInference'})
  assert.equal(verified.stages.find(s=>s.stage==='syntheticInference').evidence,'exactSyntheticReply')
  assert.equal(requests.length,1)
  const local=await invoke('p4_analysis_prepare',args)
  assert.equal(local.canConfirm,true)
  const localReceipt=await invoke('p4_analysis_confirm',{...args,previewId:local.previewId,digest:local.digest})
  assert.deepEqual(localReceipt,{state:'verifiedLocally',networkUsed:false})
  assert.equal(requests.length,1)
  const denied=await prepare()
  assert.equal(denied.routeDisclosure,'loopbackMayForward')
  const consent={sendSensitiveData:true,acceptPossibleCharge:true,acknowledgeForwarding:false}
  await assert.rejects(()=>start(denied,consent));assert.equal(requests.length,1)
  const ready=await prepare()
  assert.equal(ready.recipient,draft.destination.origin+'/v1/chat/completions')
  for(const leak of ['RAW_',report.id,token,'rect','reportId','memberId'])assert(!ready.payloadJson.includes(leak),'private field in proposed outbound payload')
  const result=await start(ready,{...consent,acknowledgeForwarding:true})
  assert.equal(requests.length,2);assert.equal(requests[1].body,ready.payloadJson);assert.equal(requests[1].auth,undefined)
  assert.equal(result.observations[0].value,'3.40');assert.deepEqual(result.comparisons,[])
  assert.deepEqual(result.limitations,['selectedRecordsOnly','notDiagnostic'])
  await assert.rejects(()=>start(ready,{...consent,acknowledgeForwarding:true}))
  const save=()=>invoke('save_p4_analysis',{token,taskId:ready.taskId})
  const seq=await save()
  await assert.rejects(save)
  assert.equal((await invoke('p4_analysis_history',{token,before:0}))[0].seq,seq)
  const read=nonce=>invoke('p4_analysis_detail',{token,seq,nonce})
  const retired=await read(null)
  const saved=await read(null)
  await assert.rejects(()=>read(retired.nonce))
  await assert.rejects(()=>invoke('delete_p4_analysis',{token,seq,deleteTicket:retired.deleteTicket}))
  assert.equal(saved.report.origins[0].reportId,report.id)
  assert.match(await read(saved.nonce),/\.json$/)
  await assert.rejects(()=>read(saved.nonce))
  const pending=await read(null)
  const stale=await prepare()
  await invoke('revise',{token,id:report.id,change:{operation:randomUUID().replaceAll('-',''),index:0,expected:1,action:'correct',row:{...row,value:'3.50'},reason:'synthetic correction'}})
  await assert.rejects(()=>start(stale,{...consent,acknowledgeForwarding:true}))
  assert.equal(requests.length,2);assert.deepEqual(errors,[])
  await assert.rejects(()=>read(pending.nonce))
  assert.equal((await read(null)).report.sourcesCurrent,false)
  const expired=await read(null)
  const remove=()=>invoke('delete_p4_analysis',{token,seq,deleteTicket:expired.deleteTicket})
  await remove()
  await assert.rejects(remove)
  assert.deepEqual(await invoke('p4_analysis_history',{token,before:0}),[])
  console.log('PASS E3b-3 archive, history, export, stale denial, delete and replay denial')
  console.log('PASS E3b-2 isolated actual IPC: separate TEST_OK verification, exact body, three consents, one send, source invalidation, evidence-only response')
 }finally{
  for(const socket of sockets)socket.destroy()
  await new Promise(resolve=>provider.close(resolve))
 }
}

async function b2Flow(){
 await launch()
 await signIn(true)
 await chooseMember()
 if(process.env.HEALTHDESK_NATIVE_B2==='1'){
  await require('./b2-native.cjs')(page,pass,processHandle.pid)
 }else await require('./b2.cjs')(page,pass,{dir,add})
 assert.deepEqual(errors,[])
}
async function bLineFlow(){
 await launch()
 await signIn(true,process.env.HEALTHDESK_D2==='1'?'Alexandra Montgomery Wellington':'Lin')
 if(process.env.HEALTHDESK_D1==='1'){
  const next='Synthetic D1 password!'
  await click('[data-test=account-security]')
  await click('[data-test=security-backup]')
  await click('[data-test=family-backup-back]')
  await click('[data-test=account-security]')
  for(const colorScheme of ['dark','light']){
   await page.emulateMedia({colorScheme})
   for(const [width,height] of [[853,480],[1440,900]]){
    await page.setViewportSize({width,height})
    for(let language=0;language<2;language++){
     await click('.gate h1 + button')
     await delay(200)
     assert(await page.locator('.gate form').evaluate(el=>el.scrollWidth<=el.clientWidth+1))
    }
   }
  }
  await fill(passwords,pass,next,pass)
  await click('.gate button[type=submit]')
  await page.waitForSelector('.gate [role=alert]')
  await fill(passwords,pass,next,next)
  await click('.gate button[type=submit]')
  await page.waitForSelector('[data-test=username] input')
  await fill('[data-test=username] input','Lin')
  await fill(passwords,next)
  await click('.gate button[type=submit]')
  await page.waitForSelector('.person')
  await chooseMember()
  await page.waitForSelector('[data-test=body-view]')
  console.log('D1 registration, confirmation, password change, sign-in and member entry OK')
  assert.deepEqual(errors,[])
  return
 }
 await chooseMember()
 if(process.env.HEALTHDESK_D4==='1'){await require('./report-d4.cjs').textFlow(page);await ocrFlow()}
 else if(process.env.HEALTHDESK_D3==='1'){await sheetFlow();await require('./daily-groups.cjs')(page)}
 else if(process.env.HEALTHDESK_D2==='1')await require('./workspace-d2.cjs')(page,clickChrome,add)
 else if(process.env.HEALTHDESK_C4==='1')await require('./body-links.cjs')(page)
 else if(process.env.HEALTHDESK_C3==='1')await require('./meals.cjs')(page)
 else if(process.env.HEALTHDESK_C2==='1')await require('./oral.cjs')(page)
 else if(process.env.HEALTHDESK_C1==='1')await require('./lifestyle.cjs')(page)
 else await require('./b-line.cjs')(page,chooseMember)
 assert.deepEqual(errors,[])
}

// GAP-01 batch 1 skeleton: release package smoke against an explicit
// isolated data root. No HEALTHDESK_TEST_ID, no inherited WebView2 profile.
// Full account/record/OCR closure lands with batch 3 physical smoke.
async function releaseIsolatedFlow(){
 const hex=n=>[...crypto.getRandomValues(new Uint8Array(n))].map(b=>b.toString(16).padStart(2,'0')).join('')
 const root=path.join(os.tmpdir(),'healthdesk-release-smoke-'+hex(16))
 fs.mkdirSync(root)
 // Negative control: no token file must refuse to start.
 const bad=spawn(app,['--isolated-data-root',root],{windowsHide:true,env:{...process.env,HEALTHDESK_TEST_ID:undefined}})
 const badExit=await new Promise(r=>{bad.once('exit',r);setTimeout(()=>{bad.kill();r(null)},15000)})
 assert(badExit!==0&&badExit!==null,'isolated root without token must refuse to start')
 fs.writeFileSync(path.join(root,'.healthdesk-isolated-token'),hex(32))
 const server=net.createServer()
 await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve))
 const port=server.address().port
 await new Promise(resolve=>server.close(resolve))
 const env={...process.env,WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:'--remote-debugging-address=127.0.0.1 --remote-debugging-port='+port}
 delete env.HEALTHDESK_TEST_ID;delete env.WEBVIEW2_USER_DATA_FOLDER
 processHandle=spawn(app,['--isolated-data-root',root],{windowsHide:true,env})
 let launchError=false
 const stats={stdoutBytes:0,stderrBytes:0,attempts:0,lastProbe:'not-run',elapsedMs:0}
 const stderrClassifier=createReleaseStderrClassifier()
 processHandle.once('error',()=>{launchError=true})
 processHandle.stdout?.on('data',b=>{stats.stdoutBytes+=b.length})
 processHandle.stderr?.on('data',b=>{stats.stderrBytes+=b.length;stderrClassifier.push(b)})
 const ready=await waitForReleaseStartup({child:processHandle,state:stats,now:()=>performance.now(),delay,launchFailed:()=>launchError,
  probe:async ms=>{
   const response=await fetch('http://127.0.0.1:'+port+'/json/version',{signal:AbortSignal.timeout(ms)})
   response.body?.cancel().catch(()=>{})
   return response.ok
  }})
 const evidence=()=>releaseStartupEvidence(root,processHandle,stats)
 const failure=()=>{
  const observed=evidence()
  // Existing readiness has already failed. The bounded extra observation cannot pass the gate.
  return {launchError,...observed,stage:releaseFailureStage(launchError,observed),stderr:stderrClassifier.summary(),
   windowsHost:releaseWindowsHostEvidence({child:processHandle}),
   entryAccessibility:releaseEntryAccessibilityEvidence({child:processHandle})}
 }
 if(!ready)throw Error('Isolated Desktop startup not ready: '+JSON.stringify(failure()))
 browser=await chromium.connectOverCDP('http://127.0.0.1:'+port)
 page=browser.contexts()[0].pages()[0]
 page.setDefaultTimeout(12000)
 await page.waitForSelector('.gate')
 assert(!fs.existsSync(path.join(root,'.healthdesk-isolated-token')),'one-time token consumed')
 assert(fs.lstatSync(path.join(root,'accounts'),{throwIfNoEntry:false})?.isDirectory(),'accounts live in isolated root')
 assert(fs.lstatSync(path.join(root,'webview2-profile'),{throwIfNoEntry:false})?.isDirectory(),'WebView2 profile lives in isolated root')
 // This is a startup/default-absence gate only; full valid-member physical smoke is batch 3.
 const flags=await page.evaluate(async()=>{
  const invoke=(name)=>window.__TAURI_INTERNALS__.invoke(name)
  const names=['device_candidate_enabled','safety_candidate_enabled','b2_candidate_enabled','preview_enabled','preview_v15_enabled']
  const states=[]
  for(const name of names)states.push(await invoke(name))
  const updater=await invoke('app_update_info')
  return {states,updater:updater.enabled}
 })
 assert.deepEqual(flags,{states:[false,false,false,false,false],updater:false})
 await assertCompileIsolated(page)
 await stop()
 fs.rmSync(root,{recursive:true,force:true})
 console.log('PASS release isolated startup, candidate flags and 64 compile-absent commands (no member/record/OCR runtime acceptance)')
}
execute().catch(async e=>{
 if(mode==='private-space'&&page&&!page.isClosed()){
  const prefix='ps-'
  console.log(await page.evaluate(prefix=>[...document.querySelectorAll('[data-test^="'+prefix+'"],[data-test=private-panel] [role=alert]')].map(el=>el.dataset.test||el.textContent),prefix))
 }
 console.error(!mode||['p2-week','conflict-native','visit-privacy-native','calendar-legend-native'].includes(mode)?e.stack:e.message,errors)
 if(mode!=='b2'&&mode!=='b-line'&&mode!=='safety-card'&&mode!=='private-space'&&mode!=='household-cabinet'&&mode!=='family-backup'&&mode!=='r2-family-import'&&mode!=='privacy'&&page&&!page.isClosed()&&fs.existsSync(dir)){
 console.log((await page.locator('body').innerText().catch(()=>'' )).slice(0,450))
 await shot('failed').catch(()=>{})
 }
 process.exitCode=1
}).finally(stop).then(()=>{
 if(!process.exitCode)console.log('HD_SMOKE_PASS '+JSON.stringify({mode:mode||'default',flow:execute.name}))
})
