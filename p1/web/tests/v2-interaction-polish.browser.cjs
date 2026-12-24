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
 window.__TAURI_INTERNALS__={transformCallback:()=>0,invoke:async cmd=>({
   authenticate:{token:'demo',username:'Demo',accountId:'demo-household',selfMemberId:member.id,members:[member],backups:[],restoreCleanupPending:false},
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
    const lock=await p.locator('[data-test=workspace-lock]').boundingBox();assert(lock&&lock.y>=0&&lock.y+lock.height<=height,'Lock is out of viewport')
    const columns=await p.locator('.trend-grid').evaluate(el=>getComputedStyle(el).gridTemplateColumns)
    assert.equal(columns.split(/\s+/).length,2,'Trend and agenda should use available width')
    const query=p.locator('aside input[type=search]');await query.fill('NO_SYNTHETIC_MATCH')
    await p.locator('aside .nav-empty [role=status]').waitFor()
    await p.locator('aside .nav-empty button').click()
    assert.equal(await query.inputValue(),'')
   }
   // A stale ECharts SVG must not push the main surface horizontally while
   // the ResizeObserver catches up; the actual SVG must then fit the host.
   if(width>=960){
    await p.locator('.metrics .metric').nth(2).click()
    await p.locator('#plot svg').waitFor()
    await p.emulateMedia({reducedMotion:'reduce'})
    await p.setViewportSize({width:960,height:720})
    const toggle=p.locator('[data-test=workspace-nav-toggle]')
    await p.waitForFunction(()=>document.querySelector('#app')?.classList.contains('fold'))
    await toggle.click()
    await p.waitForFunction(()=>!document.querySelector('#app')?.classList.contains('fold')&&document.querySelector('main').clientWidth<730)
    const transient=await p.locator('#plot').evaluate(el=>{
     const host=el.firstElementChild,svg=host.querySelector('svg'),surface=svg?.parentElement,main=el.closest('main')
     if(!svg||!surface||!host.clientWidth)throw Error('chart test has no generated visible SVG')
     const oldWidth=surface.style.width,oldSvg=svg.getAttribute('width')
     const stale=host.clientWidth+180
     try{
      surface.style.width=stale+'px';svg.setAttribute('width',String(stale))
      return {host:host.clientWidth,svg:svg.getBoundingClientRect().width,scroll:main.scrollWidth,client:main.clientWidth}
     }finally{
      surface.style.width=oldWidth
      if(oldSvg===null)svg.removeAttribute('width');else svg.setAttribute('width',oldSvg)
     }
    })
    assert(transient.svg>transient.host+100,'stale SVG reproduction must actually enlarge the inner chart')
    assert(transient.scroll<=transient.client+1,'stale chart must not enlarge the workbench '+JSON.stringify(transient))
    const fit=()=>p.waitForFunction(()=>{const host=document.querySelector('#plot .hd-chart-host'),svg=host?.querySelector('svg');return !!host?.clientWidth&&!!svg&&Math.abs(svg.getBoundingClientRect().width-host.clientWidth)<=1})
    await fit()
    await p.setViewportSize({width,height})
    await fit()
    await p.emulateMedia({reducedMotion})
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
   const card=(index)=>p.locator('.activity-grid > .card').nth(index)
   const pickHistorical=()=>month.getByRole('button',{name:'2026-12-14',exact:true}).click()
   const back=()=>p.locator('[data-test=back-overview]').click()
   await pickHistorical()
   await card(4).locator('button').click()
   await p.locator('.activity-page').waitFor()
   assert.equal(await p.locator('.activity-day').first().getAttribute('data-date'),'2026-12-14')
   assert.equal((await p.locator('.activity-day[data-date="2026-12-20"]').isEnabled()),true)
   await back()
   assert.equal(await date.inputValue(),cutoff)
   assert.equal(await month.getByRole('button',{name:'2026-12-14',exact:true}).getAttribute('aria-pressed'),'true')
   await card(2).locator('button').click()
   await p.locator('.sleep-day').first().waitFor()
   assert.equal(await p.locator('.sleep-day').first().getAttribute('data-date'),'2026-12-14')
   await back()
   await card(3).locator('button.link').click()
   assert.equal(await p.locator('.calendar-page [aria-pressed="true"][data-date]').getAttribute('data-date'),'2026-12-14')
   await p.locator('.calendar-page [data-date="2026-12-16"]').click()
   await back()
   assert.equal(await date.inputValue(),cutoff)
   assert.equal(await month.getByRole('button',{name:'2026-12-14',exact:true}).getAttribute('aria-pressed'),'true')
   await card(3).locator('button.link').click()
   await p.locator('.calendar-page [data-date="2026-12-16"]').click()
   await p.locator('[data-test=cal-overview]').click()
   assert.notEqual(await date.inputValue(),cutoff)
   assert.equal(await month.getByRole('button',{name:'2026-12-16',exact:true}).getAttribute('aria-pressed'),'true')
   const adopted=await date.inputValue()
   await p.locator('[data-test=today-calendar]').click()
   assert.equal(await date.inputValue(),cutoff)
   await back()
   assert.equal(await date.inputValue(),adopted)
   assert.equal(await p.locator('[data-test=today-calendar]').evaluate(el=>document.activeElement===el),true)
   await p.locator('main header .date .link').click()
   if(width>=960)await p.locator('aside .nav button').nth(1).click()
   else{await p.locator('[data-test=workspace-nav-toggle]').click();await p.locator('[data-test=history-menu]').click()}
   await p.locator('[data-test=removed]').click();await p.locator('main button.event').first().click()
   assert.equal(await dialog.locator('[data-test=daily-reference]').count(),0)
   console.log('PASS',width,height,lang,theme,reducedMotion)
   await p.close()
  }
 }finally{await browser?.close();server.close()}
})().catch(error=>{console.error(error);server.close();process.exitCode=1})
