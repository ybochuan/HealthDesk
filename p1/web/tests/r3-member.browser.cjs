// Run after npm run build; synthetic IPC and a disposable Chromium browser context only.
const assert=require('node:assert/strict'),http=require('node:http'),fs=require('node:fs/promises'),path=require('node:path')
const {chromium}=require(process.env.HEALTHDESK_PLAYWRIGHT||path.resolve('.p0/design-tools/playwright/package'))
const root=path.resolve(process.env.HEALTHDESK_WEB_DIST||'p1/web/dist')
const server=http.createServer(async(req,res)=>{
 const file=path.resolve(root,'.'+(req.url==='/'?'/index.html':new URL(req.url,'http://localhost').pathname))
 if(!file.startsWith(root+path.sep))return res.writeHead(404).end()
 try{const b=await fs.readFile(file);res.writeHead(200,{'content-type':({'.html':'text/html','.js':'text/javascript','.css':'text/css','.svg':'image/svg+xml'})[path.extname(file)]||'application/octet-stream'}).end(b)}catch{res.writeHead(404).end()}
})
// Chromium with synthetic IPC only; this must never open a live member database.
// Simulated Rust endpoint/guard activity and synthetic health records only.
function synthetic({lang,theme,candidate}){
 localStorage.setItem('lang',lang);localStorage.setItem('theme',theme)
 const a={id:'a',name:'Sensor synthetic',label:'First',role:'selfRole',profileAvailable:true,creationOrigin:'registration',state:'active',revision:1}
 const b={...a,id:'b',role:'child',label:'Second',profileAvailable:true,creationOrigin:'manual'}
 let serial=0,token='',profile='',ticket=null
 const pending=['accept','decline','revoke','uncertain','lock'].map((pendingId,i)=>({pendingId,batchId:'synthetic-'+pendingId,digest:String(i).repeat(64),bindingId:'paired-a',eventCount:1}))
 window.__remove=id=>{const index=pending.findIndex(x=>x.pendingId===id);if(index>=0)pending.splice(index,1)}
 const menu=()=>({accountId:'synthetic-family',selfMemberId:'a',username:'family-fixture',members:[a,b],token:token='menu-'+(++serial),restoreCleanupPending:false,backups:[]})
 const start=m=>{profile=m.id;return {...Object.fromEntries(['medications','encounters','episodes','routines','activities','sleeps','follows','entries','changes','reports'].map(k=>[k,[]])),
   token:token='member-'+(++serial),profile,member:m}}
 window.__inboxCalls=[]
 window.__TAURI_INTERNALS__={transformCallback:()=>0,invoke:async(cmd,args={})=>{
  if(cmd==='authenticate')return menu()
  if(cmd==='enter')return start(args.member==='a'?a:b)
  if(cmd==='resume_locked')return start(profile==='b'?b:a)
  if(cmd==='leave')return menu()
  if(cmd==='lock'){token='';return}
  if(cmd==='pending_alerts'||cmd==='reminder_agenda')return []
  if(cmd==='preview_enabled'||cmd==='locked_alert_status'||cmd==='safety_candidate_enabled')return false
  if(cmd==='read_alerts')return {enabled:false,version:1}
  if(cmd==='device_candidate_enabled')return candidate
  if(cmd==='ingest_receipts'||cmd==='ingest_history')return []
  if(cmd==='r3_local_receipt'){
   if(args.token!==token||profile!=='a')throw {code:'session.locked'}
   const q=args.query
   if(window.__holdCheck)await new Promise(resolve=>window.__releaseCheck=resolve)
   return q.generation===1?{batchId:q.batchId,inserted:0,revised:0,unchanged:2}:null
  }
  if(!cmd.startsWith('r3_inbox_'))return true
  window.__inboxCalls.push({cmd,args,profile})
  if(token!==args.token||!token.startsWith('member-'))throw {code:'session.locked'}
  if(cmd==='r3_inbox_list'){
   if(window.__failList){window.__failList=false;throw {code:'storage.failed'}}
   return profile==='a'?structuredClone(pending):[]
  }
  if(profile!=='a')throw {code:'session.locked'}
  const selected=pending.find(r=>r.pendingId===args.pendingId)
  if(cmd==='r3_inbox_cancel'){if(ticket?.ticket===args.ticket)ticket=null;return}
  if(!selected)throw {code:'record.stateConflict'}
  if(cmd==='r3_inbox_review'){
   const reply={...selected,ticket:'review-'+(++serial),sourceNamespace:args.pendingId==='accept'?'android.manual.weight':'fixture.scale',sourceInstance:'source-a',mode:'delegate',
    events:[{op:'upsert',identity:{external_id:'sample-original'},revision:5,origin:{app:'fixture-a',device:null},
     payload:{kind:'weight',at:{utc:'2026-12-22T08:00:00.000Z',offset_min:480,zone:'Asia/Shanghai'},value:'12345.6700',unit:'g'}}],
    projections:[{projection_version:1,view:{kilograms:'12.34567',date:'2026-12-22'}}]}
   ticket=reply
   if(window.__holdReview){window.__holdReview=false;await new Promise(r=>window.__releaseReview=r)}
   return reply
  }
  if(cmd==='r3_inbox_confirm'){
   if(!ticket||ticket.ticket!==args.ticket||ticket.pendingId!==args.pendingId)throw {code:'record.stateConflict'}
   window.__remove(args.pendingId)
   if(args.pendingId==='uncertain')throw {code:'storage.failed'}
   return {status:'committed',batchId:selected.batchId,digest:selected.digest}
  }
  if(cmd==='r3_inbox_reject'){window.__remove(args.pendingId);return}
  throw Error('Unexpected inbox command')
 }}
}
;(async()=>{
 await new Promise((ok,no)=>{server.once('error',no);server.listen(0,'127.0.0.1',ok)})
 const base='http://127.0.0.1:'+server.address().port
 const browser=await chromium.launch({headless:true,...(process.env.HEALTHDESK_CHROMIUM_PATH?{executablePath:process.env.HEALTHDESK_CHROMIUM_PATH}:{channel:'msedge'})})
 try{for(const [lang,theme,width,height] of [['zh','light',853,480],['en','dark',1440,900]]){
  let p
  const by=k=>p.locator('[data-test="'+k+'"]')
  const choose=async label=>{await p.getByRole('button',{name:new RegExp('Sensor synthetic · '+label)}).click();await by('family').waitFor()}
  const setup=async candidate=>{
   p=await browser.newPage({viewport:{width,height}});p.setDefaultTimeout(8000)
   await p.route('**/*',r=>new URL(r.request().url()).origin===base?r.continue():r.abort())
   await p.addInitScript(synthetic,{lang,theme,candidate});await p.goto(base)
   await by('username').locator('input').fill('family-fixture')
   await p.locator('.gate input[type=password]').fill('synthetic-login-pass')
   await p.locator('.gate button[type=submit]').click()
  }
  try{
   const count=cmd=>p.evaluate(c=>window.__inboxCalls.filter(x=>x.cmd===c).length,cmd)
   const menuItem=()=>by(width<959?'r3Inbox-menu':'r3Inbox')
   const open=async()=>{
    if(width<959)await by('workspace-nav-toggle').click()
    await menuItem().press('Enter');await by('r3-member-inbox').waitFor()
   }
   // Build capability is probed once. Use a whole independent browser instance state when changing it.
   await setup(false);await choose('First')
   if(width<959)await by('workspace-nav-toggle').click()
   assert.equal(await menuItem().count(),0,'Ordinary build has no candidate navigation')
   await p.close()
   await setup(true);await choose('First');await open()
   const frame=by('r3-member-inbox')
   const row=id=>by('r3-inbox-row').filter({hasText:'synthetic-'+id})
   await row('accept').locator('[data-test=r3-inbox-open]').press('Enter')
   const rev=by('r3-inbox-review')
   await rev.locator('[data-test=import-record]').waitFor()
   assert.match(await rev.innerText(),/12345\.6700/);assert.match(await rev.innerText(),/12\.34567/)
   assert.match(await rev.innerText(),/paired-a/);assert.match(await rev.innerText(),/android[.]manual[.]weight/)
   if(process.env.HEALTHDESK_R3_SHOTS){
    const shots=path.resolve(process.env.HEALTHDESK_R3_SHOTS)
    await fs.mkdir(shots,{recursive:true});await p.screenshot({path:path.join(shots,'member-review-'+theme+'.png'),animations:'disabled'})
   }
   assert(await by('r3-inbox-confirm').isDisabled())
   assert.equal(await count('r3_inbox_confirm'),0)
   await by('r3-inbox-cancel').click();await rev.waitFor({state:'detached'})
   assert.equal(await count('r3_inbox_cancel'),1)
   await row('accept').locator('[data-test=r3-inbox-open]').click();await by('r3-inbox-checked').check();await by('r3-inbox-confirm').press('Enter')
   await rev.waitFor({state:'detached'});assert.equal(await count('r3_inbox_confirm'),1);assert.equal(await row('accept').count(),0)
   await row('decline').locator('[data-test=r3-inbox-reject]').click()
   assert.equal(await count('r3_inbox_reject'),0)
   await by('r3-inbox-reject-confirm').click();await by('r3-inbox-reject-review').waitFor({state:'detached'});assert.equal(await count('r3_inbox_reject'),1)
   await row('revoke').locator('[data-test=r3-inbox-open]').click();await rev.waitFor()
   await p.evaluate(()=>window.__failList=true);await by('r3-inbox-refresh').click()
   await frame.getByRole('alert').waitFor()
   assert.equal(await rev.count(),0,'Failed manual revalidation must remove exposed facts immediately')
   assert.equal(await by('r3-inbox-row').count(),0)
   await by('r3-inbox-refresh').click();await row('revoke').locator('[data-test=r3-inbox-open]').click();await rev.waitFor()
   await p.evaluate(()=>window.__remove('revoke'));await rev.waitFor({state:'detached'});await frame.getByRole('alert').waitFor()
   assert.equal(await count('r3_inbox_confirm'),1)
   await row('uncertain').locator('[data-test=r3-inbox-open]').click();await by('r3-inbox-checked').check();await by('r3-inbox-confirm').click()
   await frame.getByRole('alert').waitFor();await rev.waitFor({state:'detached'});assert.equal(await count('r3_inbox_confirm'),2)
   await p.evaluate(()=>window.__holdReview=true);await row('lock').locator('[data-test=r3-inbox-open]').click();await p.waitForFunction(()=>!!window.__releaseReview)
   await p.evaluate(()=>{window.dispatchEvent(new Event('hd-session-lock'));window.__releaseReview()})
   await by('locked-password').waitFor();assert.equal(await frame.count(),0)
   await by('locked-password').locator('input').fill('synthetic-login-pass');await by('resume-locked').click()
   await by('family').waitFor()
   if(width<959)await by('workspace-nav-toggle').click()
   await by(width<959?'externalHistory-menu':'externalHistory').press('Enter')
   await by('external-history-receipts').press('Enter')
   const check=by('local-check'),status=check.getByRole('status')
   await check.locator('summary').press('Enter')
   for(const [key,value] of Object.entries({bindingId:'a'.repeat(32),generation:'1',sourceInstance:'demo-01',batchId:'sample-original',digest:'b'.repeat(64)}))
    await by('check-'+key).fill(value)
   await check.getByRole('button').press('Enter')
   await status.filter({hasText:lang==='zh'?'本机已入账':'Recorded on this computer'}).waitFor()
   assert.match(await status.innerText(),/2/)
   await p.evaluate(()=>window.__holdCheck=true)
   await check.getByRole('button').press('Enter')
   await p.waitForFunction(()=>!!window.__releaseCheck)
   await by('check-generation').fill('2')
   await p.evaluate(()=>{window.__holdCheck=false;window.__releaseCheck()})
   assert.equal(await status.innerText(),'')
   await check.getByRole('button').press('Enter')
   await status.filter({hasText:lang==='zh'?'无法确认':'Unable to confirm'}).waitFor()
   assert(await check.evaluate(el=>el.scrollWidth<=el.clientWidth+1))
   await by('family').click();await choose('Second');await open()
   await frame.getByText(lang==='zh'?'当前档案没有待核对的手机提交。':'No mobile submissions await review for this profile.',{exact:true}).waitFor()
   assert.equal(await row('lock').count(),0);assert.equal(await by('r3-inbox-review').count(),0)
   assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth))
   assert.equal(await p.evaluate(()=>JSON.stringify(localStorage).includes('sample-original')),false)
   console.log('PASS IA-6 member submission inbox',lang,theme,width,height)
  }finally{await p?.close()}
 }}finally{await browser.close();await new Promise(r=>server.close(r))}
})().catch(e=>{console.error(e);server.close();process.exitCode=1})
