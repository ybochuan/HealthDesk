import test from 'node:test'
import assert from 'node:assert/strict'
import {sample} from './forecast-fixture.mjs'
import {presentForecast} from '../src/p4-forecast.ts'
import {parseDevice,readDeviceView} from '../src/p4-settings.ts'
const n=Date.now(),city='shenzhen',rev=7,f=sample(city,rev,n)
test('real and synthetic forecasts require the exact source selected by the caller',()=>{
 const result={...f,source:'open-meteo'}
 assert.equal(presentForecast(result,city,rev,n),undefined)
 assert.equal(presentForecast(f,city,rev,n,'open-meteo'),undefined)
 assert.deepEqual(presentForecast(result,city,rev,n,'open-meteo'),result)
 assert.equal(presentForecast({...result,alerts:{source:'synthetic'}},city,rev,n,'open-meteo'),undefined)
 assert.equal(presentForecast(result,city,rev+1,n,'open-meteo'),undefined)
})
const device={revision:rev,weatherEnabled:true,networkPaused:false,city,autoLocate:false,notifyAlerts:false,favorites:[],refresh:'manual',weatherRuntimeAvailable:false,locationRuntimeAvailable:false,alertRuntimeAvailable:false}
test('a setting is not a capability; default device reads do not probe or need the live command',async()=>{
 assert.deepEqual(await readDeviceView(device,()=>assert.fail()),device)
 const enabled={...device,weatherRuntimeAvailable:true}
 assert.throws(()=>parseDevice(enabled))
 for(const cap of [false,'true',null])await assert.rejects(readDeviceView(enabled,async()=>cap))
 assert.deepEqual(await readDeviceView(enabled,async()=>true),enabled)
})
