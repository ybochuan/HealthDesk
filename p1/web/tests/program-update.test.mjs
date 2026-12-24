import test from 'node:test'
import assert from 'node:assert/strict'

const path = '../src/program-update.ts'
const make = async (...args) => (await import(path)).programUpdate(...args)

const release = {version:'0.2.0',notes:'Synthetic release notes'}
const info = {enabled:true,currentVersion:'0.1.0'}

test('disabled installation stays hidden and never calls updater operations', async () => {
 const calls=[]
 const updater=await make(async (command)=>{calls.push(command);return {...info,enabled:false}},()=>true)
 await updater.loadInfo()
 await updater.check()
 await updater.download()
 await updater.install()
 assert.equal(updater.state.info.enabled,false)
 assert.deepEqual(calls,['app_update_info'])
})

test('manual check, download and install are separate and version-bound',async()=>{
 const calls=[]
 const updater=await make(async (command,args)=>{
  calls.push([command,args])
  if(command==='app_update_info')return info
  if(command==='app_update_check')return release
  if(command==='app_update_download')return true
 },()=>true)
 assert.deepEqual(calls,[])
 await updater.loadInfo()
 assert.deepEqual(calls,[['app_update_info',undefined]])
 await updater.install()
 await updater.check()
 await updater.install()
 assert.deepEqual(calls.map(([command])=>command),['app_update_info','app_update_check'])
 assert.deepEqual(updater.state.release,release)
 await updater.download()
 assert.equal(updater.state.phase,'downloaded')
 assert.equal(calls.at(-1)[0],'app_update_download')
 assert.equal(calls.at(-1)[1].expectedVersion,'0.2.0')
 assert.match(calls.at(-1)[1].transferId,/^[a-f0-9]{32}$/)
 await updater.install()
 assert.deepEqual(calls.at(-1),['app_update_install',{expectedVersion:'0.2.0'}])
 assert.equal(updater.state.phase,'installing')
})

test('current workspace and family chooser cannot start an update; an in-flight request is shared',async()=>{
 const calls=[]
 let signedOut=false, resolve
 const updater=await make(async (command)=>{
  calls.push(command)
  if(command==='app_update_info')return info
  if(command==='app_update_check')return new Promise(done=>{resolve=done})
 },()=>signedOut)
 await updater.loadInfo()
 await updater.check()
 assert.deepEqual(calls,['app_update_info'])
 signedOut=true
 const checking=updater.check()
 await updater.check()
 assert.equal(updater.state.phase,'checking')
 assert.deepEqual(calls,['app_update_info','app_update_check'])
 resolve(release)
 await checking
 assert.equal(updater.state.phase,'available')
 signedOut=false
 await updater.download()
 assert.deepEqual(calls,['app_update_info','app_update_check'])
})

test('a download failure does not arm install or expose native error content', async () => {
 const calls=[]
 const updater=await make(async (command)=>{
  calls.push(command)
  if(command==='app_update_info')return info
  if(command==='app_update_check')return release
  if(command==='app_update_download')throw new Error('a secret path')
 },()=>true)
 await updater.loadInfo()
 await updater.check()
 await updater.download()
 await updater.install()
 assert.equal(updater.state.phase,'available')
 assert.equal(updater.state.error,'appUpdateDownloadError')
 assert.ok(!calls.includes('app_update_install'))
 assert.ok(!JSON.stringify(updater.state).includes('secret'))
})

test('checking again preserves a verified download on network failure and unchanged offer', async () => {
 let next=release
 const updater=await make(async command=>{
  if(command==='app_update_info')return info
  if(command==='app_update_check'){
   if(next instanceof Error)throw next
   return next
  }
  if(command==='app_update_download')return true
 },()=>true)
 await updater.loadInfo()
 await updater.check()
 await updater.download()
 next=new Error('offline')
 await updater.check()
 assert.equal(updater.state.phase,'downloaded')
 assert.equal(updater.state.release.version,release.version)
 assert.equal(updater.state.error,'appUpdateCheckRetained')
 next={...release,downloaded:true}
 await updater.check()
 assert.equal(updater.state.phase,'downloaded')
 assert.equal(updater.state.error,'')
 next={...release,downloaded:false}
 await updater.check()
 assert.equal(updater.state.phase,'available')
})

test('installation recheck blocks a changed offer and distinguishes temporary network failure',async()=>{
 let error='appUpdate.network'
 const updater=await make(async command=>{
  if(command==='app_update_info')return info
  if(command==='app_update_check')return release
  if(command==='app_update_download')return true
  if(command==='app_update_install')throw error
 },()=>true)
 await updater.loadInfo()
 await updater.check()
 await updater.download()
 await updater.install()
 assert.equal(updater.state.phase,'downloaded')
 assert.equal(updater.state.error,'appUpdateInstallRecheckError')
 error='appUpdate.changed'
 await updater.install()
 assert.equal(updater.state.phase,'idle')
 assert.equal(updater.state.release,null)
 assert.equal(updater.state.error,'appUpdateInstallChanged')
})

