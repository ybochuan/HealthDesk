// Reviewed, provider-specific metadata only. Never accepts a key in a profile/receipt.
export type WeatherCredentialProvider='qweather'|'weatherapi'
export type WeatherCredentialProfile={provider:WeatherCredentialProvider,revision:number,host:string|null,keyRevision:number,hasKey:boolean,cleanupPending:boolean,needsRevoke:boolean,runtimeAvailable:false}
export const isCredentialProvider=(v:unknown):v is WeatherCredentialProvider=>v==='qweather'||v==='weatherapi'
export function validWeatherHost(provider:WeatherCredentialProvider,host:unknown):host is string {
 if(typeof host!=='string')return false
 // Match native DedicatedHost: one or two alphanumeric lower-case labels.
 return provider==='weatherapi'?host==='api.weatherapi.com':host.length<=253&&host.endsWith('.qweatherapi.com')&&/^[a-z0-9]{1,63}(?:\.[a-z0-9]{1,63})?\.qweatherapi\.com$/.test(host)
}
export const validWeatherKey=(key:unknown):key is string=>typeof key==='string'&&key.length>0&&key.length<=128&&!/[^a-zA-Z0-9]/.test(key)
function fail():never{throw 'app.unexpected'}
const record=(v:unknown):v is Record<string,unknown>=>typeof v==='object'&&v!==null&&!Array.isArray(v)
const exact=(v:Record<string,unknown>,keys:string)=>Object.keys(v).length===keys.split(' ').length&&keys.split(' ').every(k=>Object.hasOwn(v,k))
const version=(v:unknown):v is number=>typeof v==='number'&&Number.isSafeInteger(v)&&v>=0
export function parseWeatherCredential(v:unknown,provider:WeatherCredentialProvider):WeatherCredentialProfile{
 if(!isCredentialProvider(provider)||!record(v)||!exact(v,'provider revision host keyRevision hasKey cleanupPending needsRevoke runtimeAvailable')||v.provider!==provider||!version(v.revision)||!version(v.keyRevision)||
 typeof v.hasKey!=='boolean'||typeof v.cleanupPending!=='boolean'||typeof v.needsRevoke!=='boolean'||v.runtimeAvailable!==false||v.hasKey&&(v.cleanupPending||v.needsRevoke))return fail()
 if(v.revision===0){
  if(v.host!==(provider==='qweather'?null:'api.weatherapi.com')||v.keyRevision!==0||v.hasKey||v.cleanupPending||v.needsRevoke)return fail()
 }else if(!validWeatherHost(provider,v.host)||(v.hasKey&&v.keyRevision===0))return fail()
 return {provider,revision:v.revision,host:v.host as string|null,keyRevision:v.keyRevision,hasKey:v.hasKey,cleanupPending:v.cleanupPending,needsRevoke:v.needsRevoke,runtimeAvailable:false}
}
export function hostReceipt(raw:unknown,previous:WeatherCredentialProfile,host:string){
 const result=parseWeatherCredential(raw,previous.provider)
 if(!validWeatherHost(previous.provider,host)||result.host!==host||result.revision!==previous.revision+1||result.keyRevision!==previous.keyRevision||
 result.hasKey||result.cleanupPending||result.needsRevoke||previous.hasKey||previous.cleanupPending||previous.needsRevoke)return fail()
 return result
}
export function keyReceipt(raw:unknown,previous:WeatherCredentialProfile,bind:boolean){
 const p=parseWeatherCredential(raw,previous.provider)
 if(p.revision!==previous.revision||p.host!==previous.host||p.keyRevision<previous.keyRevision)return fail()
 if(!p.cleanupPending&&(p.needsRevoke||p.hasKey!==bind||bind&&p.keyRevision===previous.keyRevision||!bind&&previous.hasKey&&p.keyRevision===previous.keyRevision))return fail()
 return p
}
export async function readWeatherCredential(provider:WeatherCredentialProvider,probe:()=>Promise<unknown>,read:()=>Promise<unknown>):Promise<WeatherCredentialProfile|null>{
 const cap=await probe()
 if(cap===false)return null
 if(cap!==true)return fail()
 return parseWeatherCredential(await read(),provider)
}
