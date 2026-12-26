// Actual Vue component in actual SettingsCenter, with isolated synthetic state.
// Navigation and all resources served from route interception, no real HTTP/IPC.
import {build} from 'vite'
import vue from '@vitejs/plugin-vue'
import {createRequire} from 'node:module'
import path from 'node:path'
import fs from 'node:fs/promises'
import assert from 'node:assert/strict'
import {fileURLToPath} from 'node:url'
const here=path.dirname(fileURLToPath(import.meta.url)),root=path.resolve(here,'..'),origin='http://127.0.0.1',id='virtual:weather-service-settings-fixture'
const {chromium}=createRequire(import.meta.url)(process.env.HEALTHDESK_PLAYWRIGHT||path.resolve('.p0/design-tools/playwright/package'))
const bundle=await build({root,configFile:false,plugins:[vue(),{name:'isolated-fixture',resolveId:s=>s===id?s:null,load:s=>s===id?`import '/tests/fixtures/weather-service-settings-preview.ts'`:null}],define:{__VUE_I18N_LEGACY_API__:false,__INTLIFY_PROD_DEVTOOLS__:false},logLevel:'error',build:{write:false,cssCodeSplit:false,rollupOptions:{input:id}}})
const entry=bundle.output.find(v=>v.isEntry),style=bundle.output.find(v=>v.fileName.endsWith('.css'))
assert(entry&&style)
const executablePath=process.env.HEALTHDESK_CHROMIUM_PATH
const browser=await chromium.launch(executablePath?{executablePath,headless:true,args:['--no-sandbox']}:{channel:'msedge',headless:true})
try{
 for(const [width,height,lang,theme,forced] of [[1280,820,'zh','light',false],[960,680,'en','dark',false],[360,640,'en','light',false],[390,740,'zh','dark',false],[800,640,'en','dark',true]]){
  const p=await browser.newPage({viewport:{width,height},reducedMotion:'reduce',forcedColors:forced?'active':'none'});p.setDefaultTimeout(8000)
  const errors=[],external=[];p.on('pageerror',e=>errors.push(e.message))
  await p.route('**/*',r=>{
   const url=r.request().url()
   if(url===origin+'/')return r.fulfill({contentType:'text/html',body:'<!doctype html><html lang="'+lang+'" class="'+(theme==='dark'?'dark':'')+'"><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><link rel="stylesheet" href="/style.css"><div id="root"></div><script type="module" src="/main.js"></script></html>'})
   if(url===origin+'/main.js')return r.fulfill({contentType:'text/javascript',body:entry.code})
   if(url===origin+'/style.css')return r.fulfill({contentType:'text/css',body:style.source})
   external.push(url);return r.abort()
  })
  await p.addInitScript(()=>{window.ipcCalls=[];window.__TAURI_INTERNALS__={invoke:(...args)=>{window.ipcCalls.push(args);throw Error('no native IPC') }}})
  const el=id=>p.locator('[data-test="'+id+'"]'),panel=el('weather-service-settings-preview'),status=el('wss-status'),provider=el('wss-provider'),city=el('wss-city')
  const events=async()=>JSON.parse(await el('fixture-events').textContent())
  const count=async()=> (await events()).length
  const scenario=async s=>{await el('fixture-scenario').selectOption(s);await p.waitForTimeout(20)}
  const statusIs=async s=>assert.equal(await status.getAttribute('data-state'),s)
  await p.goto(origin+'/');await panel.waitFor();await statusIs('available')
  assert.match(await panel.innerText(),lang==='zh'?/合成预览/:/Synthetic preview/)
  assert.equal(await provider.locator('option').count(),5);assert.equal(await city.locator('option').count(),3)
  assert.equal(await panel.locator('input:not([type=checkbox]),textarea,input[type=password]').count(),0)
  assert.equal(await el('wss-receipt').count(),1)
  assert.equal(await el('wss-receipt').getAttribute('data-freshness'),'sample-only')
  assert.equal(await count(),0)
  // Uncommitted selection cannot connect or show stale source facts.
  await provider.selectOption('qweather');await statusIs('unsaved')
  assert.equal(await el('wss-receipt').count(),0);assert(await el('wss-check').isDisabled());assert.equal(await count(),0)
  await el('wss-discard').click();await statusIs('available');assert.equal(await provider.inputValue(),'visual-crossing')
  await provider.selectOption('weatherapi');await el('wss-save').click();await statusIs('not-connected')
  assert.equal(await provider.inputValue(),'weatherapi');assert.equal(await el('wss-receipt').count(),0)
  assert.equal((await events()).at(-1).kind,'save-preferences')
  const save=(await events()).at(-1)
  assert.equal(save.preferences.provider,'weatherapi')
  assert.equal('key' in save.preferences,false);assert.equal('host' in save.preferences,false)
  await el('wss-check').click();await statusIs('not-connected');assert.equal((await events()).at(-1).kind,'check-service')
  assert.equal(await status.locator('[data-test=wss-notice]').count(),1,'simulated check feedback must be next to the action')
  assert.match(await el('wss-notice').innerText(),lang==='zh'?/未联网/:/No network/)
  // Each reason distinct; check shows only fixture status.
  for(const [s,state] of [['quota','quota-exhausted'],['paused','paused'],['disabled','disabled'],['offline','offline'],['license','awaiting-license'],['revoked','permission-revoked'],['no-city','no-city'],['expired','available'],['invalid','invalid']]){
   await scenario(s);await statusIs(state)
   if(s==='quota'){assert.equal(await el('wss-retry').count(),1);assert.match(await panel.innerText(),lang==='zh'?/全应用额度/:/Application-wide quota/)}
   if(s==='expired')assert.equal(await el('wss-receipt').getAttribute('data-freshness'),'expired')
   if(s==='license'||s==='revoked')assert.equal(await el('wss-receipt').count(),0)
   if(s==='invalid'){assert.equal(await panel.locator('button').count(),0);continue}
   const before=await count();await el('wss-check').click();assert.equal(await count(),before+1);await statusIs(state)
  }
  await scenario('ready')
  const before=await count();await el('wss-clear-cache').click();await el('wss-confirmation').waitFor()
  assert(await el('wss-confirm-cancel').evaluate(e=>document.activeElement===e))
  assert.equal(await count(),before)
  await p.keyboard.press('Escape');assert.equal(await el('wss-confirmation').count(),0)
  assert(await el('wss-clear-cache').evaluate(e=>document.activeElement===e));assert.equal(await count(),before)
  await p.keyboard.press('Enter');await el('wss-confirmation').waitFor()
  await el('wss-confirm-ok').click();assert.equal(await count(),before+1)
  assert.equal((await events()).at(-1).kind,'clear-public-cache')
  assert.equal(await el('wss-receipt').count(),0);assert(await el('wss-clear-cache').isDisabled())
  // Unknown legacy target never offers a delete action. Epoch closes confirm.
  await scenario('unknown-legacy');assert.equal(await el('wss-clear-legacy').count(),0)
  await scenario('ready');const legacyBefore=await count()
  await el('wss-clear-legacy').click();await el('wss-confirmation').waitFor()
  await el('fixture-epoch').click();assert.equal(await el('wss-confirmation').count(),0);assert.equal(await count(),legacyBefore)
  await el('wss-clear-legacy').click();await el('wss-confirm-ok').click()
  assert.equal((await events()).at(-1).kind,'clear-known-legacy-weather')
  assert.equal(await el('wss-clear-legacy').count(),0)
  // Restore sample for layout and image. Verify no hidden horizontal crop.
  await scenario('ready');await panel.scrollIntoViewIfNeeded()
  assert(await panel.evaluate(e=>e.scrollWidth<=e.clientWidth+1),'panel horizontal overflow')
  assert(await p.locator('[data-test=sc-content]').evaluate(e=>e.scrollWidth<=e.clientWidth+1),'settings horizontal overflow')
  assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),'document horizontal overflow')
  await provider.focus();await p.keyboard.press('Tab')
  assert(await p.evaluate(()=>{const e=document.activeElement;return e!==document.body&&getComputedStyle(e).outlineStyle!=='none'}),'keyboard focus indicator missing')
  assert.deepEqual(await p.evaluate(()=>window.ipcCalls),[])
  assert.deepEqual(errors,[]);assert.deepEqual(external,[])
  assert.equal(await el('fixture-blocked').textContent(),'0')
  const out=process.env.HEALTHDESK_WEATHER_SETTINGS_SCREENSHOTS
  if(out){
   await fs.mkdir(out,{recursive:true})
   await p.locator('[data-test=sc-content]').evaluate(e=>{e.scrollTop=0;if(document.activeElement instanceof HTMLElement)document.activeElement.blur()})
   await p.locator('[data-test=settings-center]').screenshot({path:path.join(out,'weather-settings-'+lang+'-'+theme+'-'+width+(forced?'-hc':'')+'.png')})
   if(width===1280){
    await scenario('quota')
    await status.scrollIntoViewIfNeeded()
    await p.locator('[data-test=settings-center]').screenshot({path:path.join(out,'weather-settings-zh-quota-1280.png')})
    await scenario('ready');await el('wss-clear-legacy').scrollIntoViewIfNeeded()
    await p.locator('[data-test=settings-center]').screenshot({path:path.join(out,'weather-settings-zh-migration-1280.png')})
   }
  }
  await p.close();console.log('PASS synthetic service settings, no IPC/network, scoped controls, keyboard and layout '+[width,height,lang,theme,forced?'forced-colors':'normal'].join(' '))
 }
}finally{await browser.close()}
