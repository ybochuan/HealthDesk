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
 const prefs={demo:{revision:0,view:'trend',cards:['bp','pulse','weight','glucose']},child:{revision:0,view:'trend',cards:['bp','pulse','weight','glucose']}}
 let activeMember=member,n=0,menu=()=>({token:'menu-'+n,username:'Demo',accountId:'demo-household',selfMemberId:'demo',members:[member,kid],backups:[],restoreCleanupPending:false})
 window.prefWrites=[]
 window.__s2Writes=[]
 window.__TAURI_INTERNALS__={transformCallback:()=>0,invoke:async (cmd,args)=> {
  if(cmd==='authenticate')return menu()
  if(cmd==='enter'){activeMember=args.member==='child'?kid:member;session.token='member-'+n;return {...session,profile:activeMember.id,member:activeMember}}
  if(cmd==='leave'){n++;return menu()}
  if(cmd==='workspace_preferences'){
   if(args.token!==session.token)throw {code:'session.locked'}
   const key=activeMember.id
   if(args.change){window.prefWrites.push([key,args.change]);if(window.delayPrefs)await new Promise(r=>window.finishPrefs=r);if(window.rejectPrefs){window.rejectPrefs=false;throw {code:'record.revisionConflict'}}
    if(args.change.expected!==prefs[key].revision)throw {code:'record.revisionConflict'}
    prefs[key]={revision:prefs[key].revision+1,view:args.change.view,cards:[...args.change.cards]}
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
 try{
  browser=await chromium.launch(process.env.HEALTHDESK_CHROMIUM_PATH?{headless:true,executablePath:process.env.HEALTHDESK_CHROMIUM_PATH,args:['--no-sandbox']}:{headless:true,channel:'msedge'})
  for(const [width,height,lang,theme] of [[1440,900,'zh','light'],[853,480,'en','dark']]){
   const p=await browser.newPage({viewport:{width,height},timezoneId:'UTC',reducedMotion:'no-preference'});p.setDefaultTimeout(7000)
   const errors=[];p.on('pageerror',e=>errors.push(e.message))
   await p.addInitScript(mock,{lang,theme});await p.goto('http://127.0.0.1:'+server.address().port)
   await sel(p,'username').locator('input').fill('Demo')
   await p.locator('.gate input[type=password]').first().fill('Synthetic-password')
   await p.locator('.gate button[type=submit]').click();await p.locator('.person').first().click()
   const category=async id=>{if(await sel(p,'sc-mobile-category').isVisible())await sel(p,'sc-mobile-category').selectOption(id);else await sel(p,'sc-nav-'+id).click()}
   const settings=async id=>{await sel(p,'workspace-settings').click();await sel(p,'settings-center').waitFor();await category(id)}
   await settings('appearance')
   await sel(p,'sc-density').selectOption('compact')
   assert.equal(await p.locator('html').getAttribute('data-hd-density'),'compact')
   assert(await sel(p,'settings-center').evaluate(el=>el.classList.contains('sc-compact')))
   await p.evaluate(()=>{const write=Storage.prototype.setItem;Storage.prototype.setItem=function(k,v){if(window.failDeviceSave&&k==='hd.device-preferences.v1')throw Error('synthetic storage failure');return write.call(this,k,v)};window.failDeviceSave=true})
   await sel(p,'sc-density').selectOption('standard')
   await p.locator('.settings-workspace [role=alert]').waitFor()
   assert.equal(await sel(p,'sc-density').inputValue(),'compact')
   assert.equal(await p.locator('html').getAttribute('data-hd-density'),'compact')
   await p.evaluate(()=>window.failDeviceSave=false)
   await sel(p,'sc-text-scale').selectOption('125')
   assert.equal(await p.locator('html').evaluate(el=>el.style.getPropertyValue('--hd-text-scale')),'1.25')
   assert(await sel(p,'settings-center').evaluate(el=>el.scrollWidth<=el.clientWidth+1))
   await sel(p,'sc-motion').selectOption('reduce')
   assert.equal(await p.locator('html').getAttribute('data-hd-motion'),'reduce')
   assert.equal(await sel(p,'sc-back').evaluate(el=>getComputedStyle(el).transitionDuration),'0s')
   await sel(p,'sc-member-view').selectOption('activity')
   await p.waitForFunction(()=>window.prefWrites.some(([m,c])=>m==='demo'&&c.view==='activity'))
   await sel(p,'sc-member-cards').click()
   const dialog=p.getByRole('dialog');await dialog.waitFor()
   await dialog.locator('input[value=temp]').check()
   await dialog.locator('button.primary').click()
   await dialog.waitFor({state:'hidden'})
   await p.waitForFunction(()=>window.prefWrites.some(([m,c])=>m==='demo'&&c.cards.includes('temp')))
   await settings('general');await sel(p,'sc-start-page').selectOption('calendar')
   await sel(p,'sc-back').click();await sel(p,'family').click();await p.locator('.person').filter({hasText:'Second synthetic'}).click()
   await sel(p,'cal-month').waitFor()
   await settings('appearance')
   assert.equal(await sel(p,'sc-member-view').inputValue(),'trend')
   assert((await sel(p,'sc-member-cards').innerText()).includes('4'))
   assert.equal(await sel(p,'sc-density').inputValue(),'compact')
   await p.evaluate(()=>window.rejectPrefs=true)
   await sel(p,'sc-member-view').selectOption('activity')
   await p.locator('.settings-workspace [role=alert]').waitFor()
   assert.equal(await sel(p,'sc-member-view').inputValue(),'trend')
   await sel(p,'sc-back').click();await sel(p,'family').click();await p.locator('.person').first().click()
   await settings('appearance');assert.equal(await sel(p,'sc-member-view').inputValue(),'activity')
   assert((await sel(p,'sc-member-cards').innerText()).includes('5'))
   await sel(p,'sc-reset-member').click();await sel(p,'sc-reset-confirm').click()
   await p.waitForFunction(()=>document.querySelector('[data-test=sc-member-view]')?.value==='trend')
   assert((await sel(p,'sc-member-cards').innerText()).includes('4'))
   assert.equal(await p.locator('html').getAttribute('data-hd-density'),'compact')
   await sel(p,'sc-reset-device').click();await sel(p,'sc-reset-confirm').click()
   assert.equal(await p.locator('html').getAttribute('data-hd-density'),'standard')
   assert.equal(await p.locator('html').getAttribute('data-hd-motion'),'system')
   assert.equal(await p.locator('html').evaluate(el=>el.style.getPropertyValue('--hd-text-scale')),'1')
   assert.equal(await p.evaluate(()=>JSON.parse(localStorage.getItem('hd.device-preferences.v1')).startPage),'overview')
   assert.equal(await p.evaluate(()=>localStorage.getItem('ui.cards')),null)
   assert.equal(await p.evaluate(()=>localStorage.getItem('ui.view')),null)
   await p.emulateMedia({reducedMotion:'reduce'})
   assert.equal(await sel(p,'sc-back').evaluate(el=>getComputedStyle(el).transitionDuration),'0s','system preference cannot be forced on')
   await sel(p,'sc-density').selectOption('compact')
   await sel(p,'sc-text-scale').selectOption('110')
   await category('general');await sel(p,'sc-start-page').selectOption('history')
   await p.reload()
   await sel(p,'username').locator('input').fill('Demo')
   await p.locator('.gate input[type=password]').first().fill('Synthetic-password')
   await p.locator('.gate button[type=submit]').click();await p.locator('.person').first().click()
   assert.equal(await p.locator('html').getAttribute('data-hd-density'),'compact')
   assert.equal(await p.locator('html').evaluate(el=>el.style.getPropertyValue('--hd-text-scale')),'1.1')
   assert.equal(await p.locator('#app .nav button[aria-current=page]').getAttribute('aria-label'),await p.locator('#app main h1').innerText())
   assert.equal(await p.evaluate(()=>JSON.parse(localStorage.getItem('hd.device-preferences.v1')).startPage),'history')
   await settings('appearance');await p.evaluate(()=>window.delayPrefs=true)
   await sel(p,'sc-member-view').selectOption('activity')
   await p.waitForFunction(()=>!!window.finishPrefs)
   await sel(p,'workspace-lock').click();await sel(p,'locked').waitFor()
   await p.evaluate(()=>window.finishPrefs())
   assert.equal(await sel(p,'settings-center').count(),0)
   assert.equal(await sel(p,'sc-member-view').count(),0)
   assert.deepEqual(errors,[]);console.log('PASS S3a preferences',width,height,lang,theme);await p.close()
  }
 }finally{await browser?.close();server.close()}
})().catch(e=>{console.error(e);process.exitCode=1})
