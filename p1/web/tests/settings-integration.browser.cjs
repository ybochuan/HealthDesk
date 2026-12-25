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
function mock({lang,theme,candidate,rollback}){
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
 const kid={...member,id:'child',name:'Second synthetic',role:'child',creationOrigin:'manual'}
 const order=['overview','history','externalHistory','r3Inbox','reports','calendar','sleep','routine','episode','encounter','medLog','familyCabinet','womenHealth','lifestyle','oralHealth','meals','activity','visit']
 const prefs={demo:{revision:0,view:'trend',cards:['bp','pulse','weight','glucose']},child:{revision:0,view:'trend',cards:['bp','pulse','weight','glucose']}}
 for(const x of Object.values(prefs))x.navigation={order:[...order],hidden:[]}
 let closeMode='automatic'
 let activeMember=member,n=0,menu=()=>({token:'menu-'+n,username:'Demo',accountId:'demo-household',selfMemberId:'demo',members:[member,kid],backups:[],restoreCleanupPending:false})
 window.supportCalls=[];window.prefWrites=[];window.allCalls=[]
 window.__s2Writes=[]
 window.__TAURI_INTERNALS__={transformCallback:()=>0,invoke:async (cmd,args)=> {
  window.allCalls.push(cmd)
  if(cmd.startsWith('settings_')){
   window.supportCalls.push({cmd,token:args?.token,preview:args?.preview,kind:args?.kind})
   const household=['settings_storage','settings_backup_ids','settings_verify_backup'].includes(cmd)
   if(args?.token!==(household?menu().token:session.token))throw {code:'session.locked'}
   const usage={bytes:1048576,count:1,latestMs:1760000000000}
   if(cmd==='settings_last_backup'){if(window.failReceipt)throw {code:'storage.failed'};return 1760000000000}
   if(cmd==='settings_storage')return {archiveBytes:2097152,memberBackups:usage,familyBackups:usage,cabinetBackups:usage}
   if(cmd==='settings_backup_ids')return ['a'.repeat(32)]
   if(cmd==='settings_verify_backup'){if(args.pass!=='synthetic-good')throw {code:'auth.invalidCredentials'};return null}
   if(cmd==='settings_ocr_status')return {loaded:false}
   if(cmd==='settings_ocr_test'){if(window.failOcr)throw {code:'report.ocrFailed',traceId:'D:/private-report-secret'};return {loaded:true}}
   if(cmd==='settings_diagnostics'){if(window.delayDiagnostic)await new Promise(r=>window.finishDiagnostic=r);return {version:'0.1.0',architecture:'x86_64',database:'passed',ocr:'notLoaded',webviewVersion:'145.0.1.2'}}
   if(cmd==='settings_export_diagnostics')return null
   if(cmd==='settings_project_page'||cmd==='settings_open_diagnostics_folder')return null
  }
  if(cmd==='authenticate')return menu()
  if(cmd==='enter'){activeMember=args.member==='child'?kid:member;session.token='member-'+n;return {...session,profile:activeMember.id,member:activeMember}}
  if(cmd==='leave'){n++;return menu()}
  if(cmd==='desktop_close_policy'){if(args?.mode){if(window.rejectClose){window.rejectClose=false;throw 'storage.failed'};closeMode=args.mode}return closeMode}
  if(cmd==='workspace_preferences'){
   if(args.token!==session.token)throw {code:'session.locked'}
   const key=activeMember.id
   if(args.change){window.prefWrites.push([key,args.change]);if(window.delayPrefs)await new Promise(r=>window.finishPrefs=r);if(window.rejectPrefs){window.rejectPrefs=false;throw {code:'record.revisionConflict'}}
    if(args.change.expected!==prefs[key].revision)throw {code:'record.revisionConflict'}
    prefs[key]={revision:prefs[key].revision+1,view:args.change.view,cards:[...args.change.cards],navigation:args.change.navigation?JSON.parse(JSON.stringify(args.change.navigation)):prefs[key].navigation}
   }
   return structuredClone(prefs[key])
  }
  if(cmd==='body_links'){if(args.change){window.__s2Writes.push([cmd,args]);body={...body,revision:body.revision+1,visible:args.change.edit.visible}}return body}
  if(cmd==='read_alerts'){if(window.__s2RejectRead){window.__s2RejectRead=false;throw 'storage.failed'};return alerts}
  if(cmd==='save_alerts'){window.__s2Writes.push([cmd,args]);if(window.__s2Reject){window.__s2Reject=false;throw 'storage.failed'};Object.assign(alerts,args.value,{version:alerts.version+1});return {settings:{...alerts},remindersSynced:true}}
  if(cmd==='p4_settings_available')return false
  if(cmd==='app_update_info'){if(window.failInfo)throw Error('unavailable');return {enabled:candidate,currentVersion:'0.1.0'}}
  if(cmd==='safety_candidate_enabled'||cmd==='device_candidate_enabled')return candidate
  if(cmd==='medical_update_status')return {configured:candidate,activeVersion:7,rollbackVersion:rollback?6:null,revoked:false}
  if(cmd==='medical_update_rollback')throw Error('no write unless explicitly selected')
  return ({
   authenticate:{token:'demo',username:'Demo',accountId:'demo-household',selfMemberId:member.id,members:[member],backups:[],restoreCleanupPending:false},
   enter:session,preview_enabled:false,pending_alerts:[],reminder_agenda:[],
   medical_reference_info:{schemaVersion:1,version:1,indicatorCount:1,sourceCount:1,categories:['vitals']},
   read_alerts:{version:1,enabled:false,desktop:false,locked:true,inAppOnly:false,follow:false,medication:false,routine:false,routineMode:'both',clock:'09:00',rules:[],marks:{}},
 })[cmd]}}
}
function sel(p,id){return p.locator('[data-test="'+id+'"]')}





