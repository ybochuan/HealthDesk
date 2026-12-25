// Build an isolated test entry in memory. No test reader or fixture in the app entry.
import {build} from 'vite'
import {execFileSync} from 'node:child_process'
import vue from '@vitejs/plugin-vue'
import {createRequire} from 'node:module'
import path from 'node:path'
import assert from 'node:assert/strict'
const {chromium}=createRequire(import.meta.url)(process.env.HEALTHDESK_PLAYWRIGHT||path.resolve('.p0/design-tools/playwright/package'))
// In the local Rust build environment, --native consumes a fresh projection
// from the real decoder, with no fixture files or test commands in the app.
function nativePackets(){
 const output=execFileSync('cargo',['test','--locked','--offline','--manifest-path','p1/core/Cargo.toml',
  '--features','p4-settings-candidate','--lib','preview_tests::synthetic_card_packet','--','--nocapture'],
  {encoding:'utf8',env:{...process.env,HEALTHDESK_FORECAST_FIXTURE:'1'}})
 const line=output.split(/\r?\n/).find(row=>row.startsWith('HD_FORECAST='))
 assert.ok(line,'missing Rust forecast packet')
 return JSON.parse(line.slice('HD_FORECAST='.length))
}
const packets=process.argv.includes('--native')?nativePackets():null
const bundle=await build({root:path.resolve('p1/web'),configFile:false,plugins:[vue()],logLevel:'error',
 build:{write:false,rollupOptions:{input:path.resolve('p1/web/tests/forecast-entry.mjs')}}})
