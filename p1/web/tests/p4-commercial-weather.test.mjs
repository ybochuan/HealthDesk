import test from 'node:test'
import assert from 'node:assert/strict'
import {parseQuota,parseQuotaStatus,parseCommercialProducts,parseCommercialPreview,parseCommercialResult} from '../src/p4-commercial-weather.ts'
const credential={provider:'qweather',revision:8,host:'publicdemo.qweatherapi.com',keyRevision:2,hasKey:true,cleanupPending:false,needsRevoke:false,runtimeAvailable:false}
const scope={city:'shenzhen',revision:4,providerRevision:3,credential,product:'current'}
const quota={used24h:2,limit24h:120,used31d:8,limit31d:3600}
const preview=()=>({ticket:'4'.repeat(32),provider:'qweather',city:scope.city,revision:4,providerRevision:3,credentialRevision:8,keyRevision:2,recipient:'https://publicdemo.qweatherapi.com',latitude:22.55,longitude:114.07,products:['current'],requests:1,quotaState:'ready',quota:{...quota},expiresInSeconds:90})
const now=Date.parse('2026-12-25T11:33:00+08:00')/1000
const result=()=>({ticket:'4'.repeat(32),provider:'qweather',city:scope.city,revision:4,providerRevision:3,credentialRevision:8,keyRevision:2,product:'current',receivedAt:now,expiresAt:now+1740,validAt:now-60,temperatureC:23,feelsLikeC:null,humidityPct:0,windKmh:0.5,condition:'clear',attempted:1,quota:{...quota,used24h:3,used31d:9}})
test('local quota distinguishes never activated, ready, blocked, and limits; no invented balance',()=>{
 assert.deepEqual(parseQuota(quota),quota)
 for(const state of ['notActivated','blocked'])assert.deepEqual(parseQuotaStatus({state,quota:null}),{state,quota:null})
 assert.deepEqual(parseQuotaStatus({state:'ready',quota}),{state:'ready',quota})
 for(const v of [{state:'blocked',quota},{state:'ready',quota:null},{state:'unknown',quota:null},{state:'ready',quota:{...quota,limit24h:999}},{state:'ready',quota:{...quota,used24h:121}},{state:'ready',quota:{...quota,used24h:11,used31d:9}},{state:'ready',quota:{...quota,used31d:7.5}}])assert.throws(()=>parseQuotaStatus(v))
})
test('preview is exactly one public current QWeather request, no raw endpoint, key, guessed city or revisions',()=>{
 assert.deepEqual(parseCommercialPreview(preview(),scope),preview())
 for(const edit of [p=>p.ticket='0'.repeat(32),p=>p.recipient='https://wrong.qweatherapi.com',p=>p.recipient='https://publicdemo.qweatherapi.com/path',p=>p.provider='weatherapi',p=>p.city='beijing',p=>p.latitude=22.54,p=>p.longitude=113,p=>p.revision++,p=>p.providerRevision++,p=>p.keyRevision++,p=>p.credentialRevision++,p=>p.products=['daily7'],p=>p.requests=2,p=>p.quotaState='blocked',p=>p.quota.used24h=120,p=>p.expiresInSeconds=0,p=>p.expiresInSeconds=121,p=>p.key='secret',p=>p.paths=['raw']]){const p=preview();edit(p);assert.throws(()=>parseCommercialPreview(p,scope))}
 assert.throws(()=>parseCommercialPreview(preview(),{...scope,credential:{...credential,hasKey:false}}))
})
test('result values distinguish zero/null, reject raw strings, stale or mismatched receipt',()=>{
 assert.deepEqual(parseCommercialResult(result(),preview(),now*1000),result())
 for(const edit of [r=>r.ticket='5'.repeat(32),r=>r.provider='weatherapi',r=>r.city='beijing',r=>r.revision++,r=>r.providerRevision++,r=>r.credentialRevision++,r=>r.keyRevision++,r=>r.product='alerts',r=>r.validAt=now-1800,r=>r.validAt=now+1,r=>r.receivedAt=now+1,r=>r.receivedAt*=1000,r=>r.temperatureC=Infinity,r=>r.humidityPct=-1,r=>r.windKmh=-1,r=>r.condition='provider text containing secret',r=>r.rawBody='secret',r=>r.attributions=['unreviewed'],r=>r.attempted=2,r=>delete r.feelsLikeC,r=>r.quota.used24h=0]){
  const r=result();edit(r);assert.throws(()=>parseCommercialResult(r,preview(),now*1000))
 }
})
test('native product capability is exact per provider, empty is unavailable, no duplicates or hidden products',()=>{
 const map={qweather:['current','hourly24','daily7','airCurrent'],weatherapi:['forecast3']}
 assert.deepEqual(parseCommercialProducts(map),map)
 assert.deepEqual(parseCommercialProducts({qweather:[],weatherapi:[]}),{qweather:[],weatherapi:[]})
 for(const b of [{...map,qweather:['forecast3']},{...map,weatherapi:['current']},{...map,qweather:['current','current']},{...map,qweather:['alerts']},{...map,qweather:[] ,hidden:['x']}, {qweather:[]}])assert.throws(()=>parseCommercialProducts(b))
})
const localMidnight=now-(now+28800)%86400,firstHour=now-now%3600
const dayName=seconds=>new Date((seconds+28800)*1000).toISOString().slice(0,10)
const metricHour=(at)=>({at,temperatureC:0,feelsLikeC:null,humidityPct:0,windKmh:0.5,precipitationMm:null,uvIndex:0,condition:null})
function scopeFor(product){return {...scope,product}}
function previewFor(product){return {...preview(),products:[product]}}
function baseFor(product){return Object.fromEntries(Object.entries({...result(),product}).filter(([key])=>!['validAt','temperatureC','feelsLikeC','humidityPct','windKmh','condition'].includes(key)))}
function hourly(){return {...baseFor('hourly24'),expiresAt:Math.min(now+3600,firstHour+3600),issuedAt:null,requested:24,returned:2,rows:[metricHour(firstHour),metricHour(firstHour+3600)]}}
function daily(){return {...baseFor('daily7'),expiresAt:Math.min(now+21600,localMidnight+86400),issuedAt:null,requested:7,returned:1,rows:[{localDay:dayName(localMidnight),startAt:localMidnight,endExclusive:localMidnight+86400,minC:null,maxC:0,precipitationMm:null}]}}
function air(){return {...baseFor('airCurrent'),expiresAt:now+900,issuedAt:null,validAt:null,cnMeeAqi:0,cnMee1hAqi:null,pm25UgM3:0,pm10UgM3:null}}
test('one selected QWeather product; actual hourly/day counts, timestamps, no fabricated precipitation or AQI',()=>{
 for(const [product,fixture] of [['hourly24',hourly],['daily7',daily],['airCurrent',air]]){
  const p=parseCommercialPreview(previewFor(product),scopeFor(product));assert.deepEqual(p.products,[product])
  const r=fixture();assert.deepEqual(parseCommercialResult(r,p,now*1000),r)
  assert.throws(()=>parseCommercialResult(r,p, r.expiresAt*1000))
  assert.throws(()=>parseCommercialPreview(previewFor(product),scopeFor('current')))
  assert.throws(()=>parseCommercialResult(r,preview(),now*1000))
 }
 for(const update of [r=>r.rows[1].at++,r=>r.returned=24,r=>r.requested=25,r=>r.issuedAt=now,r=>r.rows[0].at=firstHour-3600,r=>r.rows[0].uvIndex=16,r=>r.rows[0].temperatureC=NaN,r=>r.rows[0].condition='raw']){const r=hourly();update(r);assert.throws(()=>parseCommercialResult(r,previewFor('hourly24'),now*1000))}
 for(const update of [r=>r.rows[0].localDay='2026-11-12',r=>r.rows[0].endExclusive++,r=>r.rows[0].minC=1,r=>r.rows[0].precipitationMm=0,r=>r.returned=7]){const r=daily();update(r);assert.throws(()=>parseCommercialResult(r,previewFor('daily7'),now*1000))}
 for(const update of [r=>r.validAt=now,r=>r.issuedAt=now,r=>r.cnMeeAqi=2.5,r=>r.cnMee1hAqi=501,r=>r.pm25UgM3=-1,r=>r.pollen=0]){const r=air();update(r);assert.throws(()=>parseCommercialResult(r,previewFor('airCurrent'),now*1000))}
})
const weatherScope={...scope,product:'forecast3',credential:{...credential,provider:'weatherapi',host:'api.weatherapi.com'}}
function weatherPreview(){return {...preview(),provider:'weatherapi',products:['forecast3'],recipient:'https://api.weatherapi.com'}}
function weatherForecast(){return {...baseFor('forecast3'),provider:'weatherapi',expiresAt:Math.min(now+900,localMidnight+86400,now+1740),issuedAt:null,requested:3,returned:2,currentUpdatedAt:now-60,
 current:{temperatureC:0,feelsLikeC:null,humidityPct:50,windKmh:0,conditionCode:9999},
 days:[{localDay:dayName(localMidnight),dateEpoch:localMidnight,minC:0,maxC:20,precipitationMm:0,hours:[]},
 {localDay:dayName(localMidnight+2*86400),dateEpoch:localMidnight+2*86400+28800,minC:null,maxC:null,precipitationMm:null,hours:[{at:localMidnight+2*86400,temperatureC:1,feelsLikeC:null,humidityPct:null,windKmh:null,precipitationMm:null,conditionCode:null}]}]}}
test('WeatherAPI only the free 3-day descriptor, actual gaps and source epoch preserved; no fake current or extra products',()=>{
 const p=parseCommercialPreview(weatherPreview(),weatherScope),r=weatherForecast()
 assert.deepEqual(parseCommercialResult(r,p,now*1000),r)
 const stale=weatherForecast();stale.currentUpdatedAt=now-1800;stale.current=null;assert.deepEqual(parseCommercialResult(stale,p,now*1000),stale)
 assert.throws(()=>parseCommercialPreview(weatherPreview(),scopeFor('current')))
 for(const update of [y=>y.currentUpdatedAt=now-86401,y=>y.currentUpdatedAt=now-1800,y=>y.current=null,y=>y.current.conditionCode=100,y=>y.current.windKmh=541,y=>y.days[1].dateEpoch++,y=>y.days[1].localDay=dayName(localMidnight+86400),y=>y.days[1].hours[0].at++,y=>y.days.reverse(),y=>y.days[1].hours[0].conditionCode=-1,y=>y.requested=7,y=>y.returned=3,y=>y.alerts=[]]){
  const y=weatherForecast();update(y);assert.throws(()=>parseCommercialResult(y,p,now*1000))
 }
})
