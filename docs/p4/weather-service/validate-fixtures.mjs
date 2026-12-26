// Static W-S0-C fixture integrity / decision-predicate oracle.
// NOT production parsing, entitlement, network, budget persistence, or native authority.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';

const BASE='9854057874e4cc86f994a37ffc88f8069468fb50';
const PROVIDERS=['qweather','visual-crossing','weatherapi','met-norway','open-meteo'];
const PRODUCTS=['current','hourly24','daily7','airCurrent','forecast3'];
const RIGHTS=['display','operationalCache','archiveNew','retainExisting','privateBackup','authorizedFamilyRestore','derivedExport','rawRedistribution'];
const ERRORS=['weather_service_disabled','weather_service_contract_invalid','weather_service_permission_revoked','weather_service_license_pending','weather_service_rate_limited','weather_service_quota_exhausted','weather_service_source_unavailable','weather_service_circuit_open','weather_service_expired'];
const POLICY_REV='s0c-20261226-default-closed-v1';
// Reader contract matches both native implementations: ASCII bytes, 1..96.
const fixtureToken=v=>typeof v==='string'&&v.length>=1&&v.length<=96&&!/[^A-Za-z0-9_-]/.test(v);
const isObject=v=>v!==null && typeof v==='object' && !Array.isArray(v);
const condition=(ok,ctx,msg)=>assert.ok(ok,ctx+' '+msg);
const exact=(obj,fields,ctx,optional=[])=>{
  condition(isObject(obj),ctx,'object required');
  condition(fields.every(k=>Object.hasOwn(obj,k)) && Object.keys(obj).every(k=>fields.includes(k)||optional.includes(k)),ctx,'unknown or missing field(s)');
};
const string=(s,ctx,max=256)=>condition(typeof s==='string'&&s.trim().length>0&&s.length<=max&&!/[\x00-\x1f\x7f]/.test(s),ctx,'invalid string');
const instant=(s,ctx)=>{
  // A produces UTC whole seconds; the B reader also accepts 1..3 fractional
  // digits for source times and retryAt. Preserve exact milliseconds.
  const m=typeof s==='string'?/^(\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2})(?:\.(\d{1,3}))?Z$/.exec(s):null;
  condition(m!==null&&m[0]===s,ctx,'UTC Z seconds or 1..3 fractional digits required');
  const canonical=m[1]+'.'+(m[2]??'').padEnd(3,'0')+'Z';
  const n=Date.parse(canonical);
  // JS Date.parse can normalize impossible dates or 24:00. Round-trip
  // against the exact accepted precision, never normalize away invalid input.
  condition(Number.isFinite(n)&&new Date(n).toISOString()===canonical,ctx,'invalid UTC date');
  return n;
};
const unique=(xs,ctx)=>condition(new Set(xs).size===xs.length,ctx,'duplicate identifier');
const nonnegative=(v,ctx)=>condition(Number.isSafeInteger(v)&&v>=0,ctx,'invalid nonnegative integer');
const enumerate=(value,values,ctx)=>condition(values.includes(value),ctx,'invalid enum/value');

