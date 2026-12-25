// Browser uses the actual location/settings Vue components with synthetic native IPC.
// No provider requests, no OS permission, no coordinates and no actual device-location access.
import {build} from 'vite'
import vue from '@vitejs/plugin-vue'
import {createRequire} from 'node:module'
import path from 'node:path'
import assert from 'node:assert/strict'
const {chromium}=createRequire(import.meta.url)(process.env.HEALTHDESK_PLAYWRIGHT||path.resolve('.p0/design-tools/playwright/package'))
const root=path.resolve('p1/web'),id='virtual:location-settings',origin='http://127.0.0.1'
const bundle=await build({root,configFile:false,plugins:[vue(),{name:'fixture',resolveId:s=>s===id?s:null,load:s=>s===id?`
import {createApp,h,ref} from 'vue';import {createI18n} from 'vue-i18n';import {messages} from '/src/messages';import Device from '/src/P4DevicePanel.vue';import '/src/base.css';import '/src/app.css';import '/src/v2.css';
const gen=ref(1),mounted=ref(true);window.lock=()=>{gen.value++;mounted.value=false};window.remount=()=>{mounted.value=true}
createApp({render:()=>!mounted.value?h('p','Locked'):h(Device,{mode:'weather',token:'fixture',readGeneration:()=>gen.value})}).use(createI18n({legacy:false,messages,locale:document.documentElement.lang})).mount('#root');
`:null}],logLevel:'error',build:{write:false,rollupOptions:{input:id}}})
const entry=bundle.output.find(v=>v.isEntry),style=bundle.output.find(v=>v.fileName.endsWith('.css'))
const browser=await chromium.launch(process.env.HEALTHDESK_CHROMIUM_PATH?{executablePath:process.env.HEALTHDESK_CHROMIUM_PATH,args:['--no-sandbox']}:{channel:'msedge'})
try{
 for(const [width,height,locale,theme] of [[1440,900,'zh','light'],[853,480,'en','dark'],[360,640,'en','light'],[1280,720,'zh','light'],[1280,720,'zh','dark'],[1280,720,'en','light'],[1280,720,'en','dark']]){
  const p=await browser.newPage({viewport:{width,height},reducedMotion:width===1280?'reduce':'no-preference'});p.setDefaultTimeout(20000)
  const errors=[],external=[];p.on('pageerror',e=>errors.push(e.message))
  await p.route('**/*',r=>{
   const url=r.request().url()
   if(url===origin+'/')return r.fulfill({contentType:'text/html',body:'<!doctype html><html lang="'+locale+'" class="'+theme+'"><meta charset="utf-8"><link rel="stylesheet" href="/style.css"><div id="root"></div><script type="module" src="/main.js"></script></html>'})
   if(url===origin+'/main.js')return r.fulfill({contentType:'text/javascript',body:entry.code})
   if(url===origin+'/style.css')return r.fulfill({contentType:'text/css',body:style.source})
   external.push(url);return r.abort()
  })
  await p.clock.install({time:Date.parse('2026-12-25T11:33:00+08:00')});await p.addInitScript(()=>{
   const dev=window.dev={revision:7,city:'shenzhen',favorites:['beijing'],weatherEnabled:true,networkPaused:false,autoLocate:false,notifyAlerts:false,refresh:'manual',weatherRuntimeAvailable:false,locationRuntimeAvailable:true,alertRuntimeAvailable:false}
   const ticket='4'.repeat(32);window.cap=true;window.calls=[];window.status='proposed'
   window.__TAURI_INTERNALS__={invoke:async(cmd,args)=>{
    window.calls.push([cmd,args])
    if(cmd==='p4_weather_providers_available')return false
    if(cmd==='p4_location_available')return window.cap
    if(cmd==='p4_device_settings'){
     if(args.change){const {expectedRevision,...values}=args.change;if(expectedRevision!==dev.revision)throw {code:'record.revisionConflict'};Object.assign(dev,values);dev.revision++}
     return structuredClone(dev)
    }
    if(cmd==='prepare_p4_location'){
     if(args.expectedRevision!==dev.revision||!dev.autoLocate||dev.networkPaused)throw {code:'ai.permissionDenied'}
     const value={ticket,revision:dev.revision}
     if(window.holdPrepare){window.holdPrepare=false;await new Promise(r=>window.releasePrepare=r)}
     return value
    }
    if(cmd==='start_p4_location'){
     const result={status:window.status,city:window.status==='proposed'?'beijing':null,revision:dev.revision}
     if(window.inject)result.latitude=39.91
     if(window.hold)await new Promise(r=>window.release=r)
     return result
    }
    if(cmd==='cancel_p4_location')return
    throw Error(cmd)
   }}
  })
  const el=id=>p.locator('[data-test="'+id+'"]'),loc=()=>p.evaluate(()=>window.calls.filter(([cmd])=>cmd.endsWith('_p4_location')))
  const writes=()=>p.evaluate(()=>window.calls.filter(([cmd,args])=>cmd==='p4_device_settings'&&args.change))
  await p.goto(origin)
  const presentation=await p.evaluate(()=>({lang:document.documentElement.lang,theme:getComputedStyle(document.documentElement).colorScheme,width:innerWidth,height:innerHeight,reduced:matchMedia('(prefers-reduced-motion: reduce)').matches}))
  assert.deepEqual(presentation,{lang:locale,theme,width,height,reduced:width===1280})
  await el('location-panel').waitFor();assert.equal(await el('location-prepare').count(),0)
  assert.deepEqual(await loc(),[]);await el('p4-locate-preference').check();assert.equal(await el('location-prepare').count(),0)
  await el('p4-save-device').click();await el('location-prepare').waitFor();const initial=(await writes()).length
  await el('location-prepare').click();await el('location-review').waitFor()
  assert.match(await el('location-review').innerText(),/Windows/);assert.match(await el('location-review').innerText(),/精确位置|precise/)
  await el('location-cancel').click();assert.equal((await loc()).at(-1)[0],'cancel_p4_location')
  await p.evaluate(()=>window.holdPrepare=true)
  await el('location-prepare').click();await p.waitForFunction(()=>!!window.releasePrepare);await el('location-cancel').click()
  assert.equal(await el('location-prepare').count(),0,'canceled prepare must settle before a new request')
  await p.evaluate(()=>{window.releasePrepare();window.releasePrepare=null});await el('location-prepare').waitFor()
  assert.equal((await loc()).at(-1)[0],'cancel_p4_location','late preview is retired')
  assert.equal((await loc()).filter(([cmd])=>cmd==='start_p4_location').length,0,'local prepare never requests OS')
  for(const status of ['permissionDenied','unavailable','unsupportedVicinity','timeout']){
   await p.evaluate(status=>window.status=status,status);await el('location-prepare').press('Enter');await el('location-confirm').press('Enter');await el('location-result').waitFor()
   assert.equal(await el('location-result').getAttribute('data-status'),status)
   assert.equal(await el('location-accept').count(),0);await el('location-manual').press('Enter')
  }
  await p.evaluate(()=>{window.status='proposed';window.inject=true})
  await el('location-prepare').click();await el('location-confirm').click();await el('location-panel').getByRole('alert').waitFor();assert.equal(await el('location-accept').count(),0)
  assert.equal(await p.getByText('39.91',{exact:true}).count(),0)
  await p.evaluate(()=>window.inject=false);await el('location-prepare').click();await p.clock.fastForward(16000);assert.equal(await el('location-confirm').count(),0)
  await el('location-prepare').click();await el('location-confirm').click();await el('location-accept').waitFor()
  assert.equal(await el('p4-city').inputValue(),'shenzhen')
  await el('location-accept').click()
  assert.equal(await el('p4-city').inputValue(),'beijing');await el('location-draft').waitFor()
  assert.equal((await writes()).length,initial)
  assert.equal(await p.evaluate(()=>window.dev.city),'shenzhen')
  await el('p4-save-device').click();await el('location-prepare').waitFor()
  assert.equal(await p.evaluate(()=>window.dev.city),'beijing')
  assert.equal(await p.evaluate(()=>window.calls.some(([cmd])=>cmd.includes('weather_live')||cmd.includes('air_live'))),false)
  await p.evaluate(()=>window.hold=true);await el('location-prepare').click();await el('location-confirm').click();await p.waitForFunction(()=>!!window.release)
  await el('location-cancel').click()
  assert.equal(await el('location-prepare').count(),0,'canceled OS request must settle before new prepare')
  await p.evaluate(()=>{window.release();window.release=null;window.hold=false});await el('location-prepare').waitFor()
  assert.equal(await el('location-result').count(),0)
  await el('location-prepare').click();await p.evaluate(()=>window.hold=true);await el('location-confirm').click();await p.waitForFunction(()=>!!window.release)
  await el('p4-locate-preference').uncheck();assert.equal((await loc()).at(-1)[0],'cancel_p4_location')
  await p.evaluate(()=>{window.release();window.release=null;window.hold=false});assert.equal(await el('location-result').count(),0)
  await el('p4-locate-preference').check();await el('location-prepare').waitFor()
  await p.evaluate(()=>window.hold=true);await el('location-prepare').click();await el('location-confirm').click();await p.waitForFunction(()=>!!window.release)
  await p.evaluate(()=>window.lock());await el('location-panel').waitFor({state:'detached'});await p.evaluate(()=>window.release())
  assert.equal((await loc()).at(-1)[0],'cancel_p4_location');assert.equal(await el('location-result').count(),0)
  await p.evaluate(()=>{window.dev.locationRuntimeAvailable=false;window.cap=false;window.remount()});await el('p4-city').waitFor();assert.equal(await el('location-panel').count(),0)
  assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth))
  assert.deepEqual(errors,[]);assert.deepEqual(external,[]);await p.close()
  console.log('PASS location candidate permission, explicit confirmation, draft only, stale/cancel',locale,theme,width,height)
 }
}finally{await browser.close()}
