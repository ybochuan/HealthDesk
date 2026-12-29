// Test-only boundary projection. Never generates a request, verifies authority,
// confirms an OD1 receipt, changes source rows, or invokes a production UI/IPC.
const hidden=()=>({visible:false,local:null,legacy:null,legacyCounts:null,source:null,h9:null,currentConfirmed:false,actions:[]});
const fields=['bindingId','generation','sourceInstance','batchId','digest'];
const primitiveQuery=(data)=>data && fields.every(k=>typeof data[k]==='string');
export function bridgeStatus(input,legacyApi,oldProject){
 const result=hidden();
 if(!input||input.domain!=='weight')return result;
 const {local,record}=input;
 if(local?.allowed!==true||typeof local.scope!=='string'||local.scope.length===0||!Number.isSafeInteger(local.epoch)||local.epoch<1||!record||local.scope!==record.scope||local.epoch!==record.epoch)return result;
 // The original presenter is used only for local facts. It cannot be called as
 // an OD1 send/confirmation adapter; neither display projection nor legacy counts create permission.
 const basic=oldProject({domain:'weight',local,record,cap:{mode:'LOCAL_ONLY'}});
 if(!basic.visible)return result;
 result.visible=true;
 result.local={fact:basic.fact,quality:basic.quality,value:basic.value,trend:basic.trend};
 const stage=input.source?.stage;
 result.source=stage==='PROJECTION_ONLY'?'PROJECTION_ONLY':(typeof stage==='string'&&stage.startsWith('REVIEW_')?'NEEDS_REVIEW':'NOT_AVAILABLE');
 result.h9='NOT_AVAILABLE';
 const legacy=input.legacy;
 if(!legacy)return result;
 result.legacy='UNCONFIRMED';
 if(legacy.scope!==local.scope||legacy.epoch!==local.epoch||!Number.isSafeInteger(legacy.requestId)||legacy.requestId<1||legacy.currentRequestId!==legacy.requestId||!primitiveQuery(legacy.query)||!primitiveQuery(legacy.form))return result;
 const requested=legacyApi.receiptQuery(legacy.query);
 const current=legacyApi.receiptQuery(legacy.form);
 if(!requested||!current||fields.some(k=>requested[k]!==current[k]))return result;
 if(legacy.stage==='PENDING'){result.legacy='WAITING';return result;}
 if(legacy.stage!=='FOUND')return result;
 const counts=legacyApi.localCounts(legacy.response,requested.batchId);
 if(counts){result.legacy='LEGACY_LOCAL_RECORDED';result.legacyCounts=counts;}
 // Old API returns only batch and counts. Even a recorded result is not a current
 // H9 acknowledgement, proof of a new grant, or instruction to resend.
 return result;
}