export function validateRegistry(r){
  const c='registry';
  exact(r,['schemaVersion','registryRevision','baselineCommit','mode','productionEnabled','serviceScope','productDecision','providers'],c);
  condition(r.schemaVersion===1&&r.registryRevision===POLICY_REV&&r.baselineCommit===BASE&&r.mode==='default-closed-design-registry'&&r.productionEnabled===false&&r.serviceScope==='one-application-identity-per-provider',c,'must be frozen default closed');
  exact(r.productDecision,['confirmedDate','familyPrivateRecovery','policy'],c);
  condition(r.productDecision.confirmedDate==='2026-12-26'&&r.productDecision.familyPrivateRecovery==='design-approved-no-supplier-grant'&&r.productDecision.policy==='encrypted-authorized-recipient-attributed-no-public-redistribution',c,'product decision is not supplier grant');
  condition(Array.isArray(r.providers)&&r.providers.length===PROVIDERS.length,c,'five providers required');
  unique(r.providers.map(p=>p.providerId),c);
  let productCount=0;
  for(const p of r.providers){
    const x=c+'/'+p.providerId;
    exact(p,['providerId','serviceMode','credentialMode','credentialStatus','commercialHostedFree','previousImplementation','publicEvidence','policyRevision','products'],x);
    enumerate(p.providerId,PROVIDERS,x);
    enumerate(p.serviceMode,['application-service-account','application-identified-client','application-commercial-or-approved-self-host'],x);
    const identity={
      'qweather':['application-service-account','operator-project-key-and-reviewed-host'],
      'visual-crossing':['application-service-account','operator-project-key'],
      'weatherapi':['application-service-account','operator-project-key'],
      'met-norway':['application-identified-client','operator-identified-client-no-key-required-if-approved'],
      'open-meteo':['application-commercial-or-approved-self-host','operator-authorized-plan-dependent']
    }[p.providerId];
    condition(p.serviceMode===identity[0]&&p.credentialMode===identity[1],x,'provider/credential mode mismatch');
    condition(p.credentialStatus==='not-configured-in-fixture'&&p.policyRevision===POLICY_REV,x,'no real or client credential in registry');
    condition(p.commercialHostedFree===(p.providerId==='open-meteo'?'deny':'pending'),x,'commercial free permission must not be invented');
    enumerate(p.previousImplementation,['isolated-debug-multi-product','isolated-wire-candidate','isolated-forecast3-candidate','personal-debug-only-noncommercial'],x);
    exact(p.publicEvidence,['checkedDate','kind','sources','summary'],x);
    const vc=p.providerId==='visual-crossing';
    condition(p.publicEvidence.kind===(vc?'public-guidance-not-contract-grant':'historical-guidance-review-not-contract-grant')&&p.publicEvidence.checkedDate===(vc?'2026-12-26':'2026-12-25'),x,'public/historical review must not imply contract grant');
    string(p.publicEvidence.summary,x,600);
    condition(Array.isArray(p.publicEvidence.sources)&&p.publicEvidence.sources.length>=2,x,'official public references required');
    unique(p.publicEvidence.sources,x);
    const allowedDomains={'qweather':['dev.qweather.com','www.qweather.com'],'visual-crossing':['www.visualcrossing.com'],'weatherapi':['www.weatherapi.com'],'met-norway':['api.met.no','docs.api.met.no'],'open-meteo':['open-meteo.com']}[p.providerId];
    for(const src of p.publicEvidence.sources){
      const url=new URL(src);
      condition(url.protocol==='https:'&&allowedDomains.includes(url.hostname)&&!url.username&&!url.password&&!url.search&&!url.hash,x,'only known public reference URLs');
    }
    condition(Array.isArray(p.products)&&p.products.length===PRODUCTS.length,x,'all product dispositions required');
    unique(p.products.map(a=>a.product),x);
    for(const a of p.products){
      const y=x+'/'+a.product;
      exact(a,['product','productionEnabled','catalogStatus','capabilities','source','cost','ttl'],y);
      enumerate(a.product,PRODUCTS,y);
      enumerate(a.catalogStatus,['pending-review','not-proposed-in-s0'],y);
      condition(a.productionEnabled===false,y,'production cannot be enabled');
      exact(a.capabilities,RIGHTS,y);
      for(const right of RIGHTS){
        enumerate(a.capabilities[right],['deny','pending'],y);
        if(right==='rawRedistribution'||a.catalogStatus==='not-proposed-in-s0')condition(a.capabilities[right]==='deny',y,'prohibited or unsupported capability must deny');
      }
      exact(a.source,['plan','territory','termsRevision','licenseRevision','evidenceDigest','leaseUntil','attributionRule'],y);
      condition(Object.values(a.source).every(v=>v===null),y,'no evidence of operating contract/approved plan yet');
      exact(a.cost,['unit','hardCapVerified','freeHardCap','window','paidFallback'],y);
      condition(a.cost.unit===null&&a.cost.hardCapVerified===false&&a.cost.freeHardCap===null&&a.cost.window===null&&a.cost.paidFallback===false,y,'unknown cost and cap must fail closed');
      exact(a.ttl,['approvedMaxSeconds','publicGuidanceSeconds','publicGuidanceOnly','ruleId'],y);
      const guidance=vc?(a.product==='current'?1800:['hourly24','daily7'].includes(a.product)?21600:null):null;
      condition(a.ttl.approvedMaxSeconds===null&&a.ttl.publicGuidanceOnly===true&&a.ttl.publicGuidanceSeconds===guidance&&a.ttl.ruleId===null,y,'guidance is not approved runtime TTL');
      productCount++;
    }
  }
  return {providers:r.providers.length,products:productCount,permitted:0};
}

