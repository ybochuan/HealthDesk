import test from 'node:test'
import assert from 'node:assert/strict'
import {isCredentialProvider,validWeatherHost,validWeatherKey,parseWeatherCredential,hostReceipt,keyReceipt,readWeatherCredential} from '../src/p4-weather-credentials.ts'
const provider='qweather'
const fixture=()=>({provider,revision:1,host:'sample.qweatherapi.com',keyRevision:0,hasKey:false,cleanupPending:false,needsRevoke:false,runtimeAvailable:false})
test('exact supported provider and bare canonical reviewed hostname only',()=>{
 for(const host of ['x.qweatherapi.com','x.y1.qweatherapi.com'])assert.ok(validWeatherHost('qweather',host))
 for(const host of ['https://x.qweatherapi.com','x.qweatherapi.com:443','x.qweatherapi.com/a','x.qweatherapi.com.','x.qweatherapi.com\n','X.qweatherapi.com','qweatherapi.com','x.y.z.qweatherapi.com','a-b.qweatherapi.com','x.qweatherapi.com@evil.org','api.weatherapi.com'])assert.equal(validWeatherHost('qweather',host),false,host)
 assert.ok(validWeatherHost('weatherapi','api.weatherapi.com'));assert.equal(validWeatherHost('weatherapi','x.weatherapi.com'),false)
 assert.ok(validWeatherKey('aB012'));assert.ok(validWeatherKey('x'.repeat(128)));for(const v of ['', ' spaces','a\nb','a\n','汉字','a&b','a%b','a?b','a#b','a=b','a-b','x'.repeat(129)])assert.equal(validWeatherKey(v),false)
 assert.equal(isCredentialProvider('visual-crossing'),false)
})
test('native profile strict whitelist, no raw credentials or fake runtime status',()=>{
 assert.deepEqual(parseWeatherCredential(fixture(),provider),fixture())
 assert.deepEqual(parseWeatherCredential({ ...fixture(),revision:0,host:null},provider),{...fixture(),revision:0,host:null})
 assert.deepEqual(parseWeatherCredential({...fixture(),revision:0,provider:'weatherapi',host:'api.weatherapi.com'},'weatherapi'),{...fixture(),revision:0,provider:'weatherapi',host:'api.weatherapi.com'})
 for(const update of [p=>p.key='secret',p=>p.endpoint='https://evil.org',p=>p.host='bad.com',p=>p.runtimeAvailable=true,p=>p.keyRevision=-1,p=>p.provider='weatherapi',p=>p.hasKey=true,p=>p.revision=0,p=>p.host=null]){
  const p=fixture();update(p);assert.throws(()=>parseWeatherCredential(p,provider))
 }
})
test('native host/key mutation receipt must bind unchanged host/identity/revisions and safe status',()=>{
 const before=fixture(),host='new.qweatherapi.com'
 const after={...before,revision:2,host}
 assert.deepEqual(hostReceipt(after,before,host),after)
 assert.throws(()=>hostReceipt({...after,keyRevision:1},before,host))
 assert.throws(()=>hostReceipt({...after,host:'bad.com'},before,host))
 const key={...after,keyRevision:1,hasKey:true}
 assert.deepEqual(keyReceipt(key,after,true),key)
 assert.throws(()=>keyReceipt({...key,keyRevision:0},after,true))
 assert.throws(()=>keyReceipt({...key,host:before.host},after,true))
 assert.throws(()=>keyReceipt({...key,revision:3},after,true))
 assert.throws(()=>keyReceipt({...key,hasKey:false},after,true))
 const revoked={...key,keyRevision:2,hasKey:false}
 assert.deepEqual(keyReceipt(revoked,key,false),revoked)
})
test('strict native credential config capability, false must never attempt credential read',async()=>{
 assert.equal(await readWeatherCredential(provider,async()=>false,()=>assert.fail()),null)
 for(const v of ['true',undefined,null])await assert.rejects(readWeatherCredential(provider,async()=>v,()=>assert.fail()))
 assert.deepEqual(await readWeatherCredential(provider,async()=>true,async()=>fixture()),fixture())
})
