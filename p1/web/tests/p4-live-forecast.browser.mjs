// Isolated real Vue user flow and synthetic Tauri commands; no provider requests/data.
import {build} from 'vite'
import vue from '@vitejs/plugin-vue'
import {createRequire} from 'node:module'
import path from 'node:path'
import assert from 'node:assert/strict'
import {sample} from './forecast-fixture.mjs'
const {chromium}=createRequire(import.meta.url)(process.env.HEALTHDESK_PLAYWRIGHT||path.resolve('.p0/design-tools/playwright/package'))
const root=path.resolve('p1/web'),id='virtual:weather-review',origin='http://127.0.0.1'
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
  const timestamp=Date.parse('2026-12-25T11:33:00+08:00'),live={...sample('shenzhen',7,timestamp),source:'open-meteo',daily:null}
  await p.clock.install({time:timestamp});await p.addInitScript(({live})=>{
   const dev=window.dev={revision:7,city:'shenzhen',favorites:['beijing'],weatherEnabled:true,networkPaused:false,autoLocate:false,notifyAlerts:false,refresh:'m30',weatherRuntimeAvailable:true,locationRuntimeAvailable:false,alertRuntimeAvailable:false}
   window.calls=[];window.cap=true;window.bad=false
   const ticket='3'.repeat(32),origin='https://api.open-meteo.com'
   const base='/v1/forecast?latitude=22.55&longitude=114.07&timezone=Asia%2FShanghai&timeformat=unixtime&'
   const paths=['current=temperature_2m,relative_humidity_2m,wind_speed_10m,weather_code&temperature_unit=celsius&wind_speed_unit=ms',
    'hourly=temperature_2m,precipitation,weather_code&forecast_hours=24&temperature_unit=celsius&precipitation_unit=mm',
    'daily=temperature_2m_min,temperature_2m_max,precipitation_sum&forecast_days=7&temperature_unit=celsius&precipitation_unit=mm'].map(s=>base+s)
   window.__TAURI_INTERNALS__={invoke:async(cmd,args)=>{
    window.calls.push([cmd,args]);if(cmd==='p4_weather_providers_available')return false;if(cmd==='p4_device_settings')return structuredClone(dev)
    if(cmd==='p4_weather_live_available')return window.cap
    if(cmd==='prepare_p4_weather_live')return {ticket,city:dev.city,revision:dev.revision,recipient:origin,latitude:22.55,longitude:114.07,requests:3,paths:window.bad?paths.toReversed():paths}
    if(cmd==='start_p4_weather_live'){
     if(window.hold)await new Promise(r=>window.release=r)
     return structuredClone(live)
    }
    if(cmd==='cancel_p4_weather_live')return
    throw Error(cmd)
   }}
  },{live})
  const el=id=>p.locator('[data-test="'+id+'"]'),calls=()=>p.evaluate(()=>window.calls.filter(([k])=>k.endsWith('_p4_weather_live')))
  await p.goto(origin);await el('live-prepare').waitFor();assert.deepEqual(await calls(),[])
  await el('live-prepare').press('Enter');await el('live-review').waitFor()
  assert.match(await el('live-review').innerText(),/IP/);assert.match(await el('live-review').innerText(),/22.55, 114.07/)
  assert.match(await el('live-review').innerText(),/api.open-meteo.com/);assert.equal((await calls()).length,1)
  await el('live-cancel').click();assert.equal((await calls()).at(-1)[0],'cancel_p4_weather_live')
  await p.evaluate(()=>window.bad=true);await el('live-prepare').click();await el('live-weather').getByRole('alert').waitFor();assert.equal(await el('live-confirm').count(),0)
  await p.evaluate(()=>window.bad=false);await el('live-prepare').click();await el('live-confirm').press('Enter');await el('fc-hourly').waitFor()
  assert.deepEqual((await calls()).find(([k])=>k==='start_p4_weather_live')[1],{token:'fixture',ticket:'3'.repeat(32),confirmed:true})
  for(const key of ['current','hourly','daily']){
   const credit=el('live-credit-'+key);assert.equal(await credit.locator('a').count(),3)
   assert.deepEqual(await credit.locator('a').evaluateAll(es=>es.map(e=>e.href)),['https://open-meteo.com/','https://creativecommons.org/licenses/by/4.0/','https://www.geonames.org/1795565'])
  }
  assert.match(await el('fc-current').innerText(),/23 °C/);assert.match(await el('fc-daily').innerText(),/不可用|unavailable/i)
  assert.match(await el('live-no-alerts').innerText(),/无法确认|unknown/i);assert.equal(await el('fc-alerts').count(),0)
  assert.doesNotMatch(await el('forecast').innerText(),/合成|synthetic/i)
  await p.clock.fastForward(31*60000)
  assert.equal(await el('fc-current').locator('.expired').count(),1);assert.equal(await el('fc-hourly').locator('.expired').count(),0)
  assert.equal((await calls()).filter(([k])=>k==='start_p4_weather_live').length,1)
  await el('wb-edit').click();assert.equal(await el('forecast').count(),0)
  await el('wb-discard').click();await el('live-prepare').waitFor()
  await p.evaluate(()=>window.hold=true);await el('live-prepare').click();await el('live-confirm').click();await p.waitForFunction(()=>!!window.release)
  await p.evaluate(()=>window.lock());await el('live-weather').waitFor({state:'detached'});await p.evaluate(()=>window.release())
  assert.equal(await el('forecast').count(),0);assert.equal((await calls()).at(-1)[0],'cancel_p4_weather_live')
  assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth))
  assert.deepEqual(errors,[]);assert.deepEqual(external,[]);await p.close()
  console.log('PASS live manual consent, revoke, partial products & attribution',locale,theme,width,height)
 }
}finally{await browser.close()}