// First use the platform JSON parser for syntax. Independently scan each object
// for duplicate decoded keys (JSON.parse itself is last-write-wins). This is
// an offline contract checker, not a replacement for native deny_unknown_fields.
function strictJson(raw,ctx){
  condition(typeof raw==='string'&&Buffer.byteLength(raw,'utf8')<=262144,ctx,'raw fixture bounds');
  const value=JSON.parse(raw), stack=[];
  for(let i=0;i<raw.length;i++){
    if(raw[i]==='"'){
      const start=i++;
      for(;i<raw.length;i++){
        if(raw[i]==='\\'){i++;continue;}
        if(raw[i]==='"')break;
      }
      const next=raw.slice(i+1).match(/^\s*:/);
      if(next){
        const keys=stack.at(-1);
        condition(keys instanceof Set,ctx,'invalid object key');
        const key=JSON.parse(raw.slice(start,i+1));
        condition(!keys.has(key),ctx,'duplicate JSON field '+key);
        keys.add(key);
      }
    }else if(raw[i]==='{')stack.push(new Set());
    else if(raw[i]==='[')stack.push(null);
    else if(raw[i]==='}'||raw[i]===']')stack.pop();
  }
  return value;
}
function request(r){
  const c='wire request';
  exact(r,['schemaVersion','requestId','providerId','cityId','product','purpose','policyRevision'],c);
  condition(r.schemaVersion===1&&fixtureToken(r.requestId)&&r.policyRevision==='fixture-r1',c,'invalid version/nonce/revision');
  enumerate(r.providerId,PROVIDERS,c);
  enumerate(r.cityId,['shenzhen','beijing'],c);
  condition(r.product==='current'&&r.purpose==='public-weather-display',c,'current contract only; no history or alternate products');
}
function response(r,scope,now){
  const c='wire response';
  exact(r,['schemaVersion','requestId','status','providerId','cityId','product','policyRevision','resultId','source','cacheState','values'],c);
  condition(r.schemaVersion===1&&r.status==='ok'&&fixtureToken(r.resultId),c,'invalid version/status/result');
  for(const f of ['requestId','providerId','cityId','product','policyRevision'])condition(r[f]===scope[f],c,'not bound to request '+f);
  enumerate(r.cacheState,['hit','miss'],c);
  exact(r.source,['kind','timezone','sourceAt','receivedAt','expiresAt','freshnessRule','attribution','licenseRevision'],c);
  condition(r.source.kind==='observation'&&r.source.timezone==='Asia/Shanghai'&&r.source.freshnessRule==='fixture-current-900s'&&r.source.licenseRevision==='fixture-license-r1',c,'only agreed synthetic observation/timezone/lease');
  condition(r.source.attribution==='Fixture provider',c,'unreviewed fixture attribution');
  const src=instant(r.source.sourceAt,c),received=instant(r.source.receivedAt,c),expires=instant(r.source.expiresAt,c);
  condition(src<=received&&received<=now&&now<expires&&expires<=Math.min(received+900000,src+1800000),c,'invalid source/freshness clock');
  exact(r.values,['temperatureC','relativeHumidityPct'],c);
  const t=r.values.temperatureC,h=r.values.relativeHumidityPct;
  const bounded=(v,lo,hi)=>v===null||(Number.isFinite(v)&&v>=lo&&v<=hi);
  // Reader contract bounds; the actual broker producer may be more conservative.
  condition((t!==null||h!==null)&&bounded(t,-150,150)&&bounded(h,0,100),c,'invalid current value');
}
function errorMessage(r,scope){
  const c='wire error';
  exact(r,['schemaVersion','requestId','status','code'],c,['retryAt']);
  condition(r.schemaVersion===1&&r.status==='error',c,'invalid error envelope');
  enumerate(r.code,ERRORS,c);
  condition(r.requestId===scope.requestId||(r.requestId===null&&r.code==='weather_service_contract_invalid'),c,'error not bound (null only contract invalid)');
  if(Object.hasOwn(r,'retryAt'))instant(r.retryAt,c);
}
function checkFixtures(list,validator,section){
  const c='wire fixture '+section;
  condition(Array.isArray(list)&&list.length>0,c,'fixtures required');
  unique(list.map(f=>f.id),c);
  let accept=0,reject=0;
  for(const f of list){
    const raw=Object.hasOwn(f,'rawJson');
    exact(f,['id','expected',raw?'rawJson':'message'],c);
    string(f.id,c,80); enumerate(f.expected,['accept','reject'],c);
    let actual='accept',reason='';
    try{
      const bytes=Buffer.byteLength(raw?f.rawJson:JSON.stringify(f.message),'utf8');
      condition(bytes<=(section==='requests'?4096:65536),c,'message size bound exceeded');
      validator(raw?strictJson(f.rawJson,c):f.message);
    }catch(e){
      if(e.code!=='ERR_ASSERTION'&&!(e instanceof SyntaxError))throw e;
      actual='reject';reason=e.message;
    }
    condition(actual===f.expected,c,f.id+': expected '+f.expected+' but was '+actual+' '+reason);
    if(actual==='accept')accept++;else reject++;
  }
  return {accept,reject};
}
export function validateWireSet(w){
  const c='wire fixture set';
  exact(w,['schemaVersion','fixtureOnly','now','requests','responses','errors'],c);
  condition(w.schemaVersion===1&&w.fixtureOnly===true,c,'not v1 synthetic contract');
  const now=instant(w.now,c);
  const documented=w.requests?.find(f=>f.id==='valid-current')?.message;
  request(documented);
  condition(documented.providerId==='visual-crossing'&&documented.cityId==='shenzhen'&&documented.requestId==='fixture-nonce-a',c,'documented scope changed');
  const req=checkFixtures(w.requests,request,'requests');
  const res=checkFixtures(w.responses,r=>response(r,documented,now),'responses');
  const err=checkFixtures(w.errors,r=>errorMessage(r,documented),'errors');
  return {requestAccept:req.accept,requestReject:req.reject,responseAccept:res.accept,responseReject:res.reject,errorAccept:err.accept,errorReject:err.reject};
}

