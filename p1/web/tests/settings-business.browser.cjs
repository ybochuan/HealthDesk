// Chromium / Edge mock-IPC coverage. Run from repo root after a production web build.
const assert = require('node:assert/strict')
const http = require('node:http'), fs = require('node:fs/promises'), path = require('node:path')
const {chromium} = require(process.env.HEALTHDESK_PLAYWRIGHT || path.resolve('.p0/design-tools/playwright/package'))
const root = path.resolve(process.env.HEALTHDESK_WEB_DIST || 'p1/web/dist')
const server = http.createServer(async(req,res)=>{
 const file=path.resolve(root,'.'+(req.url==='/'?'/index.html':new URL(req.url,'http://local').pathname))
 if(!file.startsWith(root+path.sep))return res.writeHead(404).end()
 try{const body=await fs.readFile(file);res.writeHead(200,{'content-type':({'.html':'text/html','.js':'text/javascript','.css':'text/css','.svg':'image/svg+xml'})[path.extname(file)]||'application/octet-stream'}).end(body)}
 catch{res.writeHead(404).end()}
})
function mock({lang,theme}){
 localStorage.setItem('lang',lang);localStorage.setItem('theme',theme)
 const member={id:'demo',name:'Synthetic UI account',role:'selfRole',label:'',profileAvailable:true,creationOrigin:'registration',state:'active',revision:1}
 const session=Object.fromEntries(['medications','encounters','episodes','routines','activities','sleeps','follows','entries','changes','reports'].map(key=>[key,[]]))
 session.profile='demo';session.token='demo';session.member=member
 function row(id,day,value){return {id,kind:'weight',date:day,time:'07:30',values:[value],offset:0,zone:'UTC',context:'',note:''}}
 const active=row('active','2026-12-21','60'),removed=row('removed','2026-12-20','61')
 session.entries=[active,removed]
 const moment=(date,time)=>({date,time,offset:0,zone:'UTC'})
 session.activities=['2026-12-14','2026-12-20'].map(date=>({at:date+'T11:00:00Z',edit:{id:'sport-'+date,action:'create',row:{kind:'walk',intensity:'light',distance:'1',steps:'100',midnights:[],start:moment(date,'10:00'),end:moment(date,'11:00'),note:''}}}))
 session.sleeps=[{at:'2026-12-14T12:00:00Z',edit:{id:'night-14',action:'create',row:{kind:'night',start:moment('2026-12-13','23:00'),end:moment('2026-12-14','06:00'),note:''}}}]
 session.changes=[{at:'2026-12-20T09:00:00Z',edit:{operation:'removed-change',expected:1,action:'voidResult',reason:'synthetic',row:removed}}]
 const alerts={version:1,enabled:false,desktop:false,locked:true,inAppOnly:false,follow:false,medication:false,routine:false,routineMode:'both',clock:'09:00',rules:[],marks:{}}
 let body={revision:1,visible:true,mapped:{},links:{}}
 window.__s2Writes=[];window.__s2bCalls=[];let n=0
 const family=()=>({token:'menu-'+n,username:'Demo',accountId:'demo-household',selfMemberId:member.id,members:[member],backups:[],restoreCleanupPending:false})
 window.__TAURI_INTERNALS__={transformCallback:()=>0,invoke:async (cmd,args)=> {
  window.__s2bCalls.push([cmd,args?.token])
  if(cmd==='authenticate')return family()
  if(cmd==='enter'){if(args.token!==family().token)throw {code:'session.locked'};session.token='member-'+n;return {...session}}
  if(cmd==='leave'){if(args.token!==session.token)throw {code:'session.locked'};if(window.delayLeave)await new Promise(r=>window.finishLeave=r);n++;return family()}
  if(cmd==='device_candidate_enabled')return lang==='en'
  if(cmd==='device_registry'){if(args.token!==family().token)throw {code:'session.locked'};return {accountId:'demo-household',desktopId:'fixture',windowOpen:false,bindings:[],pending:null}}
  if(cmd==='medical_update_status')return {configured:lang==='en',activeVersion:7,rollbackVersion:null,revoked:false}
  if(cmd==='medical_update_check')return {version:8,available:true,summaryZh:'合成更新',summaryEn:'Synthetic update'}
  if(cmd==='read_household_cabinet'){if(args.token!==family().token)throw {code:'session.locked'};return {items:[]}}
  if(cmd==='export_snapshot')return {session:{...session},stamp:'synthetic'}
  if(cmd==='ingest_receipts'||cmd==='ingest_history'){if(args.token!==session.token)throw {code:'session.locked'};return []}
  if(cmd==='list_family_backups'){if(args.token!==family().token)throw {code:'session.locked'};return []}
  if(cmd==='body_links'){if(args.change){window.__s2Writes.push([cmd,args]);body={...body,revision:body.revision+1,visible:args.change.edit.visible}}return body}
  if(cmd==='read_alerts'){if(window.__s2RejectRead){window.__s2RejectRead=false;throw 'storage.failed'};return alerts}
  if(cmd==='save_alerts'){window.__s2Writes.push([cmd,args]);if(window.__s2Reject){window.__s2Reject=false;throw 'storage.failed'};Object.assign(alerts,args.value,{version:alerts.version+1});return {settings:{...alerts},remindersSynced:true}}
  if(cmd==='app_update_info')return {enabled:true,currentVersion:'0.1.0',lastAttempt:{targetVersion:'0.1.1',applied:false}}
  return ({
   authenticate:{token:'demo',username:'Demo',accountId:'demo-household',selfMemberId:member.id,members:[member],backups:[],restoreCleanupPending:false},
   enter:session,preview_enabled:false,pending_alerts:[],reminder_agenda:[],
   medical_reference_info:{schemaVersion:1,version:1,indicatorCount:1,sourceCount:1,categories:['vitals']},
   read_alerts:{version:1,enabled:false,desktop:false,locked:true,inAppOnly:false,follow:false,medication:false,routine:false,routineMode:'both',clock:'09:00',rules:[],marks:{}},
 })[cmd]}}
}
function sel(p,id){return p.locator('[data-test="'+id+'"]')}


