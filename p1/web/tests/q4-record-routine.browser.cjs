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
 const day='2026-12-26',prior='2026-12-25'
 const member={id:'demo',name:'Synthetic record workflow',role:'selfRole',label:'',profileAvailable:true,creationOrigin:'registration',state:'active',revision:1}
 const session=Object.fromEntries(['medications','encounters','episodes','routines','activities','sleeps','follows','entries','changes','reports'].map(key=>[key,[]]))
 session.profile='demo';session.token='demo';session.member=member
 const event=(id,row)=>({at:day+'T08:00:00Z',edit:{id,operation:id+'-initial',expected:0,action:'create',reason:'',row}})
 const moment=(date,time)=>({date,time,offset:0,zone:'UTC'})
 session.sleeps=[event('night-a',{kind:'night',start:moment(prior,'23:00'),end:moment(day,'07:00'),note:''}),event('night-b',{kind:'night',start:moment(prior,'22:50'),end:moment(day,'06:50'),note:''})]
 session.encounters=[event('fixture-enc',{date:day,hospital:'Synthetic clinic',department:'',doctor:'',reason:'Synthetic visit',diagnosis:'',advice:'',revisit:'',note:'',links:[]})]
 session.medications=[event('fixture-med',{kind:'medication',name:'Synthetic dose',date:day,time:'08:00',zone:'UTC',offset:0,utc:day+'T08:00:00Z',dose:'',frequency:'',start:'',end:'',adherence:'unknown',stop:'',note:'',links:[]})]
 session.episodes=[event('fixture-course',{kind:'course',name:'Synthetic course',source:'self',start:prior,end:null,note:''}),event('fixture-point',{kind:'symptom',parent:'fixture-course',name:'Synthetic point',date:day,time:'08:00',offset:0,zone:'UTC',utc:day+'T08:00:00Z',level:'unknown',note:''})]
 const target={bed:'23:00',wake:'07:00',window:30}
 session.routines=[{at:prior+'T10:00:00Z',edit:{operation:'routine-initial',expected:0,date:prior,rule:{kind:'plan',weekday:target,weekend:target}}}]
 const prefs={revision:0,view:'trend',cards:['bp','pulse','weight','glucose'],navigation:{order:['overview','history','externalHistory','r3Inbox','reports','calendar','sleep','routine','episode','encounter','medLog','familyCabinet','womenHealth','lifestyle','oralHealth','meals','activity','visit'],hidden:[]}}
 const alerts={version:1,enabled:false,desktop:false,locked:true,inAppOnly:false,follow:false,medication:false,routine:false,routineMode:'both',clock:'09:00',rules:[],marks:{}}
 const maps={save_encounter:'encounters',save_medication:'medications',save_episode:'episodes'}
 window.syntheticCalls=[]
 window.__TAURI_INTERNALS__={transformCallback:()=>0,invoke:async(cmd,a={})=>{
  if(cmd in maps){
   window.syntheticCalls.push([cmd,a.change.id,a.change.action])
   if(window.delayRecord){window.delayRecord=false;await new Promise(r=>window.finishRecord=r)}
   session[maps[cmd]]=[...session[maps[cmd]],{at:day+'T10:00:00Z',edit:a.change}]
   return structuredClone(session[maps[cmd]])
  }
  if(cmd==='save_routine'){
   window.syntheticCalls.push([cmd,a.change.rule.kind,a.change.rule.record])
   if(window.rejectRoutine){window.rejectRoutine=false;throw {code:'storage.failed'}}
   if(window.delayRoutine){window.delayRoutine=false;await new Promise(r=>window.finishRoutine=r)}
   session.routines=[...session.routines,{at:day+'T11:00:00Z',edit:a.change}]
   return {events:structuredClone(session.routines),remindersSynced:false}
  }
  if(cmd==='sync_alerts')return true
  if(cmd==='read_alerts')return alerts
  if(cmd==='load'||cmd==='refresh'||cmd==='refresh_session')return structuredClone(session)
  return ({authenticate:{token:'demo-account',username:'Demo',accountId:'demo-household',selfMemberId:member.id,members:[member],backups:[],restoreCleanupPending:false},enter:structuredClone(session),preview_enabled:false,workspace_preferences:prefs,dose_labels:{},pending_alerts:[],reminder_agenda:[],desktop_close_policy:'automatic',app_update_info:{enabled:false,currentVersion:'0.1.0'},body_links:{revision:0,visible:true,mapped:{},links:{}},read_generation:1})[cmd]
 }}
}
;(async()=>{
 await new Promise(r=>server.listen(0,'127.0.0.1',r));const url='http://127.0.0.1:'+server.address().port
 const b=await chromium.launch(process.env.HEALTHDESK_CHROMIUM_PATH?{headless:true,executablePath:process.env.HEALTHDESK_CHROMIUM_PATH,args:['--no-sandbox']}:{headless:true,channel:'msedge'})
 const findings=[]
 try{
 for(const {lang,theme,width,height} of [{lang:'zh',theme:'light',width:1440,height:900},{lang:'en',theme:'dark',width:853,height:480}]){
  const p=await b.newPage({viewport:{width,height},timezoneId:'UTC',reducedMotion:theme==='dark'?'reduce':'no-preference'})
  p.setDefaultTimeout(7000);await p.clock.setFixedTime(new Date('2026-12-26T12:00:00Z'))
  const by=id=>p.locator('[data-test="'+id+'"]:visible')
  const dialog=p.locator('.t-dialog:visible').last()
  const focused=el=>el.evaluate(e=>e===document.activeElement)
  const check=(ok,why)=>{if(!ok)findings.push(lang+' '+width+': '+why)}
  await p.route('**/*',r=>new URL(r.request().url()).origin===url?r.continue():r.abort())
  await p.addInitScript(mock,{lang,theme});await p.goto(url)
  await by('username').locator('input').fill('Demo');await p.locator('.gate input[type=password]').fill('synthetic password');await p.locator('.gate button[type=submit]').click();await p.locator('.person').first().click()
  const go=async key=>{if(width<960){await by('workspace-nav-toggle').click();await by(key+'-menu').click()}else await by(key).click();await by('back-overview').waitFor()}
  const change=async(prefix,action,reasonId,again,record)=>{
   const button=by(action)
   await button.press('Enter');await dialog.waitFor()
   await p.keyboard.press('Escape');await dialog.waitFor({state:'hidden'});await p.waitForTimeout(300)
   check(await focused(button),action+' cancel must return to the existing opener')
   await button.press('Enter');await dialog.waitFor();await by(reasonId).fill('synthetic reason');await by(prefix+'-save').click()
   await by(again).waitFor();await dialog.waitFor({state:'hidden'});await p.waitForTimeout(350)
   check(await focused(record),action+' success must focus the selected record when the original action vanished')
  }
  // These pages switch archive view after success. Restore as well as void removes the original action.
  for(const [page,prefix,reasonId,recordId] of [['encounter','enc','enc-change','enc-item'],['medLog','med','med-change','item-medication'],['episode','ep','ep-reason','ep-item']]){
   await go(page)
   // The list has exactly one course/visit/medication in these fixtures.
   const selected=p.locator('[data-test="'+recordId+'"][aria-pressed="true"]:visible')
   await selected.waitFor()
   await change(prefix,prefix+'-void',reasonId,prefix+'-restore',selected)
   await change(prefix,prefix+'-restore',reasonId,prefix+'-void',selected)
   if(prefix==='ep'){
    await change(prefix,'ep-point-void',reasonId,'ep-point-restore',selected)
    await change(prefix,'ep-point-restore',reasonId,'ep-point-void',selected)
   }
   await by('back-overview').click()
  }
  await go('routine')
  const pick=by('routine-pick'),plan=by('routine-plan'),retry=p.getByRole('button',{name:lang==='zh'?'重试刷新提醒':'Retry reminder refresh'})
  await pick.waitFor();await pick.focus();await pick.selectOption('night-b');await by('routine-actual').waitFor();await p.waitForFunction(()=>!document.querySelector('[data-test=routine-pick]').disabled)
  check(await focused(pick),'routine source save must restore focus to the replaced picker')
  assert.equal(await pick.inputValue(),'night-b')
  await p.evaluate(()=>window.rejectRoutine=true);await pick.focus();await pick.selectOption('night-a')
  await p.locator('.routine-page [role=alert]:visible').waitFor();await p.waitForFunction(()=>!document.querySelector('[data-test=routine-pick]').disabled)
  check(await focused(pick),'routine source rejection must restore the replaced picker')
  assert.equal(await pick.inputValue(),'night-b')
  await p.evaluate(()=>window.delayRoutine=true);await pick.focus();await pick.selectOption('night-a');await p.waitForFunction(()=>!!window.finishRoutine)
  await by('back-overview').focus();await p.evaluate(()=>window.finishRoutine())
  await p.waitForFunction(()=>document.querySelector('[data-test=routine-pick]').value==='night-a'&&!document.querySelector('[data-test=routine-pick]').disabled)
  check(await focused(by('back-overview')),'a routine save must not steal focus after the user moves elsewhere')
  await retry.press('Enter');await retry.waitFor({state:'hidden'})
  check(await focused(plan),'successful reminder retry must restore focus after its button disappears')
  await by('back-overview').click()
  await go('encounter')
  await by('enc-void').press('Enter');await dialog.waitFor();await by('enc-change').fill('synthetic reason')
  await p.evaluate(()=>window.delayRecord=true);await by('enc-save').click();await p.waitForFunction(()=>!!window.finishRecord)
  await p.evaluate(()=>window.dispatchEvent(new Event('hd-session-lock')));await by('enc-new').waitFor({state:'hidden'})
  await p.evaluate(()=>window.finishRecord());await p.waitForTimeout(100)
  check(await by('enc-new').count()===0&&await dialog.count()===0,'late record receipt after lock must not restore the revoked view')
  assert.deepEqual(await p.evaluate(()=>window.syntheticCalls.filter(c=>c[0]==='save_episode').map(c=>c.slice(1))),[['fixture-course','voidResult'],['fixture-course','reinstate'],['fixture-point','voidResult'],['fixture-point','reinstate']])
  await p.close()
  console.log('Q4 record/routine checked '+[width,height,lang,theme].join(' '))
 }
 assert.deepEqual(findings,[],'Q4 record and routine focus continuity')
 }finally{await b.close();server.close()}
})().catch(e=>{console.error(e);server.close();process.exitCode=1})
