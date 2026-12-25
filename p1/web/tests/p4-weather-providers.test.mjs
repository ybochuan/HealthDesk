import test from 'node:test'
import assert from 'node:assert/strict'
import {providerIds,parseProviderBook,providerReceipt,canUseOpenMeteo,readProviderBook,providerDirectory} from '../src/p4-weather-providers.ts'
const stamp={revision:4,provider:'open-meteo',providers:[
 ['open-meteo','Open-Meteo','personalDebugCandidate','paidOrSelfHosted','nonePersonal',true,true],
 ['qweather','QWeather','notConnected','conditional','keyAndHost',false,false],
 ['visual-crossing','Visual Crossing','notConnected','conditional','projectKey',false,false],
 ['met-norway','MET Norway','notConnected','conditional','identifiedClient',false,false],
 ['weatherapi','WeatherAPI','notConnected','conditional','projectKey',false,false]
].map(([id,name,status,commercialUse,credentials,forecastRuntimeAvailable,airRuntimeAvailable])=>({id,name,status,commercialUse,credentials,forecastRuntimeAvailable,airRuntimeAvailable,docsUrl:'https://docs.example/',termsUrl:'https://terms.example/'}))}
const book=()=>structuredClone(stamp)
test('exact five providers, fixed runtime flags and safe local directory links',()=>{
 const value=parseProviderBook(book())
 assert.deepEqual(providerIds,['qweather','visual-crossing','met-norway','weatherapi','open-meteo'])
 assert.deepEqual(value.providers.map(x=>x.id),providerIds)
 assert.deepEqual(providerDirectory.map(x=>x.id),providerIds)
 assert.equal(canUseOpenMeteo(value,'forecast'),true)
 assert.equal(canUseOpenMeteo(value,'air'),true)
 assert.equal(value.providers[0].docsUrl,undefined)
 for(const edit of [b=>b.provider='unknown',b=>b.revision=-1,b=>b.providers.pop(),b=>b.providers[1].id=b.providers[0].id,b=>b.providers[1].forecastRuntimeAvailable=true,b=>b.providers[0].status='notConnected',b=>b.providers[1].status='online',b=>b.providers[1].credentials='bearerKey',b=>b.providers[0].commercialUse='conditional',b=>b.providers[0].extraKey='secret',b=>b.providers[0].docsUrl='javascript:evil']){const b=book();edit(b);assert.throws(()=>parseProviderBook(b))}
 assert.ok(providerDirectory.every(x=>x.docs.startsWith('https://')&&x.terms.startsWith('https://')&&x.quota.zh&&x.quota.en))
})
test('selecting another source blocks all live queries instead of falling back',()=>{
 const raw=book();raw.provider='qweather';raw.revision++
 const receipt=providerReceipt(raw,4,'qweather')
 assert.equal(canUseOpenMeteo(receipt,'forecast'),false)
 assert.equal(canUseOpenMeteo(receipt,'air'),false)
 assert.throws(()=>providerReceipt(raw,4,'met-norway'))
 assert.throws(()=>providerReceipt(raw,5,'qweather'))
 // A strict native legacy=false may retain the prior compile-gated capability.
 assert.equal(canUseOpenMeteo(null,'forecast'),true)
})
test('missing capability is not guessed and forged availability errors instead of fetching',async()=>{
 assert.equal(await readProviderBook(async()=>false,()=>assert.fail()),null)
 for(const v of ['true',null,undefined])await assert.rejects(readProviderBook(async()=>v,()=>assert.fail()))
 assert.deepEqual(await readProviderBook(async()=>true,async()=>book()),parseProviderBook(book()))
 await assert.rejects(readProviderBook(async()=>true,async()=>({provider:'open-meteo'})))
})

test('commercial product capability never changes the ordinary saved provider book',async()=>{
 const {parseCommercialProducts}=await import('../src/p4-commercial-weather.ts')
 const capabilities=parseCommercialProducts({qweather:['current','hourly24','daily7','airCurrent'],weatherapi:['forecast3']})
 assert.equal(capabilities.qweather.length,4)
 assert.deepEqual(capabilities.weatherapi,['forecast3'])
 const before=parseProviderBook(book())
 assert.equal(before.provider,'open-meteo')
 assert.deepEqual(before.providers.filter(p=>p.id==='qweather'||p.id==='weatherapi').map(p=>[p.id,p.status,p.forecastRuntimeAvailable,p.airRuntimeAvailable]),[['qweather','notConnected',false,false],['weatherapi','notConnected',false,false]])
 assert.throws(()=>parseCommercialProducts({qweather:['current'],weatherapi:['current']}))
 assert.throws(()=>parseCommercialProducts({qweather:['current','current'],weatherapi:[]}))
 assert.throws(()=>parseCommercialProducts({qweather:[],weatherapi:['forecast3'],available:true}))
})
