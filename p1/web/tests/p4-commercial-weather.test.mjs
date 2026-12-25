import test from 'node:test'
import assert from 'node:assert/strict'
import {parseQuota,parseQuotaStatus,parseCommercialPreview,parseCommercialResult} from '../src/p4-commercial-weather.ts'
const credential={provider:'qweather',revision:8,host:'publicdemo.qweatherapi.com',keyRevision:2,hasKey:true,cleanupPending:false,needsRevoke:false,runtimeAvailable:false}
const scope={city:'shenzhen',revision:4,providerRevision:3,credential}
const quota={used24h:2,limit24h:120,used31d:8,limit31d:3600}
const preview=()=>({ticket:'4'.repeat(32),provider:'qweather',city:scope.city,revision:4,providerRevision:3,credentialRevision:8,keyRevision:2,recipient:'https://publicdemo.qweatherapi.com',latitude:22.55,longitude:114.07,products:['current'],requests:1,quotaState:'ready',quota:{...quota},expiresInSeconds:90})
const now=Date.parse('2026-12-25T11:33:00+08:00')/1000
const result=()=>({provider:'qweather',city:scope.city,revision:4,providerRevision:3,credentialRevision:8,keyRevision:2,product:'current',receivedAt:now,validAt:now-60,temperatureC:23,feelsLikeC:null,humidityPct:0,windKmh:0.5,condition:'clear',attempted:1,quota:{...quota,used24h:3,used31d:9}})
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
 for(const edit of [r=>r.provider='weatherapi',r=>r.city='beijing',r=>r.revision++,r=>r.providerRevision++,r=>r.credentialRevision++,r=>r.keyRevision++,r=>r.product='alerts',r=>r.validAt=now-1800,r=>r.validAt=now+1,r=>r.receivedAt=now+1,r=>r.receivedAt*=1000,r=>r.temperatureC=Infinity,r=>r.humidityPct=-1,r=>r.windKmh=-1,r=>r.condition='provider text containing secret',r=>r.rawBody='secret',r=>r.attributions=['unreviewed'],r=>r.attempted=2,r=>delete r.feelsLikeC,r=>r.quota.used24h=0]){
  const r=result();edit(r);assert.throws(()=>parseCommercialResult(r,preview(),now*1000))
 }
})
