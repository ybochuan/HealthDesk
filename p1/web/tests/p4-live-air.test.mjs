import test from 'node:test'
import assert from 'node:assert/strict'
import {parseDevice,readDeviceView} from '../src/p4-settings.ts'
import {parseAirPreview,presentAir} from '../src/p4-air-live.ts'
const constants={attribution:'CAMS global atmospheric composition forecasts (Copernicus Atmosphere Monitoring Service), via Open-Meteo; city locations: GeoNames (rounded).',sourceDocs:'https://open-meteo.com/en/docs/air-quality-api',termsUrl:'https://open-meteo.com/en/terms'}
const now=Date.parse('2026-12-25T11:33:00+08:00')/1000
const validAt=now-now%3600
const city='shenzhen',revision=8
const scope={city,revision}
const path='/v1/air-quality?latitude=22.55&longitude=114.07&domains=cams_global&current=us_aqi,pm2_5,pm10,grass_pollen&timezone=Asia%2FShanghai&timeformat=unixtime'
const preview=()=>({...scope,...constants,ticket:'3'.repeat(32),recipient:'https://air-quality-api.open-meteo.com',latitude:22.55,longitude:114.07,requests:1,paths:[path],basis:'model_estimate',scale:'US-AQI',pollenCoverage:'unsupported_region'})
const packet=()=>({...scope,...constants,source:'open-meteo-air',issuedAt:null,receivedAt:now,expiresAt:validAt+3600,air:{validAt,basis:'model_estimate',scale:'US-AQI',usAqi:0,pm25UgM3:null,pm10UgM3:0.75,grassPollenGrainsM3:null,pollenCoverage:'unsupported_region'}})
test('air preview requires exact fixed public point, one recipient, variables, model/scale, and source disclosures',()=>{
 assert.deepEqual(parseAirPreview(preview(),city,revision),preview())
 for(const update of [p=>p.recipient='https://api.open-meteo.com',p=>p.paths[0]+='&x=1',p=>p.city='beijing',p=>p.revision++,p=>p.requests=2,p=>p.latitude=22.01,p=>p.ticket='0'.repeat(32),p=>p.basis='observation',p=>p.scale='CN-AQI',p=>p.attribution='',p=>p.pollenCoverage='available',p=>p.termsUrl='https://other.test',p=>p.extra='raw']){const p=preview();update(p);assert.throws(()=>parseAirPreview(p,city,revision))}
})
test('air packet preserves zero/null and rejects source, scale, fake pollen and timestamp mismatches',()=>{
 assert.deepEqual(presentAir(packet(),city,revision,now*1000),packet())
 for(const update of [p=>p.air.usAqi=-1,p=>p.air.pm25UgM3=Infinity,p=>p.air.pm10UgM3=1000001,p=>p.air.grassPollenGrainsM3=0,p=>p.air.pollenCoverage='available',p=>p.air.scale='CN-AQI',p=>p.air.basis='observation',p=>delete p.air.pm25UgM3,p=>p.air.validAt++,p=>p.expiresAt++,p=>p.receivedAt++,p=>p.source='synthetic',p=>p.issuedAt=now,p=>p.city='beijing',p=>p.revision++,p=>p.termsUrl='https://unknown',p=>p.alerts=[]]){const p=packet();update(p);assert.throws(()=>presentAir(p,city,revision,now*1000))}
})
const defaultDevice={...scope,weatherEnabled:true,networkPaused:false,autoLocate:false,notifyAlerts:false,favorites:[],refresh:'manual',weatherRuntimeAvailable:false,locationRuntimeAvailable:false,alertRuntimeAvailable:false}
test('air is independently gated and default settings never probe it',async()=>{
 assert.deepEqual(await readDeviceView(defaultDevice,()=>assert.fail(),()=>assert.fail()),defaultDevice)
 const air={...defaultDevice,airRuntimeAvailable:true}
 assert.throws(()=>parseDevice(air))
 assert.deepEqual(await readDeviceView(air,()=>assert.fail(),async()=>true),air)
 assert.throws(()=>parseDevice({...air,airRuntimeAvailable:'true'},false,true))
 assert.throws(()=>parseDevice({...air,airRuntimeAvailable:false},false,true))
 for(const cap of [false,'true',null])await assert.rejects(readDeviceView(air,()=>assert.fail(),async()=>cap))
})
