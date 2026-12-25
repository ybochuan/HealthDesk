// Real Vue Settings selection + workbench return. Backend simulated; external requests blocked.
import {build} from 'vite'
import vue from '@vitejs/plugin-vue'
import {createRequire} from 'node:module'
import path from 'node:path'
import assert from 'node:assert/strict'
const {chromium}=createRequire(import.meta.url)(process.env.HEALTHDESK_PLAYWRIGHT||path.resolve('.p0/design-tools/playwright/package'))
const root=path.resolve('p1/web'),id='virtual:provider-settings',origin='http://127.0.0.1'
const bundle=await build({root,configFile:false,plugins:[vue(),{name:'fixture',resolveId:s=>s===id?s:null,load:s=>s===id?`
import {createApp,h,ref} from 'vue';import {createI18n} from 'vue-i18n';import {messages} from '/src/messages';import Workbench from '/src/P4WeatherWorkbench.vue';import Device from '/src/P4DevicePanel.vue';import '/src/base.css';import '/src/app.css';import '/src/v2.css';
const gen=ref(1),showSettings=ref(true),locked=ref(false);window.switchPage=()=>showSettings.value=!showSettings.value;window.lock=()=>{gen.value++;locked.value=true}
createApp({render:()=>locked.value?h('p','Locked'):showSettings.value?h(Device,{mode:'weather',token:'fixture',readGeneration:()=>gen.value}):h(Workbench,{visible:true,token:'fixture',readGeneration:()=>gen.value,configure:()=>showSettings.value=true})}).use(createI18n({legacy:false,messages,locale:document.documentElement.lang})).mount('#root');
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
  await p.addInitScript(()=>{
   const device=window.dev={revision:7,city:'shenzhen',favorites:['beijing'],weatherEnabled:true,networkPaused:false,autoLocate:false,notifyAlerts:false,refresh:'m30',weatherRuntimeAvailable:true,airRuntimeAvailable:true,locationRuntimeAvailable:false,alertRuntimeAvailable:false}
   const book=window.book={revision:4,provider:'open-meteo',providers:[
    ['open-meteo','Open-Meteo','personalDebugCandidate','paidOrSelfHosted','nonePersonal',true,true],
    ['qweather','QWeather','notConnected','conditional','keyAndHost',false,false],
    ['visual-crossing','Visual Crossing','notConnected','conditional','projectKey',false,false],
    ['met-norway','MET Norway','notConnected','conditional','identifiedClient',false,false],
    ['weatherapi','WeatherAPI','notConnected','conditional','projectKey',false,false]
   ].map(([id,name,status,commercialUse,credentials,forecastRuntimeAvailable,airRuntimeAvailable])=>({id,name,status,commercialUse,credentials,forecastRuntimeAvailable,airRuntimeAvailable,docsUrl:'https://docs.example/not-for-display',termsUrl:'https://terms.example/not-for-display'}))}
   window.calls=[];window.cap=true;window.commercialCap=false;window.commercialProducts={qweather:[],weatherapi:[]}
   window.__TAURI_INTERNALS__={invoke:async(cmd,args)=>{
    window.calls.push([cmd,args])
    if(cmd==='p4_device_settings')return structuredClone(device)
    if(cmd==='p4_weather_live_available'||cmd==='p4_air_live_available')return true
    if(cmd==='p4_weather_providers_available')return window.cap
    if(cmd==='p4_weather_credentials_available')return false
    if(cmd==='p4_commercial_weather_available')return window.commercialCap
    if(cmd==='p4_commercial_weather_products'){if(window.productsMissing)throw Error('not registered');return structuredClone(window.commercialProducts)}
    if(cmd==='p4_weather_providers'){
     if(args.change){
      if(args.change.expectedRevision!==book.revision)throw {code:'record.revisionConflict'}
      if(window.conflict)throw {code:'record.revisionConflict'}
      book.provider=args.change.provider;book.revision++
     }
     const value=structuredClone(book)
     if(window.hold){window.hold=false;await new Promise(r=>window.release=r)}
     return value
    }
    throw Error(cmd)
   }}
  })
  const el=id=>p.locator('[data-test="'+id+'"]'),select=el('weather-provider-select'),detail=el('weather-provider-detail'),save=el('weather-provider-save')
  await p.goto(origin);await select.waitFor();assert.equal(await select.locator('option').count(),5)
  assert.equal(await el('weather-provider-panel').locator('input[type=password]').count(),0)
  const switches=()=>p.evaluate(()=>window.calls.filter(([cmd,args])=>cmd==='p4_weather_providers'&&args.change))
  for(const id of ['qweather','visual-crossing','met-norway','weatherapi']){
   await select.selectOption(id)
   assert.match(await detail.innerText(),/尚未接通|Not connected/)
   assert.equal(await detail.locator('a').count(),3)
   assert(!await detail.locator('a').evaluateAll(es=>es.some(e=>e.href.includes('not-for-display'))))
  }
  assert.deepEqual(await switches(),[]);assert.match(await el('weather-provider-current').innerText(),/Open-Meteo/)
  await select.selectOption('qweather');await save.click();await el('weather-provider-saved').waitFor()
  assert.match(await el('weather-provider-current').innerText(),/QWeather/)
  assert.deepEqual((await switches()).at(-1)[1],{token:'fixture',change:{expectedRevision:4,provider:'qweather'}})
  assert(await save.isDisabled())
  await p.evaluate(()=>window.switchPage());await el('p4-wb-provider').waitFor()
  assert.match(await el('p4-wb-provider').innerText(),/QWeather/)
  assert.equal(await el('live-prepare').count(),0);assert.equal(await el('air-prepare').count(),0)
  await p.evaluate(()=>{window.commercialCap=false;window.commercialProducts={qweather:['current','hourly24','daily7','airCurrent'],weatherapi:['forecast3']};window.switchPage()})
  await select.waitFor();assert.equal(await select.inputValue(),'qweather')
  // Candidate product flags are independent from the ordinary source registry; never claim connectivity.
  assert.match(await detail.innerText(),/连接未验证|unverified/)
  const checkProducts=async(expected)=>{
   for(const [product,available] of Object.entries(expected)){
    const productStatus=detail.locator('[data-product="'+product+'"]')
    assert.equal(await productStatus.getAttribute('data-available'),String(available))
    assert.match(await productStatus.innerText(),available?/候选|Candidate/:/尚未开放|Not enabled/)
   }
  }
  await checkProducts({current:true,hourly24:true,daily7:true,airCurrent:true})
  const readsBefore=await p.evaluate(()=>window.calls.filter(([cmd])=>cmd==='p4_commercial_weather_products').length)
  await select.selectOption('weatherapi');assert.match(await detail.innerText(),/连接未验证|unverified/);await checkProducts({forecast3:true,airCurrent:false})
  assert.equal(await p.evaluate(()=>window.calls.filter(([cmd])=>cmd==='p4_commercial_weather_products').length),readsBefore)
  assert.match(await el('weather-provider-current').innerText(),/QWeather/) // inspecting another provider does not save or connect it.
  // Missing/malformed/disabled new capability does not infer availability from legacy true.
  for(const [products,missing] of [[{qweather:['current','hourly24'],weatherapi:['forecast3','unknown']},false],[{qweather:['current','current'],weatherapi:[]},false],[{qweather:['current']},false],[{qweather:[],weatherapi:[]},true],[{qweather:[],weatherapi:[]},false]]){
   await p.evaluate(({products,missing})=>{window.commercialProducts=products;window.productsMissing=missing;window.commercialCap=true;window.switchPage()},{products,missing})
   await el('p4-wb-provider').waitFor()
   await p.evaluate(()=>window.switchPage());await select.waitFor()
   assert.equal(await select.inputValue(),'qweather')
   assert.match(await detail.innerText(),/尚未接通|Not connected/)
   await checkProducts({current:false,hourly24:false,daily7:false,airCurrent:false})
   await select.selectOption('weatherapi');assert.match(await detail.innerText(),/尚未接通|Not connected/);await checkProducts({forecast3:false,airCurrent:false})
  }
  await p.evaluate(()=>{window.commercialCap=false;window.productsMissing=false;window.commercialProducts={qweather:['current'],weatherapi:[]};window.switchPage()});await el('p4-wb-provider').waitFor()
  await p.evaluate(()=>window.switchPage());await select.waitFor()
  assert.match(await detail.innerText(),/连接未验证|unverified/);await checkProducts({current:true,hourly24:false,daily7:false,airCurrent:false})
  await select.selectOption('open-meteo');await p.evaluate(()=>window.conflict=true);await save.click()
  await el('weather-provider-reload').waitFor();assert.equal(await el('weather-provider-saved').count(),0);assert(await save.isDisabled())
  await p.evaluate(()=>window.conflict=false);await el('weather-provider-reload').click();assert.equal(await select.inputValue(),'qweather')
  await select.selectOption('open-meteo');await save.click();await el('weather-provider-saved').waitFor()
  await p.evaluate(()=>window.switchPage());await el('live-prepare').waitFor();await el('air-prepare').waitFor()
  assert.equal(await p.evaluate(()=>window.calls.filter(([cmd])=>cmd.startsWith('prepare_')||cmd.startsWith('start_')).length),0)
  // Reload when focus returns; any now-unavailable preference blocks legacy fallback.
  await p.evaluate(()=>{window.book.provider='met-norway';window.book.revision++;window.dispatchEvent(new Event('focus'))})
  await el('p4-wb-provider').filter({hasText:'MET Norway'}).waitFor();assert.equal(await el('live-prepare').count(),0)
  await p.evaluate(()=>window.cap='true');await el('p4-wb-reread').click();await el('p4-weather-workbench').getByRole('alert').waitFor();assert.equal(await el('air-prepare').count(),0)
  await p.evaluate(()=>{window.cap=true;window.hold=true;window.switchPage()});await p.waitForFunction(()=>!!window.release)
  await p.evaluate(()=>window.lock());await p.evaluate(()=>window.release())
  assert.equal(await el('weather-provider-panel').count(),0)
  assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth))
  assert.deepEqual(errors,[]);assert.deepEqual(external,[]);await p.close()
  console.log('PASS provider selector, CAS, no fallback, strict capability and stale read',locale,theme,width,height)
 }
}finally{await browser.close()}
