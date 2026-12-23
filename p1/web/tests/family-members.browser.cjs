// Run after npm run build; synthetic IPC and a disposable Chromium browser context only.
const assert=require('node:assert/strict'),http=require('node:http'),fs=require('node:fs/promises'),path=require('node:path')
const {chromium}=require(process.env.HEALTHDESK_PLAYWRIGHT||path.resolve('.p0/design-tools/playwright/package'))
const root=path.resolve(process.env.HEALTHDESK_WEB_DIST||'p1/web/dist')
const server=http.createServer(async(req,res)=>{
 const file=path.resolve(root,'.'+(req.url==='/'?'/index.html':new URL(req.url,'http://localhost').pathname))
 if(!file.startsWith(root+path.sep))return res.writeHead(404).end()
 try{const b=await fs.readFile(file);res.writeHead(200,{'content-type':({'.html':'text/html','.js':'text/javascript','.css':'text/css','.svg':'image/svg+xml'})[path.extname(file)]||'application/octet-stream'}).end(b)}catch{res.writeHead(404).end()}
})
function synthetic({lang,theme}){
 localStorage.setItem('lang',lang);localStorage.setItem('theme',theme)
 const me={id:'me',name:'Same',label:'First',role:'selfRole',profileAvailable:true,creationOrigin:'registration',state:'active',revision:1}
 const kid={...me,id:'kid',label:'Second',role:'child',profileAvailable:true,creationOrigin:'manual'}
 const list=[me,kid];let serial=0,current='',conflict=true
 const menu=()=>({accountId:'house',selfMemberId:'me',username:'login-ID',members:structuredClone(list),token:current='menu-'+(++serial),restoreCleanupPending:false,backups:[]})
 window.__stateCalls=[];window.__editCalls=[];window.__touchCount=0
 const rotate=async cmd=>{
  const next=menu()
  if(window.__holdRotation===cmd){window.__holdRotation='';await new Promise(r=>window.__finishRotation=r)}
  return next
 }
 window.__TAURI_INTERNALS__={transformCallback:()=>0,invoke:async(cmd,args)=>{
  if(cmd==='touch'){++window.__touchCount;return true}
  if(cmd==='authenticate')return menu()
  if(cmd==='enter'||cmd==='resume_locked'){
   const m=cmd==='enter'?list.find(x=>x.id===args.member):window.__wrongResume?kid:me
   const session=Object.fromEntries(['medications','encounters','episodes','routines','activities','sleeps','follows','entries','changes','reports'].map(k=>[k,[]]))
   return {...session,token:'synthetic-profile-session',profile:m.id,member:{...m,label:cmd==='enter'?'Native selection':'Native unlock'}}
  }
  if(cmd==='pending_alerts'||cmd==='reminder_agenda')return []
  if(cmd==='preview_enabled'||cmd==='locked_alert_status')return false
  if(cmd==='read_alerts')return {enabled:false,version:1}

  if(['refresh_family','add_member','edit_member','change_member_state'].includes(cmd)&&args.token!==current)throw {code:'session.locked'}
  if(cmd==='refresh_family')return rotate(cmd)
  if(cmd==='add_member'){list.push({...kid,id:'new',name:args.name,label:args.label,role:args.role});return rotate(cmd)}
  if(cmd==='edit_member'){
   window.__editCalls.push(args)
   if(window.__delayEdit){await new Promise(r=>window.__finishEdit=r);return menu()}
   const m=list.find(x=>x.id===args.id)
   if(conflict){conflict=false;m.label='Changed by family';m.revision++;throw {code:'record.revisionConflict'}}
   if(args.expectedRevision!==m.revision)throw {code:'record.revisionConflict'}
   Object.assign(m,{name:args.name,role:args.role,label:args.label,revision:m.revision+1});return rotate(cmd)
  }
  if(cmd==='change_member_state'){
   const m=list.find(x=>x.id===args.id);if(m.revision!==args.expectedRevision||m.id==='me')throw {code:'record.stateConflict'}
   window.__stateCalls.push(args);m.state=args.archived?'archived':'active';m.revision++;return rotate(cmd)
  }
  return true
 }}
}
;(async()=>{
 await new Promise((resolve,reject)=>{server.once('error',reject);server.listen(0,'127.0.0.1',resolve)})
 const base='http://127.0.0.1:'+server.address().port
 const browser=await chromium.launch({headless:true,...(process.env.HEALTHDESK_CHROMIUM_PATH?{executablePath:process.env.HEALTHDESK_CHROMIUM_PATH}:{channel:'msedge'})})
 try{
 for(const [lang,theme,width,height] of [['zh','light',853,480],['en','dark',1280,720]]){
  const page=await browser.newPage({viewport:{width,height}})
  try{
   await page.route('**/*',route=>new URL(route.request().url()).origin===base?route.continue():route.abort())
   await page.addInitScript(synthetic,{lang,theme});page.setDefaultTimeout(8000);await page.goto(base)
   const delayedRotation=async(cmd,click)=>{
    await page.evaluate(c=>{window.__holdRotation=c;window.__finishRotation=null},cmd)
    await click();await page.waitForFunction(()=>!!window.__finishRotation)
    const before=await page.evaluate(()=>window.__touchCount)
    await page.keyboard.press('Shift')
    assert.equal(await page.evaluate(()=>window.__touchCount),before,cmd+' cannot send touches with its consumed ticket')
    await page.evaluate(()=>window.__finishRotation())
   }
   const submit=page.locator('.gate button[type=submit]'),back=()=>page.locator('.gate .return').click()
   await page.locator('[data-test=username] input').fill('login-ID');await page.locator('.gate input[type=password]').fill('not-a-real-password');await submit.click()
   await page.getByRole('button',{name:/Same · Second/}).waitFor()
   await page.locator('[data-test=add-member]').click();await page.locator('[data-test=member-name] input').fill('Same');await submit.click()
   await page.locator('[role=alert]').waitFor()
   await page.locator('[data-test=member-label] input').fill('Third');await delayedRotation('add_member',()=>submit.click());await page.getByRole('button',{name:/Same · Third/}).waitFor()
   await page.locator('[data-test=manage-members]').press('Enter')
   await page.locator('#hd-member-me').click();assert.equal(await page.locator('[data-test=archive-member]').count(),0);await back()
   await page.locator('#hd-member-kid').press('Enter');await page.locator('[data-test=member-label] input').fill('School');await submit.click()
   await page.locator('[role=alert]').waitFor();assert(await submit.isDisabled(),'A conflicted draft must not be retried implicitly')
   await delayedRotation('refresh_family',()=>page.locator('.review-block button').first().click());await page.getByText(/Changed by family/).waitFor()
   assert.equal(await page.locator('[data-test=member-label] input').inputValue(),'School')
   await page.locator('.review-block button').last().click();await delayedRotation('edit_member',()=>submit.click())
   await page.locator('#hd-member-kid').click();await page.locator('[data-test=archive-member]').click()
   assert.equal(await page.evaluate(()=>window.__stateCalls.length),0,'Entering confirmation must not archive')
   await delayedRotation('change_member_state',()=>submit.click());await page.locator('#hd-member-me').waitFor();assert.equal(await page.locator('#hd-member-kid').count(),0)
   await page.locator('.segment button').last().click();await page.locator('#hd-member-kid').click();await submit.click()
   await page.locator('.segment button').first().click();await page.locator('#hd-member-kid').waitFor()
   assert.deepEqual(await page.evaluate(()=>window.__stateCalls.map(x=>[x.id,x.archived,x.expectedRevision])),[['kid',true,3],['kid',false,4]])
   assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),true)
   // A slow edit completing after app lock must not re-open the member menu.
   await page.locator('#hd-member-kid').click();await page.evaluate(()=>window.__delayEdit=true)
   await submit.click();await page.waitForFunction(()=>!!window.__finishEdit)
   await page.evaluate(()=>window.dispatchEvent(new Event('hd-session-lock')))
   await page.locator('[data-test=username]').waitFor();await page.evaluate(()=>window.__finishEdit())
   await page.waitForFunction(()=>document.querySelector('[data-test=username]')!==null)
   assert.equal(await page.locator('.person').count(),0)
   await page.locator('[data-test=username] input').fill('login-ID');await page.locator('.gate input[type=password]').fill('not-a-real-password');await submit.click()
   await page.getByRole('button',{name:/Same · First/}).click()
   await page.getByText('Same · Native selection',{exact:true}).first().waitFor({state:'attached'})
   await page.evaluate(()=>window.dispatchEvent(new Event('hd-session-lock')))
   await page.locator('[data-test=locked-password] input').fill('not-a-real-password')
   await page.evaluate(()=>window.__wrongResume=true)
   await page.locator('[data-test=resume-locked]').click()
   await page.locator('[data-test=username]').waitFor()
   assert.equal(await page.locator('[data-test=family]').count(),0,'Cross-member unlock must sign out, never open the desk')
   await page.evaluate(()=>window.__wrongResume=false)
   await page.locator('[data-test=username] input').fill('login-ID');await page.locator('.gate input[type=password]').fill('not-a-real-password');await submit.click()
   await page.getByRole('button',{name:/Same · First/}).click()
   await page.getByText('Same · Native selection',{exact:true}).first().waitFor({state:'attached'})
   await page.evaluate(()=>window.dispatchEvent(new Event('hd-session-lock')))
   await page.locator('[data-test=locked-password] input').fill('not-a-real-password')
   await page.locator('[data-test=resume-locked]').click()
   await page.getByText('Same · Native unlock',{exact:true}).first().waitFor({state:'attached'})
   console.log('PASS IA-1 member lifecycle, stale edit, conflict, keyboard:',lang,theme,width,height)
  }finally{await page.close()}
 }
 }finally{await browser.close();await new Promise(r=>server.close(r))}
})().catch(e=>{console.error(e);server.close();process.exitCode=1})