const OPERATIONS=['display','archiveNew','privateBackup','authorizedFamilyRestore','healthOnlyBackup','rawRedistribution','derivedExport','ordinaryExport','aiExport'];
const GROUPS=['default-deny','quota','stale','scope','w12','backup','export'];
function scenarioShape(x,ctx){
  exact(x,['operation','mode','rights','policy','task','clock','budget','local','transfer'],ctx);
  enumerate(x.operation,OPERATIONS,ctx);
  enumerate(x.mode,['synthetic-not-production','production'],ctx);
  exact(x.rights,RIGHTS,ctx);
  Object.values(x.rights).forEach(v=>enumerate(v,['allow','deny','pending'],ctx));
  exact(x.policy,['revision','leaseUntil','authorizedDestination','hardCapVerified','costKnown','paidFallback'],ctx);
  exact(x.task,['requestRevision','destination','consent','activeSession','requestSession','cancelled','nonceState','circuitOpen','online'],ctx);
  exact(x.clock,['now','receivedAt','expiresAt','sourceAt'],ctx);
  exact(x.budget,['cap','consumed','reserved','worstCase','cacheHit','dispatchState'],ctx);
  exact(x.local,['member','receiptMember','receiptKind','receiptUsed','receiptExpiresAt','receiptRevision','sourceDigest','receiptDigest','confirmed'],ctx);
  exact(x.transfer,['scope','encrypted','recipientAuthorized','sameHouseholdAuthorized','attributionPreserved','manifestMatches','previousArchivePreserved','restoredLocked','oldGrantsRevived','includesUnlicensedWeather','explicitPartial','secondaryConfirmed'],ctx);
  for(const [obj,keys] of [[x.policy,['hardCapVerified','costKnown','paidFallback']],[x.task,['consent','cancelled','circuitOpen','online']],[x.budget,['cacheHit']],[x.local,['receiptUsed','confirmed']],[x.transfer,['encrypted','recipientAuthorized','sameHouseholdAuthorized','attributionPreserved','manifestMatches','previousArchivePreserved','restoredLocked','oldGrantsRevived','includesUnlicensedWeather','explicitPartial','secondaryConfirmed']]]){
    keys.forEach(k=>condition(typeof obj[k]==='boolean',ctx,'invalid flag '+k));
  }
  for(const [obj,keys] of [[x.policy,['revision','authorizedDestination']],[x.task,['requestRevision','destination','activeSession','requestSession']],[x.local,['member','receiptMember','receiptRevision','sourceDigest','receiptDigest']]]){
    keys.forEach(k=>condition(typeof obj[k]==='string'&&/^(fixture|synthetic|first-party-fixture|unreviewed-fixture)[-a-z0-9]*$/.test(obj[k]),ctx,'synthetic identifiers only '+k));
  }
  for(const time of [...Object.values(x.clock),x.policy.leaseUntil,x.local.receiptExpiresAt])instant(time,ctx);
  ['cap','consumed','reserved','worstCase'].forEach(k=>nonnegative(x.budget[k],ctx));
  enumerate(x.task.nonceState,['fresh','same-result','changed'],ctx);
  enumerate(x.budget.dispatchState,['not-sent','unknown'],ctx);
  enumerate(x.local.receiptKind,['native-sealed','temporary-display-ticket'],ctx);
  enumerate(x.transfer.scope,['complete-authorized','health-only'],ctx);
}
function mergeFixture(base,overrides,ctx){
  condition(isObject(overrides),ctx,'overrides object required');
  const copy=structuredClone(base);
  for(const [k,v] of Object.entries(overrides)){
    condition(Object.hasOwn(copy,k),ctx,'unknown override '+k);
    copy[k]=isObject(copy[k])?mergeFixture(copy[k],v,ctx):v;
  }
  return copy;
}
// Only the documented predicate for each synthetic scenario. This deliberately
// does not model actual persistence, reservations, singleflight, network,
// credentials, encrypted bytes or native transactions. Production remains closed.
function predicate(x){
  if(x.mode!=='synthetic-not-production')return false;
  const {operation:op,rights:r,policy:p,task:t,clock:c,budget:b,local:l,transfer:f}=x;
  const now=Date.parse(c.now);
  const leaseValid=now<Date.parse(p.leaseUntil);
  const coreTransfer=f.encrypted&&f.recipientAuthorized&&f.manifestMatches&&f.previousArchivePreserved&&!f.includesUnlicensedWeather;
  // No weather fields included: unrelated weather source attribution or permission
  // cannot block the expressly scoped core-only backup.
  if(op==='healthOnlyBackup')return coreTransfer&&f.explicitPartial&&f.scope==='health-only';
  const transferBase=coreTransfer&&f.attributionPreserved;
  if(op==='privateBackup')return leaseValid&&r.retainExisting==='allow'&&r.privateBackup==='allow'&&transferBase&&f.scope==='complete-authorized';
  if(op==='authorizedFamilyRestore')return leaseValid&&r.retainExisting==='allow'&&r.authorizedFamilyRestore==='allow'&&transferBase&&f.scope==='complete-authorized'&&f.sameHouseholdAuthorized&&f.restoredLocked&&!f.oldGrantsRevived;
  // Current product policy excludes ordinary/AI/raw and derived exports in S0.
  if(['rawRedistribution','derivedExport','ordinaryExport','aiExport'].includes(op))return false;
  const scoped=leaseValid&&t.consent&&!t.cancelled&&t.requestRevision===p.revision&&t.destination===p.authorizedDestination&&t.requestSession===t.activeSession;
  const fresh=Date.parse(c.sourceAt)<=Date.parse(c.receivedAt)&&Date.parse(c.receivedAt)<=now&&now<Date.parse(c.expiresAt);
  if(!scoped||!fresh||r.display!=='allow')return false;
  if(op==='archiveNew')return r.archiveNew==='allow'&&r.retainExisting==='allow'&&l.confirmed&&l.receiptKind==='native-sealed'&&!l.receiptUsed&&l.receiptMember===l.member&&l.receiptRevision===p.revision&&l.sourceDigest===l.receiptDigest&&now<Date.parse(l.receiptExpiresAt);
  if(op!=='display'||!t.online||t.circuitOpen||!p.hardCapVerified||!p.costKnown||p.paidFallback||b.dispatchState!=='not-sent'||t.nonceState==='changed')return false;
  if(b.cacheHit)return r.operationalCache==='allow'&&b.consumed+b.reserved<=b.cap;
  return t.nonceState==='fresh'&&b.worstCase>0&&b.consumed+b.reserved+b.worstCase<=b.cap;
}
export function validatePolicyCases(s){
  const ctx='policy fixture';
  exact(s,['schemaVersion','fixtureOnly','oracleScope','base','cases'],ctx);
  condition(s.schemaVersion===1&&s.fixtureOnly===true&&s.oracleScope==='expected-policy-predicate-not-runtime',ctx,'not synthetic oracle');
  scenarioShape(s.base,ctx);
  condition(Array.isArray(s.cases)&&s.cases.length>0,ctx,'scenarios missing');
  unique(s.cases.map(x=>x.id),ctx);
  const groups=new Set();let accept=0,reject=0;
  for(const f of s.cases){
    exact(f,['id','group','expected','overrides'],ctx);
    string(f.id,ctx,80);enumerate(f.group,GROUPS,ctx);enumerate(f.expected,['accept','reject'],ctx);groups.add(f.group);
    const x=mergeFixture(s.base,f.overrides,ctx);
    scenarioShape(x,ctx+'/'+f.id);
    const actual=predicate(x)?'accept':'reject';
    condition(actual===f.expected,ctx,f.id+' expected '+f.expected+' but was '+actual);
    if(actual==='accept')accept++;else reject++;
  }
  return {groups:[...groups].sort(),accept,reject};
}
export function validateLedger(l,w,p){
  const c='ledger';
  exact(l,['schemaVersion','baselineCommit','phase','semantics','items'],c);
  condition(l.schemaVersion===1&&l.baselineCommit===BASE&&l.phase==='W-S0-C'&&l.semantics==='synthetic-ready only means fixture exists for a subset; no WA acceptance was executed',c,'ledger version/evidence semantics incorrect');
  condition(Array.isArray(l.items)&&l.items.length===36,c,'36 fixed WA items required');
  const refs=new Set(['requests','responses','errors'].flatMap(k=>w[k].map(f=>k+'/'+f.id)).concat(p.cases.map(f=>'policy/'+f.id)));
  let notRun=0,syntheticReady=0;
  l.items.forEach((item,i)=>{
    exact(item,['wa','stage','title','status','fixtures','evidenceGap'],c);
    condition(item.wa==='WA'+String(i+1).padStart(2,'0'),c,'wrong WA order');
    const stage=i<12?'WA1':i<20?'WA2':i<28?'WA3':i<33?'WA4':'WA5';
    condition(item.stage===stage,c,'incorrect stage for '+item.wa);
    string(item.title,c);string(item.evidenceGap,c,500);
    enumerate(item.status,['not-run','synthetic-ready'],c);
    condition(Array.isArray(item.fixtures)&&item.fixtures.every(f=>refs.has(f)),c,'invalid fixture references');
    unique(item.fixtures,c);
    condition((item.status==='synthetic-ready')===(item.fixtures.length>0),c,'fixture availability is separate from execution');
    if(item.status==='not-run')notRun++;else syntheticReady++;
  });
  return {total:l.items.length,notRun,syntheticReady,executed:0};
}

if(process.argv[1]&&pathToFileURL(process.argv[1]).href===import.meta.url){
  const load=path=>JSON.parse(readFileSync(new URL(path,import.meta.url),'utf8'));
  const policy=load('policy-v1.json'),wire=load('fixtures/wire-v1.json'),cases=load('fixtures/policy-v1-cases.json'),ledger=load('acceptance-v1.json');
  console.log(JSON.stringify({registry:validateRegistry(policy),wire:validateWireSet(wire),policy:validatePolicyCases(cases),ledger:validateLedger(ledger,wire,cases)},null,2));
}
