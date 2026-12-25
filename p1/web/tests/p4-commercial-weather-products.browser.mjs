// Actual workbench with native product directory, explicit per-product consent, no real provider/Key.
import {build} from 'vite'
import vue from '@vitejs/plugin-vue'
import {createRequire} from 'node:module'
import path from 'node:path'
import assert from 'node:assert/strict'
const {chromium}=createRequire(import.meta.url)(process.env.HEALTHDESK_PLAYWRIGHT||path.resolve('.p0/design-tools/playwright/package'))
const root=path.resolve('p1/web'),id='virtual:product-weather',origin='http://127.0.0.1'
const bundle=await build({root,configFile:false,plugins:[vue(),{name:'fixture',resolveId:s=>s===id?s:null,load:s=>s===id?`
import {createApp,h,ref} from 'vue';import {createI18n} from 'vue-i18n';import {messages} from '/src/messages';import Workbench from '/src/P4WeatherWorkbench.vue';import '/src/base.css';import '/src/app.css';import '/src/v2.css';
const gen=ref(1);window.lock=()=>gen.value++;
createApp({render:()=>h(Workbench,{key:gen.value,visible:true,token:'fixture',readGeneration:()=>gen.value})}).use(createI18n({legacy:false,messages,locale:document.documentElement.lang})).mount('#root');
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
  const stamp=Date.parse('2026-12-25T11:33:00+08:00')
  await p.clock.install({time:stamp});await p.addInitScript(()=>{
   window.calls=[];window.cap={qweather:['current','hourly24','daily7','airCurrent'],weatherapi:['forecast3']}
   const callbacks=new Map(),events=new Map();let eventSeq=100,seq=1
   const quota={used24h:0,limit24h:120,used31d:0,limit31d:3600}
   window.__TAURI_EVENT_PLUGIN_INTERNALS__={unregisterListener:(_event,id)=>events.delete(id)}
   window.dev={revision:4,city:'shenzhen',favorites:[],weatherEnabled:true,networkPaused:false,autoLocate:false,notifyAlerts:false,refresh:'manual',weatherRuntimeAvailable:false,locationRuntimeAvailable:false,alertRuntimeAvailable:false}
   window.book={revision:3,provider:'qweather',providers:[
    ['open-meteo','Open-Meteo','notConnected','paidOrSelfHosted','nonePersonal'],
    ['qweather','QWeather','notConnected','conditional','keyAndHost'],
    ['visual-crossing','Visual Crossing','notConnected','conditional','projectKey'],
    ['met-norway','MET Norway','notConnected','conditional','identifiedClient'],
    ['weatherapi','WeatherAPI','notConnected','conditional','projectKey']
   ].map(([id,name,status,commercialUse,credentials])=>({id,name,status,commercialUse,credentials,forecastRuntimeAvailable:false,airRuntimeAvailable:false,docsUrl:'https://docs.example/',termsUrl:'https://terms.example/'}))}
   const host=provider=>provider==='qweather'?'publicdemo.qweatherapi.com':'api.weatherapi.com'
   const tickets=new Map(),credentialRevision=8,keyRevision=2
   const date=t=>new Date((t+28800)*1000).toISOString().slice(0,10)
   window.__TAURI_INTERNALS__={transformCallback:f=>{const id=++eventSeq;callbacks.set(id,f);return id},invoke:async(cmd,args)=>{
    if(cmd==='plugin:event|listen'){const id=++eventSeq;events.set(id,{event:args.event,handler:args.handler});return id}
    if(cmd==='plugin:event|unlisten')return
    window.calls.push([cmd,structuredClone(args??{})])
    const provider=window.book.provider
    if(cmd==='p4_device_settings')return structuredClone(window.dev)
    if(cmd==='p4_weather_providers_available'||cmd==='p4_commercial_weather_available'||cmd==='p4_weather_credentials_available')return true
    if(cmd==='p4_weather_providers')return structuredClone(window.book)
    if(cmd==='p4_commercial_weather_products')return structuredClone(window.cap)
    if(cmd==='p4_weather_credential')return {provider:args.provider,revision:credentialRevision,host:host(args.provider),keyRevision,hasKey:true,cleanupPending:false,needsRevoke:false,runtimeAvailable:false}
    if(cmd==='p4_commercial_weather_quota_status')return {state:'ready',quota:structuredClone(quota)}
    if(cmd==='prepare_p4_commercial_weather'){
     if(!window.cap[provider]?.includes(args.product))throw {code:'ai.permissionDenied'}
     const ticket=(seq++).toString(16).padStart(32,'0')
     const preview={ticket,provider,city:window.dev.city,revision:window.dev.revision,providerRevision:window.book.revision,credentialRevision,keyRevision,recipient:'https://'+host(provider),latitude:22.55,longitude:114.07,products:[args.product],requests:1,quotaState:'ready',quota:structuredClone(quota),expiresInSeconds:90}
     tickets.set(ticket,preview);return preview
    }
    if(cmd==='cancel_p4_commercial_weather'){tickets.delete(args.ticket);return}
    if(cmd==='start_p4_commercial_weather'){
     const preview=tickets.get(args.ticket)
     if(!preview||!args.confirmed)throw {code:'ai.permissionDenied'}
     tickets.delete(args.ticket);quota.used24h++;quota.used31d++
     const {ticket,provider,city,revision,providerRevision,credentialRevision,keyRevision,products:[product]}=preview
     const receivedAt=Math.floor(Date.now()/1000),floor=receivedAt-receivedAt%3600,midnight=receivedAt-(receivedAt+28800)%86400
     const base={ticket,provider,city,revision,providerRevision,credentialRevision,keyRevision,product,receivedAt,attempted:1,quota:structuredClone(quota)}
     const metric={temperatureC:0,feelsLikeC:null,humidityPct:0,windKmh:0.5}
     if(product==='current')return {...base,...metric,validAt:receivedAt-60,expiresAt:receivedAt+1740,condition:null}
     if(product==='hourly24')return {...base,expiresAt:Math.min(receivedAt+3600,floor+3600),issuedAt:null,requested:24,returned:2,rows:[{at:floor,...metric,precipitationMm:null,uvIndex:0,condition:null},{at:floor+3600,...metric,temperatureC:23,precipitationMm:0,uvIndex:2,condition:'partly_cloudy'}]}
     if(product==='daily7')return {...base,expiresAt:Math.min(receivedAt+21600,midnight+86400),issuedAt:null,requested:7,returned:1,rows:[{localDay:date(midnight),startAt:midnight,endExclusive:midnight+86400,minC:null,maxC:23,precipitationMm:null}]}
     if(product==='airCurrent')return {...base,expiresAt:receivedAt+900,issuedAt:null,validAt:null,cnMeeAqi:0,cnMee1hAqi:null,pm25UgM3:0,pm10UgM3:null}
     if(product==='forecast3')return {...base,issuedAt:null,requested:3,returned:2,expiresAt:Math.min(receivedAt+900,midnight+86400),currentUpdatedAt:receivedAt-1801,current:null,days:[
      {localDay:date(midnight),dateEpoch:midnight,minC:0,maxC:23,precipitationMm:0,hours:[]},
      {localDay:date(midnight+2*86400),dateEpoch:midnight+2*86400+28800,minC:null,maxC:null,precipitationMm:null,hours:[{at:midnight+2*86400,...metric,conditionCode:9999,precipitationMm:null}]}
     ]}
    }
    throw Error(cmd)
   }}
  })
  const el=id=>p.locator('[data-test="'+id+'"]'),select=el('commercial-product'),result=el('commercial-result'),prepare=el('commercial-prepare'),confirm=el('commercial-confirm')
  const sends=()=>p.evaluate(()=>window.calls.filter(([cmd])=>cmd==='start_p4_commercial_weather'))
  const reviews=()=>p.evaluate(()=>window.calls.filter(([cmd])=>cmd==='prepare_p4_commercial_weather'))
  async function query(id){
   await select.selectOption(id);assert.equal(await result.count(),0)
   const n=(await sends()).length
   await prepare.press('Enter');await el('commercial-review').waitFor();assert(await confirm.isDisabled());assert.equal((await sends()).length,n)
   assert.equal((await reviews()).at(-1)[1].product,id)
   await el('commercial-cost-ack').check();await confirm.press('Enter');await result.waitFor();assert.equal(await result.getAttribute('data-product'),id);assert.equal((await sends()).length,n+1)
  }
  await p.goto(origin)
  const presentation=await p.evaluate(()=>({lang:document.documentElement.lang,theme:getComputedStyle(document.documentElement).colorScheme,width:innerWidth,height:innerHeight,reduced:matchMedia('(prefers-reduced-motion: reduce)').matches}))
  assert.deepEqual(presentation,{lang:locale,theme,width,height,reduced:width===1280})
  await select.waitFor();assert.deepEqual(await select.locator('option').evaluateAll(es=>es.map(e=>e.value)),['current','hourly24','daily7','airCurrent'])
  assert.deepEqual(await sends(),[]);assert.deepEqual(await reviews(),[])
  await prepare.press('Enter');await select.selectOption('daily7');assert.equal(await confirm.count(),0);assert.deepEqual(await sends(),[])
  await query('hourly24');assert.equal(await el('commercial-hourly').locator('article').count(),2);assert.match(await el('commercial-coverage').innerText(),/2 \/ 24/)
  assert.match(await el('commercial-hourly').innerText(),/0 °C/);assert.match(await el('commercial-hourly').innerText(),/—/)
  await query('daily7');assert.equal(await el('commercial-daily').locator('article').count(),1);assert.match(await el('commercial-coverage').innerText(),/1 \/ 7/);assert.doesNotMatch(await el('commercial-daily').innerText(),/0 mm/)
  await query('airCurrent');assert.equal(await el('commercial-air-index').innerText(),'0');assert.match(await el('commercial-air').innerText(),/cn-mee-1h/);assert.match(await el('commercial-air').innerText(),/—/)
  assert.match(await result.innerText(),/QAQI/);await p.clock.fastForward(16*60000);await result.getByRole('status').waitFor();assert.equal(await el('commercial-air').count(),0);assert.equal((await sends()).length,3)
  await p.evaluate(()=>{window.book.provider='weatherapi';window.book.revision++});await el('p4-wb-reread').press('Enter');await select.filter({has: p.locator('option[value=forecast3]')}).waitFor()
  assert.deepEqual(await select.locator('option').evaluateAll(es=>es.map(e=>e.value)),['forecast3']);assert.equal(await result.count(),0)
  assert.equal((await sends()).length,3)
  await prepare.press('Enter');await el('commercial-review').waitFor()
  assert.match(await el('commercial-review').innerText(),/api.weatherapi.com/);assert.match(await el('commercial-review').innerText(),/查询参数|query parameter/)
  await el('commercial-cost-ack').check();await confirm.press('Enter');await result.waitFor();assert.equal(await result.getAttribute('data-product'),'forecast3')
  assert.match(await el('commercial-coverage').innerText(),/2 \/ 3/);assert.equal(await el('weatherapi-forecast').locator('article.day').count(),2);assert.equal(await el('commercial-current-unavailable').count(),1)
  const info=el('weatherapi-forecast');await info.locator('article.day').nth(1).locator('summary').click();assert.match(await info.innerText(),/9999/);assert.doesNotMatch(await result.innerText(),/7.day|7 日/i)
  assert.equal(await el('commercial-attribution').innerText(),'WeatherAPI.com');assert.equal(await el('commercial-attribution').getAttribute('href'),'https://www.weatherapi.com/')
  await p.evaluate(()=>{window.cap={qweather:['current'],weatherapi:['forecast3','forecast3']}});await el('p4-wb-reread').press('Enter');await el('p4-wb-provider').waitFor()
  assert.equal(await el('commercial-weather').count(),0);assert.equal((await sends()).length,4)
  assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth));assert.deepEqual(errors,[]);assert.deepEqual(external,[]);await p.close()
  console.log('PASS actual commercial products, one consent each, partial rows, native provider switch & fail closed',locale,theme,width,height)
 }
}finally{await browser.close()}
