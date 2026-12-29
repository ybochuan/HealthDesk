import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { fileURLToPath,pathToFileURL } from 'node:url';
import { resolve } from 'node:path';
import { bridgeStatus } from './bridge-status.mjs';

const snap=resolve(process.env.H9_SNAPSHOT ?? '../snapshot');
const lock=readFileSync(new URL('source-lock.tsv',import.meta.url),'utf8').trimEnd().split('\n');
for(const row of lock){
 const [ref,path,expected]=row.split('\t');
 const bytes=readFileSync(resolve(snap,ref,path));
 const actual=createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex');
 assert.equal(actual,expected,path);
}
const R3=await import(pathToFileURL(resolve(snap,'f50aacf25121cc007ac95fa923b6a50aa2444809/p1/web/src/local-receipt.ts')).href);
const { project }=await import(pathToFileURL(resolve(snap,'b1e2d2cfe5b984df38d294d0e3c779424d4695a6/docs/quality/ui-f0-presentation-20261229/projection.mjs')).href);
const query={bindingId:'a'.repeat(32),generation:'3',sourceInstance:'demo-01',batchId:'weight-01',digest:'b'.repeat(64)};
const input=()=>({
 domain:'weight',local:{allowed:true,scope:'synthetic-A',epoch:1},record:{scope:'synthetic-A',epoch:1,state:'ACTIVE',version:'v1',quality:'KNOWN',value:'61.0000'},
 source:{stage:'PROJECTION_ONLY'},
 legacy:{stage:'FOUND',scope:'synthetic-A',epoch:1,requestId:4,currentRequestId:4,query:{...query},form:{...query},response:{batchId:query.batchId,inserted:1,revised:0,unchanged:0}}
});
const run=x=>bridgeStatus(x,R3,project);
const expectNoLive=o=>{assert.equal(o.currentConfirmed,false);assert.deepEqual(o.actions,[]);};
test('the actual old local counts can report one recorded; bridge can only label legacy local check',()=>{
 const x=input();
 assert.deepEqual(R3.localCounts(x.legacy.response,query.batchId),{inserted:1,revised:0,unchanged:0});
 const o=run(x);assert.equal(o.legacy,'LEGACY_LOCAL_RECORDED');assert.deepEqual(o.legacyCounts,{inserted:1,revised:0,unchanged:0});expectNoLive(o);
});
test('same batch id but changed query digest never carries old result',()=>{const x=input();x.legacy.form.digest='c'.repeat(64);const o=run(x);assert.equal(o.legacy,'UNCONFIRMED');assert.equal(o.legacyCounts,null);expectNoLive(o)});
test('changed generation never carries old local receipt',()=>{const x=input();x.legacy.form.generation='4';assert.equal(run(x).legacy,'UNCONFIRMED')});
test('changed source instance never carries old local receipt',()=>{const x=input();x.legacy.form.sourceInstance='other';assert.equal(run(x).legacy,'UNCONFIRMED')});
test('changed binding never carries old local receipt',()=>{const x=input();x.legacy.form.bindingId='d'.repeat(32);assert.equal(run(x).legacy,'UNCONFIRMED')});
test('changed batch never carries result',()=>{const x=input();x.legacy.form.batchId='new';assert.equal(run(x).legacy,'UNCONFIRMED')});
test('invalid original query generation rejects rather than coercing',()=>{const x=input();x.legacy.query.generation=3;assert.equal(run(x).legacy,'UNCONFIRMED')});
test('stale request, scope and epoch never deliver prior counts',()=>{for(const [field,value] of [['currentRequestId',5],['scope','synthetic-B'],['epoch',2]]){const x=input();x.legacy[field]=value;const o=run(x);assert.equal(o.legacy,'UNCONFIRMED');assert.equal(o.legacyCounts,null)}});
test('unknown and pending never become committed',()=>{for(const [stage,status] of [['UNKNOWN','UNCONFIRMED'],['PENDING','WAITING']]){const x=input();x.legacy.stage=stage;const o=run(x);assert.equal(o.legacy,status);assert.equal(o.legacyCounts,null);expectNoLive(o)}});
test('wrong returned batch and malformed counts remain unconfirmed',()=>{for(const patch of [{batchId:'other'},{inserted:101},{inserted:'1'},{inserted:-1}]){const x=input();Object.assign(x.legacy.response,patch);assert.equal(run(x).legacy,'UNCONFIRMED')}});
test('all unchanged is an old local check, not a new acknowledgement',()=>{const x=input();Object.assign(x.legacy.response,{inserted:0,unchanged:1});const o=run(x);assert.deepEqual(o.legacyCounts,{inserted:0,revised:0,unchanged:1});expectNoLive(o)});
test('local original zero can display but projection review never creates a preview/send action',()=>{const x=input();x.record.value='0';x.source.stage='REVIEW_COMMON';const o=run(x);assert.equal(o.local.value,'0');assert.equal(o.source,'NEEDS_REVIEW');expectNoLive(o)});
test('projection-only source stays non-authoritative, even when old projector would offer PREVIEW',()=>{const x=input();const p=project({...x,cap:{mode:'AUTHORIZED',scope:'synthetic-A',epoch:1,binding:'a',generation:1,online:true},delivery:{state:'NOT_QUEUED'}});assert.deepEqual(p.actions,['PREVIEW']);const o=run(x);assert.equal(o.source,'PROJECTION_ONLY');expectNoLive(o)});
test('claimed newer H9 receipt and prior source projection never upgrade to current confirmation',()=>{const x=input();x.h9={stage:'COMMITTED',nativeDurable:true,terminal:'COMMITTED',digest:query.digest};const o=run(x);assert.equal(o.h9,'NOT_AVAILABLE');expectNoLive(o)});
test('legacy response extra alleged proof is ignored',()=>{const x=input();Object.assign(x.legacy.response,{nativeDurable:true,terminal:'COMMITTED',scope:'synthetic-A',digest:'wrong'});const o=run(x);assert.equal(o.legacy,'LEGACY_LOCAL_RECORDED');assert.deepEqual(o.legacyCounts,{inserted:1,revised:0,unchanged:0});expectNoLive(o)});
test('locked or old local epoch never reads legacy/existence entry',()=>{for(const local of [{allowed:false,scope:'synthetic-A',epoch:1},{allowed:true,scope:'synthetic-A',epoch:2}]){const x=input();x.local=local;Object.defineProperty(x,'legacy',{get(){throw new Error('must not read')}});const o=run(x);assert.equal(o.visible,false);assert.equal(o.legacy,null);expectNoLive(o)}});
test('unknown domain does not inspect source or return existence',()=>{const x=input();x.domain='unknown';Object.defineProperty(x,'source',{get(){throw new Error('must not read')}});assert.equal(run(x).visible,false)});
test('invalid local record does not inspect legacy',()=>{const x=input();x.record.quality='BAD';Object.defineProperty(x,'legacy',{get(){throw new Error('must not read')}});assert.equal(run(x).visible,false)});
test('missing or empty local scope/epoch cannot make an ordinary visible projection',()=>{for(const local of [{allowed:true},{allowed:true,scope:'',epoch:1},{allowed:true,scope:'synthetic-A',epoch:0},{allowed:true,scope:'synthetic-A',epoch:'1'}]){const x=input();x.local=local;x.record.scope=local.scope;x.record.epoch=local.epoch;Object.defineProperty(x,'legacy',{get(){throw new Error('must not read')}});assert.equal(run(x).visible,false)}});
