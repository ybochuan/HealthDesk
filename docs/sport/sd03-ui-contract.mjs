// SD03 *test-only* synthetic presentation model; deliberately no imports from Vue,
// Tauri/IPC, real auth, storage or network. NOT a DTO wire spec, auth authority,
// production state store, or permitted adapter. Runtime-native identity mandatory.
import { isDeepStrictEqual } from 'node:util';
const blank=()=>({summary:null,detail:null,stream:null,receipt:null});
const close=(a,b)=>isDeepStrictEqual(a,b);
export function newView(member,readGeneration){
 return {phase:'open',scope:Object.freeze({member,readGeneration}),slots:blank(),requests:{},seq:0};
}
export function begin(v,slot,identity){
 if(v.phase!=='open'||!Object.hasOwn(v.slots,slot))return null;
 const r=Object.freeze({scope:v.scope,seq:++v.seq,slot,identity:Object.freeze({...identity})});
 // Detail selection/source/revision changed: dependent old stream invalid immediately.
 if(slot==='summary'){v.slots.detail=null;delete v.requests.detail;}
 if(slot==='detail'||slot==='summary'){v.slots.stream=null;delete v.requests.stream;}
 v.slots[slot]=null;v.requests[slot]=r;
 return r;
}
export function revoke(v){
 v.phase='locked';v.slots=blank();v.requests={};v.scope=null;
}
export function finish(v,r,reply){
 if(!r||v.phase!=='open'||r.scope!==v.scope||v.requests[r.slot]!==r||!close(r.identity,reply?.identity))return false;
 delete v.requests[r.slot];
 if(reply.status==='denied'){revoke(v);return true;}
 v.slots[r.slot]=reply.status==='error'?{status:'error'}:structuredClone(reply.data);
 return true;
}
// Fixture-only ordering: this synthetic source supplies at most one point per elapsedMs.
// Real query must provide native stable order/tie-break, bounded bytes and coverage proof.
export function appendPage(current,page,limit){
 if(!close(current.identity,page.identity)||current.cursor===null||page.requestedCursor!==current.cursor||
    page.nextCursor===current.cursor||!(page.nextCursor===null||typeof page.nextCursor==='string'&&page.nextCursor.length>0)||
    !Array.isArray(page.points)||page.points.length>limit||(!page.points.length&&page.nextCursor!==null)||
    !(Number.isSafeInteger(limit)&&limit>0))return null;
 let last=current.points.at(-1)?.elapsedMs??-1;
 for(const p of page.points){
  if(!Number.isSafeInteger(p.elapsedMs)||p.elapsedMs<=last||p.elapsedMs<page.identity.fromElapsedMs||
     p.elapsedMs>page.identity.toElapsedMs||!(p.value===null||Number.isFinite(p.value)))return null;
  last=p.elapsedMs;
 }
 return {identity:current.identity,cursor:page.nextCursor,points:[...current.points,...page.points]};
}
export function metricView(status,value){
 if(status==='ready'||status==='partial'){
  if(Number.isFinite(value))return {kind:status==='ready'?'value':'partial',value};
  return {kind:status==='partial'?'partial':'missing',value:null};
 }
 return {kind:status,value:null};
}
export function actionView({compiled,available,authorized,actionSupported,conflict}){
 if(compiled!==true||available!==true)return 'unavailable';
 if(authorized!==true)return 'denied';
 if(actionSupported!==true)return 'read-only';
 return conflict===false?'enabled':'review-required';
}
export function receiptView(status){
 return {status,presentSuccess:status==='committed',autoReplay:false};
}

