// Actual integrated workbench gate. All native calls are synthetic and external requests blocked.
import {build} from 'vite'
import vue from '@vitejs/plugin-vue'
import {createRequire} from 'node:module'
import path from 'node:path'
import assert from 'node:assert/strict'
const {chromium}=createRequire(import.meta.url)(process.env.HEALTHDESK_PLAYWRIGHT||path.resolve('.p0/design-tools/playwright/package'))
const root=path.resolve('p1/web'),id='virtual:commercial-gate',origin='http://127.0.0.1'
const bundle=await build({root,configFile:false,plugins:[vue(),{name:'fixture',resolveId:s=>s===id?s:null,load:s=>s===id?`
import {createApp,h,ref} from 'vue';import {createI18n} from 'vue-i18n';import {messages} from '/src/messages';import Workbench from '/src/P4WeatherWorkbench.vue';import '/src/base.css';import '/src/app.css';import '/src/v2.css';
const visible=ref(true),compact=ref(false),generation=ref(1);window.visible=v=>visible.value=v;window.setCompact=v=>compact.value=v;window.lock=()=>generation.value++;
createApp({render:()=>h(Workbench,{key:generation.value,visible:visible.value,compact:compact.value,token:'fixture',readGeneration:()=>generation.value})}).use(createI18n({legacy:false,messages,locale:document.documentElement.lang})).mount('#root');
`:null}],logLevel:'error',build:{write:false,rollupOptions:{input:id}}})
const entry=bundle.output.find(v=>v.isEntry),style=bundle.output.find(v=>v.fileName.endsWith('.css'))
const browser=await chromium.launch(process.env.HEALTHDESK_CHROMIUM_PATH?{executablePath:process.env.HEALTHDESK_CHROMIUM_PATH,args:['--no-sandbox']}:{channel:'msedge'})
try{
 for(const [width,height,locale,theme] of [[1440,900,'zh','light'],[853,480,'en','dark']]){
  const p=await browser.newPage({viewport:{width,height}});p.setDefaultTimeout(20000)
  const errors=[],external=[];p.on('pageerror',e=>errors.push(e.message))
  await p.route('**/*',r=>{
   const url=r.request().url()
   if(url===origin+'/')return r.fulfill({contentType:'text/html',body:'<!doctype html><html lang="'+locale+'" class="'+theme+'"><meta charset="utf-8"><link rel="stylesheet" href="/style.css"><div id="root"></div><script type="module" src="/main.js"></script></html>'})
   if(url===origin+'/main.js')return r.fulfill({contentType:'text/javascript',body:entry.code})
   if(url===origin+'/style.css')return r.fulfill({contentType:'text/css',body:style.source})
   external.push(url);return r.abort()
  })
  await p.addInitScript(()=>{
   window.calls=[];window.cap=true;let eventSeq=100;const callbacks=new Map,events=new Map
   window.__TAURI_EVENT_PLUGIN_INTERNALS__={unregisterListener:(_event,id)=>events.delete(id)}
   window.fireInvalidated=event=>{for(const [id,v] of events)if(v.event===event)callbacks.get(v.handler)?.({event,id,payload:null})}
   window.dev={revision:4,city:'shenzhen',favorites:[],weatherEnabled:true,networkPaused:false,autoLocate:false,notifyAlerts:false,refresh:'manual',weatherRuntimeAvailable:false,locationRuntimeAvailable:false,alertRuntimeAvailable:false}
   window.book={revision:3,provider:'open-meteo',providers:[
    ['open-meteo','Open-Meteo','notConnected','paidOrSelfHosted','nonePersonal'],
    ['qweather','QWeather','notConnected','conditional','keyAndHost'],
    ['visual-crossing','Visual Crossing','notConnected','conditional','projectKey'],
    ['met-norway','MET Norway','notConnected','conditional','identifiedClient'],
    ['weatherapi','WeatherAPI','notConnected','conditional','projectKey']
   ].map(([id,name,status,commercialUse,credentials])=>({id,name,status,commercialUse,credentials,forecastRuntimeAvailable:false,airRuntimeAvailable:false,docsUrl:'https://docs.example/',termsUrl:'https://terms.example/'}))}
   window.__TAURI_INTERNALS__={transformCallback:f=>{const id=++eventSeq;callbacks.set(id,f);return id},invoke:async(cmd,args)=>{
    if(cmd==='plugin:event|listen'){const id=++eventSeq;events.set(id,{event:args.event,handler:args.handler});return id}
    if(cmd==='plugin:event|unlisten')return
    window.calls.push([cmd,structuredClone(args??{})])
    if(cmd==='p4_device_settings')return structuredClone(window.dev)
    if(cmd==='p4_weather_providers_available')return true
    if(cmd==='p4_weather_providers')return structuredClone(window.book)
    if(cmd==='p4_commercial_weather_available'){
     if(window.holdCap){window.holdCap=false;await new Promise(r=>window.releaseCap=r)}
     return window.cap
    }
    if(cmd==='p4_commercial_weather_products')return {qweather:['current'],weatherapi:[]}
    if(cmd==='p4_weather_credentials_available')return true
    if(cmd==='p4_weather_credential')return {provider:'qweather',revision:8,host:'publicdemo.qweatherapi.com',keyRevision:2,hasKey:true,cleanupPending:false,needsRevoke:false,runtimeAvailable:false}
    if(cmd==='p4_commercial_weather_quota_status')return {state:'ready',quota:{used24h:0,limit24h:120,used31d:0,limit31d:3600}}
    throw Error(cmd)
   }}
  })
  const el=id=>p.locator('[data-test="'+id+'"]'),commercialCalls=()=>p.evaluate(()=>window.calls.filter(([cmd])=>cmd.includes('commercial_weather')))
  const reload=async(provider,settings={})=>{
   await p.evaluate(({provider,settings})=>{window.book.provider=provider;window.book.revision++;Object.assign(window.dev,settings);window.dev.revision++},{provider,settings})
   await el('p4-wb-reread').press('Enter');await el('p4-wb-provider').waitFor()
  }
  await p.goto(origin);await el('p4-wb-provider').waitFor()
  assert.deepEqual(await commercialCalls(),[])
  await reload('weatherapi');assert.deepEqual((await commercialCalls()).map(x=>x[0]),['p4_commercial_weather_available','p4_commercial_weather_products']);assert.equal(await el('commercial-weather').count(),0);await p.evaluate(()=>window.calls=[])
  await reload('qweather',{weatherEnabled:false});assert.deepEqual(await commercialCalls(),[])
  await reload('qweather',{weatherEnabled:true,networkPaused:true});assert.deepEqual(await commercialCalls(),[])
  await reload('qweather',{networkPaused:false,city:null});assert.deepEqual(await commercialCalls(),[])
  await p.evaluate(()=>{window.cap='true'});await reload('qweather',{city:'shenzhen'});assert.equal(await el('commercial-weather').count(),0)
  assert.deepEqual((await commercialCalls()).map(x=>x[0]),['p4_commercial_weather_available'])
  await p.evaluate(()=>{window.cap=true});await reload('qweather');await el('commercial-prepare').waitFor()
  assert.deepEqual((await commercialCalls()).map(x=>x[0]),['p4_commercial_weather_available','p4_commercial_weather_available','p4_commercial_weather_products','p4_commercial_weather_quota_status'])
  // Device or provider mutation causes immediate child invalidation and a parent authority reread.
  await p.evaluate(()=>{window.dev.networkPaused=true;window.dev.revision++;window.fireInvalidated('p4-probe-invalidated')})
  await el('p4-wb-status').filter({hasText:/暂停|paused/i}).waitFor();assert.equal(await el('commercial-weather').count(),0)
  await reload('qweather',{networkPaused:false});await el('commercial-prepare').waitFor()
  // Changing to compact summary must never issue another commercial call.
  await p.evaluate(()=>window.setCompact(true));await el('forecast-summary').waitFor();assert.equal(await el('commercial-weather').count(),0)
  const before=await commercialCalls();await p.evaluate(()=>window.visible(false));await p.evaluate(()=>window.visible(true));await p.waitForFunction(()=>document.querySelector('[data-test=forecast-summary]')?.textContent.length>0)
  assert.deepEqual(await commercialCalls(),before)
  await p.evaluate(()=>{window.setCompact(false);window.visible(false);window.holdCap=true;window.visible(true)})
  await p.waitForFunction(()=>!!window.releaseCap)
  // Settings transition consumes old snapshot; release an obsolete capability.
  await p.evaluate(()=>window.visible(false));await p.evaluate(()=>window.releaseCap());assert.equal(await el('commercial-weather').count(),0)
  await p.evaluate(()=>{window.book.provider='met-norway';window.book.revision++;window.visible(true)})
  await el('p4-wb-provider').filter({hasText:'MET Norway'}).waitFor()
  assert.equal(await el('commercial-weather').count(),0)
  assert.equal((await commercialCalls()).filter(([cmd])=>cmd==='p4_commercial_weather_quota_status').length,2)
  assert((await commercialCalls()).every(([cmd])=>['p4_commercial_weather_available','p4_commercial_weather_products','p4_commercial_weather_quota_status'].includes(cmd)))
  assert.deepEqual(errors,[]);assert.deepEqual(external,[]);await p.close()
  console.log('PASS actual workbench commercial gate, paused/scope/compact, zero send',locale,theme,width,height)
 }
}finally{await browser.close()}
