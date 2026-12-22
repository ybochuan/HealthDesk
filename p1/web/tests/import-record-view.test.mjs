import test from 'node:test'
import assert from 'node:assert/strict'
import {readFile} from 'node:fs/promises'
import {describeImportedRecord} from '../src/import-record-view.ts'
const fixtures=JSON.parse(await readFile(new URL('../../../p0/fixtures/mobile-ingest-r0/golden.json',import.meta.url)))
const get=id=>fixtures.find(f=>f.id===id)
function describe(id){const f=get(id);return describeImportedRecord(f.batch.events[0],{projection_version:1,iana_tzdb:'2026f',view:f.projection})}
const field=(list,key)=>list.find(f=>f.key===key)?.value
test('preserve source decimals alongside only the native projected value, not a float conversion',()=>{
 const q=describe('weight')
 assert.equal(q.kind,'weight');assert.equal(field(q.values,'rawValue'),'60125.00');assert.equal(field(q.values,'unit'),'g')
 assert.equal(field(q.projected,'kilograms'),'60.125')
 assert.equal(q.times[0].utc,'2026-02-12T01:02:03.000Z');assert.equal(q.times[0].offset,480)
 assert.equal(field(q.meta,'sourceApp'),'test.logger')
 assert.equal(describeImportedRecord(get('weight').batch.events[0],null).projected.length,0)
})
test('missing stays null, zero remains zero, unknown zone is not the host timezone; stage gaps are not filled',()=>{
 assert.equal(field(describe('missing-weight').values,'rawValue'),null)
 assert.equal(describe('missing-weight').times[0].offset,null)
 assert.equal(field(describe('steps-spring').values,'rawValue'),0)
 assert.equal(field(describe('steps-fall').values,'rawValue'),null)
 assert.equal(describe('sleep').stages.length,get('sleep').batch.events[0].payload.stages.length)
 assert.equal(describe('sleep-unknown').stages,null)
 assert.equal(field(describe('sleep-unknown').projected,'recordDate'),null)
})
