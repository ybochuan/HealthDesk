import assert from 'node:assert/strict'
import harness from './p4-weather-workbench.browser.cjs'
const {server,native,s,mock,chromium}=harness
function historyMock(){
 const base=window.__TAURI_INTERNALS__.invoke,id='a'.repeat(32),now=Date.now(),day=new Date().toISOString().slice(0,10)
 window.requests=[]
 const provider='healthdesk-owned-fixture'
 const data={schemaVersion:1,providerId:provider,productId:'current',policyId:'fixture-current-v1',termsVersion:'fixture-unrestricted-v1',attributions:['HealthDesk synthetic fixture'],cityId:'101',cityDay:day,zone:'Asia/Shanghai',basis:'observation',sourceRevision:'fixture-1',applicableAtMs:now,sourceAtMs:now,sourceClockKind:'observationAt',validFromMs:now,validUntilMs:now+1000,fetchedAtMs:now,temperatureC:0,humidityPct:null}
 window.__TAURI_INTERNALS__.invoke=async(cmd,args)=>{
  if(cmd==='p4_weather_history_available')return {read:true,saveCandidate:false}
  if(cmd!=='p4_weather_history')return base(cmd,args)
  if(args.token!=='member-0')throw Error()
  const q=args.request
  window.requests.push(q)
  if(q==='Open')return id
  if(args.view!==id)throw Error()
  if(q==='Settings')return {enabled:false,revision:3}
  if(q==='Close')return true
  if(q.Page?.query.History){
   if(window.bad)return [[{Snapshot:{id}}],null]
   if(q.Page.query.History.cities.length)return [[],null]
   return [[{Snapshot:{id,day,at:now,provider,city:'101',basis:0,voided:false,revision:1}}],null]
  }
  if(q.Detail===id){
   if(window.hold)await new Promise(ok=>window.resume=ok)
   return [data,false,1,0]
  }
  if(q.Page?.query.Targets)return [[{Target:{kind:'Sleep',day,id,revision:2}}],null]
  if(q.Page?.query.Reverse)return [[],null]
  throw Error()
 }
}
await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve))
const origin='http://127.0.0.1:'+server.address().port
let browser
try{
 browser=await chromium.launch(process.env.HEALTHDESK_CHROMIUM_PATH?{headless:true,executablePath:process.env.HEALTHDESK_CHROMIUM_PATH}:{headless:true,channel:'msedge'})
 for(const [width,height] of [[1440,900],[1280,720],[853,480],[360,740]])for(const lang of ['zh','en'])for(const theme of ['light','dark']){
  const p=await browser.newPage({viewport:{width,height},reducedMotion:'reduce'})
  const errors=[]
  try{
   p.setDefaultTimeout(6000)
   p.on('pageerror',e=>errors.push(e.message))
   await p.route('**/*',r=>new URL(r.request().url()).origin===origin?r.continue():(errors.push('external'),r.abort()))
   await p.addInitScript({content:';('+mock.toString()+')('+JSON.stringify({lang,theme,candidate:false})+');('+native.toString()+')(true);('+historyMock.toString()+')()'})
   await p.goto(origin)
   await s(p,'username').locator('input').fill('Demo')
   await p.locator('.gate input[type=password]').first().fill('Synthetic-password')
   await p.locator('.gate button[type=submit]').click()
   await p.locator('.person').first().click()
   await s(p,'p4-weather-launch').press('Enter')
   await s(p,'w12-history').waitFor()
   await p.evaluate(()=>dispatchEvent(new Event('focus')))
   assert.deepEqual(await p.evaluate(()=>window.requests),[])
   await s(p,'w12-history').press('Enter')
   await s(p,'w12-row').waitFor()
   assert.equal(await s(p,'w12-receive').count(),0)
   const panel=s(p,'w12-panel')
   assert(await panel.evaluate(e=>e.scrollWidth<=e.clientWidth+1),'history overflow '+width)
   await s(p,'w12-row').press('Enter')
   const text=await s(p,'w12-fact').innerText()
   assert.match(text,/0 °C/);assert.match(text,/— %/)
   assert(await panel.evaluate(e=>e.scrollWidth<=e.clientWidth+1),'detail overflow '+width)
   await s(p,'w12-back').press('Enter')
   await panel.locator('input[inputmode=numeric]').fill('999')
   await s(p,'w12-search').click()
   await s(p,'w12-empty').waitFor()
   await p.evaluate(()=>window.bad=true)
   await s(p,'w12-search').click()
   await panel.locator('[role=alert]').waitFor()
   assert.equal(await p.evaluate(()=>window.requests.at(-1)),'Close')
   await s(p,'w12-timeline').press('Enter')
   await panel.locator('.records button').press('Enter')
   await s(p,'w12-empty').waitFor()
   await p.evaluate(()=>{window.bad=false;window.hold=true})
   await s(p,'w12-history').press('Enter')
   await s(p,'w12-row').press('Enter')
   await p.waitForFunction(()=>!!window.resume)
   await s(p,'w12-now').press('Enter')
   await p.evaluate(()=>window.resume())
   assert.equal(await panel.count(),0)
   assert.deepEqual(errors,[])
   console.log('PASS',width,height,lang,theme)
  }finally{await p.close()}
 }
}finally{await browser?.close();server.close()}
