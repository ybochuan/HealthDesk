// Isolated synthetic display policy only; not native authorization or receipt validation.
export function project(input){
 const hidden={visible:false,fact:null,quality:null,value:null,trend:false,capability:null,delivery:null,currentConfirmed:false,actions:[]};
 if(!input||input.domain!=="weight")return hidden;
 const {local,record,cap,delivery}=input;
 if(local?.allowed!==true||!record||local.scope!==record.scope||local.epoch!==record.epoch)return hidden;
 if(!["DRAFT","ACTIVE","HISTORICAL","VOID","REVIEW"].includes(record.state)||!["KNOWN","INCOMPLETE","MISSING","UNKNOWN","UNSUPPORTED"].includes(record.quality))return hidden;
 const complete=record.state==="ACTIVE"&&record.quality==="KNOWN"&&typeof record.value==="string"&&record.value.length>0&&typeof record.version==="string"&&record.version.length>0;
 const view={visible:true,fact:record.state,quality:record.quality,value:record.quality==="KNOWN"&&typeof record.value==="string"?record.value:null,trend:complete,capability:cap?.mode==null?"LOCAL_ONLY":(["AUTHORIZED","LOCAL_ONLY","WAIT_AUTH","REVOKED","PAUSED","UNSUPPORTED"].includes(cap.mode)?cap.mode:"UNSUPPORTED"),delivery:null,currentConfirmed:false,actions:[]};
 if(cap?.mode!=="AUTHORIZED"||cap.scope!==local.scope||cap.epoch!==local.epoch){if(cap?.mode==="AUTHORIZED")view.capability="LOCAL_ONLY";return view;}
 const d=delivery??{state:"NOT_QUEUED"};
 if(d.state==="NOT_QUEUED"||(d.state==="FROZEN"&&d.nativeFrozen===false)){view.delivery="NOT_QUEUED";if(complete&&cap.online===true)view.actions=["PREVIEW"];return view;}
 if(!["FROZEN","IN_FLIGHT","PENDING","UNKNOWN","COMMITTED","REJECTED","CANCELLED"].includes(d.state)||d.nativeFrozen!==true||d.scope!==local.scope||d.epoch!==local.epoch||d.binding!==cap.binding||d.generation!==cap.generation||!["batch","operation","digest","version"].every(k=>typeof d[k]==="string"&&d[k].length>0)){view.delivery="UNVERIFIED";return view;}
 if(d.state==="COMMITTED"||d.state==="REJECTED"){
   const r=d.receipt;
   if(!r||r.nativeDurable!==true||r.terminal!==d.state||!["scope","binding","generation","batch","operation","digest","version"].every(k=>r[k]===d[k])){view.delivery="UNVERIFIED";return view;}
   view.delivery=d.version===record.version?d.state:"HISTORICAL";
   view.currentConfirmed=d.state==="COMMITTED"&&d.version===record.version&&record.state==="ACTIVE";
   return view;
 }
 view.delivery=d.state;
 if(d.state==="FROZEN"){
   view.actions=["CANCEL"];
   if(complete&&d.version===record.version&&cap.online===true)view.actions=["SEND","CANCEL"];
 }else if(["UNKNOWN","PENDING"].includes(d.state)&&cap.online===true)view.actions=["RECONCILE"];
 return view;
}
