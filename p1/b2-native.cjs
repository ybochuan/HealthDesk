// Inject Windows notifications only into our own random-namespace debug child.
// Does not lock the workstation, suspend the OS or change the display settings.
const assert=require('node:assert/strict')
const {execFileSync}=require('node:child_process')
const path=require('node:path')
module.exports=async(p,account,pid)=>{
 const probe=action=>execFileSync('pwsh.exe',['-NoProfile','-File',path.join(__dirname,'b2-window.ps1'),'-TargetPid',String(pid),'-Action',action],{windowsHide:true,encoding:'utf8',timeout:15000}).trim()
 const dpi=Number(probe('dpi'))
 const size=await p.evaluate(()=>({width:innerWidth,height:innerHeight,dpr:devicePixelRatio}))
 console.log('Native window',dpi,JSON.stringify(size))
 assert(dpi>0&&Math.abs(dpi/96-size.dpr)<0.01)
 const by=k=>p.locator('[data-test="'+k+'"]')
 const click=k=>by(k).click()
 const pass='Synthetic-independent-2026!'
 const open=async()=>{
  if(await p.evaluate(()=>innerWidth<959)){await click('workspace-nav-toggle');await click('narrow-settings')}
  else await click('workspace-settings')
  await click('b2-open')
 }
 await open()
 await by('b2-secret').fill(pass)
 await by('b2-again').fill(pass)
 await click('b2-init')
 await by('b2-recovery-code').waitFor()
 await by('b2-candidate').evaluate(el=>{
  const input=el.querySelector('[data-test=b2-secret]')
  input.value=el.querySelector('code').textContent
  input.dispatchEvent(new Event('input',{bubbles:true}))
 })
 await click('b2-unlock')
 const marker='SyntheticNativeOnly'
 for(const [stop,start] of [['lock','unlock'],['sleep','wake']]){
  if(stop==='sleep'){
   probe('compact')
   await p.waitForFunction(()=>Math.abs(innerWidth-853)<=1&&Math.abs(innerHeight-480)<=1)
   console.log('Native compact window',await p.evaluate(()=>[innerWidth,innerHeight,devicePixelRatio]))
  }
  await click('b2-add')
  await by('b2-summary').fill(marker)
  await by('b2-proof').fill(pass)
  await click('b2-prepare')
  await by('b2-confirm').waitFor()
  assert(await by('b2-candidate').evaluate(el=>el.scrollWidth<=el.clientWidth+1))
  console.log('Sending',stop)
  probe(stop)
  const password=by('locked-password').locator('input')
  await password.waitFor({timeout:4000}).catch(async e=>{
   console.log('Window state',await by('b2-confirm').count(),await by('username').count(),await by('locked').count())
   throw e
  })
  assert.equal(await by('b2-candidate').count(),0)
  assert(!await p.evaluate(n=>document.body.innerHTML.includes(n),marker))
  probe(start)
  await password.waitFor()
  assert.equal(await by('b2-candidate').count(),0)
  await password.fill(account)
  await click('resume-locked')
  await open()
  await by('b2-secret').waitFor()
  assert.equal(await by('b2-confirm').count(),0)
  assert.equal(await by('b2-row').count(),0)
  await by('b2-secret').fill(pass)
  await click('b2-unlock')
  await by('b2-add').waitFor()
  assert.equal(await by('b2-row').count(),0)
  console.log('PASS isolated Windows message pair',stop,start)
 }
 await click('b2-revoke')
 await by('b2-secret').waitFor()
}
