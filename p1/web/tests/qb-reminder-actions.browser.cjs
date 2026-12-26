// Disposable Chromium + mock IPC only; no real provider or member data.
const assert=require('node:assert/strict')
const http=require('node:http'),fs=require('node:fs/promises'),path=require('node:path')
const {chromium}=require(process.env.HEALTHDESK_PLAYWRIGHT||path.resolve('.p0/design-tools/playwright/package'))
const root=path.resolve(process.env.HEALTHDESK_WEB_DIST||'p1/web/dist')
const server=http.createServer(async(req,res)=>{
 const file=path.resolve(root,'.'+(req.url==='/'?'/index.html':new URL(req.url,'http://local').pathname))
 if(!file.startsWith(root+path.sep))return res.writeHead(404).end()
 try{res.writeHead(200,{'content-type':({'.html':'text/html','.js':'text/javascript','.css':'text/css','.svg':'image/svg+xml'})[path.extname(file)]||'application/octet-stream'});res.end(await fs.readFile(file))}
 catch{res.writeHead(404).end()}
})
function mock({lang,theme}){
 localStorage.setItem('lang',lang);localStorage.setItem('theme',theme)
 const member={id:'demo',name:'Synthetic',role:'selfRole',label:'',profileAvailable:true,creationOrigin:'registration',state:'active',revision:1}
 const session=Object.fromEntries(['medications','encounters','episodes','routines','activities','sleeps','follows','entries','changes','reports'].map(k=>[k,[]]))
 Object.assign(session,{profile:'demo',token:'demo-member',member})
 const today=new Date().toISOString().slice(0,10),moment=(date,time)=>({date,time,offset:0,zone:'UTC'})
 session.activities=[{at:today+'T11:00:00Z',edit:{id:'a',action:'create',row:{kind:'walk',intensity:'light',distance:'1',steps:'100',midnights:[],start:moment(today,'10:00'),end:moment(today,'10:45'),note:''}}}]
 const order=['overview','history','externalHistory','r3Inbox','reports','calendar','sleep','routine','episode','encounter','medLog','familyCabinet','womenHealth','lifestyle','oralHealth','meals','activity','visit']
 window.qb={failRead:true,rows:[{key:'a',kind:'medication',at:Date.now()},{key:'b',kind:'follow',at:Date.now()}],ops:[],release:null,delay:false}
 const q=window.qb
 window.__TAURI_INTERNALS__={transformCallback:()=>0,invoke:async(cmd,args)=>{
  if(cmd==='pending_alerts'){if(q.failRead)throw {code:'storage.failed'};return structuredClone(q.rows)}
  if(cmd==='acknowledge_alert'||cmd==='acknowledge_batch'||cmd==='snooze_alert'){
   q.ops.push(cmd)
   if(q.delay)await new Promise(r=>q.release=r)
   const keys=cmd==='acknowledge_batch'?args.keys:[args.key]
   q.rows=q.rows.filter(row=>!keys.includes(row.key));return null
  }
  return ({
   authenticate:{token:'demo',username:'Demo',accountId:'demo-household',selfMemberId:member.id,members:[member],backups:[],restoreCleanupPending:false},
   enter:session,preview_enabled:false,reminder_agenda:[],dose_labels:{},
   workspace_preferences:{revision:0,view:'trend',cards:['bp','pulse','weight','glucose'],navigation:{order,hidden:[]}},
   read_alerts:{version:1,enabled:true,desktop:false,locked:false,inAppOnly:true,follow:true,medication:true,routine:false,routineMode:'both',clock:'09:00',rules:[],marks:{}},
   app_update_info:{enabled:false,currentVersion:'0.1.0'},settings_last_backup:null,
   settings_diagnostics:{version:'0.1.0',architecture:'x86_64',database:'passed',ocr:'notLoaded',webviewVersion:'145.0.1.2'}
  })[cmd]
 }}
}
const sel=(p,id)=>p.locator('[data-test="'+id+'"]')
;(async()=>{
 await new Promise(r=>server.listen(0,'127.0.0.1',r));let browser
 try{
  browser=await chromium.launch(process.env.HEALTHDESK_CHROMIUM_PATH?{headless:true,executablePath:process.env.HEALTHDESK_CHROMIUM_PATH,args:['--no-sandbox']}:{headless:true,channel:'msedge'})
  for(const [lang,theme] of [['zh','light'],['en','dark']]){
   const p=await browser.newPage({viewport:{width:1440,height:900},timezoneId:'UTC'});p.setDefaultTimeout(8000)
   await p.addInitScript(mock,{lang,theme});await p.goto('http://127.0.0.1:'+server.address().port)
   await sel(p,'username').locator('input').fill('Demo');await p.locator('.gate input[type=password]').first().fill('Synthetic-password');await p.locator('.gate button[type=submit]').click();await p.locator('.person').first().click()
   await sel(p,'center-toggle').click();await sel(p,'pending-read-error').waitFor()
   assert.match(await sel(p,'pending-read-error').innerText(),lang==='zh'?/暂时无法读取/:/Could not load reminders/)
   assert.doesNotMatch(await sel(p,'pending-alerts').innerText(),lang==='zh'?/暂无待查看/:/No pending or snoozed/)
   assert.equal((await sel(p,'center-settings').innerText()).trim(),lang==='zh'?'提醒设置':'Reminder settings')
   await sel(p,'center-private-status').waitFor()
   await p.evaluate(()=>window.qb.failRead=false);await sel(p,'pending-read-retry').click();await sel(p,'pending-alert').first().waitFor()
   assert.equal(await sel(p,'pending-alert').count(),2)
   await p.evaluate(()=>window.qb.failRead=true);await sel(p,'pending-read-error').waitFor()
   assert.match(await sel(p,'pending-read-error').innerText(),lang==='zh'?/上次读取结果/:/last results/)
   assert.equal(await sel(p,'pending-alert').count(),2)
   assert(await sel(p,'pending-alert').first().isDisabled())
   await p.evaluate(()=>window.qb.failRead=false);await sel(p,'pending-read-retry').click();await p.waitForFunction(()=>!document.querySelector('[data-test=pending-alert]').disabled)
   await sel(p,'select-visible').check()
   await p.evaluate(()=>window.qb.delay=true);await sel(p,'batch-ack').click();await p.waitForFunction(()=>!!window.qb.release)
   assert(await sel(p,'pending-alert').first().isDisabled());assert(await sel(p,'snooze-open').first().isDisabled())
   await p.evaluate(()=>{document.querySelector('[data-test=pending-alert]').click();window.qb.release()})
   await sel(p,'pending-alert').first().waitFor({state:'detached'})
   assert.deepEqual(await p.evaluate(()=>window.qb.ops),['acknowledge_batch'])
   assert.match(await sel(p,'pending-alerts').innerText(),lang==='zh'?/暂无待查看/:/No pending or snoozed/)
   await sel(p,'center-toggle').click()
   assert.equal(await sel(p,'activity-overview').count(),1)
   assert.match(await sel(p,'activity-overview').innerText(),lang==='zh'?/45 分钟/:/45 min/)
   await sel(p,'workspace-settings').click();await sel(p,'settings-center').waitFor();await sel(p,'sc-nav-about').click()
   await sel(p,'sc-diag-test').click();await sel(p,'sc-diag-preview').waitFor()
   await sel(p,'sc-row-about.diagnostics').locator('button').click()
   assert.equal(await p.evaluate(()=>document.activeElement?.dataset.test),'sc-diag-preview')
   await sel(p,'sc-row-about.selfTest').locator('button').click()
   assert.equal(await p.evaluate(()=>document.activeElement?.dataset.test),'sc-diag-test')
   console.log('PASS reminder read/error, shared mutations, action labels, unique activity and diagnostic focus',lang,theme)
   await p.close()
  }
 }finally{await browser?.close();server.close()}
})().catch(e=>{console.error(e);process.exitCode=1})