test('startup receipt is local-only and exposes only the version result',async()=>{
 const calls=[]
 const updater=await make(async command=>{
  calls.push(command)
  return {...info,lastAttempt:{targetVersion:'0.2.0',applied:false}}
 },()=>true)
 await updater.loadInfo()
 assert.equal(updater.lastResult(), 'appUpdatePreviousNotApplied')
 assert.deepEqual(calls,['app_update_info'])
 updater.state.info={...info,currentVersion:'0.2.0',lastAttempt:{targetVersion:'0.2.0',applied:true}}
 assert.equal(updater.lastResult(), 'appUpdatePreviousApplied')
 updater.state.info={...info,currentVersion:'0.3.0',lastAttempt:{targetVersion:'0.2.0',applied:null}}
 assert.equal(updater.lastResult(), 'appUpdatePreviousUnknown')
})

test('invalid package has its own safe error and cannot be installed',async()=>{
 const updater=await make(async command=>{
  if(command==='app_update_info')return info
  if(command==='app_update_check')return release
  if(command==='app_update_download')throw {code:'appUpdate.package',traceId:'a'.repeat(32)}
  assert.fail('installer should not be called')
 },()=>true)
 await updater.loadInfo()
 await updater.check()
 await updater.download()
 await updater.install()
 assert.equal(updater.state.phase,'available')
 assert.equal(updater.state.error,'appUpdateUnverifiedPackage')
})

test('download progress is version and attempt bound and cancellation waits for native completion',async()=>{
 const calls=[];let finish
 const key='a'.repeat(32)
 const updater=await make(async (command,args)=>{
  calls.push([command,args])
  if(command==='app_update_info')return info
  if(command==='app_update_check')return release
  if(command==='app_update_download')return new Promise(resolve=>{finish=resolve})
  if(command==='app_update_transfer_status')return {transferId:key,version:release.version,received:30,total:100,phase:'receiving',cancelled:false}
  if(command==='app_update_cancel_download')return true
 },()=>true,undefined,()=>key)
 await updater.loadInfo();await updater.check()
 const operation=updater.download()
 await updater.readTransfer()
 assert.equal(updater.state.transfer.received,30)
 await updater.cancelDownload()
 assert.equal(updater.state.phase,'downloading')
 assert.equal(updater.state.cancelRequested,true)
 finish(false);await operation
 assert.equal(updater.state.phase,'available')
 assert.equal(updater.state.cancelRequested,false)
 assert.equal(updater.state.cancelled,true)
 assert(calls.some(([cmd,args])=>cmd==='app_update_cancel_download'&&args.transferId===key))
})

test('malformed/mismatched progress and stale response never arm install',async()=>{
 let finish
 const updater=await make(async(command)=>{
  if(command==='app_update_info')return info
  if(command==='app_update_check')return release
  if(command==='app_update_download')return new Promise(resolve=>{finish=resolve})
  if(command==='app_update_transfer_status')return {transferId:'b'.repeat(32),version:release.version,received:4,total:2,phase:'receiving',cancelled:false}
 },()=>true,undefined,()=> 'a'.repeat(32))
 await updater.loadInfo();await updater.check()
 const operation=updater.download()
 await updater.readTransfer();assert.equal(updater.state.transfer,null)
 finish({unverified:true});await operation
 assert.equal(updater.state.phase,'available')
 assert.equal(updater.state.error,'appUpdateDownloadError')
})

test('loss of signed-out access drops old transfer result even after becoming signed out again',async()=>{
 let finish,signedOut=true
 const u=await make(async cmd=>{
  if(cmd==='app_update_info')return info
  if(cmd==='app_update_check')return release
  if(cmd==='app_update_download')return new Promise(resolve=>{finish=resolve})
 },()=>signedOut,undefined,()=> 'a'.repeat(32))
 await u.loadInfo();await u.check();const old=u.download()
 signedOut=false;u.resetAccess();signedOut=true
 finish(true);await old
 assert.equal(u.state.phase,'idle');assert.equal(u.state.release,null);assert.equal(u.state.transfer,null)
})

test('startup receipt cannot claim applied while running another version or carry arbitrary data',async()=>{
 let response={...info,lastAttempt:{targetVersion:'0.2.0',applied:true}}
 const u=await make(async()=>response,()=>true)
 await u.loadInfo()
 assert.equal(u.state.info,null)
 response={...info,lastAttempt:{targetVersion:'0.2.0',applied:null,token:'never-store'}}
 await u.loadInfo()
 assert.deepEqual(u.state.info.lastAttempt,{targetVersion:'0.2.0',applied:null})
 assert.equal(JSON.stringify(u.state).includes('never-store'),false)
})
