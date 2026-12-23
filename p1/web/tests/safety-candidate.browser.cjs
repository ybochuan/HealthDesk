// Run after npm run build; synthetic IPC and a disposable Chromium browser context only.
const assert=require('node:assert/strict'),http=require('node:http'),fs=require('node:fs/promises'),path=require('node:path')
const {chromium}=require(process.env.HEALTHDESK_PLAYWRIGHT||path.resolve('.p0/design-tools/playwright/package'))
const root=path.resolve(process.env.HEALTHDESK_WEB_DIST||'p1/web/dist')
const server=http.createServer(async(req,res)=>{
 const file=path.resolve(root,'.'+(req.url==='/'?'/index.html':new URL(req.url,'http://localhost').pathname))
 if(!file.startsWith(root+path.sep))return res.writeHead(404).end()
 try{const b=await fs.readFile(file);res.writeHead(200,{'content-type':({'.html':'text/html','.js':'text/javascript','.css':'text/css','.svg':'image/svg+xml'})[path.extname(file)]||'application/octet-stream'}).end(b)}catch{res.writeHead(404).end()}
})
// Exercises the candidate page with isolated synthetic IPC, never a real archive.
const image=Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+jpBUAAAAASUVORK5CYII=','base64')
function synthetic({lang,theme,image}){
 localStorage.setItem('lang',lang);localStorage.setItem('theme',theme)
 const wall=Date.now.bind(Date),mono=performance.now.bind(performance)
 let wallOffset=0,monoOffset=0
 Date.now=()=>wall()+wallOffset;Object.defineProperty(performance,'now',{value:()=>mono()+monoOffset})
 window.__moveClocks=(wallMs,monoMs)=>{wallOffset+=wallMs;monoOffset+=monoMs}
 const me={id:'me',name:'Synthetic A',label:'',role:'selfRole',profileAvailable:true,creationOrigin:'registration',state:'active',revision:1}
 const person={...me,id:'two',name:'Synthetic B'}
 const pass='separate-safety-pass', key='independent-recovery-mock'
 let s=null,data={},grants=new Map(),tickets=new Map(),counter=0
 let candidate=false
 window.__setSafety=v=>{candidate=v}
 window.__trace=[];window.__badAck=false;window.__released=[]
 const menu=()=>({accountId:'a',selfMemberId:'me',username:'synthetic',members:[me,person],token:'menu',restoreCleanupPending:false,backups:[]})
 const start=m=>(s={...Object.fromEntries(['medications','encounters','episodes','routines','activities','sleeps','follows','entries','changes','reports'].map(k=>[k,[]])),token:'profile-'+(++counter),profile:m.id,member:m})
 const reject=code=>{throw {code}}
 const valid=token=>{if(!s||token!==s.token)reject('session.locked')}
 window.__TAURI_INTERNALS__={transformCallback:()=>0,invoke:async(cmd,a={})=>{
  if(cmd==='authenticate')return menu()
  if(cmd==='enter')return start(a.member==='me'?me:person)
  if(cmd==='resume_locked')return start(me)
  if(cmd==='leave'){s=null;grants.clear();tickets.clear();return menu()}
  if(cmd==='lock'){s=null;grants.clear();tickets.clear();return true}
  if(cmd==='safety_candidate_enabled')return candidate
  if(cmd==='pending_alerts'||cmd==='reminder_agenda')return []
  if(cmd==='read_alerts')return {enabled:false,version:1}
  if(cmd==='preview_enabled'||cmd==='locked_alert_status')return false
  if(!cmd.startsWith('safety_'))return true
  window.__trace.push([cmd,a?.change?.action??null,JSON.stringify(a?.scope??null)])
  valid(a.token)
  const item=data[s.profile]
  const proof=()=>{if(a.secret!==(a.recovery?key:pass))reject('private.credentialInvalid')}
  const grant=()=>{if(grants.get(a.nonce)!==s.token)reject('private.revoked')}
  if(cmd==='safety_status')return {code:'card',exists:!!item,enabled:item?.enabled??true}
  if(cmd==='safety_init'){if(a.pass!==pass)reject('input.invalid');data[s.profile]={book:{stamp:'v0',records:[],attached:[]},enabled:true};return key}
  if(cmd==='safety_authorize'){
   proof()
   const n='nonce-'+(++counter);grants.set(n,s.token);return n
  }
  if(cmd==='safety_view'){grant();return structuredClone(item.book)}
  if(cmd==='safety_revoke'){
   if(window.__holdRevoke)await new Promise(r=>window.__releaseRevoke=r)
   if(window.__rejectRevoke)reject('storage.failed')
   valid(a.token);window.__released.push(a.nonce);grants.delete(a.nonce);tickets.clear();return true
  }
  if(cmd==='safety_set_enabled'){proof();item.enabled=a.enabled;grants.clear();tickets.clear();return true}
  if(cmd==='safety_original'){
   grant()
   if(window.__holdOriginal)await new Promise(r=>window.__releaseOriginal=r)
   return image
  }
  if(cmd==='safety_prepare_write'||cmd==='safety_prepare_export'){
   proof();grant();const p='once-'+(++counter)
   tickets.set(p,{payload:structuredClone(a.change??a.scope),token:s.token,nonce:a.nonce})
   return p
  }
  const k=a.ticket??a.permit
  const p=tickets.get(k);tickets.delete(k)
  if(!p||p.token!==a.token||!grants.has(p.nonce))reject('private.revoked')
  if(cmd==='safety_confirm_export'){window.__lastScope=p.payload;return 'synthetic-card.json'}
  if(cmd==='safety_confirm_write'){
   if(JSON.stringify(p.payload)!==JSON.stringify(a.change))reject('record.stateConflict')
   const c=p.payload
   const r={...c,at:'2026-12-22T12:00:00Z'}
   if(c.action==='create')item.book.records=[{id:'record',revisions:[r]}]
   else{
    const rev=item.book.records[0].revisions
    r.card=c.card??rev.at(-1).card
    if(c.action==='attach'){r.file={id:'file-one',name:c.name,size:image.length,digest:'mockdigest'};item.book.attached=['file-one']}
    rev.push(r)
   }
   item.book.stamp='v'+(++counter)
   return structuredClone(item.book)
  }
 }}
}
;(async()=>{
 await new Promise((ok,no)=>{server.once('error',no);server.listen(0,'127.0.0.1',ok)})
 const base='http://127.0.0.1:'+server.address().port
 const browser=await chromium.launch({headless:true,...(process.env.HEALTHDESK_CHROMIUM_PATH?{executablePath:process.env.HEALTHDESK_CHROMIUM_PATH}:{channel:'msedge'})})
 try{for(const [lang,theme,width,height] of [['zh','light',853,480],['en','dark',1440,900]]){
  const p=await browser.newPage({viewport:{width,height}});p.setDefaultTimeout(10000)
  const by=k=>p.locator('[data-test="'+k+'"]'), card=by('safety-candidate')
  const pass='separate-safety-pass'
  const choose=async name=>{await p.getByRole('button',{name}).click();await by('family').waitFor()}
  const settings=async()=>{
   if(!await by('workspace-settings').isVisible())await by('chrome-more').click()
   await by('workspace-settings').click()
   if(await by('sc-mobile-category').isVisible())await by('sc-mobile-category').selectOption('privacy');else await by('sc-nav-privacy').click()
  }
  const closeSettings=async()=>{await p.keyboard.press('Escape');await by('settings-center').waitFor({state:'detached'})}
  const authorize=async()=>{await by('safety-secret').fill(pass);await by('safety-unlock').click()}
  const trace=cmd=>p.evaluate(cmd=>window.__trace.filter(a=>a[0]===cmd).length,cmd)
  try{
   await p.route('**/*',r=>new URL(r.request().url()).origin===base?r.continue():r.abort())
   await p.addInitScript(synthetic,{lang,theme,image:[...image]});await p.goto(base)
   await by('username').locator('input').fill('synthetic');await p.locator('.gate input[type=password]').fill('synthetic-login-pass');await p.locator('.gate button[type=submit]').click()
   await choose(/Synthetic A/);await settings()
   assert.equal(await by('safety-candidate-open').count(),0,'Non-candidate build must omit the entry')
   await closeSettings();await by('family').click();await p.evaluate(()=>window.__setSafety(true))
   await choose(/Synthetic A/);await settings();await by('safety-candidate-open').click()
   await by('safety-secret').fill(pass);await by('safety-again').fill(pass);await by('safety-init').click()
   const code=await by('safety-recovery-code').textContent()
   await by('safety-secret').fill('wrong');await by('safety-unlock').click()
   assert.equal(await trace('safety_authorize'),0)
   await by('safety-secret').fill(code);await by('safety-unlock').click();await by('safety-edit').click()
   assert.equal(await by('safety-recovery-code').count(),0)
   await by('sc-notes').fill('Synthetic confidential note');await by('sc-save').click()
   assert.equal(await trace('safety_confirm_write'),0)
   await by('safety-proof').fill('not-the-password');await by('safety-prepare').click();await card.getByRole('alert').waitFor()
   assert.equal(await by('safety-confirm').count(),0)
   await by('safety-proof').fill(pass);await by('safety-prepare').click();await by('safety-confirm').waitFor()
   assert.equal(await trace('safety_confirm_write'),0);await by('safety-confirm').click()
   await by('sc-view').getByText('Synthetic confidential note').first().waitFor()
   assert.equal(await trace('safety_confirm_write'),1)
   await card.getByRole('button',{name:lang==='zh'?'添加 PNG 原件':'Attach PNG original',exact:true}).click()
   await by('safety-file').setInputFiles({name:'fixture.png',mimeType:'image/png',buffer:image})
   await by('safety-reason').fill('Synthetic evidence');await card.locator('form button[type=submit]').click()
   await card.locator('img[src^="blob:"]').waitFor();assert.equal(await trace('safety_confirm_write'),1)
   await by('safety-proof').fill(pass);await by('safety-prepare').click();await by('safety-confirm').click();await by('safety-preview').click()
   await card.locator('img[src^="blob:"]').waitFor()
   await by('safety-export').click();await by('safety-export-body').check();await by('safety-export-reviewed').check();await by('safety-export-review').click()
   await by('safety-proof').fill(pass);await by('safety-prepare').click();await by('safety-confirm').waitFor()
   assert.equal(await trace('safety_confirm_export'),0);await by('safety-confirm').click()
   await card.getByRole('status').filter({hasText:'synthetic-card.json'}).waitFor()
   assert.deepEqual(await p.evaluate(()=>window.__lastScope.bodies),['record'])
   assert.deepEqual(await p.evaluate(()=>window.__lastScope.files),[])
   const disable=async proof=>{
    await card.getByRole('button',{name:lang==='zh'?'停用模块':'Disable module',exact:true}).click()
    await by('safety-proof').fill(proof);await by('safety-prepare').click()
   }
   await p.evaluate(()=>window.__holdRevoke=true)
   await disable(pass);await p.waitForFunction(()=>!!window.__releaseRevoke)
   assert.equal(await by('sc-view').count(),0);assert.equal(await trace('safety_set_enabled'),0)
   await p.evaluate(()=>{window.__holdRevoke=false;window.__releaseRevoke()})
   await p.getByRole('button',{name:lang==='zh'?'重新启用':'Enable again',exact:true}).waitFor()
   assert.equal(await trace('safety_set_enabled'),1)
   await authorize();await by('safety-unlock').getByText(lang==='zh'?'授权并查看':'Authorize and view').waitFor()
   assert.equal(await by('sc-view').count(),0)
   await authorize();await by('sc-view').getByText('Synthetic confidential note').first().waitFor()
   await p.evaluate(()=>window.__rejectRevoke=true)
   await disable(pass);await card.getByRole('alert').waitFor()
   assert.equal(await by('sc-view').count(),0)
   assert.equal(await trace('safety_set_enabled'),2,'on revoke failure no disable is sent')
   await p.evaluate(()=>window.__rejectRevoke=false);await authorize();await by('sc-view').getByText('Synthetic confidential note').first().waitFor()
   await p.evaluate(()=>window.__holdOriginal=true);await by('safety-preview').click();await p.waitForFunction(()=>!!window.__releaseOriginal)
   await by('safety-revoke').click()
   await p.evaluate(()=>{window.__releaseOriginal();window.__holdOriginal=false})
   assert.equal(await card.locator('img').count(),0)
   await by('safety-secret').waitFor()
   await authorize();await by('sc-view').getByText('Synthetic confidential note').first().waitFor()
   await by('safety-edit').click();await by('sc-notes').fill('Unsubmitted synthetic draft')
   const revoked=await trace('safety_revoke')
   // Focus runs the same check as the 250ms interval without relying on a sleep.
   await p.evaluate(()=>{window.__moveClocks(600000,1000);window.dispatchEvent(new Event('focus'))})
   assert.equal(await by('sc-notes').count(),1,'forward wall-clock adjustment must retain the fixed grant and draft')
   assert.equal(await by('sc-notes').inputValue(),'Unsubmitted synthetic draft');assert.equal(await trace('safety_revoke'),revoked)
   await p.evaluate(()=>window.__moveClocks(-600000,300001))
   await by('safety-secret').waitFor();assert.equal(await by('sc-notes').count(),0);assert.equal(await trace('safety_revoke'),revoked+1)

   await authorize();await by('sc-view').getByText('Synthetic confidential note').first().waitFor()
   await p.evaluate(()=>{window.__holdRevoke=true;window.__releaseRevoke=null})
   await disable(pass);await p.waitForFunction(()=>!!window.__releaseRevoke)
   await p.evaluate(()=>{window.dispatchEvent(new Event('hd-session-lock'));window.__holdRevoke=false;window.__releaseRevoke()});await by('locked-password').waitFor()
   assert.equal(await trace('safety_set_enabled'),2,'a revoked generation cannot disable after lock')
   assert.equal(await card.count(),0)
   await by('locked-password').locator('input').fill('synthetic-login-pass');await by('resume-locked').click()
   await by('family').click();await choose(/Synthetic B/);await settings();await by('safety-candidate-open').click()
   await by('safety-init').waitFor();assert.equal(await by('sc-view').count(),0)
   assert.equal(await p.evaluate(()=>JSON.stringify(localStorage).includes('Synthetic confidential note')),false)
   console.log('PASS safety candidate entry, independent reauth, exact write & export, attachment revoke, timeout, OS lock and member isolation',lang,theme)
  }finally{await p.close()}
 }}finally{await browser.close();await new Promise(r=>server.close(r))}
})().catch(e=>{console.error(e);server.close();process.exitCode=1})
