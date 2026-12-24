import test from 'node:test'
import assert from 'node:assert/strict'
import {readPreview,readStatus,safeError,finalReceipt} from '../src/p4-probe.ts'
const id='a'.repeat(32),taskId='b'.repeat(32)
const p={id,revision:3,origin:'https://api.example.org',pathPrefix:'/v1',draft:{modelId:'synthetic.v1',authKind:'bearer'}}
const preview={taskId,stage:'reachability',profileId:id,profileRevision:3,modelId:'synthetic.v1',origin:p.origin,pathPrefix:'/v1',usesKey:false,mayCharge:false}
const stages=['reachability','listModels','syntheticInference']
const view=()=>({profileId:id,profileRevision:3,stages:stages.map(stage=>({stage,state:'notRun',taskId:null,elapsedMs:null,evidence:null,code:null,traceId:null,safeActionKey:null,requestedModel:p.draft.modelId,actualModelIfVerified:null}))})
test('preview binds saved recipient, revision, stage, model, key use and billing disclaimer before confirmation',()=>{
 assert.deepEqual(readPreview(preview,p,'reachability'),preview)
 for(const change of [{taskId:'0'.repeat(32)},{profileRevision:2},{stage:'listModels'},{modelId:'other'},{origin:'https://elsewhere'},{usesKey:true},{mayCharge:true},{extra:'raw'}])assert.throws(()=>readPreview({...preview,...change},p,'reachability'))
 assert.deepEqual(readPreview({...preview,stage:'syntheticInference',usesKey:true,mayCharge:true},p,'syntheticInference').usesKey,true)
 assert.throws(()=>readPreview({...preview,stage:'syntheticInference',usesKey:true,mayCharge:false},p,'syntheticInference'))
})
test('only native states with matching evidence, stage, profile and task may become visible',()=>{
 let v=view();assert.deepEqual(readStatus(v,p),v)
 let s={...v.stages[0],state:'passed',taskId,elapsedMs:15,evidence:'transportReached'};v.stages[0]=s
 assert.deepEqual(finalReceipt(v,p,'reachability',taskId),v)
 for(const bad of [{...v,profileId:'e'.repeat(32)},{...v,stages:[s,s,s]},{...v,stages:v.stages.map((x,i)=>i===0?{...x,evidence:'exactSyntheticReply'}:x)},{...v,stages:v.stages.map((x,i)=>i===0?{...x,code:'ai.cancelled'}:x)}])assert.throws(()=>readStatus(bad,p))
 assert.throws(()=>finalReceipt(view(),p,'reachability',taskId))
 assert.throws(()=>finalReceipt(v,p,'reachability','d'.repeat(32)))
})
test('failures expose only registered code, bilingual message key and strictly validated native trace',()=>{
 const validTrace='a1'.repeat(16)
 assert.deepEqual(safeError({code:'ai.authenticationFailed',traceId:validTrace,message:'raw-health-info'}),{code:'ai.authenticationFailed',messageKey:'errAiAuthenticationFailed',traceId:validTrace,locked:false})
 const e=safeError({code:'DO NOT PUBLISH UNKNOWN',traceId:'raw-key'});
 assert.equal(e.code,'app.unexpected');assert.equal(e.traceId,undefined)
 const v=view();v.stages[1]={...v.stages[1],state:'failed',taskId,elapsedMs:1,code:'raw-provider-key'};assert.throws(()=>readStatus(v,p))
})

test('verified model and failure diagnostics match the stage, never arbitrary trace or text',()=>{
 const v=view();const failed={...v.stages[1],state:'failed',taskId,elapsedMs:18,code:'ai.authenticationFailed',traceId:'a1'.repeat(16),safeActionKey:'ai.authenticationFailed'};v.stages[1]=failed
 assert.deepEqual(readStatus(v,p),v)
 for(const change of [{traceId:'my-secret'},{safeActionKey:'my raw payload'},{actualModelIfVerified:'synthetic.v1'},{requestedModel:'another'}])assert.throws(()=>readStatus({...v,stages:v.stages.map((r,i)=>i===1?{...r,...change}:r)},p))
 const f=view();const ok={...f.stages[2],state:'passed',taskId,elapsedMs:10,evidence:'exactSyntheticReply',actualModelIfVerified:'synthetic.v1'};f.stages[2]=ok;assert.deepEqual(readStatus(f,p),f)
 assert.throws(()=>readStatus({...f,stages:f.stages.map((r,i)=>i===2?{...r,actualModelIfVerified:'wrong'}:r)},p))
})
