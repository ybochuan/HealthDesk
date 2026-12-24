import test from 'node:test'
import assert from 'node:assert/strict'
import {parseSendPreview,parseSendResult,sendRoute} from '../src/p4-analysis-send.ts'
const hex=c=>c.repeat(32)
const profile={origin:'http://127.0.0.1:11434',pathPrefix:'/v1',draft:{modelId:'fixture',presetId:'ollama',protocol:'chatCompletions',destination:{kind:'preset'}}}
const fact={evidenceId:hex('a'),sourceAlias:hex('b'),metricCode:'hba1c',date:'2026-12-24',value:'4.70',unit:'%'}
const source={reportId:hex('1'),index:2,expectedRevision:1,row:{metric:'HbA1c',date:fact.date,value:'4.70',unit:'%',page:2,rect:[1,2,3,4]}}
const bundle={schema:1,scope:'singleReport',sources:[{sourceAlias:fact.sourceAlias}],facts:[fact],comparisons:[]}
const req={model:'fixture',messages:[{role:'system',content:'Fixed synthetic instruction'},{role:'user',content:JSON.stringify(bundle)}],stream:false,max_tokens:2048}
const preview={taskId:hex('c'),digest:'f'.repeat(64),recipient:profile.origin+'/v1/chat/completions',method:'POST',modelId:'fixture',routeDisclosure:'loopbackMayForward',referenceVersion:3,expiresInSeconds:90,payloadJson:JSON.stringify(req),origins:[{evidenceId:fact.evidenceId,reportId:source.reportId,index:2,revision:1,page:2,rect:[1,2,3,4]}],omitted:[]}
const read=(v=preview,p=profile)=>parseSendPreview(v,p,'singleReport',[source],'Fixed synthetic instruction')
const reply={taskId:preview.taskId,observations:[fact],comparisons:[],limitations:['selectedRecordsOnly','notDiagnostic'],clinicianQuestions:['measurementConditions']}
test('first hop binds saved destination and route; exact provider bytes and evidence source required',()=>{
 assert.equal(read().payloadJson,preview.payloadJson)
 for(const changes of [{recipient:'http://example.org/v1/chat/completions'},{routeDisclosure:'namedService'},{rawBody:'health'},{payloadJson:JSON.stringify({...req,tools:[]})},{payloadJson:JSON.stringify({...req,model:'other'})},{payloadJson:JSON.stringify({...req,messages:[req.messages[0],{role:'user',content:JSON.stringify({...bundle,facts:[{...fact,value:'5.12'}]})}]})}])assert.throws(()=>read({...preview,...changes}))
 assert.equal(sendRoute({...profile,draft:{...profile.draft,presetId:'openrouter'}}),null)
 assert.equal(sendRoute({...profile,origin:'https://unknown.example',draft:{...profile.draft,presetId:'custom',destination:{kind:'custom',networkClass:'publicHttps'}}}),null)
})
test('only matching frozen facts are rendered; no unsolicited pairs, free prose, partial or duplicate result',()=>{
 const frozen=read();assert.deepEqual(parseSendResult(reply,frozen).observationIds,[fact.evidenceId])
 for(const change of [{taskId:hex('d')},{observations:[]},{observations:[{...fact,value:'0'}]},{observations:[fact,fact]},{diagnosis:'raw'},{comparisons:[{from:fact,to:fact}]},{limitations:['other']},{clinicianQuestions:['arbitrary unsafe prose']}])assert.throws(()=>parseSendResult({...reply,...change},frozen))
})
test('named provider envelopes follow their actual protocol; extra fields and altered fixed instructions fail closed',()=>{
 const fixed='Fixed synthetic instruction',content=JSON.stringify(bundle),user={role:'user',content}
 for(const [presetId,protocol,suffix,body] of [
  ['openai','chatCompletions','/chat/completions',{model:'fixture',messages:[{role:'system',content:fixed},user],stream:false,max_completion_tokens:2048,store:false}],
  ['openai','responses','/responses',{model:'fixture',input:content,instructions:fixed,max_output_tokens:2048,stream:false,store:false}],
  ['anthropic','messages','/messages',{model:'fixture',messages:[user],system:fixed,max_tokens:2048,stream:false}]
 ]){
  const p={...profile,origin:'https://provider.example',draft:{...profile.draft,presetId,protocol}}
  const v={...preview,recipient:p.origin+p.pathPrefix+suffix,routeDisclosure:'namedService',payloadJson:JSON.stringify(body)}
  assert.equal(read(v,p).routeDisclosure,'namedService');assert.throws(()=>read({...v,payloadJson:JSON.stringify({...body,tools:[]})},p))
  assert.throws(()=>parseSendPreview(v,p,'singleReport',[source],'different instructions'))
 }
})
