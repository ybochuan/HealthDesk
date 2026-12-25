// Run from the repository root after the frontend build. Synthetic Tauri IPC only.
const assert=require('node:assert/strict')
const http=require('node:http')
const fs=require('node:fs/promises')
const path=require('node:path')
const {chromium}=require(process.env.HEALTHDESK_PLAYWRIGHT||path.resolve('.p0/design-tools/playwright/package'))
const root=path.resolve('p1/web/dist')
const server=http.createServer(async(req,res)=>{
 const file=path.resolve(root,'.'+(req.url==='/'?'/index.html':new URL(req.url,'http://localhost').pathname))
 if(!file.startsWith(root+path.sep))return res.writeHead(404).end()
 try{
  const body=await fs.readFile(file)
  res.writeHead(200,{'content-type':({'.html':'text/html','.js':'text/javascript','.css':'text/css','.svg':'image/svg+xml'})[path.extname(file)]||'application/octet-stream'}).end(body)
 }catch{res.writeHead(404).end()}
})
function mock({lang,theme,enabled}){
 localStorage.setItem('lang',lang);localStorage.setItem('theme',theme)
 const member={id:'fixture',name:'Fixture Member',role:'selfRole',label:'',profileAvailable:true,creationOrigin:'registration',state:'active',revision:1}
 const family={token:'fixture',username:'Fixture',accountId:'fixture-household',selfMemberId:member.id,members:[member],backups:[],restoreCleanupPending:false}
 const session=Object.fromEntries(['medications','encounters','episodes','routines','activities','sleeps','follows','entries','changes','reports'].map(key=>[key,[]]))
 session.token='fixture';session.profile='fixture';session.member=member
 window.updateCalls=[]
 window.updateMode='normal';window.transfer=null;window.downloadCount=0
 window.__TAURI_INTERNALS__={transformCallback:()=>0,invoke:async(cmd,args)=>{
  if(cmd.startsWith('app_update_'))window.updateCalls.push([cmd,args??{}])
  if(cmd==='app_update_download'){
   const n=++window.downloadCount
   window.transfer={transferId:args.transferId,version:args.expectedVersion,received:512*1024,total:n===1?1024*1024:null,phase:'receiving',cancelled:false}
   return new Promise(resolve=>{window.finishDownload=completed=>{window.transfer=null;resolve(completed)}})
  }
  if(cmd==='app_update_transfer_status')return window.transfer
  if(cmd==='app_update_cancel_download'){
   if(args.transferId!==window.transfer?.transferId)return false
   window.transfer.cancelled=true;return true
  }
  if(cmd==='app_update_check'&&window.updateMode==='offline')throw 'appUpdate.network'
  if(cmd==='app_update_install'&&window.updateMode==='withdrawn')throw 'appUpdate.changed'
  return ({authenticate:family,enter:session,leave:family,preview_enabled:false,pending_alerts:[],reminder_agenda:[],
   read_alerts:{version:1,enabled:false,desktop:false,locked:true,inAppOnly:false,follow:false,medication:false,routine:false,routineMode:'both',clock:'09:00',rules:[],marks:{}},
   app_update_info:{enabled,currentVersion:'0.1.0',lastAttempt:{targetVersion:'0.1.1',applied:false}},
   app_update_check:{version:'0.2.0',notes:'<img src="https://example.com/private" onerror="alert(1)">'},
  })[cmd]
 }}
}
;(async()=>{
 await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve))
 const executablePath=process.env.HEALTHDESK_CHROMIUM_PATH
 const browser=await chromium.launch(executablePath?{headless:true,executablePath,args:['--no-sandbox']}:{headless:true,channel:'msedge'})
 try{
  const url='http://127.0.0.1:'+server.address().port
  for(const [width,height,lang,theme,enabled] of [[1440,900,'zh','light',true],[853,480,'en','dark',true],[853,480,'zh','dark',true],[1440,900,'en','light',true],[853,480,'en','dark',false],[1280,720,'zh','light',false]]){
   const page=await browser.newPage({viewport:{width,height}})
   const foreign=[]
   await page.route('**/*',route=>{if(new URL(route.request().url()).origin===url)return route.continue();foreign.push(route.request().url());return route.abort()})
   await page.addInitScript(mock,{lang,theme,enabled});await page.goto(url)
   const at=id=>page.locator(`[data-test="${id}"]`)
   const opener=at('program-update-open')
   const reads=()=>page.evaluate(()=>window.updateCalls.map(([cmd])=>cmd).filter(cmd=>cmd!=='app_update_transfer_status'))
   await page.waitForFunction(()=>window.updateCalls.length===1)
   if(enabled){
    await opener.waitFor()
    await at('public-medical-reference').press('Enter');await at('public-reader').waitFor()
    assert.equal(await opener.count(),0,'public reader cannot start a program update')
    await at('public-reference-back').click();await opener.waitFor()
    const notice=at('program-update-startup-notice')
    assert.equal(await notice.count(),1)
    assert((await notice.innerText()).includes('0.1.1'))
   }else{
    assert.equal(await opener.count(),0)
    assert.equal(await at('program-update-startup-notice').count(),0)
   }
   await at('username').locator('input').fill('Fixture')
   await page.locator('.gate input[type=password]').first().fill('Fixture-password')
   await page.locator('.gate button[type=submit]').click()
   await page.locator('.person').first().waitFor()
   assert.equal(await opener.count(),0,'family session cannot find updater')
   await page.locator('.person').first().click()
   const settings=at('workspace-settings')
   if(!(await settings.isVisible()))await at('chrome-more').click()
   await settings.click()
   await at('settings-center').waitFor()
   const category=at('sc-mobile-category')
   if(await category.isVisible())await category.selectOption('update');else await at('sc-nav-update').click()
   assert.equal(await at('sc-update-status').getAttribute('data-enabled'),String(enabled))
   assert((await at('sc-update-status').innerText()).includes('0.1.0'))
   assert.equal(await at('sc-action-update.check').count(),0,'signed-in update cannot invoke a check')
   assert.equal(await at('sc-legacy').count(),0)
   const familyRoute=at('sc-update-family')
   assert.equal(await familyRoute.count(),enabled?1:0)
   if(enabled)assert((await familyRoute.locator('..').innerText()).includes(lang==='zh'?'完成导入':'finish any imports'))
   assert.deepEqual(await reads(),['app_update_info'])
   if(enabled){
    await familyRoute.click()
    await at('signout').click()
    await opener.press('Enter')
    const dialog=page.getByRole('dialog').last()
    await dialog.waitFor()
    await at('public-medical-reference').evaluate(b=>b.click())
    assert.equal(await at('public-reader').count(),0,'program dialog and public reader are mutually exclusive')
    assert((await dialog.innerText()).includes('0.1.0'))
    await at('program-update-last-attempt').waitFor()
    assert((await at('program-update-last-attempt').innerText()).includes('0.1.1'))
    assert.deepEqual(await reads(),['app_update_info'])
    await at('program-update-check').click()
    await dialog.getByText(/img src=/).waitFor()
    assert.equal(await dialog.locator('.update-notes img').count(),0)
    assert.equal(await at('program-update-install').getAttribute('aria-disabled'),'true')
    assert(await dialog.evaluate(el=>el.scrollWidth<=el.clientWidth+3),'dialog must not overflow horizontally')
    await at('program-update-download').click()
    await page.waitForFunction(()=>document.querySelector('[data-test=program-update-bytes]')?.textContent?.includes('50%'))
    await page.keyboard.press('Escape')
    await dialog.waitFor({state:'hidden'})
    await page.waitForFunction(()=>document.activeElement?.getAttribute('data-test')==='program-update-open')
    assert(await page.locator('.gate button[type=submit]').isDisabled(),'authentication is blocked during transfer')
    assert(await at('public-medical-reference').isDisabled(),'reader does not hide an in-flight program update')
    await opener.press('Enter')
    await dialog.waitFor()
    assert.equal(await at('program-update-download').getAttribute('aria-disabled'),'true')
    await at('program-update-cancel').click()
    await at('program-update-cancelling').waitFor()
    assert.equal(await at('program-update-install').getAttribute('aria-disabled'),'true')
    await page.evaluate(()=>window.finishDownload(false))
    await at('program-update-cancelled').waitFor()
    await at('program-update-download').click()
    await page.waitForFunction(()=>window.downloadCount===2)
    await page.waitForFunction(()=>document.querySelector('[data-test=program-update-transfer] progress')&&!document.querySelector('[data-test=program-update-transfer] progress').hasAttribute('value'))
    await page.evaluate(()=>window.finishDownload(true))
    await page.waitForFunction(()=>document.querySelector('[data-test=program-update-install]')?.getAttribute('aria-disabled')==='false')
    assert.deepEqual(await reads(),['app_update_info','app_update_check','app_update_download','app_update_cancel_download','app_update_download'])
    await page.evaluate(()=>{window.updateMode='offline'})
    await at('program-update-check').click()
    const error=dialog.getByRole('alert')
    await error.waitFor()
    assert.equal(await at('program-update-download').getAttribute('aria-disabled'),'true')
    assert.equal(await at('program-update-install').getAttribute('aria-disabled'),'false')
    await page.evaluate(()=>{window.updateMode='withdrawn'})
    await at('program-update-install').click()
    await at('program-update-confirmation').waitFor()
    assert.equal((await reads()).includes('app_update_install'),false)
    await at('program-update-install-confirm').click()
    await at('program-update-install').waitFor({state:'detached'})
    assert((await error.innerText()).includes(lang==='zh'?'撤下':'withdrawn'))
    assert.deepEqual(await page.evaluate(()=>window.updateCalls.slice(-2)),[['app_update_check',{}],['app_update_install',{expectedVersion:'0.2.0'}]])
   }
   assert.deepEqual(foreign,[])
   console.log('OK',width,height,lang,theme,enabled)
   await page.close()
  }
 }finally{await browser.close();server.close()}
})().catch(error=>{console.error(error);server.close();process.exitCode=1})
