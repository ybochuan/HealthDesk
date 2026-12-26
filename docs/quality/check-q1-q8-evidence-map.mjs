#!/usr/bin/env node
// Verify the inventory and arithmetic, never execute product tests or approve a release.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import {fileURLToPath} from 'node:url'
const dir=path.dirname(fileURLToPath(import.meta.url)),repo=path.resolve(dir,'../..')
const read=name=>JSON.parse(fs.readFileSync(path.join(dir,name),'utf8'))
const q0=read('acceptance.json'),map=read('q1-q8-evidence-map.json')
const md=fs.readFileSync(path.join(dir,'q1-q8-evidence-map.md'),'utf8')
const count=(items,key)=>Object.fromEntries([...new Set(items.map(i=>i[key]))].map(v=>[v,items.filter(i=>i[key]===v).length]))
const round=n=>Number(n.toFixed(4))
const status=new Set(['pass','partial','notRun','blocked','physicalRequired','authorizationRequired'])
const domains=new Set(['engineering','physical','authorization'])
assert.equal(q0.cases.length,48)
assert.equal(map.cases.length,48)
assert.deepEqual(map.weights,q0.weights)
assert.equal(Object.values(map.weights).reduce((a,b)=>a+b,0),100)
assert.equal(map.target,q0.target)
assert.equal(map.final_score,null,'Evidence map does not approve final product score')
assert.ok(map.as_of_product_and_evidence_commit.match(/^[a-f0-9]{40}$/))
assert.equal(map.plan_commit,q0.plan_commit)
for(const [id,e] of Object.entries(map.evidence_catalog)){
 assert.ok(id&&e.path&&e.locator&&e.measuredAt&&e.evidenceClass&&e.meaning)
 if(!e.path.startsWith('https://'))assert.ok(fs.existsSync(path.resolve(repo,e.path)),'missing durable evidence path '+e.path)
}
const seen=new Set()
for(const [i,c] of map.cases.entries()){
 const original=q0.cases[i]
 assert.equal(c.id,original.id)
 assert.equal(c.name,original.name)
 assert.equal(c.predicate,original.predicate)
 assert.ok(md.includes('| '+c.id+' '),'human table omits '+c.id)
 assert.equal(c.subcases.length,3)
 for(const [j,s] of c.subcases.entries()){
  assert.equal(s.id,c.id+'.'+'abc'[j]);assert.ok(!seen.has(s.id));seen.add(s.id)
  assert.ok(domains.has(s.domain));assert.ok(status.has(s.status))
  assert.ok(s.assertion&&s.observed)
  assert.ok(Array.isArray(s.evidenceIds))
  assert.equal(s.credit,s.status==='pass'?1:0)
  for(const ref of s.evidenceIds)assert.ok(map.evidence_catalog[ref],'undefined evidence '+s.id+': '+ref)
  if(s.status==='pass'){
   assert.ok(s.evidenceIds.length&&s.evidenceIds.some(id=>!map.evidence_catalog[id].evidenceClass.startsWith('sourceOnly')),'source-only pass '+s.id)
   assert.equal(s.remaining,'')
  }else assert.ok(s.remaining,'missing next acceptance '+s.id)
  if(s.status==='physicalRequired')assert.equal(s.domain,'physical')
  if(s.status==='authorizationRequired')assert.equal(s.domain,'authorization')
 }
 const st=c.subcases.map(s=>s.status)
 const state=st.every(s=>s==='pass')?'covered':st.some(s=>s==='partial'||s==='pass')?'partial':st.includes('blocked')?'blocked':st.includes('physicalRequired')||st.includes('authorizationRequired')?'unverifiedGate':'notRun'
 assert.equal(c.state,state)
 assert.deepEqual(c.open_gate_types,[...new Set(st.filter(s=>['physicalRequired','authorizationRequired','blocked'].includes(s)))])
}
const children=map.cases.flatMap(c=>c.subcases),summary=map.summary
assert.equal(children.length,144)
assert.equal(seen.size,144)
assert.equal(summary.highLevelCases,map.cases.length)
assert.deepEqual(summary.highLevelByState,count(map.cases,'state'))
assert.equal(summary.frozenProposedSubcases,children.length)
assert.deepEqual(summary.subcaseByStatus,count(children,'status'))
for(const domain of domains){
 const scope=children.filter(s=>s.domain===domain)
 assert.deepEqual(summary.byDomain[domain],{denominator:scope.length,pass:scope.filter(s=>s.status==='pass').length,states:count(scope,'status')})
}
let fullFloor=0,engineeringFloor=0
for(const [q,w] of Object.entries(map.weights)){
 const all=children.filter(s=>s.id.startsWith(q+'-')),eng=all.filter(s=>s.domain==='engineering')
 const pass=all.filter(s=>s.status==='pass').length,ep=eng.filter(s=>s.status==='pass').length
 assert.equal(all.length,18);assert.ok(eng.length>0)
 const f=w*pass/all.length,e=w*ep/eng.length
 fullFloor+=f;engineeringFloor+=e
 assert.deepEqual(summary.byQ[q],{weight:w,frozenDenominator:all.length,pass,partial:all.filter(s=>s.status==='partial').length,notPassed:all.length-pass,engineeringDenominator:eng.length,engineeringPass:ep,allStatus:count(all,'status'),planEvidenceFloor:round(f),engineeringEvidenceFloor:round(e)})
}
assert.equal(summary.weightedAllEvidenceFloor,round(fullFloor))
assert.equal(summary.weightedEngineeringEvidenceFloor,round(engineeringFloor))
console.log('Evidence map consistency: 48 original cases, 144 unique proposed children; '+Object.keys(map.evidence_catalog).length+' evidence references; status '+JSON.stringify(summary.subcaseByStatus))
console.log('High-level states '+JSON.stringify(summary.highLevelByState)+'; all-plan evidence floor '+round(fullFloor)+'/100, engineering evidence floor '+round(engineeringFloor)+'/100; final score still null.')
