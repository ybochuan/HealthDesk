import test from 'node:test'
import assert from 'node:assert/strict'
import {activeEvidenceReports,makeSelection,canPreview} from '../src/p4-analysis.ts'
const date='2026-12-18'
const row=(value)=>({page:3,rect:[1,2,3,4],metric:'HbA1c',date,value,unit:'%',context:'',range:'a reference',flag:'-',confidence:98})
const r=(id)=>({id,name:'Local name',pages:5,candidates:[row('999')],decisions:[{index:2,skip:false,row:row('1.20')},{index:4,skip:false,row:row('10')},{index:7,skip:true,row:row('90')}],revisions:[{change:{index:2,action:'correct',row:row('1.35')}},{change:{index:4,action:'voidResult',row:null}}]})
test('only active confirmed rows are presented, using decision indexes and latest revisions',()=>{
 const reports=activeEvidenceReports([r('a')])
 assert.equal(reports.length,1);assert.equal(reports[0].rows.length,1)
 const item=reports[0].rows[0];assert.equal(item.index,2);assert.equal(item.expectedRevision,2);assert.equal(item.row.value,'1.35')
 assert.deepEqual(makeSelection('singleReport',[item]),{scope:'singleReport',rows:[{reportId:'a',index:2,expectedRevision:2}]})
})
test('nothing is automatically selected and compare requires two distinct reports',()=>{
 const [a,b]=activeEvidenceReports([r('a'),r('b')]).map(r=>r.rows[0])
 assert.equal(canPreview('singleReport',[]),false);assert.equal(canPreview('singleReport',[a,b]),false)
 assert.equal(canPreview('compareReports',[a]),false);assert.equal(canPreview('compareReports',[a,b]),true)
 assert.equal(canPreview('compareReports',[a,b,a]),false);assert.equal(canPreview('singleReport',Array.from({length:33},(_,i)=>({...a,index:i}))),false)
 assert.equal(activeEvidenceReports([{...r('e'),decisions:[],revisions:[]}]).length,0)
})

import {parsePreview,confirmedLocally} from '../src/p4-analysis.ts'
const alias='c'.repeat(32),evidenceId='f'.repeat(32)
const raw=()=>({canConfirm:true,previewId:'a'.repeat(32),digest:'e'.repeat(64),recipient:'https://example.test/v1',modelId:'local-demo',routeDisclosure:'unknownUpstream',referenceVersion:1,expiresInSeconds:100,
  payloadJson:JSON.stringify({schema:1,scope:'singleReport',sources:[{sourceAlias:alias}],facts:[{evidenceId,sourceAlias:alias,metricCode:'hba1c',date,value:'1.35',unit:'%'}],comparisons:[]}),
  origins:[{evidenceId,reportId:'a',index:2,revision:2,page:3,rect:[1,2,3,4]}],omitted:[]})
const parse=x=>parsePreview(x,'singleReport',activeEvidenceReports([r('a')])[0].rows,raw().recipient,'local-demo')
test('exact proposed facts and local locators are cross-checked; unrecognized fields never render',()=>{
 assert.equal(parse(raw()).payloadJson,raw().payloadJson)
 for(const patch of [{recipient:'https://other.test'},{expiresInSeconds:9999},{secret:'raw'},{routeDisclosure:'networkIsSafe'},{origins:[{...raw().origins[0],reportId:'other'}]},{omitted:[{reason:'unsupportedUnit',count:1}]}])assert.throws(()=>parse({...raw(),...patch}))
 for(const mutate of [b=>b.path='hidden',b=>b.facts[0].unit='mismatch',b=>b.facts[0].value='1.350',b=>b.comparisons=[{delta:0}],b=>b.sources.push(b.sources[0])]){
  const v=raw(),b=JSON.parse(v.payloadJson);mutate(b);v.payloadJson=JSON.stringify(b);assert.throws(()=>parse(v))
 }
 assert(confirmedLocally({state:'verifiedLocally',networkUsed:false}));assert(!confirmedLocally({state:'verifiedLocally',networkUsed:true}))
})
test('no contributing report returns explanatory omissions, never a confirmable ticket',()=>{
 const blank={...raw(),canConfirm:false,previewId:null,expiresInSeconds:0,origins:[],omitted:[{reason:'unsupportedUnit',count:1}],payloadJson:JSON.stringify({schema:1,scope:'singleReport',sources:[],facts:[],comparisons:[]})}
 assert.equal(parse(blank).previewId,null);assert.throws(()=>parse({...blank,canConfirm:true}));assert.throws(()=>parse({...blank,previewId:'a'.repeat(32)}))
})
