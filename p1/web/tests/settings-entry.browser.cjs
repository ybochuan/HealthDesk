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
 window.__s2Writes=[]
 window.__TAURI_INTERNALS__={transformCallback:()=>0,invoke:async (cmd,args)=> {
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
function sel(p,id){return p.locator('[data-test='+id+']')}

;(async()=>{
 await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve))
 let browser
 try{
  browser=await chromium.launch(process.env.HEALTHDESK_CHROMIUM_PATH?{headless:true,executablePath:process.env.HEALTHDESK_CHROMIUM_PATH,args:['--no-sandbox']}:{headless:true,channel:'msedge'})
  for(const [width,height,lang,theme] of [[1440,900,'zh','light'],[853,480,'en','dark']]){
   const p=await browser.newPage({viewport:{width,height},timezoneId:'UTC'});p.setDefaultTimeout(5000)
   const errors=[];p.on('pageerror',e=>errors.push(e.message))
   await p.addInitScript(mock,{lang,theme});await p.goto('http://127.0.0.1:'+server.address().port)
   await sel(p,'username').locator('input').fill('Demo')
   await p.locator('.gate input[type=password]').first().fill('Synthetic-password')
   await p.locator('.gate button[type=submit]').click();await p.locator('.person').first().click()
   await sel(p,'workspace-settings').click()
   await sel(p,'settings-center').waitFor()
   assert.equal(await p.locator('#app').isVisible(),false)
   assert.equal(await sel(p,'sc-legacy').count(),0)
   assert.equal(await p.locator('.t-dialog:visible').count(),0)
   await p.waitForFunction(()=>document.activeElement?.getAttribute('data-test')==='sc-title')
   await sel(p,'sc-language').selectOption(lang==='zh'?'en':'zh')
   assert.equal(await p.locator('html').getAttribute('lang'),lang==='zh'?'en-US':'zh-CN')
   const category=async id=>{if(await sel(p,'sc-mobile-category').isVisible())await sel(p,'sc-mobile-category').selectOption(id);else await sel(p,'sc-nav-'+id).click()}
   await category('appearance')
   await sel(p,'sc-theme-preview-'+(theme==='light'?'dark':'light')).click()
   assert.equal(await p.locator('html').getAttribute('theme-mode'),theme==='light'?'dark':'light')
   await sel(p,'atlas-visible').click()
   await p.waitForFunction(()=>window.__s2Writes.some(([c,a])=>c==='body_links'&&a.change.edit.visible===false))
   if(process.env.HD_S2_SCREENSHOTS){await fs.mkdir(process.env.HD_S2_SCREENSHOTS,{recursive:true});await p.screenshot({path:path.join(process.env.HD_S2_SCREENSHOTS,'appearance-'+width+'.png')})}
   await category('notifications')
   await sel(p,'alert-enabled').check()
   await p.waitForFunction(()=>window.__s2Writes.some(([c,a])=>c==='save_alerts'&&a.value.enabled===true))
   await p.evaluate(()=>{window.__s2Reject=true})
   await sel(p,'alert-follow').click()
   await p.waitForFunction(()=>!document.querySelector('[data-test=alert-follow]').checked&&!document.querySelector('[data-test=alert-follow]').disabled)
   assert.equal(await p.locator('.settings-workspace [role=alert]').count(),1,'failed save must report unconfirmed state')
   await sel(p,'alert-follow').check()
   await p.waitForFunction(()=>document.querySelector('[data-test=alert-follow]').checked&&!document.querySelector('[data-test=alert-follow]').disabled)
   await sel(p,'alert-private').check()
   await p.waitForFunction(()=>document.querySelector('[data-test=alert-preview]').disabled)
   await sel(p,'alert-private').uncheck()
   if(process.env.HD_S2_SCREENSHOTS)await p.screenshot({path:path.join(process.env.HD_S2_SCREENSHOTS,'notifications-'+width+'.png')})
   await sel(p,'dose-add').click()
   await sel(p,'dose-name').fill('Synthetic draft')
   await sel(p,'dose-time').fill('12:00')
   assert(await sel(p,'sc-back').isDisabled(),'a rule draft must not disappear on navigation')
   await p.evaluate(()=>{window.__s2Reject=true;window.__s2RejectRead=true})
   await sel(p,'dose-save').click()
   await p.locator('.settings-workspace [role=alert]').waitFor()
   assert.equal(await sel(p,'dose-name').inputValue(),'Synthetic draft','failed readback must not discard draft')
   assert(await sel(p,'sc-back').isDisabled(),'draft must remain protected after failed readback')
   await p.keyboard.press('Escape')
   await sel(p,'dose-add').waitFor()
   await p.locator('.settings-workspace .sc-live-advice button').first().click()
   await sel(p,'alert-enabled').waitFor()
   await sel(p,'sc-back').click()
   await sel(p,'settings-center').waitFor({state:'detached'})
   assert.equal(await p.locator('#app').isVisible(),true)
   assert.equal(await sel(p,'body-view').count(),0)
   assert.equal(await p.evaluate(()=>document.activeElement?.getAttribute('data-test')),'workspace-settings')
   await sel(p,'center-toggle').click()
   await sel(p,'center-settings').click()
   await sel(p,'settings-center').waitFor()
   await sel(p,'sc-section-notifications').waitFor()
   await p.keyboard.press('Escape');await sel(p,'settings-center').waitFor({state:'detached'})
   await sel(p,'workspace-settings').click();await sel(p,'settings-center').waitFor()
   await category('notifications');await sel(p,'dose-add').click();await sel(p,'dose-name').fill('Synthetic lock draft')
   await sel(p,'workspace-lock').click();await sel(p,'locked').waitFor()
   assert.equal(await sel(p,'settings-center').count(),0)
   assert.equal(await sel(p,'dose-name').count(),0)
   assert.deepEqual(errors,[])
   console.log('PASS settings entry',width,height,lang,theme);await p.close()
  }
 }finally{await browser?.close();server.close()}
})().catch(e=>{console.error(e);process.exitCode=1})
