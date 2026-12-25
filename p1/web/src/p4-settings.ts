// Only validated, non-secret view models are retained. Native code owns the final policy.
export const cities=['shenzhen','beijing'] as const
export const refreshes=['manual','m30','m60','m120'] as const
type City=typeof cities[number]
export type DeviceView={revision:number,weatherEnabled:boolean,autoLocate:boolean,notifyAlerts:boolean,networkPaused:boolean,city:City|null,favorites:City[],refresh:typeof refreshes[number],weatherRuntimeAvailable:boolean,airRuntimeAvailable?:true,locationRuntimeAvailable:boolean,alertRuntimeAvailable:false}
function fail():never{throw 'app.unexpected'}
function rec(v:unknown):v is Record<string,unknown>{return typeof v==='object'&&v!==null&&!Array.isArray(v)}
function exact(v:Record<string,unknown>,s:string){const keys=s.split(' ');return keys.length===Object.keys(v).length&&keys.every(k=>Object.hasOwn(v,k))}
function has<T extends string>(a:readonly T[],v:unknown):v is T{return typeof v==='string'&&(a as readonly string[]).includes(v)}
function revision(v:unknown):v is number{return typeof v==='number'&&Number.isSafeInteger(v)&&v>=0}
export function deviceChange(v:DeviceView){return {expectedRevision:v.revision,weatherEnabled:v.weatherEnabled,autoLocate:v.autoLocate,notifyAlerts:v.notifyAlerts,networkPaused:v.networkPaused,city:v.city,favorites:[...v.favorites],refresh:v.refresh}}
export function parseDevice(v:unknown,liveAvailable=false,airAvailable=false,locationAvailable=false):DeviceView{
 if(!rec(v)||!exact(v,'revision weatherEnabled autoLocate notifyAlerts networkPaused city favorites refresh weatherRuntimeAvailable locationRuntimeAvailable alertRuntimeAvailable'+(Object.hasOwn(v,'airRuntimeAvailable')?' airRuntimeAvailable':''))||('airRuntimeAvailable' in v&&!(airAvailable===true&&v.airRuntimeAvailable===true))||!revision(v.revision)||!['weatherEnabled','autoLocate','notifyAlerts','networkPaused'].every(k=>typeof v[k]==='boolean')||
 (v.weatherRuntimeAvailable!==false&&!(liveAvailable===true&&v.weatherRuntimeAvailable===true))||(v.locationRuntimeAvailable!==false&&!(locationAvailable===true&&v.locationRuntimeAvailable===true))||v.alertRuntimeAvailable!==false||v.city!==null&&!has(cities,v.city)||!has(refreshes,v.refresh)||!Array.isArray(v.favorites)||v.favorites.length>cities.length||!v.favorites.every(x=>has(cities,x))||new Set(v.favorites).size!==v.favorites.length)return fail()
 return {...v,favorites:[...v.favorites]} as DeviceView
}
// Preferences are not authority. Ordinary settings reads do not even probe live capability.
export async function readDeviceView(raw:unknown,probe:()=>Promise<unknown>,probeAir?:()=>Promise<unknown>,probeLocation?:()=>Promise<unknown>):Promise<DeviceView>{
 const live=rec(raw)&&raw.weatherRuntimeAvailable===true&&await probe()===true
 const air=rec(raw)&&raw.airRuntimeAvailable===true&&!!probeAir&&await probeAir()===true
 const location=rec(raw)&&raw.locationRuntimeAvailable===true&&!!probeLocation&&await probeLocation()===true
 return parseDevice(raw,live,air,location)
}
export const protocols=['chatCompletions','responses','messages'] as const
type Protocol=typeof protocols[number]
type Auth='noKey'|'bearer'|'anthropicKey'
export const regions=['beijing','singapore','tokyo','frankfurt','virginia','hongKong'] as const
export const classes=['publicHttps','loopbackHttp','loopbackHttps'] as const
type Destination={kind:'preset'}|{kind:'workspace',region:typeof regions[number],workspace:string}|{kind:'custom',origin:string,prefix:string,networkClass:typeof classes[number]}
export interface Draft{catalogVersion:1,presetId:string,protocol:Protocol,authKind:Auth,modelId:string,destination:Destination}
export interface Profile{id:string,revision:number,endpointRevision:number,draft:Draft,origin:string,pathPrefix:string,keyRevision:number,hasKey:boolean,cleanupPending:boolean,needsRevoke:boolean}
const named:Record<string,string>={openai:'OpenAI',anthropic:'Anthropic',gemini:'Gemini',deepseek:'DeepSeek',dashscope:'Qwen / DashScope',kimi:'Kimi',doubao:'Doubao',glm:'GLM',siliconflow:'SiliconFlow',openrouter:'OpenRouter',ollama:'Ollama',lmstudio:'LM Studio',custom:'Custom API'}
export const presets=Object.entries(named).map(([id,label])=>({id,label,protocols:(id==='openai'?['responses','chatCompletions']:id==='anthropic'?['messages']:id==='custom'?protocols:['chatCompletions']) as readonly Protocol[]}))
export function authOptions(id:string,p:Protocol):Auth[]{return id==='custom'?['noKey',p==='messages'?'anthropicKey':'bearer']:id==='ollama'||id==='lmstudio'?['noKey','bearer']:[id==='anthropic'?'anthropicKey':'bearer']}
export function defaultDraft(id:string):Draft{
 const preset=presets.find(p=>p.id===id)??fail(),protocol=preset.protocols[0]
 return {catalogVersion:1,presetId:id,protocol,authKind:authOptions(id,protocol)[0],modelId:'',destination:id==='dashscope'?{kind:'workspace',region:'beijing',workspace:''}:id==='custom'?{kind:'custom',origin:'',prefix:'',networkClass:'publicHttps'}:{kind:'preset'}}
}
const originOk=(v:unknown)=>{if(typeof v!=='string'||v.length>300)return false;try{const u=new URL(v);return (u.protocol==='https:'||u.protocol==='http:')&&u.origin===v&&!u.username&&!u.password}catch{return false}}
const prefixOk=(v:unknown)=>typeof v==='string'&&v.length<=256&&(v===''||v.startsWith('/')&&v.slice(1).split('/').every(s=>/^[a-zA-Z0-9_.~-]{1,64}$/.test(s)&&s!=='.'&&s!=='..'))
export function validDraft(v:unknown):v is Draft{
 if(!rec(v)||!exact(v,'catalogVersion presetId protocol authKind modelId destination')||v.catalogVersion!==1||typeof v.presetId!=='string'||typeof v.modelId!=='string'||!/^[a-zA-Z0-9_.:/-]{1,128}$/.test(v.modelId))return false
 const p=presets.find(x=>x.id===v.presetId),d=v.destination
 if(!p||!has(p.protocols,v.protocol)||!has(authOptions(p.id,v.protocol),v.authKind)||!rec(d))return false
 if(p.id==='dashscope')return exact(d,'kind region workspace')&&d.kind==='workspace'&&has(regions,d.region)&&typeof d.workspace==='string'&&d.workspace.length<=63&&/^ws-[a-z0-9](?:[a-z0-9-]*[a-z0-9])?$/.test(d.workspace)
 if(p.id==='custom')return exact(d,'kind origin prefix networkClass')&&d.kind==='custom'&&has(classes,d.networkClass)&&originOk(d.origin)&&prefixOk(d.prefix)
 return exact(d,'kind')&&d.kind==='preset'
}
function parseProfile(v:unknown):Profile{
 if(!rec(v)||!exact(v,'id revision endpointRevision draft origin pathPrefix keyRevision hasKey cleanupPending needsRevoke')||typeof v.id!=='string'||!/^[0-9a-f]{32}$/.test(v.id)||/^0+$/.test(v.id)||!revision(v.revision)||v.revision===0||!revision(v.endpointRevision)||v.endpointRevision===0||!revision(v.keyRevision)||typeof v.hasKey!=='boolean'||typeof v.cleanupPending!=='boolean'||typeof v.needsRevoke!=='boolean'||!originOk(v.origin)||!prefixOk(v.pathPrefix)||!validDraft(v.draft))return fail()
 return v as unknown as Profile
}
export function parseProfiles(raw:unknown):Profile[]{if(!Array.isArray(raw)||raw.length>16)return fail();const p=raw.map(parseProfile);if(new Set(p.map(x=>x.id)).size!==p.length)return fail();return p}
export function sameDraft(a:Draft,b:Draft){return a.catalogVersion===b.catalogVersion&&a.presetId===b.presetId&&a.protocol===b.protocol&&a.authKind===b.authKind&&a.modelId===b.modelId&&Object.keys(a.destination).length===Object.keys(b.destination).length&&Object.entries(a.destination).every(([k,v])=>Reflect.get(b.destination,k)===v)}
export function profileReceipt(raw:unknown,id:string|null,previous:number,draft:Draft):Profile{const p=parseProfile(raw);if((id!==null&&p.id!==id)||p.revision!==previous+1||!sameDraft(p.draft,draft))return fail();return p}
export function keyReceipt(raw:unknown,expected:Profile,bind:boolean):Profile{
 const p=parseProfile(raw)
 if(p.id!==expected.id||p.revision!==expected.revision||p.endpointRevision!==expected.endpointRevision||p.origin!==expected.origin||p.pathPrefix!==expected.pathPrefix||!sameDraft(p.draft,expected.draft)||p.keyRevision<expected.keyRevision)return fail()
 // A cleanup-only retry may legitimately leave the durable key revision unchanged.
 if(!p.cleanupPending&&(p.hasKey!==bind||p.needsRevoke||bind&&p.keyRevision===expected.keyRevision||!bind&&expected.hasKey&&p.keyRevision===expected.keyRevision))return fail()
 return p
}
