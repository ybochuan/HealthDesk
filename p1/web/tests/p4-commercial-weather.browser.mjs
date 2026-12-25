// Real isolated Vue consent workflow; synthetic native owner only, no real keys or provider calls.
import {build} from 'vite'
import vue from '@vitejs/plugin-vue'
import {createRequire} from 'node:module'
import path from 'node:path'
import assert from 'node:assert/strict'
const {chromium}=createRequire(import.meta.url)(process.env.HEALTHDESK_PLAYWRIGHT||path.resolve('.p0/design-tools/playwright/package'))
const root=path.resolve('p1/web'),id='virtual:commercial-weather',origin='http://127.0.0.1'
const bundle=await build({root,configFile:false,plugins:[vue(),{name:'fixture',resolveId:s=>s===id?s:null,load:s=>s===id?`
import {createApp,h,ref} from 'vue';import {createI18n} from 'vue-i18n';import {messages} from '/src/messages';import Commercial from '/src/P4CommercialWeather.vue';import '/src/base.css';import '/src/app.css';import '/src/v2.css';
const mounted=ref(true),generation=ref(0);window.lock=()=>{generation.value++;mounted.value=false};window.remount=()=>mounted.value=true;
createApp({render:()=>!mounted.value?h('p','Locked'):h(Commercial,{key:generation.value,token:'fixture',city:'shenzhen',revision:4,providerRevision:3,provider:'qweather',products:['current','hourly24','daily7','airCurrent'],authorized:()=>mounted.value,onConfigure:()=>{window.visitedSettings=true}})}).use(createI18n({legacy:false,messages,locale:document.documentElement.lang})).mount('#root');
`:null}],logLevel:'error',build:{write:false,rollupOptions:{input:id}}})
const entry=bundle.output.find(v=>v.isEntry),style=bundle.output.find(v=>v.fileName.endsWith('.css'))
const browser=await chromium.launch(process.env.HEALTHDESK_CHROMIUM_PATH?{executablePath:process.env.HEALTHDESK_CHROMIUM_PATH,args:['--no-sandbox']}:{channel:'msedge'})
try{
 for(const [width,height,locale,theme] of [[1440,900,'zh','light'],[853,480,'en','dark'],[360,640,'en','light']]){
  const p=await browser.newPage({viewport:{width,height}});p.setDefaultTimeout(20000)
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
   window.calls=[];window.quota={used24h:0,limit24h:120,used31d:0,limit31d:3600};window.quotaState='notActivated'
   window.bound=true;window.cap=true;let eventSeq=100;const callbacks=new Map,events=new Map
   window.liveListeners=()=>events.size
   window.__TAURI_EVENT_PLUGIN_INTERNALS__={unregisterListener:(_event,id)=>events.delete(id)}
   window.fireInvalidated=event=>{for(const [id,v] of events)if(v.event===event)callbacks.get(v.handler)?.({event,id,payload:null})}
   const fixture={provider:'qweather',revision:8,host:'publicdemo.qweatherapi.com',keyRevision:2,hasKey:true,cleanupPending:false,needsRevoke:false,runtimeAvailable:false}
   const scope={provider:'qweather',city:'shenzhen',revision:4,providerRevision:3,credentialRevision:8,keyRevision:2},ticket='4'.repeat(32)
   window.__TAURI_INTERNALS__={transformCallback:f=>{const id=++eventSeq;callbacks.set(id,f);return id},invoke:async(cmd,args)=>{
    if(cmd==='plugin:event|listen'){
     if(window.failListen===args.event)throw {code:'app.unexpected'}
     const id=++eventSeq;events.set(id,{event:args.event,handler:args.handler})
     if(window.holdListen===args.event){window.holdListen=null;await new Promise(r=>window.releaseListen=r)}
     return id
    }
    if(cmd==='plugin:event|unlisten')return
    window.calls.push([cmd,structuredClone(args??{})])
    if(cmd==='p4_weather_credentials_available')return window.cap
    if(cmd==='p4_weather_credential')return {...fixture,hasKey:window.bound}
    if(cmd==='p4_commercial_weather_quota_status')return {state:window.quotaState,quota:window.quotaState==='ready'?structuredClone(window.quota):null}
    if(cmd==='activate_p4_commercial_weather_quota'){
     if(window.quotaState!=='notActivated'||args.confirmed!==true)throw {code:'ai.permissionDenied'}
     window.quotaState='ready';return structuredClone(window.quota)
    }
    if(cmd==='prepare_p4_commercial_weather'){
     if(args.product!=='current')throw Error('unexpected product');
     if(window.quotaState!=='ready'||args.expectedRevision!==4||args.expectedProviderRevision!==3)throw {code:'ai.permissionDenied'}
     const value={...scope,ticket,recipient:window.bad?'https://wrong.qweatherapi.com':'https://publicdemo.qweatherapi.com',latitude:22.55,longitude:114.07,products:['current'],requests:1,quotaState:'ready',quota:structuredClone(window.quota),expiresInSeconds:90}
     if(window.holdPrepare){window.holdPrepare=false;await new Promise(r=>window.releasePrepare=r)}
     return value
    }
    if(cmd==='start_p4_commercial_weather'){
     if(args.ticket!==ticket||!args.confirmed)throw {code:'ai.permissionDenied'}
     window.quota.used24h++;window.quota.used31d++
     if(window.rateLimited)throw {code:'ai.rateLimited',traceId:'synthetic-private-content'}
     const receivedAt=Math.floor(Date.now()/1000)
     const value={...scope,ticket,product:'current',receivedAt,expiresAt:receivedAt+1740,validAt:receivedAt-60,temperatureC:23,feelsLikeC:null,humidityPct:0,windKmh:0.5,condition:'clear',attempted:1,quota:structuredClone(window.quota)}
     if(window.hold){window.hold=false;await new Promise(r=>window.release=r)}
     if(window.tamper)value.credentialRevision++
     return value
    }
    if(cmd==='cancel_p4_commercial_weather')return
    throw Error(cmd)
   }}
  })
  const el=id=>p.locator('[data-test="'+id+'"]'),calls=async cmd=>p.evaluate(cmd=>window.calls.filter(([name])=>name===cmd),cmd),starts=()=>calls('start_p4_commercial_weather')
  await p.goto(origin);await el('commercial-activate').waitFor();assert.equal(await p.evaluate(()=>window.liveListeners()),2)
  assert.deepEqual(await starts(),[]);assert.deepEqual(await calls('activate_p4_commercial_weather_quota'),[])
  await el('commercial-activate').press('Enter');await el('commercial-activation-review').waitFor();await el('commercial-cancel').press('Enter')
  assert.deepEqual(await calls('activate_p4_commercial_weather_quota'),[])
  await el('commercial-activate').press('Enter');await el('commercial-confirm-activate').press('Enter');await el('commercial-prepare').waitFor()
  assert.deepEqual((await calls('activate_p4_commercial_weather_quota'))[0][1],{token:'fixture',expectedRevision:4,expectedProviderRevision:3,confirmed:true})
  assert.deepEqual(await starts(),[])
  await el('commercial-prepare').press('Enter');await el('commercial-review').waitFor()
  assert.match(await el('commercial-review').innerText(),/publicdemo.qweatherapi.com/);assert.match(await el('commercial-review').innerText(),/22.55, 114.07/);assert.match(await el('commercial-review').innerText(),/IP/)
  assert(await el('commercial-confirm').isDisabled());await el('commercial-cancel').press('Enter')
  assert.deepEqual(await starts(),[]);assert.equal((await calls('cancel_p4_commercial_weather')).length,1)
  await p.evaluate(()=>window.holdPrepare=true);await el('commercial-prepare').press('Enter');await p.waitForFunction(()=>!!window.releasePrepare);await el('commercial-cancel').press('Enter')
  assert.equal(await el('commercial-prepare').count(),0);assert(await el('commercial-product').isDisabled());await p.evaluate(()=>window.releasePrepare());await el('commercial-prepare').waitFor();assert.equal((await starts()).length,0)
  await p.evaluate(()=>window.bad=true);await el('commercial-prepare').press('Enter');await el('commercial-weather').getByRole('alert').waitFor();assert.equal(await el('commercial-confirm').count(),0)
  await p.evaluate(()=>window.bad=false);await el('commercial-reload').press('Enter');await el('commercial-prepare').waitFor()
  const query=async()=>{await el('commercial-prepare').press('Enter');await el('commercial-cost-ack').check();await el('commercial-confirm').press('Enter')}
  await query();await el('commercial-result').waitFor()
  assert.deepEqual((await starts())[0][1],{token:'fixture',ticket:'4'.repeat(32),confirmed:true})
  assert.equal(await el('commercial-temperature').innerText(),'23 °C');assert.equal(await el('commercial-humidity').innerText(),'0 %')
  assert.match(await el('commercial-result').innerText(),/—/);assert.match(await el('commercial-no-alerts').innerText(),/无法确认|unknown/i)
  assert.equal(await el('commercial-result').locator('a').count(),5)
  assert.equal(await el('commercial-attribution').innerText(),'https://developer.qweather.com/attribution.html');assert.equal(await el('commercial-attribution').getAttribute('href'),'https://developer.qweather.com/attribution.html')
  assert.match(await el('commercial-quota-day').innerText(),/1 \/ 120/)
  await p.evaluate(()=>window.setTimeout(()=>{},0));await p.clock.setSystemTime(timestamp-60000);await p.evaluate(()=>window.dispatchEvent(new Event('focus')));await el('commercial-result').getByRole('status').waitFor();await p.clock.setSystemTime(timestamp);assert.equal(await el('commercial-temperature').count(),0);assert.equal((await starts()).length,1)
  await p.evaluate(()=>window.rateLimited=true);await query();await el('commercial-weather').getByRole('alert').waitFor()
  assert.equal(await el('commercial-result').count(),0);assert.equal(await el('commercial-quota-day').count(),0);assert.equal(await p.getByText('synthetic-private-content').count(),0)
  assert.match(await el('commercial-weather').getByRole('alert').innerText(),/ai.rateLimited/)
  await p.evaluate(()=>window.rateLimited=false);await el('commercial-reload').press('Enter');await el('commercial-prepare').waitFor();assert.match(await el('commercial-quota-day').innerText(),/2 \/ 120/)
  await p.evaluate(()=>window.tamper=true);await query();await el('commercial-weather').getByRole('alert').waitFor();assert.equal(await el('commercial-result').count(),0)
  await p.evaluate(()=>window.tamper=false);await el('commercial-reload').press('Enter');await el('commercial-prepare').waitFor()
  await el('commercial-prepare').press('Enter');await p.clock.fastForward(91000);assert.equal(await el('commercial-confirm').count(),0);assert.equal((await starts()).length,3)
  await p.evaluate(()=>window.hold=true);await query();await p.waitForFunction(()=>!!window.release);await p.evaluate(()=>window.lock())
  await el('commercial-weather').waitFor({state:'detached'});await p.evaluate(()=>window.release());assert.equal(await el('commercial-result').count(),0)
  await p.evaluate(()=>{window.quotaState='blocked';window.remount()});await el('commercial-quota').waitFor();assert.equal(await el('commercial-activate').count(),0);assert.equal(await el('commercial-prepare').count(),0)
  await p.evaluate(()=>{window.bound=false;window.lock();setTimeout(window.remount,0)});await el('commercial-settings').waitFor();await el('commercial-settings').press('Enter');assert(await p.evaluate(()=>window.visitedSettings))
  // A credential invalidation while data is displayed clears old projection and reads only local metadata.
  await p.evaluate(()=>{window.bound=true;window.quotaState='ready';window.fireInvalidated('p4-weather-credential-invalidated')})
  await el('commercial-prepare').waitFor();await query();await el('commercial-result').waitFor()
  const beforeEvent=(await starts()).length
  await p.evaluate(()=>{window.bound=false;window.fireInvalidated('p4-weather-credential-invalidated')})
  await el('commercial-settings').waitFor();assert.equal(await el('commercial-result').count(),0);assert.equal((await starts()).length,beforeEvent)
  // Credential invalidation during an in-flight result retires the current ticket and denies late delivery.
  await p.evaluate(()=>{window.bound=true;window.fireInvalidated('p4-weather-credential-invalidated')})
  await el('commercial-prepare').waitFor();await p.evaluate(()=>{window.hold=true;window.release=null})
  await query();await p.waitForFunction(()=>!!window.release)
  const priorCancel=(await calls('cancel_p4_commercial_weather')).length
  await p.evaluate(()=>{window.bound=false;window.fireInvalidated('p4-weather-credential-invalidated')})
  await el('commercial-result').waitFor({state:'detached'});assert.equal(await el('commercial-prepare').count(),0);assert.equal(await el('commercial-quota-day').count(),0);await p.evaluate(()=>window.release())
  await el('commercial-settings').waitFor();assert.equal(await el('commercial-result').count(),0);assert.equal((await starts()).length,beforeEvent+1)
  assert.equal((await calls('cancel_p4_commercial_weather')).length,priorCancel+1)
  // An explicit cancel must not reread quota until the prior native start settles.
  await p.evaluate(()=>{window.bound=true;window.fireInvalidated('p4-weather-credential-invalidated')})
  await el('commercial-prepare').waitFor();await p.evaluate(()=>{window.hold=true;window.release=null})
  const readsBeforeCancel=(await calls('p4_commercial_weather_quota_status')).length
  await query();await p.waitForFunction(()=>!!window.release)
  await el('commercial-cancel').press('Enter')
  assert.equal(await el('commercial-prepare').count(),0);assert.equal(await el('commercial-quota-day').count(),0)
  assert.equal((await calls('p4_commercial_weather_quota_status')).length,readsBeforeCancel)
  await p.evaluate(()=>window.release());await el('commercial-prepare').waitFor()
  assert.equal((await calls('p4_commercial_weather_quota_status')).length,readsBeforeCancel+1)
  assert.equal(await el('commercial-result').count(),0)
  // Losing the second subscription fails closed before any local credential/quota read.
  const priorRead=(await calls('p4_weather_credential')).length
  await p.evaluate(()=>{window.lock();window.failListen='p4-probe-invalidated';window.bound=true;window.remount()})
  await el('commercial-weather').getByRole('alert').waitFor();assert.equal(await el('commercial-prepare').count(),0)
  assert.equal((await calls('p4_weather_credential')).length,priorRead);assert.equal(await p.evaluate(()=>window.liveListeners()),0)
  await p.evaluate(()=>window.failListen=null);await el('commercial-reload').press('Enter');await el('commercial-prepare').waitFor()
  assert.equal(await p.evaluate(()=>window.liveListeners()),2)
  // Registration resolving after unmount must unregister, not trigger a read.
  await p.evaluate(()=>{window.lock();window.holdListen='p4-probe-invalidated';window.releaseListen=null;window.remount()})
  await p.waitForFunction(()=>!!window.releaseListen);await p.evaluate(()=>window.lock());await p.evaluate(()=>window.releaseListen())
  await p.waitForFunction(()=>window.liveListeners()===0);assert.equal(await el('commercial-weather').count(),0)
  assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth))
  assert.deepEqual(errors,[]);assert.deepEqual(external,[]);await p.close()
  console.log('PASS QWeather explicit activation, consent, quota, stale and no replay',locale,theme,width,height)
 }
}finally{await browser.close()}
