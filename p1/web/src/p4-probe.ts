// No caller-provided URLs, headers, keys or prompt text are accepted by these controls.
import type {Profile} from './p4-settings.ts'
import {isKnownErrorCode,presentError} from './errors.ts'
export const probeStages=['reachability','listModels','syntheticInference'] as const
export type Stage=typeof probeStages[number]
export const actions={reachability:'checkTransport',listModels:'checkModels',syntheticInference:'confirmPotentiallyBillableInference'} as const
type State='notRun'|'unavailable'|'running'|'passed'|'failed'|'unsupported'|'cancelled'
type Evidence='transportReached'|'selectedOnPage'|'selectedNotOnPage'|'exactSyntheticReply'
export type Preview={taskId:string,stage:Stage,profileId:string,profileRevision:number,modelId:string,origin:string,pathPrefix:string,usesKey:boolean,mayCharge:boolean}
export type StageView={stage:Stage,state:State,taskId:string|null,elapsedMs:number|null,evidence:Evidence|null,code:string|null,traceId:string|null,safeActionKey:string|null,requestedModel:string,actualModelIfVerified:string|null}
export type ProbeStatus={profileId:string,profileRevision:number,stages:StageView[]}
const fail=():never=>{throw 'app.unexpected'}
function obj(v:unknown):v is Record<string,unknown>{return !!v&&typeof v==='object'&&!Array.isArray(v)}
function exact(o:Record<string,unknown>,keys:string){const k=keys.split(' ');return Object.keys(o).length===k.length&&k.every(s=>Object.hasOwn(o,s))}
function task(v:unknown):v is string{return typeof v==='string'&&/^[0-9a-f]{32}$/.test(v)&&!/^0+$/.test(v)}
function elapsed(v:unknown):v is number{return typeof v==='number'&&Number.isSafeInteger(v)&&v>=0}
export function readPreview(v:unknown,p:Profile,stage:Stage):Preview{
 if(!obj(v)||!exact(v,'taskId stage profileId profileRevision modelId origin pathPrefix usesKey mayCharge')||!task(v.taskId)||v.stage!==stage||v.profileId!==p.id||v.profileRevision!==p.revision||v.modelId!==p.draft.modelId||v.origin!==p.origin||v.pathPrefix!==p.pathPrefix||v.usesKey!==(stage!=='reachability'&&p.draft.authKind!=='noKey')||v.mayCharge!==(stage==='syntheticInference'))return fail()
 return v as Preview
}
const evidence:Record<Stage,readonly string[]>={reachability:['transportReached'],listModels:['selectedOnPage','selectedNotOnPage'],syntheticInference:['exactSyntheticReply']}
function row(v:unknown,stage:Stage,p:Profile):StageView{
 if(!obj(v)||!exact(v,'stage state taskId elapsedMs evidence code traceId safeActionKey requestedModel actualModelIfVerified')||v.stage!==stage)return fail()
 if(v.requestedModel!==p.draft.modelId||v.actualModelIfVerified!==(v.state==='passed'&&v.evidence==='exactSyntheticReply'?p.draft.modelId:null))return fail()
 if(v.state==='failed'?(typeof v.traceId!=='string'||!/^[0-9a-f]{32}$/.test(v.traceId)||v.safeActionKey!==v.code):(v.traceId!==null||v.safeActionKey!==null))return fail()
 const {state:s,taskId:id,elapsedMs:ms,evidence:e,code:c}=v
 if(s==='notRun'||s==='unavailable'){if(id!==null||ms!==null||e!==null||c!==null||s==='unavailable'&&stage!=='listModels')return fail()}
 else if(!task(id))return fail()
 else if(s==='running'){if(ms!==null||e!==null||c!==null)return fail()}
 else if(!elapsed(ms))return fail()
 else if(s==='passed'){if(typeof e!=='string'||!evidence[stage].includes(e)||c!==null)return fail()}
 else if(s==='failed'){if(e!==null||!isKnownErrorCode(c))return fail()}
 else if(s==='unsupported'||s==='cancelled'){if(e!==null||c!==null||s==='unsupported'&&stage!=='listModels')return fail()}
 else return fail()
 return v as StageView
}
export function readStatus(v:unknown,p:Profile):ProbeStatus{
 if(!obj(v)||!exact(v,'profileId profileRevision stages')||v.profileId!==p.id||v.profileRevision!==p.revision||!Array.isArray(v.stages)||v.stages.length!==probeStages.length)return fail()
 const rows=v.stages.map((r,i)=>row(r,probeStages[i],p));const ids=rows.flatMap(r=>r.taskId?[r.taskId]:[])
 if(new Set(ids).size!==ids.length||rows.filter(r=>r.state==='running').length>1)return fail()
 return {profileId:p.id,profileRevision:p.revision,stages:rows}
}
export function finalReceipt(v:unknown,p:Profile,stage:Stage,taskId:string){
 const status=readStatus(v,p),r=status.stages.find(x=>x.stage===stage)!
 if(r.taskId!==taskId||!['passed','failed','unsupported','cancelled'].includes(r.state))return fail()
 return status
}
export function safeError(e:unknown){
 const v=presentError(e),traceId=typeof v.traceId==='string'&&/^[0-9a-f]{32}$/.test(v.traceId)?v.traceId:undefined
 return {code:v.code,messageKey:v.messageKey,...(traceId?{traceId}:{}),locked:v.ui==='lock'}
}
