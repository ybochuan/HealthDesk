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
 const me={id:'m1',name:'Alpha',label:'One',role:'selfRole',profileAvailable:true,creationOrigin:'registration',state:'active',revision:1}
 let counter=0;const meta=()=>({accountId:'a1',selfMemberId:'m1',username:'Synthetic',token:'menu-'+ ++counter,members:[me],backups:[],restoreCleanupPending:false})
 const session=()=>({...Object.fromEntries(['entries','changes','reports','activities','sleeps','medications','episodes','encounters','routines','follows'].map(k=>[k,[]])),token:'session-'+ ++counter,profile:me.id,member:me})
 const mono=performance.now.bind(performance);window.__mono=0;Object.defineProperty(performance,"now",{value:()=>mono()+window.__mono});
 const now=Date.now.bind(Date);window.__offset=0;Date.now=()=>now()+window.__offset
 let wait='',release=null,liveToken='',oldTouchRelease=null
 window.__hasOldTouch=()=>!!oldTouchRelease
 window.__releaseOldTouch=()=>{oldTouchRelease?.();oldTouchRelease=null}
 window.__hold=cmd=>wait=cmd
 window.__release=()=>{release?.();release=null}
 window.__waiting=()=>!!release
 window.__commands=[]
 window.__TAURI_INTERNALS__={transformCallback:()=>0,invoke:async(cmd,args)=>{
  window.__commands.push(cmd)
  const held=wait===cmd
  if(held)wait=''
  // Like the core, rotate on command execution, not on JS promise delivery.
  const next=['authenticate','leave','refresh_family','add_member','edit_member','change_member_state'].includes(cmd)?meta():['enter','resume_locked'].includes(cmd)?session():null
  if(next)liveToken=next.token
  if(cmd==='touch'){
   if(window.__holdOldTouch){window.__holdOldTouch=false;await new Promise(r=>oldTouchRelease=r)}
   if(args.token!==liveToken||window.__rejectCurrentTouch){window.__rejectCurrentTouch=false;throw {code:'session.locked'}}
   return null
  }
  if(held)await new Promise(r=>release=r)
  if(cmd==='lock'&&window.__failOnce){window.__failOnce=false;throw {code:'storage.failed'}}

  if(next)return next
  if(cmd==='pending_alerts')return held?[{key:'old-account-reminder',at:Date.now(),kind:'medication'}]:[]
  if(cmd==='locked_alert_status')return true
  if(cmd==='preview_enabled')return false
  if(cmd==='reminder_agenda')return []
  if(cmd==='read_alerts')return {enabled:false,version:1}
  return null
 }}
}
;(async()=>{
 await new Promise((resolve,reject)=>{server.once('error',reject);server.listen(0,'127.0.0.1',resolve)})
 const base='http://127.0.0.1:'+server.address().port
 const browser=await chromium.launch(process.env.HEALTHDESK_CHROMIUM_PATH?{headless:true,executablePath:process.env.HEALTHDESK_CHROMIUM_PATH}:{headless:true,channel:'msedge'})
 try{
 for(const [lang,theme,width,height] of [['zh','light',853,480],['en','dark',1280,720]]){
  const page=await browser.newPage({viewport:{width,height}});page.setDefaultTimeout(5000)
  try{
   await page.route('**/*',r=>new URL(r.request().url()).origin===base?r.continue():r.abort())
   await page.addInitScript(synthetic,{lang,theme});await page.goto(base);await page.bringToFront()
   const access=page.locator('[data-test=username] input'),pw=page.locator('[data-test=locked-password] input'),chooser=page.locator('.person').first(),desk=page.locator('[data-test=family]')
   const login=async()=>{await access.fill('Synthetic');await page.locator('.gate input[type=password]').fill('synthetic-pass');await page.locator('.gate button[type=submit]').click()}
   const resume=async()=>{await pw.fill('synthetic-pass');await page.locator('[data-test=resume-locked]').click()}
   const osLock=()=>page.evaluate(()=>window.dispatchEvent(new CustomEvent('hd-session-lock',{detail:{nativeLocked:true}})))
   const hold=cmd=>page.evaluate(c=>window.__hold(c),cmd)
   const ready=()=>page.waitForFunction(()=>window.__waiting())
   const release=()=>page.evaluate(async()=>{window.__release();await new Promise(r=>setTimeout(r,35))})
   const count=cmd=>page.evaluate(c=>window.__commands.filter(x=>x===c).length,cmd)
   // Native consumed the menu but its enter ACK hasn't reached the page. A touch
   // already dispatched by pointerdown can now reject while the old menu is visible.
   await login();await chooser.waitFor();await hold('enter')
   await page.evaluate(()=>window.__holdOldTouch=true);await chooser.click();await ready()
   await page.waitForFunction(()=>window.__hasOldTouch())
   const touches=await count('touch');await page.keyboard.press('Shift')
   await page.evaluate(async()=>{window.__releaseOldTouch();await new Promise(r=>setTimeout(r,0))})
   assert.equal(await count('lock'),0,'late rejection from the consumed menu must not lock the new member')
   await page.keyboard.press('Shift');assert.equal(await count('touch'),touches,'no new touch during native enter ACK')
   await release();await desk.waitFor();await page.keyboard.press('Shift')
   assert.equal(await count('touch'),touches+1,'newly entered member receives fresh input')
   await desk.click();await page.locator('[data-test=copies]').click()
   await hold('refresh_family');await page.locator('.gate .row button').last().click();await ready()
   const beforeRefresh=await count('touch');await page.keyboard.press('Shift')
   assert.equal(await count('touch'),beforeRefresh,'same-account refresh also suspends the retired menu publisher')
   await release();await page.keyboard.press('Shift');assert.equal(await count('touch'),beforeRefresh+1)
   await page.evaluate(()=>window.__rejectCurrentTouch=true);await page.keyboard.press('Shift');await access.waitFor()
   assert.equal(await count('lock'),1,'a current token failure outside transition must lock')
   await page.evaluate(()=>window.__commands.length=0)
   // Native lock before auth settles must also discard the credential fields.
   await hold('authenticate');await login();await ready();await osLock();await release()
   assert.equal(await page.locator('.people').count(),0,'late login must not expose family')
   assert.equal(await access.inputValue(),'');assert.equal(await count('lock'),0,'native lock must not echo through IPC')
   await page.locator('[data-test=public-medical-reference]').click()
   const reader=page.locator('[data-test=public-reader]'),refLink=page.locator('[data-test=public-medical-reference]')
   await reader.waitFor()
   await osLock();await reader.waitFor({state:'detached'})
   // Public browsing neither renews an account via trusted input nor reveals the chooser.
   await login();await chooser.waitFor();await refLink.click();await reader.waitFor()
   const menuTouches=await count('touch');await page.keyboard.press('Tab');await page.keyboard.press('Shift')
   assert.equal(await count('touch'),menuTouches);assert.equal(await chooser.count(),0)
   await page.keyboard.press('Escape');await chooser.waitFor()
   assert.equal(await refLink.evaluate(el=>el===document.activeElement),true)
   // An already-dispatched touch may settle after the reader closes. Its coalesced
   // successor was observed before the reader opened and must never be revalidated.
   await chooser.focus();await page.evaluate(()=>window.__holdOldTouch=true)
   await page.keyboard.press('Shift');await page.waitForFunction(()=>window.__hasOldTouch())
   await page.keyboard.press('Shift')
   const beforeReaderTouch=await count('touch')
   await refLink.click();await reader.waitFor();await page.keyboard.press('Escape');await chooser.waitFor()
   await page.evaluate(async()=>{window.__releaseOldTouch();await new Promise(r=>setTimeout(r,35))})
   assert.equal(await count('touch'),beforeReaderTouch,'a retired pre-reader publisher cannot send queued input after return')
   await chooser.focus();await page.evaluate(()=>window.__holdOldTouch=true)
   await page.keyboard.press('Shift');await page.waitForFunction(()=>window.__hasOldTouch())
   await refLink.click();await reader.waitFor();await page.keyboard.press('Escape');await chooser.waitFor()
   const beforeRetiredRejection=await count('lock')
   await page.evaluate(async()=>{window.__rejectCurrentTouch=true;window.__releaseOldTouch();await new Promise(r=>setTimeout(r,35))})
   assert.equal(await count('lock'),beforeRetiredRejection,'a retired touch rejection cannot lock the returned menu')
   await refLink.click();await reader.waitFor();await page.evaluate(()=>window.__mono+=900000)
   await page.keyboard.press('Tab');await access.waitFor();assert.equal(await reader.count(),0)
   await login();await chooser.waitFor();await hold('enter');await chooser.click();await ready();await osLock();await release()
   await access.waitFor();assert.equal(await desk.count(),0,'late enter must not open a member')
   // A superseded leave cannot deliver its old member menu into a newer account/login context.
   await login();await chooser.click();await desk.waitFor();await hold('leave');await desk.click();await ready();await osLock()
   await login();await chooser.click();await desk.waitFor();await release()
   assert.equal(await desk.count(),1);assert.equal(await page.locator('.people').count(),0)
   // No background or scripted activity should renew; real focused keyboard input may.
   const initialTouches=await count('touch')
   await page.evaluate(()=>{window.__offset+=3600000;window.dispatchEvent(new KeyboardEvent('keydown',{key:'Space',bubbles:true}));window.dispatchEvent(new WheelEvent('wheel'))})
   assert.equal(await count('touch'),initialTouches,'synthetic activity cannot renew')
   await page.evaluate(()=>Object.defineProperty(document,'hasFocus',{configurable:true,value:()=>false}));await page.keyboard.press('Shift')
   assert.equal(await count('touch'),initialTouches,'unfocused activity cannot renew');await page.evaluate(()=>delete document.hasFocus)
   await page.keyboard.press('Shift');assert.equal(await count('touch'),initialTouches+1,'trusted active keyboard counts once')
   await page.keyboard.press('Shift');assert.equal(await count('touch'),initialTouches+2,'last deliberate input within 30s is not lost')
   // Notification results obtained before lock cannot re-open the desk.
   await hold('pending_alerts');await page.evaluate(()=>window.dispatchEvent(new Event('hd-alert-open')));await ready();await osLock();await pw.waitFor();await release()
   assert.equal(await desk.count(),0);await page.evaluate(()=>window.dispatchEvent(new Event('hd-alert-open')))
   await page.waitForFunction(()=>document.activeElement===document.querySelector('[data-test=locked-password] input'))
   assert.equal(await count('acknowledge_alert'),0)
   await refLink.click();await reader.waitFor();assert.equal(await pw.count(),0)
   await reader.locator('[data-test=public-reference-back]').click();await pw.waitFor()
   assert.equal(await refLink.evaluate(el=>el===document.activeElement),true)
   // Real Shell delivery is a separate acceptance gate. A synthetic notification
   // activation from the public reader must still lead to the locked password,
   // without unlocking on its own or acknowledging / writing any record.
   await refLink.click();await reader.waitFor()
   const beforeAlertResume=await count('resume_locked')
   await page.evaluate(()=>window.dispatchEvent(new Event('hd-alert-open')))
   await pw.waitFor()
   await page.waitForFunction(()=>document.activeElement===document.querySelector('[data-test=locked-password] input'))
   assert.equal(await reader.count(),0);assert.equal(await desk.count(),0)
   assert.equal(await count('resume_locked'),beforeAlertResume)
   assert.equal(await count('acknowledge_alert'),0)
   // Even a second OS lock on the lock screen revokes an in-flight resume.
   await hold('resume_locked');await resume();await ready();await osLock();await release();await pw.waitFor()
   assert.equal(await desk.count(),0,'late resume cannot present health data');assert.equal(await pw.inputValue(),'')
   await resume();await desk.waitFor()
   await hold('pending_alerts');await page.evaluate(()=>window.dispatchEvent(new Event('hd-alert-open')));await ready();await osLock()
   await resume();await desk.waitFor();await release();assert.equal(await page.locator('#item-old-account-reminder').count(),0,'old pending data must not cross a lock/unlock boundary')
   // If the IPC lock fails, data stays hidden until an explicit retry succeeds.
   await page.evaluate(()=>{window.__failOnce=true;window.dispatchEvent(new Event('hd-session-lock'))})
   const retry=page.getByRole('button',{name:lang==='zh'?'重试锁定':'Retry lock'})
   await retry.waitFor();assert.equal(await desk.count(),0);assert.equal(await access.count(),0);assert.equal(await pw.count(),0)
   await retry.click();await pw.waitFor();await resume();await desk.waitFor()
   // At the exact idle deadline the click is consumed rather than switching profiles.
   const before=await count('leave')
   await page.evaluate(()=>window.__mono+=900000)
   await page.keyboard.press('Tab');await pw.waitFor();assert.equal(await count('leave'),before)
   console.log('PASS access boundaries: login/enter/leave/resume/notifications/idle/focus',lang,theme)
  }finally{await page.close()}
 }
 }finally{await browser.close();await new Promise(r=>server.close(r))}
})().catch(e=>{console.error(e);server.close();process.exitCode=1})
