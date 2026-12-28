import test from 'node:test';
import assert from 'node:assert/strict';
import { newView, begin, finish, revoke, appendPage, metricView, actionView, receiptView } from './sd03-ui-contract.mjs';

// Pure synthetic display-contract fixture. Never call a real member, IPC, or database.
const view=()=>newView('synthetic-member-A',1);
const item={id:'activity-A',revision:3,sourceId:'source-A',sourceRev:4};
const d={...item};
const series={...item,metric:'power',fromElapsedMs:0,toElapsedMs:9000};
const emptySlots={summary:null,detail:null,stream:null,receipt:null};
const q=(v,slot,identity)=>begin(v,slot,identity);
const payload=(r,data)=>({identity:r.identity,data});
const set=(v,slot,identity,data)=>{const r=q(v,slot,identity);finish(v,r,payload(r,data));return r};
test('different-member late detail has no content after A/B/A and epoch change',()=>{
 const a=view(),r=q(a,'detail',d);revoke(a);
 const b=newView('synthetic-member-B',2),a2=newView('synthetic-member-A',3);
 assert.equal(finish(b,r,payload(r,{private:'fixture-A'})),false);
 assert.equal(finish(a2,r,payload(r,{private:'fixture-A'})),false);
 assert.deepEqual(b.slots,emptySlots);assert.deepEqual(a2.slots,emptySlots);
});
test('lock or scope change clears summary detail stream receipt and disables pending responses',()=>{
 const v=view(); for(const slot of Object.keys(emptySlots)) set(v,slot,d,{value:11});
 const late=q(v,'detail',d); revoke(v);
 assert.deepEqual(v.slots,emptySlots);assert.equal(v.phase,'locked');
 assert.equal(finish(v,late,payload(late,{value:8})),false);
 assert.equal(q(v,'detail',d),null);
});
test('two same-session requests: old summary cannot overwrite latest range',()=>{
 const v=view(),a=q(v,'summary',{range:'R1'}),b=q(v,'summary',{range:'R2'});
 assert.equal(finish(v,b,payload(b,{state:'ready',rows:['R2']})),true);
 assert.equal(finish(v,a,payload(a,{state:'ready',rows:['R1']})),false);
 assert.deepEqual(v.slots.summary.rows,['R2']);
});
test('late previous detail revision rejected; response identity never inferred from payload',()=>{
 const v=view(),r=q(v,'detail',d);const old=q(v,'detail',{...d,revision:4});
 assert.equal(finish(v,r,payload(r,{row:3})),false);
 assert.equal(finish(v,old,{identity:d,data:{row:3}}),false);
 assert.equal(v.slots.detail,null);
});
test('primary source revision change removes old detail stream and cursor',()=>{
 const v=view();set(v,'detail',d,{source:'source-A'});set(v,'stream',series,{cursor:'old'});
 const late=q(v,'stream',series);
 q(v,'detail',{...d,sourceId:'source-B',sourceRev:1,revision:4});
 assert.equal(v.slots.detail,null);assert.equal(v.slots.stream,null);
 assert.equal(finish(v,late,payload(late,{cursor:'old'})),false);
});
test('a current unauthorized result clears all sensitive display slots',()=>{
 const v=view();for(const slot of Object.keys(emptySlots))set(v,slot,d,{value:11});
 const r=q(v,'stream',series);
 assert.equal(finish(v,r,{identity:r.identity,status:'denied'}),true);
 assert.equal(v.phase,'locked');assert.deepEqual(v.slots,emptySlots);
});
test('loading, empty, error, missing, unsupported, planned, genuine zero, partial are distinct',()=>{
 const cases=[['loading',null,'loading'],['empty',null,'empty'],['error',null,'error'],['missing',null,'missing'],['unsupported',null,'unsupported'],['planned',null,'planned'],['ready',0,'value'],['partial',0,'partial']];
 for(const [status,value,kind] of cases) assert.equal(metricView(status,value).kind,kind);
 assert.deepEqual(metricView('ready',0),{kind:'value',value:0});
 assert.deepEqual(metricView('partial',0),{kind:'partial',value:0});
 assert.notEqual(metricView('missing',0).value,0);
});
test('NaN, Infinity, blank or null cannot become genuine zero in valid numeric state',()=>{
 for(const raw of [NaN,Infinity,'',null]) assert.deepEqual(metricView('ready',raw),{kind:'missing',value:null});
});
test('bounded page must match source metric range revision and requested cursor',()=>{
 const start={identity:series,cursor:'p1',points:[{elapsedMs:1000,value:0}]};
 for(const change of [{sourceRev:9},{sourceId:'other'},{metric:'hr'},{fromElapsedMs:1},{toElapsedMs:2},{revision:4}]){
  assert.equal(appendPage(start,{identity:{...series,...change},requestedCursor:'p1',nextCursor:null,points:[]},8),null);
 }
 assert.equal(appendPage(start,{identity:series,requestedCursor:'p0',nextCursor:null,points:[]},8),null);
});
test('reject extra points, overlapping or reversed elapsed values, unsafe ranges and repeated cursor',()=>{
 const start={identity:series,cursor:'p1',points:[{elapsedMs:1000,value:0}]};
 const page=points=>({identity:series,requestedCursor:'p1',nextCursor:null,points});
 for(const pts of [[{elapsedMs:1000,value:10}],[{elapsedMs:500,value:10}],[{elapsedMs:9001,value:10}],[{elapsedMs:2000,value:2},{elapsedMs:2000,value:3}],Array.from({length:9},(_,i)=>({elapsedMs:2000+i,value:1}))])
  assert.equal(appendPage(start,page(pts),8),null);
 assert.equal(appendPage(start,{...page([]),nextCursor:'p1'},8),null);
});
test('valid page keeps actual zero, explicit null gap and ending cursor; no source mutation',()=>{
 const first={identity:series,cursor:'p1',points:[{elapsedMs:1000,value:0}]};
 const second={identity:series,requestedCursor:'p1',nextCursor:null,points:[{elapsedMs:2000,value:null},{elapsedMs:3000,value:42}]};
 assert.deepEqual(appendPage(first,second,8).points,[{elapsedMs:1000,value:0},...second.points]);
 assert.equal(appendPage(first,second,8).cursor,null);
 assert.equal(first.points.length,1);
 assert.equal(appendPage({...first,cursor:null},second,8),null);
});
test('compiled capability is not runtime permission; read-only stays read-only',()=>{
 assert.equal(actionView({compiled:true,available:false,authorized:true,actionSupported:true,conflict:false}),'unavailable');
 assert.equal(actionView({compiled:true,available:true,authorized:false,actionSupported:true,conflict:false}),'denied');
 assert.equal(actionView({compiled:true,available:true,authorized:true,actionSupported:false,conflict:false}),'read-only');
 assert.equal(actionView({compiled:false,available:true,authorized:true,actionSupported:true,conflict:false}),'unavailable');
});
test('unresolved source conflict needs review; only exact enabled action can be offered',()=>{
 const c={compiled:true,available:true,authorized:true,actionSupported:true,conflict:true};
 assert.equal(actionView(c),'review-required');assert.equal(actionView({...c,conflict:false}),'enabled');
});
test('unknown or missing receipt never visually converts stale statistics into success or replays',()=>{
 for(const status of ['unknown','conflict','not-found','denied']) assert.deepEqual(receiptView(status),{status,presentSuccess:false,autoReplay:false});
 assert.deepEqual(receiptView('committed'),{status:'committed',presentSuccess:true,autoReplay:false});
});


