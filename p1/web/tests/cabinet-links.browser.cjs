// User entry points, isolated account/member fixtures, native IPC mocked, no database or real health data.
const assert=require('node:assert/strict'),http=require('node:http'),fs=require('node:fs/promises'),path=require('node:path')
const root=path.resolve(process.env.HEALTHDESK_WEB_DIST||'p1/web/dist'),{chromium}=require(process.env.HEALTHDESK_PLAYWRIGHT||path.resolve('.p0/design-tools/playwright/package'))
const server=http.createServer(async(req,res)=>{const file=path.resolve(root,'.'+(req.url==='/'?'/index.html':new URL(req.url,'http://localhost').pathname));if(!file.startsWith(root+path.sep))return res.writeHead(404).end();try{const b=await fs.readFile(file);res.writeHead(200,{'content-type':({'.html':'text/html','.js':'text/javascript','.css':'text/css','.svg':'image/svg+xml'})[path.extname(file)]||'application/octet-stream'}).end(b)}catch{res.writeHead(404).end()}})
function setup({lang,theme}){
 localStorage.setItem('lang',lang);localStorage.setItem('theme',theme)
 const members=['A','B'].map((id,i)=>({id,name:'Nori',label:id,role:i?'child':'selfRole',profileAvailable:true,creationOrigin:'manual',state:'active',revision:1}))
 let token='',serial=0,who=null
 const rows={A:[],B:[]},ledger=new Map(),lot={name:'Shared box fixture',category:'medicine',owner:'Family',batch:'S01',unit:'mL',balance:'10',location:'Shelf',purchased:'2023-01-01',opened:'',expires:'2030-01-01'}
 const id='shared-lot',label=lot.name+' · '+lot.batch
 const menu=()=>({accountId:'acct',selfMemberId:'A',username:'local',members,token:token='menu'+(++serial),restoreCleanupPending:false,backups:[]})
 window.__calls=[];window.__writes=[];window.__menuReads=0
 const fail=code=>{throw {code}}
 const book=m=>({choices:[{id,label}],doses:[{id:'dose-'+m,label:'Dose fixture '+m}],links:structuredClone(rows[m])})
 window.__TAURI_INTERNALS__={transformCallback:()=>0,invoke:async(cmd,a={})=>{
  window.__calls.push(cmd)
  if(cmd==='authenticate'){who=null;return menu()}
  if(cmd==='enter'){if(a.token!==token)fail('session.locked');who=a.member;const m=members.find(r=>r.id===who);return {...Object.fromEntries(['encounters','episodes','routines','activities','sleeps','follows','entries','changes','reports'].map(k=>[k,[]])),
   token:token='desk'+(++serial),profile:who,member:m,medications:[{edit:{id:'dose-'+who,operation:'op'+who,expected:0,action:'create',reason:'',row:{kind:'medication',name:'Dose fixture '+who,date:'2020-01-01',time:'12:01',zone:'UTC',utc:'2020-01-01T12:01Z',offset:0,dose:'',frequency:'',start:'',end:'',adherence:'unknown',stop:'',note:'',links:[]}},at:'2020-01-01'}]}}
  if(cmd==='leave'){if(a.token!==token)fail('session.locked');who=null;return menu()}
  if(cmd==='logout'||cmd==='lock'){who=null;token='';return}
  if(cmd==='pending_alerts'||cmd==='reminder_agenda')return []
  if(cmd==='locked_alert_status'||cmd==='preview_enabled'||cmd==='safety_candidate_enabled')return false
  if(cmd==='read_alerts')return {enabled:false,version:1}
  if(cmd==='read_household_cabinet')return {items:[{id,lot,voided:false,files:[],history:[]}]}
  if(cmd==='cabinet_links'||cmd==='save_cabinet_link'){
   if(!who){window.__menuReads++;fail('session.locked')}
   if(token!==a.token)fail('session.locked')
   const m=who
   if(cmd==='cabinet_links'){if(window.__readError){window.__readError=false;fail('storage.failed')}const out=book(m);if(window.__hold){window.__hold=false;await new Promise(r=>window.__release=r)}return out}
   const c=structuredClone(a.change);window.__writes.push(c)
   if(Object.keys(c).sort().join()!==['doseId','expected','linked','lotId','operation','reason'].sort().join()||c.doseId!=='dose-'+m||c.lotId!==id||!c.reason.trim())fail('input.invalid')
   const k=m+':'+c.operation
   if(ledger.has(k)){assertNotChanged();return book(m)}
   function assertNotChanged(){if(ledger.get(k)!==JSON.stringify(c))fail('operation.conflict')}
   const old=rows[m][0]
   if(window.__conflict){window.__conflict=false;rows[m]=[{doseId:c.doseId,lotId:id,linked:!!old?.linked,revision:(old?.revision||0)+1}];fail('record.revisionConflict')}
   if((old?.revision||0)!==c.expected)fail('record.revisionConflict')
   ledger.set(k,JSON.stringify(c));rows[m]=[{doseId:c.doseId,lotId:id,linked:c.linked,revision:c.expected+1}]
   if(window.__drop){window.__drop=false;fail('app.unexpected')}
   return book(m)
  }
  return true
 }}
}
;(async()=>{
 await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));const origin='http://127.0.0.1:'+server.address().port
 const browser=await chromium.launch({headless:true,...(process.env.HEALTHDESK_CHROMIUM_PATH?{executablePath:process.env.HEALTHDESK_CHROMIUM_PATH}:{channel:'msedge'})})
 try{for(const [lang,theme,width,height] of [['zh','light',853,480],['en','dark',1440,900]]){
  const p=await browser.newPage({viewport:{width,height}});p.setDefaultTimeout(8000);const by=id=>p.locator('[data-test="'+id+'"]')
  await p.route('**/*',r=>new URL(r.request().url()).origin===origin?r.continue():r.abort());await p.addInitScript(setup,{lang,theme});await p.goto(origin)
  const nav=async id=>{if(await by(id).isVisible())await by(id).click();else{await by('workspace-nav-toggle').click();await by(id+'-menu').click()}}
  const enter=async m=>{await p.getByRole('button',{name:'Nori · '+m,exact:false}).click();await by('family').waitFor()}
  await by('username').locator('input').fill('local');await p.locator('.gate input[type=password]').fill('synthetic-password');await p.locator('.gate button[type=submit]').click()
  await by('household-menu').click();await by('hh-row').waitFor();assert.equal(await by('lot-current-doses').count(),0);await by('household-back').click()
  await enter('A');await p.evaluate(()=>window.__readError=true);await nav('medLog');await by('dose-links-refresh').click();await by('dose-manage-lots').click();await by('dose-lot-select').selectOption('shared-lot');assert(await by('dose-link-review').isDisabled())
  await by('dose-link-reason').fill('Verified package');await by('dose-link-review').click();assert.equal(await p.evaluate(()=>window.__writes.length),0)
  await p.evaluate(()=>{window.__conflict=true});await by('dose-link-confirm').click();await by('dose-link-review').waitFor();assert.equal(await by('dose-link-reason').inputValue(),'Verified package')
  await by('dose-link-review').click();await p.evaluate(()=>window.__drop=true);await by('dose-link-confirm').click();await p.waitForFunction(()=>window.__writes.length===2);await by('dose-link-confirm').click();await by('dose-open-lot').waitFor()
  const writes=await p.evaluate(()=>window.__writes);assert.equal(writes.length,3);assert.deepEqual(writes[1],writes[2]);assert.equal(writes[1].expected,1)
  await by('dose-open-lot').click();await by('lot-open-dose').waitFor();assert.equal(await by('lot-open-dose').innerText(),'Dose fixture A')
  assert(await p.evaluate(()=>document.activeElement.id==='hh-lot-shared-lot'));assert.match(await by('hh-row').innerText(),/10 mL/)
  await by('lot-open-dose').click();await by('dose-open-lot').waitFor();assert.match(await by('med-detail').innerText(),/Dose fixture A/)
  await by('family').click();await enter('B');await nav('familyCabinet');await by('hh-row').waitFor();assert.equal(await by('lot-open-dose').count(),0);assert(!(await p.locator('body').textContent()).includes('Dose fixture A'))
  await by('family').click();await by('household-menu').click();await by('hh-row').waitFor();assert.equal(await by('lot-open-dose').count(),0);assert.equal(await p.evaluate(()=>window.__menuReads),0)
  await by('household-back').click();await enter('A');await nav('medLog');await by('dose-manage-lots').click();await by('dose-lot-select').selectOption('shared-lot');await by('dose-link-reason').fill('Removed');await by('dose-link-review').click();await by('dose-link-confirm').click();await by('dose-manage-lots').waitFor();assert.equal(await by('dose-open-lot').count(),0)
  await nav('familyCabinet');await by('hh-row').waitFor();assert.equal(await by('lot-open-dose').count(),0);assert.match(await by('hh-row').innerText(),/10 mL/)
  await p.evaluate(()=>window.__hold=true);await nav('medLog');await p.waitForFunction(()=>!!window.__release)
  await p.evaluate(()=>{window.dispatchEvent(new CustomEvent('hd-session-lock',{detail:{nativeLocked:true}}));window.__release()});await p.waitForFunction(()=>!document.querySelector('[data-test="med-detail"]'))
  assert(!(await p.locator('body').textContent()).includes('Dose fixture A'));assert(!(await p.evaluate(()=>window.__calls)).includes('save_household_cabinet'))
  console.log('PASS IA4 explicit member-lot links, stale revisions, receipt retry, account-menu suppression, reverse focus, isolation, lock',lang,theme)
  await p.close()
 }}finally{await browser.close();await new Promise(resolve=>server.close(resolve))}
})().catch(e=>{console.error(e);server.close();process.exitCode=1})