module.exports={mock}
if(require.main===module)(async()=>{
 await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve))
 let browser
 try{
  browser=await chromium.launch(process.env.HEALTHDESK_CHROMIUM_PATH?{headless:true,executablePath:process.env.HEALTHDESK_CHROMIUM_PATH,args:['--no-sandbox']}:{headless:true,channel:'msedge'})
  const registry=JSON.parse(await fs.readFile(path.resolve('docs/settings-registry.json'),'utf8'))
  for(const [width,height,lang,theme,candidate,rollback,forcedColors] of [[1440,900,'zh','light',false,true,'none'],[1280,720,'en','dark',false,false,'none'],[853,480,'en','dark',true,true,'active'],[720,480,'zh','dark',false,false,'active']]){
   const p=await browser.newPage({viewport:{width,height},timezoneId:'UTC',forcedColors,reducedMotion:'reduce',serviceWorkers:'block'});p.setDefaultTimeout(8000)
   const errors=[],foreign=[];p.on('pageerror',e=>errors.push(e.message))
   const url='http://127.0.0.1:'+server.address().port
   await p.route('**/*',r=>{if(new URL(r.request().url()).origin===url)return r.continue();foreign.push(r.request().url());return r.abort()})
   await p.addInitScript(mock,{lang,theme,candidate,rollback});await p.goto(url)
   await sel(p,'username').locator('input').fill('Demo')
   await p.locator('.gate input[type=password]').first().fill('Synthetic-password')
   await p.locator('.gate button[type=submit]').click();await p.locator('.person').first().click()
   const launch=sel(p,'workspace-settings');if(!await launch.isVisible())await sel(p,'chrome-more').click();await launch.click();await sel(p,'settings-center').waitFor()
   const category=async id=>{if(await sel(p,'sc-mobile-category').isVisible())await sel(p,'sc-mobile-category').selectOption(id);else await sel(p,'sc-nav-'+id).click();await sel(p,'sc-section-'+id).waitFor()}
   // Load public local status first; never an online operation.
   await category('privacy');await sel(p,'sc-network-summary').waitFor()
   await p.waitForFunction(()=>window.allCalls.includes('medical_update_status'))
   const seen=new Set()
   const expected=(r)=>{
    if(['privacy.privateCredentials','devices.bindings','update.check','update.download','update.install','reference.check','reference.install'].includes(r.id))return candidate
    if(r.id==='reference.rollback')return candidate||rollback
    return true
   }
   for(const section of registry.sections){
    await category(section.id)
    const ids=await p.locator('[data-test^="sc-row-"]').evaluateAll(els=>els.map(el=>el.getAttribute('data-test').slice(7)))
    assert.deepEqual([...ids].sort(),registry.items.filter(r=>r.section===section.id&&expected(r)).map(r=>r.id).sort(),section.id)
    for(const id of ids)seen.add(id)
    assert(await sel(p,'sc-content').evaluate(el=>el.scrollWidth<=el.clientWidth+2),section.id+' overflow')
    assert(await p.locator('[data-test^="sc-row-"] .sc-row-label strong').evaluateAll(els=>els.every(el=>!el.textContent.includes('settingsCenterRow_'))))
   }
   assert.equal(seen.size,registry.items.filter(expected).length)
   if(candidate)assert.equal(seen.size,66)
   // These mocks never advertise P4, even when other optional capabilities are enabled.
   for(const id of ['weather.preferences','privacy.p4Pause','ai.services'])assert(!seen.has(id),id+' must stay hidden without native capability')
   await category('privacy')
   assert((await sel(p,'sc-network-summary').innerText()).includes(lang==='zh'?'本地离线':'On-device offline'))
   await category('devices');await sel(p,'sc-ocr-cpu').waitFor()
   const search=sel(p,'sc-search')
   await search.fill('回滚')
   if(rollback){
    await sel(p,'sc-result-reference.rollback').waitFor()
    await search.press('Enter')
    assert(await sel(p,'sc-row-reference.rollback').evaluate(el=>el===document.activeElement))
    assert(await sel(p,'sc-row-reference.rollback').evaluate(el=>getComputedStyle(el).outlineStyle==='solid'))
   }else{await sel(p,'sc-no-results').waitFor();await search.press('Escape')}
   await category('family')
   const account=sel(p,'sc-route-family.password')
   assert((await account.getAttribute('aria-label')).toLowerCase().includes(lang==='zh'?'密码':'password'))
   await category('data')
   await p.waitForFunction(()=>document.querySelector('[data-test=sc-last-backup]')?.textContent?.includes('2025'))
   await p.evaluate(()=>window.failReceipt=true)
   await category('appearance');await category('data')
   await sel(p,'sc-last-backup-error').waitFor()
   assert((await sel(p,'sc-last-backup').innerText()).includes('2025'))
   await category('update')
   // Capability refresh can fail without redirecting the user away from the status.
   await p.evaluate(()=>window.failInfo=true);await sel(p,'sc-program-reload').click()
   await p.waitForFunction(()=>document.querySelector('[data-test=sc-update-status]')?.getAttribute('data-enabled')==='false')
   await sel(p,'sc-section-update').waitFor()
   assert.equal(await sel(p,'sc-row-update.install').count(),0)
   await category('general')
   assert.equal(await sel(p,'sc-restore-window').isChecked(),false)
   assert.equal(await sel(p,'sc-start-page').inputValue(),'overview')
   const calls=await p.evaluate(()=>window.allCalls)
   assert(calls.every(cmd=>!cmd.startsWith('app_update_')||cmd==='app_update_info'))
   assert(calls.every(cmd=>!cmd.startsWith('medical_update_')||cmd==='medical_update_status'))
   assert(!calls.includes('settings_export_diagnostics'))
   assert(calls.every(cmd=>!cmd.startsWith('device_')||cmd==='device_candidate_enabled'),'No pairing or binding on entry')
   // The single on-device availability query is not permission to look up a key, locate, sync or send.
   assert.deepEqual(calls.filter(cmd=>/(^|_)p[45](_|$)/.test(cmd)),['p4_settings_available'])
   assert.deepEqual(foreign,[]);assert.deepEqual(errors,[])
   await sel(p,'sc-back').click()
   await sel(p,'settings-center').waitFor({state:'hidden'})
   assert.equal(await sel(p,'p4-workbench-config').count(),0)
   console.log('PASS S4 real entry registry and boundary matrix',width,height,lang,theme,seen.size,forcedColors)
   await p.close()
  }
 }finally{await browser?.close();server.close()}
})().catch(e=>{console.error(e);process.exitCode=1})
