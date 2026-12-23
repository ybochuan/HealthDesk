// Run after npm run build; synthetic IPC and a disposable Chromium browser context only.
const assert=require('node:assert/strict'),http=require('node:http'),fs=require('node:fs/promises'),path=require('node:path')
const {chromium}=require(process.env.HEALTHDESK_PLAYWRIGHT||path.resolve('.p0/design-tools/playwright/package'))
const root=path.resolve(process.env.HEALTHDESK_WEB_DIST||'p1/web/dist')
const server=http.createServer(async(req,res)=>{
 const file=path.resolve(root,'.'+(req.url==='/'?'/index.html':new URL(req.url,'http://localhost').pathname))
 if(!file.startsWith(root+path.sep))return res.writeHead(404).end()
 try{const b=await fs.readFile(file);res.writeHead(200,{'content-type':({'.html':'text/html','.js':'text/javascript','.css':'text/css','.svg':'image/svg+xml'})[path.extname(file)]||'application/octet-stream'}).end(b)}catch{res.writeHead(404).end()}
})
// Mocked capabilities rotate by login/enter/leave. No application DB, real profile, or filesystem export.
function synthetic({lang,theme}){
 localStorage.setItem('lang',lang);localStorage.setItem('theme',theme)
 const me={id:'me',name:'Nori',label:'First',role:'selfRole',profileAvailable:true,creationOrigin:'registration',state:'active',revision:1}
 const kid={...me,id:'kid',label:'Second',role:'child',profileAvailable:true,creationOrigin:'manual'}
 const members=[me,kid],books={},copies={},passFor={},ledger=new Map()
 let serial=0,account='',token='',who=null
 window.__writes=[];window.__commands=[]
 const clone=structuredClone
 const menu=()=>({accountId:account,selfMemberId:'me',username:account,members,token:token='menu-'+(++serial),restoreCleanupPending:false,backups:[]})
 const e=(code)=>{throw {code}}
 window.__invalidate=()=>{token=''}
 window.__placeCopy=(from,to)=>{const id=Object.keys(copies[from])[0];copies[to][id]=clone(copies[from][id]);passFor[to]=passFor[from]} // Models explicit file placement, never app discovery.
 window.__empty=()=>{books[account]={items:[]}} // synthetic empty-restore fixture only
 window.__TAURI_INTERNALS__={transformCallback:()=>0,invoke:async(cmd,a={})=>{
  window.__commands.push(cmd)
  if(cmd==='authenticate'){account=a.username;who=null;books[account]??={items:[]};copies[account]??={};return menu()}
  if(cmd==='enter'){if(a.token!==token)e('session.locked');who=members.find(x=>x.id===a.member)
   return {...Object.fromEntries(['medications','encounters','episodes','routines','activities','sleeps','follows','entries','changes','reports'].map(k=>[k,[]])),
   token:token='profile-'+(++serial),profile:who.id,member:who}}
  if(cmd==='leave'){if(a.token!==token)e('session.locked');who=null;return menu()}
  if(cmd==='logout'||cmd==='lock'){token='';return}
  if(cmd==='pending_alerts'||cmd==='reminder_agenda')return []
  if(cmd==='preview_enabled'||cmd==='locked_alert_status')return false
  if(cmd==='read_alerts')return {enabled:false,version:1}
  if(cmd==='member_book'){if(a.kind!=='cycle')throw Error('personal cabinet must not be called');return {items:[],targets:{'dose:local':'Individual dose fixture'}}}
  if(!cmd.includes('household_cabinet'))return true
  if(a.token!==token||!token)e('session.locked')
  const book=books[account]
  if(cmd==='read_household_cabinet')return clone(book)
  if(cmd==='list_household_cabinet_backups')return Object.keys(copies[account])
  if(cmd==='backup_household_cabinet'){const id='b'.repeat(32);copies[account][id]=clone(book);passFor[account]=a.pass;return id}
  if(cmd==='restore_household_cabinet'){if(!copies[account][a.id]||book.items.length||passFor[account]!==a.pass)e('auth.failed');return books[account]=clone(copies[account][a.id])}
  if(cmd==='export_household_cabinet'){
   if(window.__conflictExport){window.__conflictExport=false;e('record.revisionConflict')}
   window.__scope=a.scope;return 'synthetic.json'
  }
  if(cmd==='household_cabinet_original'){
   if(window.__holdOriginal)await new Promise(r=>window.__releaseOriginal=r)
   return [137,80,78,71]
  }
  if(cmd!=='save_household_cabinet')return
  const c=clone(a.change)
  if(a.member||c.actor||'collection'in c||c.period!==undefined)e('input.invalid')
  window.__writes.push({...c,withToken:a.token})
  const key=account+':'+c.operation
  if(ledger.has(key)){if(ledger.get(key)!==JSON.stringify(c))e('operation.conflict');return clone(book)}
  let r=book.items.find(x=>x.id===c.id)
  const actor={principalId:account+'-holder',memberContextId:who?.id??null,memberContextName:who?.name??null}
  if(!r&&c.action==='create'){r={id:c.id,lot:{...c.lot},voided:false,files:[],history:[]};book.items.push(r)}
  if(!r||c.expected!==r.history.length)e('record.revisionConflict')
  const before=c.action==='create'?'0':r.lot.balance
  if(c.action==='stock'){
   if(window.__conflict){window.__conflict=false;r.lot.balance='15';r.history.push({edit:{...c,operation:'other',reason:'external'},actor,at:new Date().toISOString(),before,delta:'5',after:'15'});e('record.revisionConflict')}
   r.lot.balance=String(Number(r.lot.balance)+Number(c.movement.amount))
  }
  if(c.action==='edit'){
   if(window.__conflictEdit){window.__conflictEdit=false;r.lot.balance='20';r.history.push({edit:{...c,action:'stock',lot:null,movement:{date:'2020-01-01',direction:'receive',amount:'2.5'},operation:'other-edit-base',reason:'external'},actor,at:new Date().toISOString(),before,delta:'2.5',after:'20'});e('record.revisionConflict')}
   if(c.lot.balance!==r.lot.balance||c.lot.unit!==r.lot.unit)e('input.invalid')
   r.lot={...c.lot}
  }
  if(c.action==='attach')r.files.push({id:c.operation,name:c.name,digest:'synthetic'})
  if(c.action==='void'||c.action==='restore')r.voided=c.action==='void'
  r.history.push({edit:c,actor,at:new Date().toISOString(),before,after:r.lot.balance,delta:String(Number(r.lot.balance)-Number(before))})
  ledger.set(key,JSON.stringify(c))
  if(window.__holdReceipt){window.__holdReceipt=false;await new Promise(r=>window.__releaseReceipt=r)}
  if(window.__dropReceipt){window.__dropReceipt=false;e('app.unexpected')}
  return clone(book)
 }}
}
;(async()=>{
 await new Promise((ok,no)=>{server.once('error',no);server.listen(0,'127.0.0.1',ok)});const base='http://127.0.0.1:'+server.address().port
 const browser=await chromium.launch({headless:true,...(process.env.HEALTHDESK_CHROMIUM_PATH?{executablePath:process.env.HEALTHDESK_CHROMIUM_PATH}:{channel:'msedge'})})
 try{for(const [lang,theme,width,height] of [['zh','light',853,480],['en','dark',1440,900]]){
  const p=await browser.newPage({viewport:{width,height}});p.setDefaultTimeout(10000)
  const by=k=>p.locator('[data-test="'+k+'"]'), seen=async(k)=>by(k).first().waitFor()
  const login=async name=>{await by('username').locator('input').fill(name);await p.locator('.gate input[type=password]').fill('synthetic-password');await p.locator('.gate button[type=submit]').click();await seen('household-menu')}
  const openDesk=async()=>{
   if(await by('familyCabinet').isVisible())await by('familyCabinet').click()
   else{await by('workspace-nav-toggle').click();await by('familyCabinet-menu').click()}
   await seen('hh-row')
  }
  try{
   await p.route('**/*',r=>new URL(r.request().url()).origin===base?r.continue():r.abort())
   await p.addInitScript(synthetic,{lang,theme});await p.goto(base);await login('family-one')
   await by('household-menu').press('Enter');await seen('hh-search');assert.equal(await by('hh-row').count(),0)
   await by('lot-create').click()
   for(const [k,v] of [['lot-name','Shared inventory fixture'],['lot-owner','Family label'],['lot-batch','B1'],['lot-location','Shelf'],['lot-unit','mL'],['lot-expiry','2030-07-20'],['lot-initial','10']])await by(k).fill(v)
   await by('lot-review').click();await p.evaluate(()=>window.__dropReceipt=true);await by('lot-confirm').click();await seen('hh-retry');assert(await by('household-back').isDisabled(),'unknown receipt must keep operation available for idempotent retry')
   await by('hh-retry').click();await seen('hh-row')
   assert.deepEqual(await p.evaluate(()=>window.__writes.slice(0,2).map(w=>w.operation===window.__writes[0].operation)),[true,true])
   assert.equal(await by('hh-row').count(),1)
   await by('hh-export').click();assert(await by('hh-apply').isDisabled());await by('hh-confirm').check();await by('hh-apply').click();await p.getByRole('status').filter({hasText:'synthetic.json'}).waitFor()
   assert.deepEqual(await p.evaluate(()=>[window.__scope.version,window.__scope.history,window.__scope.files]),[1,false,[]])
   await by('lot-stock').click();await by('lot-amount').fill('2.5');await by('lot-reason').fill('Synthetic receiving');await by('lot-review').click();await p.evaluate(()=>window.__conflict=true)
   await by('lot-confirm').click();await seen('hh-conflict');assert(await by('lot-confirm').isDisabled())
   await by('hh-rebase').click();assert.equal(await by('lot-amount').inputValue(),'2.5');await by('lot-review').click();assert.match(await by('lot-summary').textContent(),/15 → 17.5/);await by('lot-confirm').click();await seen('hh-row')
   await by('hh-row').locator('summary').click();assert.match(await by('hh-row').textContent(),/15 → 17.5/);assert.match(await by('hh-row').textContent(),/2.5 mL/)
   await by('hh-row').getByRole('button',{name:lang==='zh'?'修订批次':'Edit lot'}).click()
   await by('lot-location').fill('New shelf');await by('lot-reason').fill('moved box');await by('lot-review').click()
   await p.evaluate(()=>window.__conflictEdit=true);await by('lot-confirm').click();await seen('hh-conflict');await by('hh-rebase').click()
   assert.equal(await by('lot-location').inputValue(),'New shelf');await by('lot-review').click();await by('lot-confirm').click();await seen('hh-row');assert.match(await by('hh-row').textContent(),/20 mL/)
   await by('hh-row').getByRole('button',{name:lang==='zh'?'添加原件':'Attach original'}).click()
   await by('hh-file').setInputFiles({name:'lot.png',mimeType:'image/png',buffer:Buffer.from([137,80,78,71])});await by('hh-reason').fill('synthetic package image');assert(await by('hh-apply').isDisabled())
   await by('hh-confirm').check();await by('hh-apply').click();await seen('hh-preview')
   await by('hh-export').click();const checks=by('household-cabinet').locator('form input[type=checkbox]')
   await checks.nth(0).check();await checks.nth(1).check();await by('hh-confirm').check();await p.evaluate(()=>window.__conflictExport=true)
   await by('hh-apply').click();await p.getByRole('alert').first().waitFor();assert(!(await checks.nth(0).isChecked()));assert(!(await checks.nth(1).isChecked()));assert(await by('hh-apply').isDisabled())
   await by('household-cabinet').getByRole('button',{name:lang==='zh'?'取消':'Cancel'}).click()
   await by('hh-backup').click();await by('hh-pass').fill('separate-synthetic-pass');await by('hh-pass-again').fill('separate-synthetic-pass');await by('hh-copy-submit').click();await seen('hh-row')
   await by('hh-restore').click();await seen('hh-backup-id');assert(await by('hh-copy-submit').isDisabled());await by('household-cabinet').getByRole('button',{name:lang==='zh'?'取消':'Cancel'}).click()
   await p.evaluate(()=>window.__empty());await by('household-cabinet').getByRole('button',{name:lang==='zh'?'刷新列表':'Refresh',exact:true}).click()
   await by('hh-restore').click();await by('hh-pass').fill('wrong-synthetic-pass');await by('household-cabinet').locator('form input[type=checkbox]').check();await by('hh-copy-submit').click();await p.getByRole('alert').first().waitFor()
   await by('hh-pass').fill('separate-synthetic-pass');await by('hh-copy-submit').click();await seen('hh-row')
   await by('hh-void').click();await by('hh-reason').fill('synthetic void');await by('hh-apply').click();await seen('hh-row');assert.equal(await by('hh-preview').count(),0)
   await by('hh-row').getByRole('button',{name:lang==='zh'?'恢复':'Restore',exact:true}).click();await by('hh-reason').fill('synthetic restore');await by('hh-apply').click();await seen('hh-preview')
   assert.equal(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),true)
   await by('household-back').click()
   for(const tag of ['First','Second']){
    await p.getByRole('button',{name:new RegExp('Nori · '+tag)}).click();await seen('family');await openDesk()
    assert.match(await by('hh-row').textContent(),/Shared inventory fixture/);assert.match(await by('hh-row').textContent(),/20 mL/)
    if(tag==='First'){
     assert(!await by('household-cabinet').getByText('Individual dose fixture',{exact:false}).count())
     if(await by('womenHealth').isVisible())await by('womenHealth').click()
     else{await by('workspace-nav-toggle').click();await by('womenHealth-menu').click()}
     await seen('member-records')
     assert.equal(await by('member-records').locator('option[value="dose:local"]').textContent(),(lang==='zh'?'实际用药':'Recorded dose')+' · Individual dose fixture')
     assert.equal(await by('household-cabinet').count(),0)
    }
    await by('family').click();await seen('household-menu')
   }
   await by('signout').click();await login('family-two');await by('household-menu').click();await seen('hh-search');assert.equal(await by('hh-row').count(),0)
   await by('hh-restore').click();assert.equal(await by('hh-backup-id').locator('option').count(),0)
   // Only an explicitly copied backup + the separate pass + affirmative consent can populate this other account.
   await p.evaluate(()=>window.__placeCopy('family-one','family-two'))
   await by('household-cabinet').locator('form').getByRole('button',{name:lang==='zh'?'刷新列表':'Refresh',exact:true}).click()
   await by('hh-pass').fill('separate-synthetic-pass');assert(await by('hh-copy-submit').isDisabled())
   await by('household-cabinet').locator('form input[type=checkbox]').check();await by('hh-copy-submit').click();await seen('hh-row')
   await by('hh-row').locator('summary').click();assert.match(await by('hh-row').textContent(),/family-o/)
   await by('household-back').click();await by('signout').click();await login('family-one');await by('household-menu').click();await seen('hh-preview')
   await p.evaluate(()=>window.__holdOriginal=true);await by('hh-preview').click();await p.waitForFunction(()=>!!window.__releaseOriginal)
   await p.evaluate(()=>{window.dispatchEvent(new CustomEvent('hd-session-lock',{detail:{nativeLocked:true}}));window.__releaseOriginal()});await seen('username')
   assert.equal(await by('household-cabinet').count(),0);assert.equal(await p.locator('img[src^="blob:"]').count(),0)
   await login('family-one');await by('household-menu').click();await seen('hh-search');await p.evaluate(()=>window.__invalidate())
   await by('household-cabinet').getByRole('button',{name:lang==='zh'?'刷新列表':'Refresh',exact:true}).click();await seen('username')
   assert.equal(await p.evaluate(()=>window.__commands.some(n=>['cabinet_original','export_cabinet','save_member_record'].includes(n))),false)
   assert.equal(await p.evaluate(()=>JSON.stringify(localStorage).includes('Shared inventory fixture')),false)
   // R2 audit: keep the committed operation and its response together through
   // ordinary navigation. Locking still overrides a waiting receipt.
   await login('family-one');await by('household-menu').click();await seen('hh-row');await by('lot-stock').click();await by('lot-amount').fill('2.5');await by('lot-reason').fill('Delayed acknowledgement');await by('lot-review').click();await p.evaluate(()=>window.__holdReceipt=true);await by('lot-confirm').click();await p.waitForFunction(()=>!!window.__releaseReceipt)
   assert(await by('household-back').isDisabled(),'family back must wait for committed receipt');await p.evaluate(()=>window.__releaseReceipt());await seen('hh-row');assert.match(await by('hh-row').textContent(),/22.5 mL/);assert(!await by('household-back').isDisabled());await by('household-back').click()
   await p.getByRole('button',{name:/Nori · First/}).click();await seen('family');await openDesk();await by('lot-stock').click();await by('lot-amount').fill('1');await by('lot-reason').fill('Member workspace receipt');await by('lot-review').click();await p.evaluate(()=>{window.__releaseReceipt=undefined;window.__holdReceipt=true});await by('lot-confirm').click();await p.waitForFunction(()=>!!window.__releaseReceipt)
   assert(await by('family').isDisabled(),'member switch must wait for committed receipt');assert(await by('back-overview').isDisabled(),'overview navigation must wait');await p.evaluate(()=>window.__releaseReceipt());await seen('hh-row');assert.match(await by('hh-row').textContent(),/23.5 mL/);assert(!await by('family').isDisabled());await by('family').click();await seen('household-menu')
   console.log('PASS IA-3a shared inventory UI, member/account isolation, stable receipt, conflict, explicit scopes, copies and lock',lang,theme,width,height)
  }finally{await p.close()}
 }}finally{await browser.close();await new Promise(r=>server.close(r))}
})().catch(e=>{console.error(e);server.close();process.exitCode=1})
