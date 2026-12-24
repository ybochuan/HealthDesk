import test from 'node:test'
import assert from 'node:assert/strict'
import {checkForecast,presentForecast,staleAt} from '../src/p4-forecast.ts'
import {sample} from './forecast-fixture.mjs'
const now=Date.parse('2026-12-24T23:45:00+08:00')
const fixture=()=>sample('shenzhen',4,now)
const valid=f=>checkForecast(f,'shenzhen',4,now)
test('forecast preserves missing and zero, expires daily at local midnight',()=>{
 const f=fixture()
 assert.ok(valid(f))
 assert.equal(f.current.data.windMS,0)
 assert.equal(f.hourly.data[1].temperatureC,null)
 assert.deepEqual(staleAt(f),{current:now+1800000,hourly:now+3600000,daily:now+900000})
})
test('forecast rejects foreign scope, false issuance, excessive TTL, broken dates and invalid readings',()=>{
 for(const change of [
  f=>f.city='beijing',f=>f.revision++,f=>f.source='live',f=>f.issuedAt=now,
  f=>f.current.expiresAt++,f=>f.daily.receivedAt++,f=>f.hourly.expiresAt=now,
  f=>f.hourly.data.pop(),f=>f.hourly.data.reverse(),f=>f.daily.data[1].at++,
  f=>f.current.data.humidityPct=101,f=>f.current.data.windMS=-1,
  f=>f.daily.data[0].minC=99,f=>f.hourly.data[0].condition='other',
  f=>f.hourly.data[2].temperatureC=NaN
 ]){
  const f=fixture();change(f);assert.equal(valid(f),false,String(change))
 }
})
test('presentation isolates missing products and rejects mixed seconds or invalid dates',()=>{
 const f=fixture()
 for(const key of ['current','hourly','daily']){
  const partial=presentForecast({...f,[key]:null},f.city,f.revision,now)
  assert.deepEqual(partial,{...f,[key]:null})
 }
 f.current.data.at/=1000
 f.hourly.data[0].precipitationMm=-1
 let result=presentForecast(f,f.city,f.revision,now)
 assert.equal(result.current,null)
 assert.equal(result.hourly,null)
 assert.equal(result.daily.data.length,7)
 f.daily.data[0].at+=28800000
 assert.equal(presentForecast(f,f.city,f.revision,now),undefined)
})
test('a malformed product cannot suppress valid siblings or bypass city and revision checks',()=>{
 const f=fixture()
 f.current.data=null
 f.daily.data[3]=null
 const result=presentForecast(f,f.city,f.revision,now)
 assert.equal(result.hourly.data.length,24)
 assert.equal(result.current,null)
 assert.equal(result.daily,null)
 assert.equal(presentForecast(f,'beijing',f.revision,now),undefined)
 assert.equal(presentForecast(f,f.city,f.revision+1,now),undefined)
})
