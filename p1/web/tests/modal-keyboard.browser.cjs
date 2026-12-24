const assert=require('node:assert/strict'),http=require('node:http'),fs=require('node:fs/promises'),path=require('node:path')

// Run from the repository root after a frontend build. Uses a fresh Edge profile and fake Tauri IPC only.
const {chromium}=require(process.env.HEALTHDESK_PLAYWRIGHT || path.resolve('.p0/design-tools/playwright/package'))
const root=path.resolve(process.env.HEALTHDESK_WEB_DIST || 'p1/web/dist')
const failures=[]
const server=http.createServer(async (req,res)=>{
 const file=path.resolve(root,'.'+(req.url==='/'?'/index.html':new URL(req.url,'http://localhost').pathname))
 if(!file.startsWith(root+path.sep)){res.writeHead(404).end();return}
 try{const b=await fs.readFile(file);res.writeHead(200,{'content-type':({'.html':'text/html','.js':'text/javascript','.css':'text/css','.svg':'image/svg+xml'})[path.extname(file)]||'application/octet-stream'}).end(b)}catch{res.writeHead(404).end()}
})
;(async()=>{
 await new Promise(r=>server.listen(0,'127.0.0.1',r))
 const browser=await chromium.launch(process.env.HEALTHDESK_CHROMIUM_PATH?{headless:true,executablePath:process.env.HEALTHDESK_CHROMIUM_PATH,args:['--no-sandbox']}:{headless:true,channel:'msedge'})
 try{
 for(const [width,height,lang,theme] of ([700,853,1440].flatMap(w=>['zh','en'].flatMap(l=>['light','dark'].map(t=>[w,w===700?400:w===853?480:900,l,t])))).slice(0,process.env.HEALTHDESK_MODAL_QUICK?1:12)){
  const page=await browser.newPage({viewport:{width,height},reducedMotion:theme==='dark'?'reduce':'no-preference'})
  await page.addInitScript(({lang,theme})=>{
   localStorage.setItem('lang',lang);localStorage.setItem('theme',theme)
   const member={id:'demo',name:'Test member',role:'selfRole',label:'',profileAvailable:true,creationOrigin:'registration',state:'active',revision:1}
   const session=Object.fromEntries(['medications','encounters','episodes','routines','activities','sleeps','follows','entries','changes','reports'].map(key=>[key,[]]))
   session.profile='demo';session.token='demo';session.member=member
   window.__TAURI_INTERNALS__={transformCallback:()=>0,invoke:async cmd=>({
    authenticate:{token:'demo',username:'Demo',accountId:'demo-household',selfMemberId:member.id,members:[member],backups:[],restoreCleanupPending:false},enter:session,preview_enabled:false,workspace_preferences:{revision:0,view:'trend',cards:['bp','pulse','weight','glucose'],navigation:{order:['overview','history','externalHistory','r3Inbox','reports','calendar','sleep','routine','episode','encounter','medLog','familyCabinet','womenHealth','lifestyle','oralHealth','meals','activity','visit'],hidden:[]}},read_alerts:{version:1,enabled:true,desktop:true,locked:true,inAppOnly:false,follow:true,medication:true,routine:true,routineMode:'both',clock:'09:00',rules:[],marks:{}},dose_labels:{},pending_alerts:[],reminder_agenda:[]
   })[cmd]}
  },{lang,theme})
  const base='http://127.0.0.1:'+server.address().port
  await page.goto(base)
  await page.locator('[data-test=username] input').fill('Demo')
  await page.locator('.gate input[type=password]').first().fill('Demo-only-password')
  await page.locator('.gate button[type=submit]').click()
  await page.locator('.person').first().click()
  page.setDefaultTimeout(4500)


  const find=id=>page.locator('[data-test='+id+']:visible').first()
  const issue=async (name,work)=>{try{await work()}catch(e){failures.push({width,lang,theme,name,error:e.message.split('\n')[0]});console.error(failures.at(-1))}}
  const pane=page.locator('.t-drawer--open:visible,.t-dialog:visible').last()
  const inside=()=>pane.evaluate(el=>el.contains(document.activeElement))
  const close=async()=>{await page.keyboard.press('Escape');await pane.waitFor({state:'hidden'});await page.waitForTimeout(350)}
  const test=async (name,trigger)=>{
   await trigger.press('Enter')
   await pane.waitFor()
   await issue(name+' first Tab',async()=>{
    await page.keyboard.press('Tab')
    assert(await inside(),'first Tab escapes to the background')
   })
   await issue(name+' modal semantics',async()=>{
    assert.equal(await pane.getAttribute('role'),'dialog')
    assert.equal(await pane.getAttribute('aria-modal'),'true')
    const label=await pane.getAttribute('aria-labelledby')
    assert(label && (await pane.locator('[id="'+label+'"]').textContent()).trim(),'dialog needs a readable title')
   })
   await issue(name+' Tab cycle',async()=>{
    for(const key of ['Tab','Shift+Tab']) for(let i=0;i<10;i++){
     await page.keyboard.press(key)
     assert(await inside(),key+' escapes to the background')
    }
   })
   await close()
   await issue(name+' return focus',async()=>assert(await trigger.evaluate(e=>e===document.activeElement),'focus did not return to the opener'))
  }
  const go=async key=>{
   if(width<960){await find('workspace-nav-toggle').click();await find(key+'-menu').click()}
   else await find(key).click()
   await find('back-overview').waitFor()
  }
  await test('follow-up list',find('plans'))
  await test('new follow-up',find('new-plan'))
  await test('custom metrics',page.locator('.section-line button').first())
  await go('sleep')
  await test('new sleep record',find('sleep-new'))
  await page.locator('[data-test=back-overview]').click()
  await go('activity')
  await test('new activity record',find('activity-new'))
  await page.close()
  console.log('CHECK '+[width,lang,theme].join(' '))
 }
 assert.equal(failures.length,0,'modal keyboard failures: '+failures.length)
 }finally{await browser.close()}
})().catch(e=>{console.error(e.message);process.exitCode=1}).finally(()=>server.close())