test('retry clears previous content before response; sanitized error never exposes raw error fields',()=>{
 const v=view();set(v,'detail',d,{private:'fixture'});const r=q(v,'detail',d);
 assert.equal(v.slots.detail,null);
 assert.equal(finish(v,r,{identity:r.identity,status:'error',data:{message:'synthetic private path'}}),true);
 assert.deepEqual(v.slots.detail,{status:'error'});
});
test('stale denied completion cannot invalidate current member authenticated view',()=>{
 const v=view(),old=q(v,'detail',d);const cur=q(v,'detail',{...d,revision:4});
 assert.equal(finish(v,old,{identity:old.identity,status:'denied'}),false);
 assert.equal(v.phase,'open');
 assert.equal(finish(v,cur,payload(cur,{record:'current'})),true);
});


test('range change drops old selected detail and pending stream before new summary arrives',()=>{
 const v=view();set(v,'detail',d,{value:11});const old=q(v,'stream',series);
 q(v,'summary',{range:'new'});
 assert.equal(v.slots.detail,null);assert.equal(v.slots.stream,null);
 assert.equal(finish(v,old,payload(old,{value:11})),false);
});
test('unknown or absent capability fields are never truthy permission',()=>{
 const c={compiled:true,available:true,authorized:true,actionSupported:true,conflict:false};
 assert.equal(actionView({...c,authorized:'true'}),'denied');
 assert.equal(actionView({...c,actionSupported:undefined}),'read-only');
 assert.equal(actionView({...c,conflict:undefined}),'review-required');
});
test('fixture pages need explicit bounded cursor and finite numeric or null points',()=>{
 const start={identity:series,cursor:'p1',points:[{elapsedMs:1000,value:0}]};
 const page={identity:series,requestedCursor:'p1',nextCursor:null,points:[{elapsedMs:2000,value:null}]};
 assert.equal(appendPage(start,{...page,nextCursor:undefined},8),null);
 assert.equal(appendPage(start,{...page,nextCursor:2},8),null);
 assert.equal(appendPage(start,{...page,nextCursor:'p2',points:[]},8),null);
 assert.equal(appendPage(start,{...page,points:[{elapsedMs:3000,value:'0'}]},8),null);
});

