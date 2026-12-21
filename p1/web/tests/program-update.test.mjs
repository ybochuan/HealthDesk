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
 assert.deepEqual(calls.at(-1),['app_update_download',{expectedVersion:'0.2.0'}])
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