const entry=bundle.output.find(v=>v.isEntry)
const css=bundle.output.find(v=>v.fileName.endsWith('.css'))
const browser=await chromium.launch(process.env.HEALTHDESK_CHROMIUM_PATH?{executablePath:process.env.HEALTHDESK_CHROMIUM_PATH}:{channel:'msedge'})
try{
 for(const [width,height,locale,theme] of [[1440,900,'zh','light'],[853,480,'en','dark'],[360,640,'en','light'],[853,480,'zh','dark']]){
  const p=await browser.newPage({viewport:{width,height},reducedMotion:'reduce'})
  p.setDefaultTimeout(5000)
  const errors=[]
  p.on('pageerror',e=>errors.push(e.message))
  const origin='http://127.0.0.1'
  await p.route('**/*',r=>{
   const url=r.request().url()
   if(url===origin+'/')return r.fulfill({contentType:'text/html',body:'<!doctype html><html lang="'+locale+'" class="'+theme+'"><meta charset="utf-8"><link rel="stylesheet" href="/style.css"><div id="root"></div><script type="module" src="/main.js"></script></html>'})
   if(url===origin+'/main.js')return r.fulfill({contentType:'text/javascript',body:entry.code})
   if(url===origin+'/style.css')return r.fulfill({contentType:'text/css',body:css.source})
   errors.push(url);return r.abort()
  })
  const el=id=>p.locator('[data-test="'+id+'"]')
  await p.clock.install({time:new Date('2026-12-24T23:45:00+08:00')})
  await p.goto(origin)
  const card=el('forecast'),reload=el('p4-wb-reread')
  await el('fc-current').waitFor()
  // Record illegal native timer delays without allowing the browser to spin on overflow.
  await p.evaluate(()=>{
   const schedule=window.setTimeout.bind(window)
   window.overflowDelays=[]
   window.setTimeout=(fn,delay,...args)=>{
    if(delay>0x7fffffff)window.overflowDelays.push(delay)
    return schedule(fn,Math.min(delay,0x7fffffff),...args)
   }
  })
  assert.match(await card.innerText(),/合成预览|Synthetic preview/)
  assert.match(await card.innerText(),/23 °C/)
  assert.match(await card.innerText(),/0 m\/s/)
  assert.equal(await card.locator('li').count(),24)
  assert.match(await card.locator('li').nth(1).innerText(),/—/)
  assert.equal(await card.locator('tbody tr').count(),7)
  assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth))
  const hours=card.locator('ol')
  await hours.focus();await hours.press('End')
  await p.waitForFunction(()=>document.querySelector('.hours').scrollLeft>0)
  await hours.press('Home')
  await p.waitForFunction(()=>document.querySelector('.hours').scrollLeft===0)
  await hours.press('ArrowRight')
  await p.waitForFunction(()=>document.querySelector('.hours').scrollLeft>0)
  await hours.press('ArrowLeft')
  await p.waitForFunction(()=>document.querySelector('.hours').scrollLeft===0)
  const days=card.locator('.day-choice')
  await days.first().press('Enter')
  assert.equal(await card.locator('li').count(),1)
  assert(await card.locator('.hour-window').evaluate(e=>document.activeElement===e))
  assert.equal(await days.first().getAttribute('aria-pressed'),'true')
  await hours.press('ArrowRight')
  assert.match(await hours.innerText(),/23:00/)
  await days.nth(1).click()
  assert.equal(await card.locator('li').count(),23)
  assert.match(await card.locator('li').first().innerText(),/00:00/)
  assert.match(await card.locator('li').first().innerText(),/—/)
  await days.last().click()
  assert.equal(await card.locator('li').count(),0)
  assert.match(await el('fc-hourly').innerText(),/范围内|outside/)
  assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth))
  await el('fc-all').click()
  assert.equal(await card.locator('li').count(),24)
  assert.equal(await el('fc-alerts').locator('[data-state=active]').count(),1)
  await p.clock.fastForward(16*60000)
  assert.match(await el('fc-alerts').innerText(),/数据已过期|data expired/)
  assert.equal(await el('fc-alerts').locator('[data-state=active]').count(),0)
  assert.equal(await card.locator('.expired').count(),1)
  assert.equal(await el('fc-daily').locator('.expired').count(),1)
  await p.clock.fastForward(45*60000)
  assert.equal(await card.locator('.expired').count(),3)
  assert.deepEqual(await p.evaluate(()=>window.overflowDelays),[],
   'a long-lived bulletin must never overflow a signed 32-bit browser timeout')
  // A stale feed stays unknown while its bulletin is live; after the actual end it is history.
  assert.equal(await el('fc-alerts').locator('[data-state=unknown]').count(),1)
  await p.clock.fastForward(24*86400000)
  assert.equal(await el('fc-alerts').locator('[data-state=unknown]').count(),1)
  await p.clock.fastForward(17*86400000)
  assert.equal(await el('fc-alerts').locator('[data-state=ended]').count(),1)
  await p.evaluate(()=>window.hold=true)
  await reload.click();await p.waitForFunction(()=>!!window.release)
  await p.evaluate(()=>window.hold=false)
  await el('wb-quick-beijing').click()
  assert.match(await card.innerText(),/深圳|Shenzhen/)
  await el('wb-save').click()
  await card.filter({hasText:/北京|Beijing/}).waitFor()
  await el('fc-current').waitFor()
  await p.evaluate(()=>{window.release();window.release=null})
  assert.match(await card.innerText(),/-4 °C/)
  await p.evaluate(()=>window.mismatch=true);await reload.click()
  await card.getByRole('status').filter({hasText:/不可用|unavailable/}).waitFor()
  assert.equal(await card.locator('li').count(),0)
  await p.evaluate(()=>window.device.networkPaused=true);await reload.click()
  assert.equal(await card.count(),0)
  if(packets){
   const [full,partial]=packets
   await p.evaluate(packet=>{
    window.mismatch=false
    Object.assign(window.device,{city:'shenzhen',revision:1,networkPaused:false})
    window.nativePacket=packet
   },full)
   await reload.click()
   await el('fc-current').waitFor()
   assert.match(await el('fc-current').innerText(),/0 %/)
   assert.match(await el('fc-current').innerText(),/0\.5 m\/s/)
   assert.match(await el('fc-current').innerText(),/00:05/)
   assert.match(await el('fc-current').innerText(),/00:00/)
   assert.match(await card.locator('li').first().innerText(),/0\.125 mm/)
   assert.match(await card.locator('li').first().innerText(),/局部多云|Partly cloudy/)
   assert.equal(await card.locator('tbody tr').count(),7)
   await p.evaluate(packet=>window.nativePacket=packet,partial)
   await reload.click()
   await el('fc-hourly').getByRole('status').filter({hasText:/暂不可用|unavailable/}).waitFor()
   assert.equal(await card.locator('li').count(),0)
   assert.equal(await card.locator('tbody tr').count(),7)
   assert.match(await el('fc-current').innerText(),/0 %/)
   await p.evaluate(()=>{window.device.revision++})
   await reload.click()
   await card.getByRole('status').filter({hasText:/不可用|unavailable/}).waitFor()
   assert.equal(await card.locator('tbody tr').count(),0)
   console.log('PASS Rust decoder to Vue, independent failure, stale revision',width,locale)
  }
  await p.evaluate(()=>{window.nativePacket=null;window.mismatch=false;window.device.networkPaused=false;window.hold=true})
  await reload.click();await p.waitForFunction(()=>!!window.release)
  await p.evaluate(()=>{window.lock();window.release()})
  await card.waitFor({state:'detached'})
  assert.equal(await el('p4-wb-city').count(),0)
  await p.reload()
  await el('fc-current').waitFor()
  await p.evaluate(()=>window.showSummary())
  const summary=el('forecast-summary')
  await summary.filter({hasText:/23 °C/}).waitFor()
  assert.match(await summary.innerText(),/合成预览|Synthetic preview/)
  assert.equal(await card.count(),0)
  await p.clock.fastForward(31*60000)
  await summary.filter({hasText:/已过期|Expired/}).waitFor()
  assert.doesNotMatch(await summary.innerText(),/°C/)
  await p.evaluate(()=>window.lock())
  await summary.locator('.brief').waitFor({state:'detached'})
  assert.doesNotMatch(await summary.innerText(),/深圳|Shenzhen|23 °C/)
  assert.deepEqual(errors,[])
  console.log('PASS isolated forecast',width,height,locale,theme)
  await p.close()
 }
}finally{await browser.close()}
