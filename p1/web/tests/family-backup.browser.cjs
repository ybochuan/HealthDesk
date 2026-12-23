// Run after npm run build; synthetic IPC and a disposable Chromium browser context only.
const assert=require('node:assert/strict'),http=require('node:http'),fs=require('node:fs/promises'),path=require('node:path')
const {chromium}=require(process.env.HEALTHDESK_PLAYWRIGHT||path.resolve('.p0/design-tools/playwright/package'))
const root=path.resolve(process.env.HEALTHDESK_WEB_DIST||'p1/web/dist')
const server=http.createServer(async(req,res)=>{
 const file=path.resolve(root,'.'+(req.url==='/'?'/index.html':new URL(req.url,'http://localhost').pathname))
 if(!file.startsWith(root+path.sep))return res.writeHead(404).end()
 try{const b=await fs.readFile(file);res.writeHead(200,{'content-type':({'.html':'text/html','.js':'text/javascript','.css':'text/css','.svg':'image/svg+xml'})[path.extname(file)]||'application/octet-stream'}).end(b)}catch{res.writeHead(404).end()}
})
function fixture({lang,theme}) {
 localStorage.setItem('lang',lang);localStorage.setItem('theme',theme)
 let token='menu';const members=[
  {id:'self',name:'Alex',label:'A',role:'selfRole',profileAvailable:true,creationOrigin:'registration',state:'active',revision:1},
  {id:'child',name:'Alex',label:'B',role:'child',profileAvailable:false,creationOrigin:'manual',state:'active',revision:1},
  {id:'archived',name:'Archived fixture',label:'',role:'child',profileAvailable:true,creationOrigin:'manual',state:'archived',revision:2}
 ];let valid=true
 const id='a'.repeat(32),digest='b'.repeat(64)
 window.calls=[]
 window.__TAURI_INTERNALS__={transformCallback:()=>0,invoke:async(cmd,a={})=>{
  if(cmd==='authenticate'){valid=true;return {token,accountId:'original',selfMemberId:'self',username:'Source',members,backups:[],restoreCleanupPending:false}}
  if(cmd==='lock'||cmd==='logout'){valid=false;return}
  if(cmd==='refresh_family'){if(a.token!==token||!valid)throw {code:'session.locked'};window.refreshCount=(window.refreshCount||0)+1;await new Promise(r=>window.finishRefresh=r);token='menu-new';members.find(m=>m.id==='archived').profileAvailable=false;return {token,accountId:'original',selfMemberId:'self',username:'Source',members,backups:[],restoreCleanupPending:false}}
  if(!/(family_backups?|family_backup_folder|restore_family|backup_family)/.test(cmd))return true
  if(a.token!==token||!valid)throw {code:'session.locked'}
  window.calls.push([cmd,cmd==='backup_family'?a.memberIds:cmd==='restore_family'?[a.newUsername,a.expectedDigest]:null])
  if(cmd==='list_family_backups')return [id]
  if(cmd==='backup_family'&&window.scopeChanged){window.scopeChanged=false;throw {code:'restore.conflict'}}
  if(cmd==='backup_family'){window.confirmedOmissions=a.omittedUnavailable;await new Promise(r=>window.finishBackup=r);return id}
  if(cmd==='preview_family_backup'){
   if(a.pass!=='synthetic backup pass')throw {code:'auth.invalidCredentials'}
   if(window.delay)await new Promise(r=>window.release=r)
   return {digest,includesHouseholdCabinet:true,selfSourceMemberId:'self',members:members.filter(x=>x.id!=='child').map(x=>({sourceMemberId:x.id,name:x.name,label:x.label,role:x.role,state:x.state})),privateModules:['DO NOT SHOW']}
  }
  if(cmd==='restore_family'){
   if(window.changed){window.changed=false;throw {code:'restore.conflict'}}
   await new Promise(r=>window.finishRestore=r);return {accountId:'different',newUsername:a.newUsername,members:[]}
  }
 }}
}
;(async()=>{
 await new Promise(r=>server.listen(0,'127.0.0.1',r))
 const base='http://127.0.0.1:'+server.address().port
 const browser=await chromium.launch(process.env.HEALTHDESK_CHROMIUM_PATH?{executablePath:process.env.HEALTHDESK_CHROMIUM_PATH}:{channel:'msedge'})
 try {
  for(const [lang,theme,width,height] of [['zh','light',853,480],['en','dark',1440,900]]){
   const page=await browser.newPage({viewport:{width,height}});page.setDefaultTimeout(3000)
   const by=(id)=>page.locator('[data-test="'+id+'"]')
   try{
    await page.route('**/*',r=>new URL(r.request().url()).origin===base?r.continue():r.abort())
    await page.addInitScript(fixture,{lang,theme});await page.goto(base)
    await by('username').locator('input').fill('Source');await page.locator('.gate input[type=password]').fill('synthetic login pass');await page.locator('.gate button[type=submit]').click()
    await by('family-backup-menu').press('Enter')
    await by('fb-create').click();assert(await by('fb-member-self').isDisabled());assert(await by('fb-member-self').isChecked())
    assert(await by('fb-member-child').isDisabled());assert(!await by('fb-member-child').isChecked());assert(await by('fb-create-submit').isDisabled());await by('fb-confirm-partial').check();await by('fb-member-archived').check()
    await by('fb-pass').fill('synthetic backup pass');await by('fb-pass-again').fill('synthetic backup pass');await by('fb-create-submit').click()
    await page.waitForFunction(()=>!!window.finishBackup);assert(await by('family-backup-back').isDisabled());await page.evaluate(()=>window.finishBackup());await page.getByRole('status').filter({hasText:'.hdfamily'}).waitFor()
    assert.deepEqual(await page.evaluate(()=>window.calls.find(x=>x[0]==='backup_family')[1]),['self','archived'])
    assert.deepEqual(await page.evaluate(()=>window.confirmedOmissions),['child'])
    await by('fb-restore').click();await by('fb-pass').fill('wrong pass');await by('fb-preview').click()
    await page.getByRole('alert').waitFor();assert.equal(await by('fb-scope').count(),0)
    await by('fb-pass').fill('synthetic backup pass');await by('fb-preview').click();await by('fb-scope').waitFor()
    assert(!(await by('fb-scope').textContent()).includes('DO NOT SHOW'));assert(!(await by('fb-scope').textContent()).includes('Alex · B'))
    await by('fb-username').fill(' source ');await by('fb-new-pass').fill('synthetic new pass');await by('fb-pass-again').fill('synthetic new pass')
    await by('fb-confirm').check();await by('fb-restore-submit').click()
    assert.equal(await page.evaluate(()=>window.calls.filter(x=>x[0]==='restore_family').length),0)
    await by('fb-username').fill('New household');await by('fb-new-pass').fill('synthetic new pass');await by('fb-pass-again').fill('synthetic new pass');await by('fb-confirm').check()
    await page.evaluate(()=>window.changed=true);await by('fb-restore-submit').click()
    await by('fb-preview').waitFor();assert.equal(await by('fb-scope').count(),0)
    await by('fb-pass').fill('synthetic backup pass');await by('fb-preview').click();await by('fb-scope').waitFor()
    await by('fb-username').fill('New household');await by('fb-new-pass').fill('synthetic new pass');await by('fb-pass-again').fill('synthetic new pass');await by('fb-confirm').check();await by('fb-restore-submit').click()
    await page.waitForFunction(()=>!!window.finishRestore);assert(await by('family-backup-back').isDisabled());await page.evaluate(()=>window.finishRestore());await by('fb-restored').waitFor();assert.equal(await by('username').count(),0)
    assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),true)
    await by('family-backup-back').click();await by('family-backup-menu').waitFor()
    await page.waitForFunction(()=>document.activeElement?.getAttribute('data-test')==='family-backup-menu')
    assert.equal(await page.getByText('Source',{exact:true}).count(),1)
    await by('family-backup-menu').press('Enter')
    assert.equal(await page.evaluate(()=>window.calls.find(x=>x[0]==='restore_family')[1][1]),'b'.repeat(64))
    await by('fb-restore').click();await by('fb-pass').fill('synthetic backup pass');await page.evaluate(()=>window.delay=true);await by('fb-preview').click();await page.waitForFunction(()=>!!window.release)
    assert(!await by('family-backup-back').isDisabled());await page.evaluate(()=>{window.dispatchEvent(new Event('hd-session-lock'));window.release()});await by('username').waitFor();assert.equal(await by('fb-scope').count(),0)
    // R2 audit: the archive became unavailable after the last displayed roster. The
    // native scope conflict rotates the menu ticket through an authoritative refresh.
    await by('username').locator('input').fill('Source');await page.locator('.gate input[type=password]').fill('synthetic login pass');await page.locator('.gate button[type=submit]').click()
    await by('family-backup-menu').click();await by('fb-create').click();await by('fb-confirm-partial').check();await by('fb-member-archived').check();await page.evaluate(()=>window.scopeChanged=true)
    await by('fb-pass').fill('synthetic backup pass');await by('fb-pass-again').fill('synthetic backup pass');await by('fb-create-submit').click();await page.waitForFunction(()=>!!window.finishRefresh)
    assert(await by('family-backup-back').isDisabled());await page.evaluate(()=>window.finishRefresh());await page.waitForFunction(()=>document.querySelector('[data-test=fb-member-archived]')?.disabled===true)
    assert.equal(await page.evaluate(()=>window.refreshCount),1);assert(!await by('fb-member-archived').isChecked());assert(!await by('fb-confirm-partial').isChecked());assert(await by('fb-create-submit').isDisabled());assert.equal(await by('fb-pass').inputValue(),'')
    await by('fb-confirm-partial').check();await by('fb-pass').fill('synthetic backup pass');await by('fb-pass-again').fill('synthetic backup pass');await page.evaluate(()=>window.finishBackup=undefined);await by('fb-create-submit').click();await page.waitForFunction(()=>!!window.finishBackup);await page.evaluate(()=>window.finishBackup());await page.getByRole('status').filter({hasText:'.hdfamily'}).waitFor();assert.deepEqual((await page.evaluate(()=>window.confirmedOmissions)).sort(),['archived','child'])
    await by('family-backup-back').click();await by('family-backup-menu').click();await by('fb-create').click();assert(await by('fb-member-archived').isDisabled());assert(!await by('fb-confirm-partial').isChecked())
    await by('fb-confirm-partial').check();await by('fb-pass').fill('synthetic backup pass');await by('fb-pass-again').fill('synthetic backup pass');await page.evaluate(()=>{window.scopeChanged=true;window.finishRefresh=undefined});await by('fb-create-submit').click();await page.waitForFunction(()=>!!window.finishRefresh);await page.evaluate(()=>{window.dispatchEvent(new Event('hd-session-lock'));window.finishRefresh()});await by('username').waitFor();assert.equal(await by('family-backup').count(),0)
    console.log('PASS family backup',lang,theme)
   }finally{await page.close()}
  }
 }finally{await browser.close();await new Promise(r=>server.close(r))}
})().catch(e=>{console.error(e);server.close();process.exitCode=1})
