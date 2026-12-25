// Real isolated Vue rendering; all Tauri commands simulated, all external web requests blocked.
import {build} from 'vite'
import vue from '@vitejs/plugin-vue'
import {createRequire} from 'node:module'
import path from 'node:path'
import assert from 'node:assert/strict'
const {chromium}=createRequire(import.meta.url)(process.env.HEALTHDESK_PLAYWRIGHT||path.resolve('.p0/design-tools/playwright/package'))
const root=path.resolve('p1/web'),id='virtual:air-review',origin='http://127.0.0.1'
const bundle=await build({root,configFile:false,plugins:[vue(),{name:'fixture',resolveId:s=>s===id?s:null,load:s=>s===id?`
import {createApp,h,ref} from 'vue';import {createI18n} from 'vue-i18n';import {messages} from '/src/messages';import Workbench from '/src/P4WeatherWorkbench.vue';import '/src/base.css';import '/src/app.css';import '/src/v2.css';const generation=ref(1);window.lock=()=>generation.value++;
createApp({render:()=>h(Workbench,{visible:true,token:'fixture',readGeneration:()=>generation.value})}).use(createI18n({legacy:false,messages,locale:document.documentElement.lang})).mount('#root');
`:null}],logLevel:'error',build:{write:false,rollupOptions:{input:id}}})
const entry=bundle.output.find(v=>v.isEntry),style=bundle.output.find(v=>v.fileName.endsWith('.css'))
const browser=await chromium.launch(process.env.HEALTHDESK_CHROMIUM_PATH?{executablePath:process.env.HEALTHDESK_CHROMIUM_PATH,args:['--no-sandbox']}:{channel:'msedge'})
try{
 for(const [width,height,locale,theme] of [[1440,900,'zh','light'],[853,480,'en','dark'],[360,640,'en','light']]){
  const p=await browser.newPage({viewport:{width,height}});p.setDefaultTimeout(8000)
  const errors=[],external=[];p.on('pageerror',e=>errors.push(e.message))
  await p.route('**/*',r=>{
   const url=r.request().url()
   if(url===origin+'/')return r.fulfill({contentType:'text/html',body:'<!doctype html><html lang="'+locale+'" class="'+theme+'"><meta charset="utf-8"><link rel="stylesheet" href="/style.css"><div id="root"></div><script type="module" src="/main.js"></script></html>'})
   if(url===origin+'/main.js')return r.fulfill({contentType:'text/javascript',body:entry.code})
   if(url===origin+'/style.css')return r.fulfill({contentType:'text/css',body:style.source})
   external.push(url);return r.abort()
  })
  const timestamp=Date.parse('2026-12-25T11:33:00+08:00')
  await p.clock.install({time:timestamp});await p.addInitScript(()=>{
   const device=window.dev={revision:7,city:'shenzhen',favorites:['beijing'],weatherEnabled:true,networkPaused:false,autoLocate:false,notifyAlerts:false,refresh:'m30',weatherRuntimeAvailable:false,airRuntimeAvailable:true,locationRuntimeAvailable:false,alertRuntimeAvailable:false}
   window.calls=[];window.cap=true
   const ticket='4'.repeat(32),recipient='https://air-quality-api.open-meteo.com'
   const credit={attribution:'CAMS global atmospheric composition forecasts (Copernicus Atmosphere Monitoring Service), via Open-Meteo; city locations: GeoNames (rounded).',sourceDocs:'https://open-meteo.com/en/docs/air-quality-api',termsUrl:'https://open-meteo.com/en/terms'}
   const convention={basis:'model_estimate',scale:'US-AQI',pollenCoverage:'unsupported_region'}
   window.__TAURI_INTERNALS__={invoke:async(cmd,args)=>{
    window.calls.push([cmd,args])
    if(cmd==='p4_weather_providers_available')return false
    if(cmd==='p4_device_settings'){
     if(args.change){const {expectedRevision,...values}=args.change;Object.assign(device,values);device.revision=expectedRevision+1}
     return structuredClone(device)
    }
    if(cmd==='p4_air_live_available')return window.cap
    if(cmd==='prepare_p4_air_live'){
     const [latitude,longitude]=device.city==='beijing'?[39.91,116.4]:[22.55,114.07]
     const paths=['/v1/air-quality?latitude='+latitude.toFixed(2)+'&longitude='+longitude.toFixed(2)+'&domains=cams_global&current=us_aqi,pm2_5,pm10,grass_pollen&timezone=Asia%2FShanghai&timeformat=unixtime']
     return {ticket,city:device.city,revision:device.revision,recipient:window.wrong?'https://api.open-meteo.com':recipient,latitude,longitude,requests:1,paths,...credit,...convention}
    }
    if(cmd==='start_p4_air_live'){
     const receivedAt=Math.floor(Date.now()/1000),validAt=Math.floor(receivedAt/3600)*3600
     const value={source:'open-meteo-air',issuedAt:null,city:device.city,revision:device.revision,receivedAt,expiresAt:validAt+3600,air:{validAt,...convention,usAqi:0,pm25UgM3:null,pm10UgM3:0.75,grassPollenGrainsM3:window.fakePollen?0:null},...credit}
     if(window.hold)await new Promise(r=>window.release=r)
     return value
    }
    if(cmd==='cancel_p4_air_live')return
    throw Error(cmd)
   }}
  })
  const el=id=>p.locator('[data-test="'+id+'"]'),calls=()=>p.evaluate(()=>window.calls.filter(([k])=>k.endsWith('_p4_air_live')))
  await p.goto(origin);await el('air-prepare').waitFor();assert.deepEqual(await calls(),[]);assert.equal(await el('live-prepare').count(),0)
  // Declared capability still needs independent native confirmation.
  await p.evaluate(()=>window.cap='true');await el('p4-wb-reread').click();await el('p4-weather-workbench').getByRole('alert').waitFor();assert.equal(await el('air-prepare').count(),0)
  await p.evaluate(()=>window.cap=true);await el('p4-wb-reread').click();await el('air-prepare').waitFor()
  await el('air-prepare').press('Enter');await el('air-review').waitFor()
  assert.match(await el('air-review').innerText(),/IP/);assert.match(await el('air-review').innerText(),/air-quality-api.open-meteo.com/)
  assert.match(await el('air-review').innerText(),/22.55, 114.07/)
  await el('air-cancel').click();assert.equal((await calls()).at(-1)[0],'cancel_p4_air_live')
  await p.evaluate(()=>window.wrong=true);await el('air-prepare').click();await el('air-live').getByRole('alert').waitFor();assert.equal(await el('air-confirm').count(),0)
  await p.evaluate(()=>window.wrong=false);await el('air-prepare').click();await el('air-confirm').press('Enter');await el('air-result').waitFor()
  assert.deepEqual((await calls()).find(([k])=>k==='start_p4_air_live')[1],{token:'fixture',ticket:'4'.repeat(32),confirmed:true})
  assert.equal(await el('air-aqi').innerText(),'0');assert.match(await el('air-pm25').innerText(),/—/);assert.equal(await el('air-pm10').innerText(),'0.75 μg/m³')
  assert.match(await el('air-result').innerText(),/CAMS Global/);assert.match(await el('air-result').innerText(),/非中国空气质量标准|not the China AQI standard/)
  assert.match(await el('air-pollen').innerText(),/不支持|unsupported/)
  assert.equal(await el('air-credit').locator('a').count(),5)
  await p.clock.fastForward(28*60000);await el('air-result').getByRole('status').waitFor();assert.equal(await el('air-aqi').count(),0);assert.equal((await calls()).filter(([k])=>k==='start_p4_air_live').length,1)
  await p.evaluate(()=>window.fakePollen=true);await el('air-prepare').click();await el('air-confirm').click();await el('air-live').getByRole('alert').waitFor();assert.equal(await el('air-result').count(),0)
  await p.evaluate(()=>window.fakePollen=false);await el('air-prepare').click();await p.clock.fastForward(121000);assert.equal(await el('air-confirm').count(),0)
  await el('air-prepare').click();await el('air-confirm').click();await el('air-result').waitFor();await el('wb-quick-beijing').click();assert.equal(await el('air-result').count(),0);await el('wb-save').click();await el('air-prepare').waitFor()
  await p.evaluate(()=>window.hold=true);await el('air-prepare').click();await el('air-confirm').click();await p.waitForFunction(()=>!!window.release)
  await p.evaluate(()=>window.lock());await el('air-live').waitFor({state:'detached'});await p.evaluate(()=>window.release())
  assert.equal(await el('air-result').count(),0);assert.equal((await calls()).at(-1)[0],'cancel_p4_air_live')
  assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth))
  assert.deepEqual(errors,[]);assert.deepEqual(external,[]);await p.close()
  console.log('PASS air-only candidate manual consent, source, expiry, unsupported pollen, late response',locale,theme,width,height)
 }
}finally{await browser.close()}
