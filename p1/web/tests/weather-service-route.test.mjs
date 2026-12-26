import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
const api=await import('../src/weather-service-route.ts').catch(e=>{if(e.code==='ERR_MODULE_NOT_FOUND'&&e.url?.endsWith('/src/weather-service-route.ts'))return {};throw e})
const missing=()=>assert.fail('application weather route implementation missing')
const {parseClosedWeatherServiceCapabilities=missing,parseLegacyWeatherStatus=missing,readLocalWeatherDevice=missing,readClosedWeatherServiceCapabilities=missing}=api
const cap=()=>({schemaVersion:1,mode:'disabled',runtimeAvailable:false,actualAuthorization:false,policyRevision:null,allowedProviders:[],allowedCities:[],allowedProducts:[],display:false,operationalCache:false,archiveNew:false,privateBackup:false,authorizedFamilyRestore:false,derivedExport:false,reason:'not-connected'})
const legacy=()=>({schemaVersion:1,cleanupAvailable:false,providers:[{providerId:'qweather',state:'bound-metadata'},{providerId:'weatherapi',state:'cleanup-pending'}]})
const oldDevice=()=>({revision:7,weatherEnabled:true,autoLocate:true,notifyAlerts:true,networkPaused:false,city:'shenzhen',favorites:['beijing'],refresh:'m60',weatherRuntimeAvailable:true,airRuntimeAvailable:true,locationRuntimeAvailable:true,alertRuntimeAvailable:false})
test('production Desk routes only the application weather settings and workbench, not legacy direct wrappers',()=>{
 const root=new URL('../src/',import.meta.url)
 const desk=fs.readFileSync(new URL('Desk.vue',root),'utf8')
 assert.match(desk,/import P4DevicePanel from '\.\/P4ApplicationWeatherDevicePanel\.vue'/)
 assert.match(desk,/import P4WeatherWorkbench from '\.\/P4ApplicationWeatherWorkbench\.vue'/)
 for(const name of ['P4ApplicationWeatherDevicePanel.vue','P4ApplicationWeatherWorkbench.vue','P4WeatherServiceRoute.vue']){
  const source=fs.readFileSync(new URL(name,root),'utf8')
  assert.doesNotMatch(source,/import .*P4(?:WeatherProviders|WeatherCredentials|LiveForecast|LiveAir|CommercialWeather|LocationPanel)\.vue/)
  assert.doesNotMatch(source,/invoke\(['"](?:prepare_p4_weather|start_p4_weather|p4_weather_live_available|p4_air_live_available|p4_commercial_weather|p4_weather_credential|p4_save_weather_|p4_weather_legacy_prepare|p4_weather_legacy_confirm)/)
 }
})
test('accept exact native closed DTO only: fake positive flags, unsupported schemas, unknown fields or provider list never enable',()=>{
 const x=cap()
 assert.deepEqual(parseClosedWeatherServiceCapabilities(x),x)
 assert.equal(parseClosedWeatherServiceCapabilities({...x,reason:'window-unavailable'}).reason,'window-unavailable')
 for(const mutate of [v=>v.schemaVersion=2,v=>v.mode='available',v=>v.runtimeAvailable=true,v=>v.actualAuthorization=true,v=>v.policyRevision='copied-old',v=>v.allowedProviders=['qweather'],v=>v.allowedCities=['shenzhen'],v=>v.allowedProducts=['current'],v=>v.display=true,v=>v.operationalCache=true,v=>v.archiveNew=true,v=>v.privateBackup=true,v=>v.authorizedFamilyRestore=true,v=>v.derivedExport=true,v=>v.reason='unknown',v=>v.quotaRemaining=500,v=>delete v.mode]){
  const wrong=cap();mutate(wrong);assert.equal(parseClosedWeatherServiceCapabilities(wrong),null)
 }
 assert.equal(parseClosedWeatherServiceCapabilities(null),null)
})
test('missing/throwing local discovery reports unknown, not fallback to any old provider',async()=>{
 assert.deepEqual(await readClosedWeatherServiceCapabilities(async()=>cap()),cap())
 assert.equal(await readClosedWeatherServiceCapabilities(async()=>{throw {code:'internal.unavailable',raw:'synthetic-should-not-display'}}),null)
 assert.equal(await readClosedWeatherServiceCapabilities(async()=>({available:true})),null)
})
test('legacy metadata is exact, closed and no credential material or enabled cleanup is accepted',()=>{
 assert.deepEqual(parseLegacyWeatherStatus(legacy()),legacy())
 const x=legacy();x.providers.reverse();assert.deepEqual(parseLegacyWeatherStatus(x),legacy())
 for(const state of ['unavailable','absent','configured','bound-metadata','cleanup-pending','unknown']){
  const y=legacy();y.providers[0].state=state;assert.equal(parseLegacyWeatherStatus(y).providers[0].state,state)
 }
 for(const mutate of [v=>v.schemaVersion=2,v=>v.cleanupAvailable=true,v=>v.providers.pop(),v=>v.providers[1].providerId='qweather',v=>v.providers[0].providerId='visual-crossing',v=>v.providers[0].state='os-verified',v=>v.providers[0].host='fixture.invalid',v=>v.providers[0].key='synthetic-forbidden',v=>v.accountId='synthetic-forbidden']){
  const v=legacy();mutate(v);assert.equal(parseLegacyWeatherStatus(v),null)
 }
})
test('old true live/air/location bits are metadata discarded, but device preferences retain local city/favorites/refresh and exact CAS',async()=>{
 const old=oldDevice();const value=readLocalWeatherDevice(old)
 assert.deepEqual(value,{revision:7,weatherEnabled:true,autoLocate:true,notifyAlerts:true,networkPaused:false,city:'shenzhen',favorites:['beijing'],refresh:'m60',weatherRuntimeAvailable:false,locationRuntimeAvailable:false,alertRuntimeAvailable:false})
 value.favorites.push('shenzhen');assert.deepEqual(old.favorites,['beijing'])
 for(const mutate of [v=>v.weatherRuntimeAvailable='true',v=>v.airRuntimeAvailable='false',v=>v.airRuntimeAvailable=null,v=>v.locationRuntimeAvailable='true',v=>v.alertRuntimeAvailable=true,v=>v.city='other',v=>v.memberId='synthetic-forbidden']){
  const bad=oldDevice();mutate(bad);assert.throws(()=>readLocalWeatherDevice(bad))
 }
})

test('actual shared-mode air-candidate false bit is valid local metadata but never grants access',()=>{
 const old=oldDevice()
 const actual={...old,weatherRuntimeAvailable:false,airRuntimeAvailable:false,locationRuntimeAvailable:false}
 const projected=readLocalWeatherDevice(actual)
 assert.deepEqual(projected,readLocalWeatherDevice(old))
 assert.equal(projected.weatherRuntimeAvailable,false)
 assert.equal(projected.locationRuntimeAvailable,false)
 assert.equal(Object.hasOwn(projected,'airRuntimeAvailable'),false)
 const absent={...actual};delete absent.airRuntimeAvailable
 assert.deepEqual(readLocalWeatherDevice(absent),projected)
})
