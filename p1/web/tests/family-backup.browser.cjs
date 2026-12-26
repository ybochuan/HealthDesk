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
  if(cmd==='authenticate'){window.authenticateCount=(window.authenticateCount||0)+1;if(window.rejectLogin)throw {code:'auth.invalidCredentials'};valid=true;return {token,accountId:'original',selfMemberId:'self',username:'Source',members,backups:[],restoreCleanupPending:false}}
  if(cmd==='lock'||cmd==='logout'){valid=false;return}
  if(cmd==='refresh_family'){if(a.token!==token||!valid)throw {code:'session.locked'};window.refreshCount=(window.refreshCount||0)+1;await new Promise(r=>window.finishRefresh=r);token='menu-new';members.find(m=>m.id==='archived').profileAvailable=false;return {token,accountId:'original',selfMemberId:'self',username:'Source',members,backups:[],restoreCleanupPending:false}}
  if(!/(family_backups?|family_backup_folder|restore_family|backup_family)/.test(cmd))return true
  if(a.token!==token||!valid)throw {code:'session.locked'}
  window.calls.push([cmd,cmd==='backup_family'?a.memberIds:cmd==='restore_family'?[a.newUsername,a.expectedDigest]:null])
  if(cmd==='list_family_backups'){if(window.backupListFailed)throw {code:'storage.failed'};return window.backupListEmpty?[]:[id]}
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
 const findings=[]
 const browser=await chromium.launch(process.env.HEALTHDESK_CHROMIUM_PATH?{executablePath:process.env.HEALTHDESK_CHROMIUM_PATH}:{channel:'msedge'})
 try {
  for(const [lang,theme,width,height] of [['zh','light',853,480],['en','dark',1440,900]]){
   const page=await browser.newPage({viewport:{width,height}});page.setDefaultTimeout(3000)
   const by=(id)=>page.locator('[data-test="'+id+'"]')
   try{
    await page.route('**/*',r=>new URL(r.request().url()).origin===base?r.continue():r.abort())
    await page.addInitScript(fixture,{lang,theme});await page.goto(base)
    const claim=(ok,why)=>{if(!ok)findings.push(lang+': '+why)}
    const errorText=async()=>await page.locator('.gate [role="alert"]').innerText()
    const submit=page.locator('.gate button[type=submit]')
    await submit.click()
    claim((await errorText())===(lang==='zh'?'请输入用户名。':'Enter your username.'),'blank account login must name the username field')
    await by('username').locator('input').fill('Source');await submit.click()
    claim((await errorText())===(lang==='zh'?'请输入账户密码。':'Enter your account password.'),'blank password must request an account password')
    await page.locator('.gate input[type=password]').fill('short');await submit.click()
    claim((await errorText())===(lang==='zh'?'请检查账户密码后重试。':'Check your account password and try again.'),'short existing login password must not instruct resetting')
    claim(await page.evaluate(()=>!window.authenticateCount),'invalid fields must not invoke authenticate')
    await page.locator('.gate .segment button').nth(1).click()
    await page.locator('.gate input[type=password]').first().fill('short');await submit.click()
    claim((await errorText())===(lang==='zh'?'密码至少需要 10 个字符。':'Use at least 10 characters for your password.'),'new passwords should give the actionable minimum')
    await page.locator('.gate .segment button').first().click();await page.locator('.gate input[type=password]').fill('synthetic login pass')
    await page.evaluate(()=>window.rejectLogin=true);await submit.click()
    const nativeError=await errorText()
    await by('username').locator('input').fill('another account');await submit.click()
    await page.locator('.gate [role="alert"]').waitFor();claim((await errorText())===nativeError,'native failures remain credential-obscuring and account-independent')
    await page.evaluate(()=>window.rejectLogin=false)
    await by('username').locator('input').fill('Source');await page.locator('.gate input[type=password]').fill('synthetic login pass');await page.locator('.gate button[type=submit]').click()
    await by('account-security').click()
    await page.locator('.gate button[type=submit]').click()
    claim((await errorText())===(lang==='zh'?'请输入当前账户密码。':'Enter your current account password.'),'password change must name the missing current credential')
    await page.locator('.gate .return').click()
    await by('family-backup-menu').press('Enter')
    await by('fb-create').click();assert(await by('fb-member-self').isDisabled());assert(await by('fb-member-self').isChecked())
    assert(await by('fb-member-child').isDisabled());assert(!await by('fb-member-child').isChecked());assert(await by('fb-create-submit').isDisabled());await by('fb-confirm-partial').check();await by('fb-member-archived').check()
    await by('fb-pass').fill('synthetic backup pass');await by('fb-pass-again').fill('synthetic backup pass');await by('fb-create-submit').click()
    await page.waitForFunction(()=>!!window.finishBackup);assert(await by('family-backup-back').isDisabled());await page.evaluate(()=>window.finishBackup());await page.getByRole('status').filter({hasText:'.hdfamily'}).waitFor()
    assert.deepEqual(await page.evaluate(()=>window.calls.find(x=>x[0]==='backup_family')[1]),['self','archived'])
    assert.deepEqual(await page.evaluate(()=>window.confirmedOmissions),['child'])
    await page.evaluate(()=>window.backupListFailed=true);await by('fb-restore').click()
    await page.getByRole('alert').waitFor()
    const backup=by('family-backup'),reload=backup.getByRole('button',{name:lang==='zh'?'刷新列表':'Refresh'})
    const emptyLabel=lang==='zh'?'没有找到家庭备份文件。':'No family backups found.'
    const failureLabel=lang==='zh'?'未能读取备份列表。请重新加载。':'Couldn’t load the backup list. Reload.'
    claim((await backup.innerText()).includes(failureLabel),'first enumeration failure must explicitly say list read failed')
    claim(!(await backup.innerText()).includes(emptyLabel),'failed enumeration is not an empty list')
    await page.evaluate(()=>{window.backupListFailed=false;window.backupListEmpty=true});await reload.click()
    await backup.getByText(emptyLabel,{exact:true}).waitFor()
    claim(!(await backup.innerText()).includes(failureLabel),'confirmed empty after reload must not keep a failed label')
    await page.evaluate(()=>window.backupListEmpty=false);await reload.click();await page.waitForFunction(()=>!!document.querySelector('[data-test=fb-file]')?.value)
    await by('fb-pass').fill('typed backup pass')
    await page.evaluate(()=>window.backupListFailed=true);await reload.click();await page.getByRole('alert').waitFor();await reload.click({trial:true})
    claim((await backup.innerText()).includes(failureLabel),'a refresh failure must be distinguished from actual successful enumeration')
    claim(await by('fb-preview').isDisabled(),'a failed list cannot leave an actionable stale backup selection')
    claim((await by('fb-pass').inputValue())==='','discard entered recovery secret if the refreshed selection can no longer be verified')
    await page.evaluate(()=>window.backupListFailed=false);await reload.click()
    await page.waitForFunction(()=>!!document.querySelector('[data-test=fb-file]')?.value)
    await by('fb-pass').fill('wrong pass');await by('fb-preview').click()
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
  assert.deepEqual(findings,[],'Q3 account and backup status feedback')
 }finally{await browser.close();await new Promise(r=>server.close(r))}
})().catch(e=>{console.error(e);server.close();process.exitCode=1})
