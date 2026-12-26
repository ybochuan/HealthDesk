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
 const kid={...member,id:'child',name:'Second synthetic',role:'child',creationOrigin:'manual'}
 const order=['overview','history','externalHistory','r3Inbox','reports','calendar','sleep','routine','episode','encounter','medLog','familyCabinet','womenHealth','lifestyle','oralHealth','meals','activity','visit']
 const prefs={demo:{revision:0,view:'trend',cards:['bp','pulse','weight','glucose']},child:{revision:0,view:'trend',cards:['bp','pulse','weight','glucose']}}
 for(const x of Object.values(prefs))x.navigation={order:[...order],hidden:[]}
 let closeMode='automatic'
 let activeMember=member,n=0,menu=()=>({token:'menu-'+n,username:'Demo',accountId:'demo-household',selfMemberId:'demo',members:[member,kid],backups:[],restoreCleanupPending:false})
 window.supportCalls=[];window.prefWrites=[]
 Object.defineProperty(navigator,'clipboard',{configurable:true,value:{writeText:async value=>{window.copiedDiagnostic=value;if(window.delayClipboard){window.delayClipboard=false;await new Promise((_,reject)=>window.rejectOldCopy=()=>reject(new Error('denied old copy')))}if(window.rejectClipboard)throw new Error('denied')}}})
 window.__s2Writes=[]
 window.__TAURI_INTERNALS__={transformCallback:()=>0,invoke:async (cmd,args)=> {
  if(cmd.startsWith('settings_')){
   window.supportCalls.push({cmd,token:args?.token,preview:args?.preview,kind:args?.kind})
   const household=['settings_storage','settings_backup_ids','settings_verify_backup'].includes(cmd)
   if(args?.token!==(household?menu().token:session.token))throw {code:'session.locked'}
   const usage={bytes:1048576,count:1,latestMs:1760000000000}
   if(cmd==='settings_last_backup')return null
   if(cmd==='settings_storage')return {archiveBytes:2097152,memberBackups:usage,familyBackups:usage,cabinetBackups:usage}
   if(cmd==='settings_backup_ids')return ['a'.repeat(32)]
   if(cmd==='settings_verify_backup'){if(args.pass!=='synthetic-good')throw {code:'auth.invalidCredentials'};return null}
   if(cmd==='settings_ocr_status')return {loaded:false}
   if(cmd==='settings_ocr_test'){if(window.failOcr)throw {code:'report.ocrFailed',traceId:window.validTrace?'a'.repeat(32):'D:/private-report-secret'};return {loaded:true}}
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
  if(cmd==='app_update_info')return {enabled:false,currentVersion:'0.1.0'}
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
 const findings=[]
 try{
  browser=await chromium.launch(process.env.HEALTHDESK_CHROMIUM_PATH?{headless:true,executablePath:process.env.HEALTHDESK_CHROMIUM_PATH,args:['--no-sandbox']}:{headless:true,channel:'msedge'})
  for(const [width,height,lang,theme] of [[1440,900,'zh','light'],[853,480,'en','dark']]){
   const p=await browser.newPage({viewport:{width,height},timezoneId:'UTC'});p.setDefaultTimeout(8000)
   const errors=[];p.on('pageerror',e=>errors.push(e.message))
   await p.addInitScript(mock,{lang,theme});await p.goto('http://127.0.0.1:'+server.address().port)
   await sel(p,'username').locator('input').fill('Demo')
   await p.locator('.gate input[type=password]').first().fill('Synthetic-password')
   await p.locator('.gate button[type=submit]').click();await p.locator('.person').first().click()
   const category=async id=>{if(await sel(p,'sc-mobile-category').isVisible())await sel(p,'sc-mobile-category').selectOption(id);else await sel(p,'sc-nav-'+id).click()}
   await sel(p,'workspace-settings').click();await sel(p,'settings-center').waitFor();await category('data')
   await sel(p,'sc-last-backup').waitFor();await sel(p,'sc-cache-pending').waitFor()
   await sel(p,'sc-route-data.storage').click();await sel(p,'family-storage').waitFor();await sel(p,'sc-storage-summary').waitFor()
   assert((await sel(p,'sc-storage-summary').innerText()).includes('2 MiB'))
   for(const kind of ['member','family','cabinet']){
    await sel(p,'sc-verify-kind').selectOption(kind)
    await sel(p,'sc-verify-file').waitFor()
    await sel(p,'sc-verify-pass').fill('wrong')
    await sel(p,'sc-verify-backup').click();await sel(p,'sc-storage-error').waitFor()
    assert.equal(await sel(p,'sc-verify-pass').inputValue(),'')
    await sel(p,'sc-verify-pass').fill('synthetic-good')
    await sel(p,'sc-verify-backup').click();await sel(p,'sc-verify-pass-result').waitFor()
   }
   const storageCalls=await p.evaluate(()=>window.supportCalls)
   assert(storageCalls.filter(c=>c.cmd==='settings_verify_backup').every(c=>c.token.startsWith('menu-')))
   await sel(p,'family-storage-back').click();await p.locator('.person').first().click()
   await sel(p,'workspace-settings').click();await category('devices');await sel(p,'sc-ocr-state').waitFor()
   await p.evaluate(()=>window.failOcr=true);await sel(p,'sc-ocr-test').click();await sel(p,'sc-support-error').waitFor()
   assert(!(await sel(p,'sc-support-error').innerText()).includes('private-report'))
   const claim=(ok,why)=>{if(!ok)findings.push(lang+': '+why)}
   const copy=sel(p,'sc-support-error').locator('button').first(),copied=lang==='zh'?'已复制':'Copied'
   claim(await copy.innerText()===(lang==='zh'?'复制错误码':'Copy error code'),'when trace is invalid the action must name only the error code')
   await p.evaluate(()=>window.rejectClipboard=true);await copy.click()
   claim((await sel(p,'sc-support-error').innerText()).includes(lang==='zh'?'未能复制。请选中上方错误码手动复制。':'Couldn’t copy. Select and copy the code above.'),'clipboard denial must provide feedback')
   await p.evaluate(()=>window.rejectClipboard=false);await copy.click()
   await sel(p,'sc-support-error').getByText(copied,{exact:true}).waitFor()
   assert.equal(await p.evaluate(()=>window.copiedDiagnostic),'report.ocrFailed')
   await p.evaluate(()=>{window.validTrace=true;window.delayClipboard=true})
   await sel(p,'sc-ocr-test').click()
   await sel(p,'sc-support-error').locator('code').getByText('report.ocrFailed · '+'a'.repeat(32),{exact:true}).waitFor()
   assert.equal(await copy.innerText(),lang==='zh'?'复制错误码与追踪号':'Copy code and trace')
   await copy.click();await p.waitForFunction(()=>!!window.rejectOldCopy)
   await copy.click();await sel(p,'sc-support-error').getByText(copied,{exact:true}).waitFor()
   assert.equal(await p.evaluate(()=>window.copiedDiagnostic),'report.ocrFailed · '+'a'.repeat(32))
   await p.evaluate(async()=>{window.rejectOldCopy();await new Promise(r=>setTimeout(r,0))})
   claim((await sel(p,'sc-support-error').innerText()).includes(copied),'a stale failed copy cannot erase the newer successful feedback')
   await p.evaluate(()=>window.failOcr=false);await sel(p,'sc-ocr-test').click();await sel(p,'sc-ocr-test-result').waitFor()
   await category('about');await sel(p,'sc-diag-test').click();await sel(p,'sc-diag-preview').waitFor()
   assert(await sel(p,'sc-diag-export').isDisabled())
   await sel(p,'sc-diag-confirm').check();await sel(p,'sc-diag-export').click();await sel(p,'sc-diag-exported').waitFor()
   const exported=await p.evaluate(()=>window.supportCalls.find(c=>c.cmd==='settings_export_diagnostics'))
   assert.deepEqual(exported.preview,{version:'0.1.0',architecture:'x86_64',database:'passed',ocr:'notLoaded',webviewVersion:'145.0.1.2'})
   assert(exported.token.startsWith('member-'))
   await sel(p,'sc-error-search').fill('session.locked');assert.equal(await p.locator('.sc-error-list code').count(),1)
   assert.equal(await p.locator('.sc-error-list code').innerText(),'session.locked')
   await sel(p,'sc-error-search').fill('no.such.synthetic.code')
   claim((await p.locator('.sc-error-list').innerText()).includes(lang==='zh'?'没有匹配的错误码。请换个关键词。':'No matching error codes. Try another keyword.'),'error catalog no-results must not say no matching settings')
   assert.equal(await p.evaluate(()=>window.supportCalls.filter(c=>c.cmd==='settings_project_page').length),0)
   await p.evaluate(()=>window.delayDiagnostic=true);await sel(p,'sc-diag-test').click();await p.waitForFunction(()=>!!window.finishDiagnostic)
   await category('devices');await p.evaluate(()=>window.finishDiagnostic());await sel(p,'sc-ocr-panel').waitFor()
   assert.equal(await sel(p,'sc-diag-preview').count(),0)
   assert.deepEqual(errors,[])
   console.log('PASS S3b support and scoped backup verification',width,height,lang,theme)
   await p.close()
  }
  assert.deepEqual(findings,[],'Q3 diagnostic status feedback')
 }finally{await browser?.close();server.close()}
})().catch(e=>{console.error(e);process.exitCode=1})
