const assert=require('node:assert/strict'),http=require('node:http'),fs=require('node:fs/promises'),path=require('node:path')
// Browser regression using a disposable Chromium context and synthetic Tauri IPC.
const {chromium}=require(process.env.HEALTHDESK_PLAYWRIGHT||path.resolve('.p0/design-tools/playwright/package'))
const root=path.resolve(process.env.HEALTHDESK_WEB_DIST||'p1/web/dist')
const server=http.createServer(async(req,res)=>{
 const file=path.resolve(root,'.'+(req.url==='/'?'/index.html':new URL(req.url,'http://localhost').pathname))
 if(!file.startsWith(root+path.sep))return res.writeHead(404).end()
 try{const body=await fs.readFile(file);res.writeHead(200,{'content-type':({'.html':'text/html','.js':'text/javascript','.css':'text/css','.svg':'image/svg+xml','.woff2':'font/woff2'})[path.extname(file)]||'application/octet-stream'}).end(body)}catch{res.writeHead(404).end()}
})
function mock({lang,theme}){
 localStorage.setItem('lang',lang);localStorage.setItem('theme',theme)
 const day=new Date().toISOString().slice(0,10),prior=new Date(Date.now()-86400000).toISOString().slice(0,10)
 const member={id:'demo',name:'Synthetic Q4 member',role:'selfRole',label:'',profileAvailable:true,creationOrigin:'registration',state:'active',revision:1}
 const session=Object.fromEntries(['medications','encounters','episodes','routines','activities','sleeps','follows','entries','changes','reports'].map(key=>[key,[]]))
 session.profile='demo';session.token='demo';session.member=member
 session.entries=[{id:'fixture-entry',kind:'weight',date:day,time:'07:30',values:['60'],offset:0,zone:'UTC',context:'',note:''}]
 session.sleeps=[{at:day+'T08:00:00Z',edit:{id:'fixture-sleep',operation:'sleep-new',expected:0,action:'create',reason:'',row:{kind:'night',start:{date:prior,time:'23:00',offset:0,zone:'UTC'},end:{date:day,time:'07:00',offset:0,zone:'UTC'},note:''}}}]
 session.activities=[{at:day+'T09:00:00Z',edit:{id:'fixture-activity',operation:'activity-new',expected:0,action:'create',reason:'',row:{kind:'walk',intensity:'light',distance:'1',steps:'100',midnights:[],start:{date:day,time:'08:00',offset:0,zone:'UTC'},end:{date:day,time:'09:00',offset:0,zone:'UTC'},note:''}}}]
 const alerts={version:1,enabled:true,desktop:false,locked:true,inAppOnly:false,follow:true,medication:false,routine:false,routineMode:'both',clock:'09:00',rules:[],marks:{}}
 const prefs={revision:0,view:'trend',cards:['bp','pulse','weight','glucose'],navigation:{order:['overview','history','externalHistory','r3Inbox','reports','calendar','sleep','routine','episode','encounter','medLog','familyCabinet','womenHealth','lifestyle','oralHealth','meals','activity','visit'],hidden:[]}}
 const now=Date.now()
 window.syntheticAgenda=[0,1,2].map((x)=>({kind:'follow',key:'fixture-reminder-'+x,source:'fixture-source-'+x,at:now+(x+1)*600000,until:null}))
 window.syntheticCalls=[]
 window.__TAURI_INTERNALS__={transformCallback:()=>0,invoke:async(cmd,a={})=>{
 if(['prepare_export','commit_export','save_sleep','save_activity','reminder_agenda'].includes(cmd))window.syntheticCalls.push(cmd)
 if(cmd==='save_sleep'){session.sleeps=[...session.sleeps,{at:day+'T09:00:00Z',edit:a.change}];return structuredClone(session.sleeps)}
 if(cmd==='save_activity'){session.activities=[...session.activities,{at:day+'T10:00:00Z',edit:a.change}];return structuredClone(session.activities)}
 if(cmd==='reminder_agenda')return structuredClone(window.syntheticAgenda)
 if(cmd==='read_alerts')return alerts
 if(cmd==='ordinary_export_catalog')return {schemaVersion:1,stamp:'b'.repeat(64),rows:[{rowRef:{kind:'daily',id:'d'.repeat(32),revision:1},category:'weight',date:day,time:'07:30',zone:'UTC',offset:0,metric:'Weight',value:'60',unit:'kg',context:'',source:'Manual',optional:[],links:[],linkId:'weight-1'}]}
 if(cmd==='cancel_export')return true
 if(cmd==='prepare_export')return {schemaVersion:1,permit:'a'.repeat(32),digest:'c'.repeat(64),format:a.request.selection.format,selectedCount:1,omittedCount:0,memberName:null,printQuestion:null,headers:['#','Date','Time','Zone','Metric','Value','Unit','Context','Source','Related','Note'],rows:[['#1',day,'07:30','UTC','Weight','60','kg','','Manual','','']],rowMeta:[{category:'weight',offset:0}]}
 if(cmd==='commit_export'){await new Promise(r=>window.finishCommit=r);return 'fixture-export'}
 if(cmd==='load'||cmd==='refresh'||cmd==='refresh_session')return structuredClone(session)
 return ({authenticate:{token:'demo-account',username:'Demo',accountId:'demo-household',selfMemberId:member.id,members:[member],backups:[],restoreCleanupPending:false},enter:structuredClone(session),preview_enabled:false,workspace_preferences:prefs,dose_labels:{},pending_alerts:[],desktop_close_policy:'automatic',app_update_info:{enabled:false,currentVersion:'0.1.0'},body_links:{revision:0,visible:true,mapped:{},links:{}}})[cmd]}}
}
async function snapshot(page){return page.evaluate(()=>({tag:document.activeElement?.tagName,test:document.activeElement?.getAttribute('data-test'),role:document.activeElement?.getAttribute('role'),inside:!!document.activeElement?.closest('.t-dialog'),text:document.activeElement?.textContent?.trim().slice(0,45)}))}
;(async()=>{
 await new Promise(r=>server.listen(0,'127.0.0.1',r));const url='http://127.0.0.1:'+server.address().port
 const b=await chromium.launch(process.env.HEALTHDESK_CHROMIUM_PATH?{headless:true,executablePath:process.env.HEALTHDESK_CHROMIUM_PATH,args:['--no-sandbox']}:{headless:true,channel:'msedge'})
 const findings=[]
 try{
  for(const {lang,theme,width,height} of [{lang:'zh',theme:'light',width:1440,height:900},{lang:'en',theme:'dark',width:853,height:480}]){
   const p=await b.newPage({viewport:{width,height},timezoneId:'UTC',reducedMotion:theme==='dark'?'reduce':'no-preference'})
   p.setDefaultTimeout(6500)
   await p.clock.setFixedTime(new Date('2026-12-26T12:00:00Z'))
   const by=id=>p.locator('[data-test="'+id+'"]:visible')
   await p.route('**/*',r=>new URL(r.request().url()).origin===url?r.continue():r.abort())
   await p.addInitScript(mock,{lang,theme});await p.goto(url)
   await by('username').locator('input').fill('Demo');await p.locator('.gate input[type=password]').fill('synthetic password');await p.locator('.gate button[type=submit]').click();await p.locator('.person').first().click()
   const go=async key=>{if(width<960){await by('workspace-nav-toggle').click();await by(key+'-menu').click()}else await by(key).click();await by('back-overview').waitFor()}
   const check=(ok,why)=>{if(!ok)findings.push(lang+' '+width+': '+why)}
   const focused=id=>by(id).evaluate(el=>el===document.activeElement)
   await by('today-toggle').waitFor();await by('today-toggle').click()
   await by('today-row').last().focus();assert(await by('today-row').last().evaluate(el=>el===document.activeElement))
   await p.evaluate(()=>{window.savedSyntheticAgenda=window.syntheticAgenda;window.syntheticAgenda=window.syntheticAgenda.slice(0,1);window.dispatchEvent(new Event('hd-agenda-refresh'))})
   await by('today-toggle').waitFor({state:'hidden'});await p.waitForTimeout(100)
   check(await focused('today-next'),'removed agenda row must leave focus on the surviving next reminder')
   await by('today-next').focus()
   await p.evaluate(()=>{window.syntheticAgenda=[];window.dispatchEvent(new Event('hd-agenda-refresh'))})
   await by('today-next').waitFor({state:'hidden'});await p.waitForTimeout(100)
   check(await focused('today-calendar'),'empty agenda must restore the removed row focus to its calendar entry')
   await by('workspace-nav-toggle').focus()
   await p.evaluate(()=>{window.syntheticAgenda=window.savedSyntheticAgenda;window.dispatchEvent(new Event('hd-agenda-refresh'))})
   await by('today-toggle').waitFor();check(await focused('workspace-nav-toggle'),'background agenda refresh must not steal outside focus')
   for(const kind of ['sleep','activity']){
    await go(kind);await by(kind+'-item').waitFor();await by(kind+'-item').first().press('Enter')
    await by(kind+'-void').click();await by(kind+'-reason').fill('synthetic void reason');await by(kind+'-save').click()
    await by(kind+'-item').waitFor({state:'hidden'});await p.locator('.t-dialog:visible').waitFor({state:'hidden'});await p.waitForTimeout(400)
    assert(await p.evaluate(kind=>window.syntheticCalls.includes('save_'+kind),kind))
    check(await focused(kind+'-new'),kind+' void must return focus to the stable new record control')
    await by('back-overview').click()
   }
   await go('visit');await by('format-csv').click();await by('visit-output').press('Enter')
   const dialog=p.locator('.t-dialog:visible').last();await dialog.waitFor()
   const before=await snapshot(p)
   check(before.inside,'visit confirmation must initially focus inside the dialog')
   check(before.text===(lang==='zh'?'取消':'Cancel'),'visit confirmation should initially focus the safe cancel action')
   const label=await dialog.getAttribute('aria-labelledby')
   check(await dialog.getAttribute('role')==='dialog'&&await dialog.getAttribute('aria-modal')==='true'&&!!label&&!!(await dialog.locator('[id="'+label+'"]').textContent()).trim(),'visit confirmation needs a named modal role')
   for(const key of ['Tab','Shift+Tab'])for(let i=0;i<5;i++){await p.keyboard.press(key);check((await snapshot(p)).inside,'visit confirmation '+key+' escaped to background')}
   await p.keyboard.press('Escape');await dialog.waitFor({state:'hidden'});await p.waitForTimeout(350)
   check(await focused('visit-output'),'visit confirmation cancellation must restore opener')
   assert.equal(await p.evaluate(()=>window.syntheticCalls.filter(c=>c==='commit_export').length),0)
   await by('visit-output').press('Enter');await dialog.waitFor();await by('visit-accept').click();await p.waitForFunction(()=>!!window.finishCommit)
   await p.keyboard.press('Tab');check((await snapshot(p)).inside,'visit confirmation busy focus must remain inside')
   await p.keyboard.press('Escape');check(await dialog.isVisible(),'visit confirmation must not close during committed IPC')
   await p.evaluate(()=>window.finishCommit());await dialog.waitFor({state:'hidden'});await by('exported').waitFor();await p.waitForTimeout(350)
   check(await focused('visit-output'),'successful visit output must restore opener')
   assert.equal(await p.evaluate(()=>window.syntheticCalls.filter(c=>c==='commit_export').length),1)
   // Lock takes precedence even if a publication receipt is still in flight.
   await p.evaluate(()=>{window.finishCommit=undefined})
   await by('visit-output').press('Enter');await dialog.waitFor();await by('visit-accept').click();await p.waitForFunction(()=>!!window.finishCommit)
   await p.evaluate(()=>window.dispatchEvent(new Event('hd-session-lock')))
   await by('visit-output').waitFor({state:'hidden'})
   await p.evaluate(()=>window.finishCommit());await p.waitForTimeout(100)
   check(await by('exported').count()===0&&await dialog.count()===0,'a late export receipt must not revive the locked view')
   await p.close()
   console.log('Q4 checked '+[width,height,lang,theme].join(' '))
  }
  assert.deepEqual(findings,[],'Q4 stable navigation and sensitive confirmation focus')
 }finally{await b.close();server.close()}
})().catch(e=>{console.error(e);server.close();process.exitCode=1})
