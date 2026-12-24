// Only the separate optional execution capability uses these IPC envelopes. The renderer never
// constructs an outbound body or submits a credential/body/URL. Rust owns the frozen bytes.
import {parsePreview,type Scope,type LocalRow} from './p4-analysis.ts'
import type {Profile} from './p4-settings.ts'
const reject=():never=>{throw 'ai.evidenceRejected'}
const exact=(x:unknown,fields:string):x is Record<string,unknown>=>typeof x==='object'&&x!==null&&!Array.isArray(x)&&Object.keys(x).length===fields.split(' ').length&&fields.split(' ').every(k=>Object.hasOwn(x,k))
const id=(x:unknown):x is string=>typeof x==='string'&&/^[a-f0-9]{32}$/.test(x)
export function sendTicket(x:unknown):string|null{return x!==null&&typeof x==='object'&&'taskId'in x&&id(x.taskId)?x.taskId:null}
const named=new Set(['openai','anthropic','gemini','deepseek','dashscope','kimi','doubao','glm','siliconflow'])
export function sendRoute(p:Profile):'namedService'|'loopbackMayForward'|null{
 const preset=p.draft.presetId,d=p.draft.destination
 if(preset==='openrouter')return null
 if(named.has(preset)&&p.origin.startsWith('https://')&&d.kind!=='custom')return 'namedService'
 if(preset==='ollama'||preset==='lmstudio'||(preset==='custom'&&d.kind==='custom'&&d.networkClass!=='publicHttps')){
  const host=new URL(p.origin).hostname
  if(host==='localhost'||host==='[::1]'||/^127\.(\d{1,3}\.){2}\d{1,3}$/.test(host))return 'loopbackMayForward'
 }
 return null
}
type Fact={evidenceId:string,sourceAlias:string,metricCode:string,date:string,value:string,unit:string}
export type SendPreview={taskId:string,digest:string,recipient:string,modelId:string,method:'POST',routeDisclosure:'namedService'|'loopbackMayForward',referenceVersion:number,expiresInSeconds:number,payloadJson:string,facts:Fact[],origins:ReturnType<typeof parsePreview>['origins'],omitted:ReturnType<typeof parsePreview>['omitted']}
const suffix={chatCompletions:'/chat/completions',responses:'/responses',messages:'/messages'} as const
function factsJson(x:unknown,p:Profile,fixed:string):string{
 const proto=p.draft.protocol
 const message=(v:unknown,r:string)=>exact(v,'role content')&&v.role===r&&typeof v.content==='string'?v.content:reject()
 if(proto==='chatCompletions'){
  const max=p.draft.presetId==='openai'?'max_completion_tokens':'max_tokens'
  if(!exact(x,'model messages stream '+max+(p.draft.presetId==='openai'?' store':''))||(p.draft.presetId==='openai'&&x.store!==false)||x.model!==p.draft.modelId||x.stream!==false||x[max]!==2048||!Array.isArray(x.messages)||x.messages.length!==2||message(x.messages[0],'system')!==fixed)return reject()
  return message(x.messages[1],'user')
 }
 if(proto==='responses'){
  if(!exact(x,'model instructions input max_output_tokens store stream')||x.model!==p.draft.modelId||x.instructions!==fixed||x.max_output_tokens!==2048||x.store!==false||x.stream!==false||typeof x.input!=='string')return reject()
  return x.input
 }
 if(!exact(x,'model system messages max_tokens stream')||x.model!==p.draft.modelId||x.system!==fixed||x.max_tokens!==2048||x.stream!==false||!Array.isArray(x.messages)||x.messages.length!==1)return reject()
 return message(x.messages[0],'user')
}
export function parseSendPreview(x:unknown,p:Profile,scope:Scope,selected:LocalRow[],fixed:string):SendPreview{
 const route=sendRoute(p),addr=p.origin+p.pathPrefix+suffix[p.draft.protocol]
 if(!route||!exact(x,'taskId digest recipient method modelId routeDisclosure referenceVersion expiresInSeconds payloadJson origins omitted')||!id(x.taskId)||x.routeDisclosure!==route||x.recipient!==addr||x.method!=='POST'||x.modelId!==p.draft.modelId||typeof x.payloadJson!=='string'||x.payloadJson.length>262144)return reject()
 const body:unknown=JSON.parse(x.payloadJson)
 if(JSON.stringify(body)!==x.payloadJson)return reject()
 const bundle=factsJson(body,p,fixed)
 const v=parsePreview({previewId:x.taskId,canConfirm:true,digest:x.digest,recipient:addr,modelId:x.modelId,routeDisclosure:route,payloadJson:bundle,referenceVersion:x.referenceVersion,expiresInSeconds:x.expiresInSeconds,origins:x.origins,omitted:x.omitted},scope,selected,addr,p.draft.modelId)
 return {taskId:x.taskId,digest:v.digest,recipient:addr,modelId:v.modelId,method:'POST',routeDisclosure:route,referenceVersion:v.referenceVersion,expiresInSeconds:v.expiresInSeconds,payloadJson:x.payloadJson,facts:JSON.parse(bundle).facts,origins:v.origins,omitted:v.omitted}
}
type Question='measurementConditions'|'referenceApplicability'
export type SendResult={observationIds:string[],questions:Question[]}
export function parseSendResult(x:unknown,v:SendPreview):SendResult{
 if(!exact(x,'taskId observations comparisons limitations clinicianQuestions')||x.taskId!==v.taskId||!Array.isArray(x.observations)||x.observations.length<1||x.observations.length>v.facts.length||
 !Array.isArray(x.comparisons)||x.comparisons.length!==0||!Array.isArray(x.limitations)||x.limitations.length!==2||x.limitations[0]!=='selectedRecordsOnly'||x.limitations[1]!=='notDiagnostic'||
 !Array.isArray(x.clinicianQuestions)||x.clinicianQuestions.length>2||new Set(x.clinicianQuestions).size!==x.clinicianQuestions.length||!x.clinicianQuestions.every(q=>q==='measurementConditions'||q==='referenceApplicability'))return reject()
 const observationIds=x.observations.map((o:unknown)=>{
  if(!exact(o,'evidenceId sourceAlias metricCode date value unit'))return reject()
  const f=v.facts.find(f=>f.evidenceId===o.evidenceId)
  if(!f||Object.entries(f).some(([k,value])=>o[k]!==value))return reject()
  return f.evidenceId
 })
 if(new Set(observationIds).size!==observationIds.length)return reject()
 return {observationIds,questions:[...x.clinicianQuestions]}
}
