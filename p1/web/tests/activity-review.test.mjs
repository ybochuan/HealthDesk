import test from 'node:test'
import assert from 'node:assert/strict'
import {fitBytes,fixture} from './fixtures/activity-fit.mjs'
import {parseFit,plotMetric} from '../src/activity-files.ts'

const body=()=>Array.from(fixture().slice(12,-2))
for(const message of [18,19]){
 test('FIT trailing summaries split samples at the next '+(message===18?'session':'lap'),()=>{
  const data=body()
  const def=data.indexOf(66)
  data[def+3]=message
  data.push(2,60,0,0,64,96,234,0,0,152,58,0,0)
  const {points}=parseFit(fitBytes(data).buffer)
  assert.deepEqual(plotMetric(points,'power').runs.map(run=>run.length),[1,1])
 })
}
test('FIT timer stop and restart break the power line even within one lap',()=>{
 const data=body()
 data.splice(data.indexOf(66)-15,0,67,0,0,21,0,2,0,1,0,1,1,0,3,0,1,3,0,0)
 const {points}=parseFit(fitBytes(data).buffer)
 assert.deepEqual(plotMetric(points,'power').runs.map(run=>run.length),[1,1])
})
test('FIT rejects reserved definition flag even with valid CRC',()=>{
 const data=body()
 data[0]|=16
 assert.throws(()=>parseFit(fitBytes(data).buffer))
})
test('sub-millisecond samples retain their relative time and offset',()=>{
 const points=['00.0001Z','00.0003Z','00.0009+00:00'].map(time=>({time:'2026-01-01T00:00:'+time,segment:0,power:30}))
 assert.deepEqual(plotMetric(points,'power').runs.map(r=>r.map(p=>p.x)),[[0,0.25,1]])
})
for(const message of [18,19]){
 test('FIT inline summary '+message+' separates records without next start',()=>{
  const data=body()
  const tail=data.splice(data.indexOf(66))
  tail[3]=message
  data.splice(data.length-15,0,...tail)
  const {points}=parseFit(fitBytes(data).buffer)
  assert.deepEqual(plotMetric(points,'power').runs.map(run=>run.length),[1,1])
 })
}
