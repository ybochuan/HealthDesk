// Actual Vue weather settings/credential flow with synthetic commands. No real keys,
// provider connections, credential manager, localStorage or external request.
import {build} from 'vite'
import vue from '@vitejs/plugin-vue'
import {createRequire} from 'node:module'
import path from 'node:path'
import assert from 'node:assert/strict'
const {chromium}=createRequire(import.meta.url)(process.env.HEALTHDESK_PLAYWRIGHT||path.resolve('.p0/design-tools/playwright/package'))
const root=path.resolve('p1/web'),id='virtual:weather-credential-settings',origin='http://127.0.0.1'
const bundle=await build({root,configFile:false,plugins:[vue(),{name:'fixture',resolveId:s=>s===id?s:null,load:s=>s===id?`
import {createApp,h,ref} from 'vue';import {createI18n} from 'vue-i18n';import {messages} from '/src/messages';import Device from '/src/P4DevicePanel.vue';import '/src/base.css';import '/src/app.css';import '/src/v2.css';
const gen=ref(1),mounted=ref(true);window.lock=()=>{gen.value++;mounted.value=false};window.remount=()=>mounted.value=true;
createApp({render:()=>!mounted.value?h('p','Locked'):h(Device,{mode:'weather',token:'fixture',readGeneration:()=>gen.value})}).use(createI18n({legacy:false,messages,locale:document.documentElement.lang})).mount('#root');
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
  await p.addInitScript(()=>{
   const dev={revision:7,city:'shenzhen',favorites:[],weatherEnabled:true,networkPaused:false,autoLocate:false,notifyAlerts:false,refresh:'manual',weatherRuntimeAvailable:false,locationRuntimeAvailable:false,alertRuntimeAvailable:false}
   const book=window.book={revision:3,provider:'open-meteo',providers:[
    ['open-meteo','Open-Meteo','notConnected','paidOrSelfHosted','nonePersonal'],
    ['qweather','QWeather','notConnected','conditional','keyAndHost'],
    ['visual-crossing','Visual Crossing','notConnected','conditional','projectKey'],
    ['met-norway','MET Norway','notConnected','conditional','identifiedClient'],
    ['weatherapi','WeatherAPI','notConnected','conditional','projectKey']
   ].map(([id,name,status,commercialUse,credentials])=>({id,name,status,commercialUse,credentials,forecastRuntimeAvailable:false,airRuntimeAvailable:false,docsUrl:'https://docs.example/',termsUrl:'https://terms.example/'}))}
   const profile=(provider,host)=>({provider,revision:0,host,keyRevision:0,hasKey:false,cleanupPending:false,needsRevoke:false,runtimeAvailable:false})
   const records=window.records={qweather:profile('qweather',null),weatherapi:profile('weatherapi','api.weatherapi.com')}
   window.calls=[];window.cap=true
   window.__TAURI_INTERNALS__={invoke:async(cmd,args)=>{
    // Test instrumentation keeps metadata only, not the synthetic key.
    const copy=args?{...args}:null;if(copy&&'key' in copy){if(copy.key!=='SyntheticWeatherTestOnly123')throw Error('unexpected test input');delete copy.key}
    window.calls.push([cmd,copy])
    if(cmd==='p4_device_settings')return structuredClone(dev)
    if(cmd==='p4_weather_providers_available')return true
    if(cmd==='p4_weather_providers'){
     if(args.change){book.provider=args.change.provider;book.revision++}
     return structuredClone(book)
    }
    if(cmd==='p4_weather_credentials_available')return window.cap
    const r=records[args.provider]
    if(!r)throw Error('unexpected provider')
    if(cmd==='p4_weather_credential'){
     const value=structuredClone(r)
     if(window.holdRead){window.holdRead=false;await new Promise(resolve=>window.releaseRead=resolve)}
     return value
    }
    if(args.expectedRevision!==r.revision)throw {code:'record.revisionConflict'}
    if(cmd==='p4_save_weather_credential_host'){
     if(r.hasKey||r.cleanupPending||r.needsRevoke)throw {code:'ai.permissionDenied'}
     r.host=args.host;r.revision++
     return structuredClone(r)
    }
    if(args.expectedKeyRevision!==r.keyRevision)throw {code:'record.revisionConflict'}
    if(cmd==='p4_save_weather_credential_key'){
     if(window.holdKey){window.holdKey=false;await new Promise(resolve=>window.releaseKey=resolve)}
     if(window.badReceipt)return {...r,key:'bad-secret-from-native'}
     r.keyRevision++;r.hasKey=true
     return structuredClone(r)
    }
    if(cmd==='p4_revoke_weather_credential_key'){
     if(r.hasKey){r.keyRevision++;r.hasKey=false}
     r.cleanupPending=!!window.pendingCleanup
     return structuredClone(r)
    }
    throw Error(cmd)
   }}
  })
  const el=id=>p.locator('[data-test="'+id+'"]'),select=el('weather-provider-select'),providerSave=el('weather-provider-save'),key=el('weather-key-input'),host=el('weather-host-input'),status=el('weather-key-status')
  const switchTo=async(id)=>{await select.selectOption(id);await providerSave.press('Enter')}
  await p.goto(origin);await select.waitFor();assert.equal(await el('weather-credentials').count(),0)
  await switchTo('qweather');await host.waitFor();assert.equal(await key.count(),0)
  await host.fill('https://bad.qweatherapi.com');assert(await el('weather-host-save').isDisabled())
  await host.fill('sample.qweatherapi.com');await el('weather-host-save').press('Enter');await key.waitFor()
  // Changing an unbound hand-edited host immediately clears any old key draft.
  await key.fill('SyntheticWeatherTestOnly123');await host.fill('other.qweatherapi.com');assert.equal(await key.count(),0)
  await host.fill('sample.qweatherapi.com');await key.waitFor();assert.equal(await key.inputValue(),'')
  for(const invalid of ['invalid whitespace','invalid&key','invalid%key','a'.repeat(129),'a'.repeat(300)]){await key.fill(invalid);if(invalid.length>128)assert.equal((await key.inputValue()).length,129);await el('weather-key-save').press('Enter');await el('weather-credentials').getByRole('alert').waitFor();assert.equal(await key.inputValue(),'')}
  await key.fill('SyntheticWeatherTestOnly123');await p.evaluate(()=>window.holdKey=true);await el('weather-key-save').press('Enter');await p.waitForFunction(()=>!!window.releaseKey)
  assert.equal(await key.inputValue(),'');assert(await select.isDisabled());assert(await key.isDisabled())
  assert(!await p.evaluate(()=>JSON.stringify({...localStorage,...sessionStorage}).includes('SyntheticWeatherTestOnly123')))
  await p.evaluate(()=>window.releaseKey());await status.filter({hasText:/未验证|unverified/}).waitFor();assert.equal(await status.getAttribute('data-state'),'bound');assert(await host.isDisabled())
  await p.evaluate(()=>window.pendingCleanup=true);await el('weather-key-revoke').press('Enter');await el('weather-key-confirm-revoke').press('Enter');await p.waitForFunction(()=>document.querySelector('[data-test=weather-key-status]')?.dataset.state==='cleanupPending')
  assert.equal(await key.count(),0);assert(await host.isDisabled())
  await p.evaluate(()=>window.pendingCleanup=false);await el('weather-key-revoke').press('Enter');await el('weather-key-confirm-revoke').press('Enter');await key.waitFor();assert.equal(await status.getAttribute('data-state'),'empty')
  await key.fill('SyntheticWeatherTestOnly123');await p.evaluate(()=>window.badReceipt=true);await el('weather-key-save').press('Enter');await el('weather-credentials').getByRole('alert').waitFor();assert.equal(await key.count(),0)
  assert.equal(await p.getByText('bad-secret-from-native',{exact:true}).count(),0)
  await p.evaluate(()=>window.badReceipt=false);await el('weather-credential-reload').press('Enter');await key.waitFor()
  // Explicit provider selection before mounting fixed-host credentials, canceled late old read.
  await p.evaluate(()=>{window.holdRead=true});await switchTo('weatherapi');await p.waitForFunction(()=>!!window.releaseRead)
  await select.selectOption('met-norway');await providerSave.press('Enter');await p.evaluate(()=>window.releaseRead());assert.equal(await el('weather-credentials').count(),0)
  await switchTo('weatherapi');await el('weather-host-save').waitFor();assert.equal(await host.count(),0);assert.equal(await key.count(),0)
  await el('weather-host-save').press('Enter');await key.waitFor()
  await key.fill('SyntheticWeatherTestOnly123');await p.evaluate(()=>{window.holdKey=true;window.releaseKey=null});await el('weather-key-save').press('Enter');await p.waitForFunction(()=>!!window.releaseKey)
  await p.evaluate(()=>{window.lock();window.releaseKey()});await el('weather-credentials').waitFor({state:'detached'})
  await p.evaluate(()=>{window.cap=false;window.remount()});await select.waitFor();assert.equal(await el('weather-credentials').count(),0)
  const invoked=await p.evaluate(()=>window.calls.map(([cmd,args])=>({cmd,args})))
  assert(invoked.every(x=>!x.cmd.includes('_weather_live')&&!x.cmd.includes('_air_live')&&!x.cmd.includes('_probe')))
  assert(!JSON.stringify(invoked).includes('SyntheticWeatherTestOnly123'))
  assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth))
  assert.deepEqual(errors,[]);assert.deepEqual(external,[]);await p.close()
  console.log('PASS weather credential settings, host binding, immediate key clear & stale scope',locale,theme,width,height)
 }
}finally{await browser.close()}
