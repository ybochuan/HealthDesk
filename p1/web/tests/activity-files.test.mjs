import test from 'node:test'
import assert from 'node:assert/strict'
import * as parser from '../src/tcx.ts'

// Bit-at-a-time FIT CRC, independent of the decoder.
function fixture(){
 const body=[
  64,0,0,0,0,1,0,1,0, 0,4,
  65,0,0,20,0,6,253,4,134,3,1,2,4,1,2,5,4,134,6,2,132,7,2,132,
  1,0,0,0,64,120,0,0,0,0,0,196,9,200,0,
  1,60,0,0,64,255,90,152,58,0,0,255,255,0,0,
  66,0,0,19,0,3,2,4,134,7,4,134,9,4,134,
  2,0,0,0,64,96,234,0,0,152,58,0,0
 ]
 const bytes=[12,16,0,0,body.length,0,0,0,46,70,73,84,...body]
 let crc=0
 for(const b of bytes){
  crc^=b
  for(let i=0;i<8;i++)crc=crc&1?(crc>>>1)^0xa001:crc>>>1
 }
 return Uint8Array.from([...bytes,crc&255,crc>>>8])
}
test('FIT records preserve SI scales, timestamp, invalid sentinels and explicit zero',()=>{
 const file=fixture()
 const row=parser.parseFit?.(file.buffer)
 assert.equal(row?.laps[0].metres,'150')
 assert.equal(row.laps[0].seconds,'60')
 assert.equal(row.points[0].time,new Date(Date.UTC(1989,11,31)+1073741824000).toISOString())
 assert.deepEqual(row.points.map(p=>[p.hr,p.speed,p.cadence,p.power]),[[120,2.5,0,200],[undefined,undefined,90,0]])
 assert.deepEqual(parser.parseFit(file.buffer),row)
})
test('FIT rejects truncated or corrupted data',()=>{
 const file=fixture()
 assert.throws(()=>parser.parseFit?.(file.slice(0,-1).buffer))
 file[35]^=1
 assert.throws(()=>parser.parseFit(file.buffer))
})
