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
 const member={id:'demo',name:'Synthetic UI account',role:'selfRole'}
 const session=Object.fromEntries(['medications','encounters','episodes','routines','activities','sleeps','follows','entries','changes','reports'].map(key=>[key,[]]))
 session.profile='demo';session.token='demo'
 function row(id,day,value){return {id,kind:'weight',date:day,time:'07:30',values:[value],offset:0,zone:'UTC',context:'',note:''}}
 const active=row('active','2026-12-21','60'),removed=row('removed','2026-12-20','61')
 session.entries=[active,removed]
 session.changes=[{at:'2026-12-20T09:00:00Z',edit:{operation:'removed-change',expected:1,action:'voidResult',reason:'synthetic',row:removed}}]
 window.__TAURI_INTERNALS__={transformCallback:()=>0,invoke:async cmd=>({
   authenticate:{token:'demo',username:'Demo',members:[member],backups:[],legacy:{profiles:[],backups:[]}},
   enter:session,preview_enabled:false,pending_alerts:[],reminder_agenda:[],
   medical_reference_info:{schemaVersion:1,version:1,indicatorCount:1,sourceCount:1,categories:['vitals']},
   read_alerts:{version:1,enabled:false,desktop:false,locked:true,inAppOnly:false,follow:false,medication:false,routine:false,routineMode:'both',clock:'09:00',rules:[],marks:{}},
 })[cmd]}
}
const whiteContrast=rgb=>{
 const linear=rgb.map(v=>{const x=v/255;return x<=.04045?x/12.92:((x+.055)/1.055)**2.4})
 return 1.05/(.05+linear[0]*.2126+linear[1]*.7152+linear[2]*.0722)
}
;(async()=>{
 await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve))
 let browser
 try{
  const executablePath=process.env.HEALTHDESK_CHROMIUM_PATH
  browser=await chromium.launch(executablePath?{headless:true,executablePath,args:['--no-sandbox']}:{headless:true,channel:'msedge'})
  for(const [width,height,lang,theme,reducedMotion] of [[1280,720,'zh','light','no-preference'],[853,480,'en','dark','reduce']]){
   const p=await browser.newPage({viewport:{width,height},reducedMotion,timezoneId:'UTC'})
   p.setDefaultTimeout(6500)
   await p.clock.setFixedTime(new Date('2026-12-21T12:00:00Z'))
   await p.addInitScript(mock,{lang,theme});await p.goto('http://127.0.0.1:'+server.address().port)
   await p.locator('[data-test=username] input').fill('Demo')
   await p.locator('.gate input[type=password]').first().fill('Synthetic-password')
   await p.locator('.gate button[type=submit]').click();await p.locator('.person').first().click()
   const vp=await p.locator('#app').boundingBox()
   assert(vp)
   const primary=p.locator('[data-test=quick]')
   const gradient=()=>primary.evaluate(n=>getComputedStyle(n).backgroundImage)
   const contrast=async()=>{const colors=[...(await gradient()).matchAll(/rgb\((\d+), (\d+), (\d+)\)/g)].map(match=>match.slice(1).map(Number));assert(colors.length>=2);assert(colors.every(rgb=>whiteContrast(rgb)>=4.5))}
   await contrast();await primary.hover();await contrast()
   if(width>=960){
    const lock=await p.locator('aside .who button').boundingBox();assert(lock&&lock.y>=0&&lock.y+lock.height<=height,'Lock is out of viewport')
    const columns=await p.locator('.trend-grid').evaluate(el=>getComputedStyle(el).gridTemplateColumns)
    assert.equal(columns.split(/\s+/).length,2,'Trend and agenda should use available width')
    const query=p.locator('aside input[type=search]');await query.fill('NO_SYNTHETIC_MATCH')
    await p.locator('aside .nav-empty [role=status]').waitFor()
    await p.locator('aside .nav-empty button').click()
    assert.equal(await query.inputValue(),'')
   }
   const detail=p.locator('main button.event').first()
   await detail.click()
   const dialog=p.getByRole('dialog').last()
   await dialog.locator('[data-test=daily-correct]').click()
   const reason=dialog.locator('[data-test=daily-reason] input')
   await reason.fill('SYNTHETIC UNSAVED EDIT')
   assert(await dialog.locator('[data-test=daily-reference]').isDisabled())
   assert.equal(await reason.inputValue(),'SYNTHETIC UNSAVED EDIT')
   await p.keyboard.press('Escape');await dialog.waitFor({state:'hidden'})
   await p.locator('[data-test=activity-view]').click()
   const date=p.locator('main header .date input'), cutoff=await date.inputValue()
   const month=p.locator('.activity-month')
   await month.getByRole('button',{name:'2026-12-11',exact:true}).click()
   assert.equal(await date.inputValue(),cutoff)
   assert.equal(await month.getByRole('button',{name:'2026-12-11',exact:true}).getAttribute('aria-pressed'),'true')
   assert(!await month.getByRole('button',{name:'2026-12-21',exact:true}).isDisabled())
   if(width>=960)await p.locator('aside .nav button').nth(1).click()
   else{await p.locator('[data-test=workspace-nav-toggle]').click();await p.locator('[data-test=history-menu]').click()}
   await p.locator('[data-test=removed]').click();await p.locator('main button.event').first().click()
   assert.equal(await dialog.locator('[data-test=daily-reference]').count(),0)
   console.log('PASS',width,height,lang,theme,reducedMotion)
   await p.close()
  }
 }finally{await browser?.close();server.close()}
})().catch(error=>{console.error(error);server.close();process.exitCode=1})
