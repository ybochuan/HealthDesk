import test from 'node:test'
import assert from 'node:assert/strict'
import {checkForecast,staleAt} from '../src/p4-forecast.ts'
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