;(async()=>{
 await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve))
 let browser
 try{
  browser=await chromium.launch(process.env.HEALTHDESK_CHROMIUM_PATH?{headless:true,executablePath:process.env.HEALTHDESK_CHROMIUM_PATH,args:['--no-sandbox']}:{headless:true,channel:'msedge'})
  for(const [width,height,lang,theme] of [[1440,900,'zh','light'],[853,480,'en','dark']]){
   const p=await browser.newPage({viewport:{width,height},timezoneId:'UTC'});p.setDefaultTimeout(6000)
   const errors=[];p.on('pageerror',e=>errors.push(e.message))
   await p.addInitScript(mock,{lang,theme});await p.goto('http://127.0.0.1:'+server.address().port)
   await sel(p,'username').locator('input').fill('Demo')
   await p.locator('.gate input[type=password]').first().fill('Synthetic-password')
   await p.locator('.gate button[type=submit]').click();await p.locator('.person').first().click()
   const category=async id=>{if(await sel(p,'sc-mobile-category').isVisible())await sel(p,'sc-mobile-category').selectOption(id);else await sel(p,'sc-nav-'+id).click()}
   const settings=async id=>{await sel(p,'workspace-settings').click();await sel(p,'settings-center').waitFor();await category(id)}
   const action=id=>sel(p,'sc-route-'+id).click()
   await settings('data');await action('data.memberBackup');await p.getByRole('dialog').waitFor()
   assert.equal(await p.getByRole('dialog').locator('input[type=password]').count(),2)
   await p.keyboard.press('Escape')
   await settings('data');await action('data.memberExport');await sel(p,'visit-output').waitFor()
   await settings('devices');await action('devices.receipts');await sel(p,'member-external-history').waitFor()
   assert.equal(await sel(p,'external-history-receipts').getAttribute('aria-pressed'),'true')
   await settings('reference');await sel(p,'sc-reference-version').waitFor();assert((await sel(p,'sc-reference-version').innerText()).includes('7'))
   assert.equal(await p.evaluate(()=>window.__s2bCalls.filter(([cmd])=>cmd==='medical_update_check').length),0)
   if(lang==='en'){
    await p.locator('[data-test=sc-reference-updates] .update-buttons button').first().click()
    await p.waitForFunction(()=>window.__s2bCalls.some(([cmd])=>cmd==='medical_update_check'))
    await p.getByText('Synthetic update',{exact:false}).waitFor()
   }else assert.equal(await p.locator('[data-test=sc-reference-updates] .update-buttons button').count(),0)
   await sel(p,'sc-route-reference.browse').click();await p.getByRole('dialog').waitFor();await p.keyboard.press('Escape')
   await settings('update');assert((await sel(p,'sc-program-last').innerText()).includes('0.1.1'))
   assert.equal(await sel(p,'sc-action-update.check').count(),0)
   await category('about');assert((await sel(p,'sc-about-version').innerText()).includes('0.1.0'))
   await category('family');await p.evaluate(()=>window.delayLeave=true)
   await action('family.members')
   await p.waitForFunction(()=>!!window.finishLeave)
   assert.equal(await sel(p,'settings-center').count(),0)
   assert.equal(await sel(p,'manage-members').count(),0)
   await p.evaluate(()=>{window.delayLeave=false;window.finishLeave()})
   await p.locator('[data-member-id=demo]').waitFor()
   await p.locator('.gate .return').click();await p.locator('.person').first().click()
   await settings('family');await action('family.password');await p.locator('.gate input[type=password]').first().waitFor()
   assert.equal(await p.locator('.gate input[type=password]').count(),3)
   await p.locator('.gate .return').click();await p.locator('.person').first().click()
   await settings('data');await action('data.cabinetBackup');await sel(p,'hh-backup').waitFor()
   await sel(p,'household-back').click();await p.locator('.person').first().click()
   await settings('data');await action('data.recovery');await sel(p,'member-name').waitFor()
   await p.locator('.gate .return').click();await p.locator('.person').first().click()
   await settings('data');await action('data.familyBackup')
   await sel(p,'family-backup').waitFor();await sel(p,'family-backup-back').click()
   await p.locator('.person').first().click()
   await settings('devices')
   if(lang==='en'){
    await action('devices.bindings');await sel(p,'r3-family').waitFor();assert(await sel(p,'r3-new').isDisabled())
    await sel(p,'r3-family-back').click();await p.locator('.person').first().click();await settings('devices')
   }else assert.equal(await sel(p,'sc-route-devices.bindings').count(),0)
   await action('devices.offlineImport');await sel(p,'offline-family-import-back').waitFor()
   assert.equal(await p.evaluate(()=>window.__s2bCalls.filter(([cmd])=>cmd==='leave').length),lang==='en'?7:6)
   assert.equal(await p.evaluate(()=>window.__s2bCalls.filter(([cmd])=>['app_update_check','app_update_download','app_update_install','medical_update_install','backup_family','backup_household_cabinet','commit_export','change_account_password','device_pair_begin'].includes(cmd)).length),0)
   await sel(p,'offline-family-import-back').click();await p.locator('.person').first().click()
   await settings('update');await sel(p,'sc-update-family').click();await sel(p,'signout').waitFor()
   assert.equal(await p.evaluate(()=>window.__s2bCalls.filter(([cmd])=>cmd==='logout').length),0,'no implicit sign out')
   await p.locator('.person').first().click()
   await settings('family');await p.evaluate(()=>{window.delayLeave=true;window.finishLeave=null})
   await action('family.members');await p.waitForFunction(()=>!!window.finishLeave)
   await p.evaluate(()=>window.dispatchEvent(new CustomEvent('hd-session-lock',{detail:{nativeLocked:true}})))
   await p.evaluate(()=>window.finishLeave());await sel(p,'username').waitFor()
   assert.equal(await p.locator('[data-member-id=demo]').count(),0,'late leave cannot resurrect family after native lock')
   assert.deepEqual(errors,[]);console.log('PASS S2b routes',width,height,lang,theme);await p.close()
  }
 }finally{await browser?.close();server.close()}
})().catch(e=>{console.error(e);process.exitCode=1})
