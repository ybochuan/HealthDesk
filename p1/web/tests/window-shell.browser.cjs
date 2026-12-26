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
function mock({lang,theme,native=false}){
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
 window.__TAURI_INTERNALS__={transformCallback:()=>0,invoke:async cmd=>({
   authenticate:{token:'demo',username:'Demo',accountId:'demo-household',selfMemberId:member.id,members:[member],backups:[],restoreCleanupPending:false},
   enter:session,preview_enabled:false,pending_alerts:[],reminder_agenda:[],
   medical_reference_info:{schemaVersion:1,version:1,indicatorCount:1,sourceCount:1,categories:['vitals']},
   read_alerts:{version:1,enabled:false,desktop:false,locked:true,inAppOnly:false,follow:false,medication:false,routine:false,routineMode:'both',clock:'09:00',rules:[],marks:{}},
 })[cmd]}
 if(!native)return
 // Only this disposable browser context models Win32 geometry. Exercise the real
 // Tauri JS adapter / controller / Vue gate together without claiming a physical HWND.
 window.isTauri=true
 const bridge=window.__TAURI_INTERNALS__,ordinary=bridge.invoke
 bridge.metadata={currentWindow:{label:'main'},currentWebview:{label:'main'}}
 const win=window.__testWindow={x:250,y:190,width:890,height:482,max:false,resizable:false,calls:[]}
 const display={position:{x:0,y:0},size:{width:1536,height:900}}
 bridge.invoke=async(cmd,args={})=>{
  win.calls.push(cmd)
  if(cmd==='set_window_surface'){
   if(!['auth','workspace'].includes(args.surface))throw new Error('Unknown native appearance')
   if(window.__failReader&&args.surface==='workspace')throw new Error('Synthetic resize dependency failure')
   if(window.__holdAuth&&args.surface==='auth'){
    window.__holdAuth=false
    await new Promise(r=>window.__releaseAuth=r)
    window.__releaseAuth=null
   }
   return args.surface==='auth'?'custom-rounded':'rectangular'
  }
  if(cmd==='plugin:event|listen')return 1
  if(!cmd.startsWith('plugin:window|'))return ordinary(cmd,args)
  const op=cmd.split('|')[1]
  if(op==='current_monitor')return {name:'Synthetic monitor',scaleFactor:1,...display,workArea:display}
  if(op==='is_maximized')return win.max
  if(op==='is_minimized')return false
  if(op==='is_visible')return true
  if(op==='scale_factor')return 1
  if(op==='outer_position')return {x:win.x,y:win.y}
  if(op==='outer_size'||op==='inner_size')return {width:win.width,height:win.height}
  if(op==='set_resizable')win.resizable=args.value
  if(op==='toggle_maximize')win.max=!win.max
  if(op==='unmaximize')win.max=false
  if(op==='set_size'||op==='set_position'){
   const box=JSON.parse(JSON.stringify(args.value)).Physical
   Object.assign(win,box)
   if(op==='set_size')await window.__sizeViewport(box)
  }
 }

}
function sel(p,id){return p.locator('[data-test='+id+']')}
;(async()=>{
 await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve))
 let browser
 try{
  const executablePath=process.env.HEALTHDESK_CHROMIUM_PATH
  browser=await chromium.launch(executablePath?{headless:true,executablePath,args:['--no-sandbox']}:{headless:true,channel:'msedge'})
  for(const [width,height,lang,theme,reducedMotion] of [[1440,900,'zh','light','no-preference'],[1280,810,'en','dark','reduce'],[853,480,'zh','dark','no-preference'],[700,400,'en','light','reduce']]){
   const p=await browser.newPage({viewport:{width,height},reducedMotion,timezoneId:'UTC'})
   p.setDefaultTimeout(10000)
   const errors=[];p.on('pageerror',e=>errors.push(e.message))
   await p.addInitScript(mock,{lang,theme});await p.goto('http://127.0.0.1:'+server.address().port)
   assert.equal(await sel(p,'auth-minimize').count(),1,'login minimize button unavailable')
   assert.equal(await sel(p,'auth-close').count(),1)
   assert.equal(await sel(p,'chrome-maximize').count(),0)
   assert.equal(await sel(p,'workspace-settings').count(),0,'unauthenticated member action')
   const authBox=await sel(p,'auth-window-bar').boundingBox()
   assert(authBox&&Math.abs(authBox.height-32)<=1)
   if(process.env.HD_WINDOW_SCREENSHOTS&&width>=1280){
    await fs.mkdir(process.env.HD_WINDOW_SCREENSHOTS,{recursive:true})
    await p.setViewportSize({width:890,height:482})
    await p.screenshot({path:path.join(process.env.HD_WINDOW_SCREENSHOTS,'auth-'+theme+'.png'),animations:'disabled'})
    await p.setViewportSize({width,height})
   }
   await sel(p,'public-medical-reference').click()
   const authDialog=sel(p,'public-reader');await authDialog.waitFor()
   assert.equal(await p.locator('.window-stage').getAttribute('data-surface'),'reference')
   assert.equal(await p.locator('.gate,[data-test=workspace-settings]').count(),0)
   for(const key of ['chrome-minimize','chrome-maximize','chrome-close'])assert(await sel(p,key).evaluate(el=>{const r=el.getBoundingClientRect();return el.contains(document.elementFromPoint(r.x+r.width/2,r.y+r.height/2))}),key+' blocked by reference modal')
   await p.keyboard.press('Escape');await authDialog.waitFor({state:'hidden'})
   await sel(p,'username').locator('input').fill('Demo')
   await p.locator('.gate input[type=password]').first().fill('Synthetic-password')
   await p.locator('.gate button[type=submit]').click();await p.locator('.person').first().click()
   const bar=sel(p,'window-chrome');await bar.waitFor()
   assert.equal(await sel(p,'auth-window-bar').count(),0)
   assert.equal(await p.locator('#app aside .setting').count(),0,'duplicate old sidebar actions')
   assert.equal(await sel(p,'family').count(),1,'duplicate member selector')
   const box=await bar.boundingBox();assert(box&&box.y===0&&Math.abs(box.height-36)<=1)
   const content=await p.locator('.window-stage__body').boundingBox();assert(content&&content.y>=box.height&&content.height+content.y<=height+1)
   if(process.env.HD_WINDOW_SCREENSHOTS&&width>=1280)await p.screenshot({path:path.join(process.env.HD_WINDOW_SCREENSHOTS,'workspace-'+theme+'.png'),animations:'disabled'})

   for(const key of ['chrome-minimize','chrome-maximize','chrome-close']){
    const element=await sel(p,key).boundingBox()
    assert(element&&element.x>=0&&element.x+element.width<=width)
   }
   const hit=control=>control.evaluate(el=>{const r=el.getBoundingClientRect();return el.contains(document.elementFromPoint(r.x+r.width/2,r.y+r.height/2))})
   const openAction=async id=>{if(!(await sel(p,id).isVisible()))await sel(p,'chrome-more').click();assert(await sel(p,id).isVisible(),id+' invisible');await sel(p,id).click()}
   await openAction('medical-reference-open');let dlg=p.getByRole('dialog').last();await dlg.waitFor()
   for(const key of ['chrome-minimize','chrome-maximize','chrome-close'])assert(await hit(sel(p,key)),key+' blocked by business modal')
   if(width>760)assert(!await hit(sel(p,'workspace-settings')),'business shortcuts must not cross a modal')

   await p.keyboard.press('Escape');await dlg.waitFor({state:'hidden'})
   await openAction('workspace-backup');await dlg.waitFor()
   await p.keyboard.press('Escape');await dlg.waitFor({state:'hidden'})
   await openAction('workspace-settings');await sel(p,'settings-center').waitFor()
   await p.keyboard.press('Escape');await sel(p,'settings-center').waitFor({state:'detached'})
   await p.locator('.window-stage__body').evaluate(el=>{el.scrollTop=el.scrollHeight})
   assert.equal((await bar.boundingBox()).y,0)
   await openAction('workspace-lock')
   await sel(p,'auth-window-bar').waitFor();await sel(p,'locked').waitFor()
   assert.equal(await sel(p,'window-chrome').count(),0,'locked chrome still showed workspace')
   assert.equal(await sel(p,'workspace-settings').count(),0,'locked member action remains')
   assert.deepEqual(errors,[])
   console.log('PASS shell',width,height,lang,theme)
   await p.close()
  }
  const p=await browser.newPage({viewport:{width:890,height:482}});p.setDefaultTimeout(6000)
  await p.exposeFunction('__sizeViewport',size=>p.setViewportSize(size))
  await p.addInitScript(mock,{lang:'en',theme:'light',native:true});await p.goto('http://127.0.0.1:'+server.address().port)
  const open=sel(p,'public-medical-reference'),reader=sel(p,'public-reader')
  await open.waitFor();await sel(p,'username').locator('input').fill('Synthetic-only')
  await p.locator('.gate input[type=password]').fill('mock-password')
  const auth=await p.evaluate(()=>({width:window.__testWindow.width,height:window.__testWindow.height}))
  await open.press('Enter');await reader.waitFor()
  const snap=()=>p.evaluate(()=>({...window.__testWindow}))
  assert.deepEqual(p.viewportSize(),{width:1280,height:810})
  assert(await p.locator('.gate').count()===0)
  assert.equal((await snap()).resizable,true)
  await sel(p,'chrome-maximize').click();assert((await snap()).max)
  await reader.locator('[data-test=public-reference-back]').click()
  await open.waitFor();assert.deepEqual(p.viewportSize(),auth)
  assert(!(await snap()).resizable&&!(await snap()).max)
  assert.equal(await sel(p,'username').locator('input').inputValue(),'Synthetic-only')
  assert.equal(await p.locator('.gate input[type=password]').inputValue(),'')
  await p.waitForFunction(()=>document.activeElement?.dataset.test==='public-medical-reference')
  // Failed resize never exposes the reader or credentials; Back does not require a successful retry.
  await p.evaluate(()=>window.__failReader=true);await open.press('Enter')
  await p.locator('.chrome-transition button').first().waitFor()
  assert.equal(await reader.count(),0);assert.equal(await p.locator('.gate').count(),0)
  await p.getByRole('button',{name:'Back',exact:true}).click();await open.waitFor()
  assert.equal((await snap()).calls.filter(x=>['enter','authenticate','resume_locked','touch','original_pdf','medical_update_check'].includes(x)).length,0)
  await p.evaluate(()=>window.__failReader=false)
  await open.press('Enter');await reader.waitFor()
  const alert=()=>p.evaluate(()=>window.dispatchEvent(new Event('hd-alert-open')))
  await alert();assert.equal(await reader.count(),1,'signed-out reader is not an unlock context')
  await p.keyboard.press('Escape');await open.waitFor()
  await p.locator('.gate input[type=password]').fill('Synthetic-password')
  await p.locator('.gate button[type=submit]').click();await p.locator('.person').first().click()
  await sel(p,'workspace-lock').click();await sel(p,'locked').waitFor()
  const pw=sel(p,'locked-password').locator('input')
  await open.click();await reader.waitFor();await p.evaluate(()=>window.__holdAuth=true)
  const resumeCount=(await snap()).calls.filter(x=>x==='resume_locked').length
  await alert()
  await p.waitForFunction(()=>!!window.__releaseAuth)
  assert.equal(await reader.count(),0);assert.equal(await pw.count(),0)
  assert.equal(await p.locator('.chrome-transition').count(),1,'unlock must wait for native geometry')
  await p.evaluate(()=>window.__releaseAuth());await pw.waitFor()
  await p.waitForFunction(()=>document.activeElement===document.querySelector('[data-test=locked-password] input'))
  assert.equal((await snap()).calls.filter(x=>x==='resume_locked').length,resumeCount)
  assert.equal((await snap()).calls.filter(x=>x==='acknowledge_alert').length,0)
  // An intervening system lock invalidates the deferred notification focus.
  await open.click();await reader.waitFor();await p.evaluate(()=>window.__holdAuth=true)
  await alert();await p.waitForFunction(()=>!!window.__releaseAuth)
  await p.evaluate(()=>{window.dispatchEvent(new CustomEvent('hd-session-lock',{detail:{nativeLocked:true}}));window.__releaseAuth()})
  await pw.waitFor()
  assert.equal(await pw.evaluate(el=>el===document.activeElement),false,'a revoked return must not deliver old notification focus')
  await p.close();console.log('PASS real JS native adapter with simulated display: expand, maximize, Back, resize rejection, no member IPC, deferred notification focus')

 }finally{await browser?.close();server.close()}
})().catch(error=>{console.error(error);server.close();process.exitCode=1})
