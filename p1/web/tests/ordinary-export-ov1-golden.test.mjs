import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import {facts,scope,numbered} from '../src/visit.ts'
import {messages} from '../src/messages.ts'
const fixture=JSON.parse(fs.readFileSync(new URL('../../../docs/p4/evidence/ordinary-export-ov1-golden.json',import.meta.url),'utf8'))
const fields=['visitRef','visitDate','time','visitZone','metric','visitValue','labUnit','context','visitSource','visitRelated','note']
test('OV1 native projection golden remains the existing bilingual ordinary visit display contract',()=>{
 const notes=new Set([fixture.originals.find(e=>e.kind==='weight').id+'@1',fixture.planId])
 for(const locale of ['zh','en'])for(const named of [false,true]){
  const t=k=>messages[locale][k]
  const rows=numbered(scope(facts(fixture.session,t,fixture.from,fixture.to),fixture.from,fixture.to,fixture.categories),notes)
  const actual={headers:[...fields,...named?['memberName']:[]].map(t),rows:rows.map(r=>[r.ref,r.date,r.time,r.zone,r.metric,r.value,r.unit,r.context,r.source,r.related,r.note,...named?[fixture.memberName]:[]])}
  const expected=fixture.outputs[locale+(named?'Named':'Anonymous')]
  assert.deepEqual(actual,expected)
  assert.equal(actual.rows.length,8)
  assert.doesNotMatch(JSON.stringify(actual),/source-secret|not-selected/)
 }
})
test('ordinary visit uses only registered native projection commands',()=>{
 const main=fs.readFileSync(new URL('../../core/src/main.rs',import.meta.url),'utf8')
 const visit=fs.readFileSync(new URL('../src/Visit.vue',import.meta.url),'utf8')
 for(const command of ['ordinary_export_catalog','prepare_export','commit_export','cancel_export']){
  assert.ok(main.slice(main.indexOf('generate_handler!')).includes(command+','))
  assert.ok(visit.includes("'"+command+"'"))
 }
 assert.doesNotMatch(visit,/export_snapshot|data:request/)
})
test('OV2 temporal native-session golden preserves source selection, DST, day ownership and routine projection',()=>{
 const fixture=JSON.parse(fs.readFileSync(new URL('../../../docs/p4/evidence/ordinary-export-ov2-temporal-golden.json',import.meta.url),'utf8'))
 for(const locale of ['zh','en'])for(const named of [false,true]){
  const t=k=>messages[locale][k]
  const rows=numbered(scope(facts(fixture.session,t,fixture.from,fixture.to),fixture.from,fixture.to,fixture.categories),new Set(fixture.notes))
  const actual={headers:[...fields,...named?['memberName']:[]].map(t),rows:rows.map(r=>[r.ref,r.date,r.time,r.zone,r.metric,r.value,r.unit,r.context,r.source,r.related,r.note,...named?[fixture.memberName]:[]])}
  assert.deepEqual(actual,fixture.outputs[locale+(named?'Named':'Anonymous')])
  assert.equal(actual.rows.length,6)
  assert.doesNotMatch(JSON.stringify(actual),/hidden-src|Manual source should be optional/)
 }
})
test('OV2 complete native-session golden preserves all 14 ordinary categories, optional sources and scoped links',()=>{
 const fixture=JSON.parse(fs.readFileSync(new URL('../../../docs/p4/evidence/ordinary-export-ov2-clinical-golden.json',import.meta.url),'utf8'))
 for(const locale of ['zh','en'])for(const named of [false,true]){
  const t=k=>messages[locale][k]
  const scoped=scope(facts(fixture.session,t,fixture.from,fixture.to),fixture.from,fixture.to,fixture.categories)
  assert.equal(new Set(scoped.map(r=>r.category)).size,14)
  const rows=numbered(scoped,new Set(fixture.notes))
  const actual={headers:[...fields,...named?['memberName']:[]].map(t),rows:rows.map(r=>[r.ref,r.date,r.time,r.zone,r.metric,r.value,r.unit,r.context,r.source,r.related,r.note,...named?[fixture.memberName]:[]])}
  assert.deepEqual(actual,fixture.outputs[locale+(named?'Named':'Anonymous')])
  assert.equal(actual.rows.length,22)
  assert.doesNotMatch(JSON.stringify(actual),/Hidden|hidden-src|source-secret|Old advice|New hidden advice|not-selected/)
 }
})
