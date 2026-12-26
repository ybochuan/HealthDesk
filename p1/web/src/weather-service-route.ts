// Closed-only adapter for the actual S1 native owner. This is deliberately
// separate from the detached synthetic preview and from old direct provider gates.
import {parseDevice,type DeviceView} from './p4-settings.ts'
const record=(v:unknown):v is Record<string,unknown>=>v!==null&&typeof v==='object'&&!Array.isArray(v)
const exact=(v:Record<string,unknown>,names:string)=>{const keys=names.split(' ');return keys.length===Object.keys(v).length&&keys.every(k=>Object.hasOwn(v,k))}
const empty=(v:unknown)=>Array.isArray(v)&&v.length===0
const reasons=['not-connected','window-unavailable'] as const
const capabilities=['display','operationalCache','archiveNew','privateBackup','authorizedFamilyRestore','derivedExport'] as const
export type ClosedWeatherServiceCapabilities={
 schemaVersion:1,mode:'disabled',runtimeAvailable:false,actualAuthorization:false,policyRevision:null,
 allowedProviders:[],allowedCities:[],allowedProducts:[],display:false,operationalCache:false,archiveNew:false,privateBackup:false,authorizedFamilyRestore:false,derivedExport:false,reason:typeof reasons[number]
}
export function parseClosedWeatherServiceCapabilities(v:unknown):ClosedWeatherServiceCapabilities|null{
 if(!record(v)||!exact(v,'schemaVersion mode runtimeAvailable actualAuthorization policyRevision allowedProviders allowedCities allowedProducts display operationalCache archiveNew privateBackup authorizedFamilyRestore derivedExport reason')||
 v.schemaVersion!==1||v.mode!=='disabled'||v.runtimeAvailable!==false||v.actualAuthorization!==false||v.policyRevision!==null||
 ![v.allowedProviders,v.allowedCities,v.allowedProducts].every(empty)||!capabilities.every(k=>v[k]===false)||!(reasons as readonly unknown[]).includes(v.reason))return null
 return {schemaVersion:1,mode:'disabled',runtimeAvailable:false,actualAuthorization:false,policyRevision:null,allowedProviders:[],allowedCities:[],allowedProducts:[],display:false,operationalCache:false,archiveNew:false,privateBackup:false,authorizedFamilyRestore:false,derivedExport:false,reason:v.reason as typeof reasons[number]}
}
export async function readClosedWeatherServiceCapabilities(read:()=>Promise<unknown>){
 try{return parseClosedWeatherServiceCapabilities(await read())}catch{return null}
}
// The migration owner may not be present in this build. Missing or malformed
// read-only metadata is unknown; never query the former credential endpoint.
export const legacyWeatherProviders=['qweather','weatherapi'] as const
export const legacyWeatherStates=['unavailable','absent','configured','bound-metadata','cleanup-pending','unknown'] as const
export type LegacyWeatherProvider=typeof legacyWeatherProviders[number]
export type LegacyWeatherState=typeof legacyWeatherStates[number]
type LegacyMetadata={providerId:LegacyWeatherProvider,state:LegacyWeatherState}
export type ClosedLegacyWeatherStatus={schemaVersion:1,cleanupAvailable:false,providers:LegacyMetadata[]}
export function parseLegacyWeatherStatus(v:unknown):ClosedLegacyWeatherStatus|null{
 if(!record(v)||!exact(v,'schemaVersion cleanupAvailable providers')||v.schemaVersion!==1||v.cleanupAvailable!==false||!Array.isArray(v.providers)||v.providers.length!==legacyWeatherProviders.length)return null
 const rows:LegacyMetadata[]=[]
 for(const row of v.providers){
  if(!record(row)||!exact(row,'providerId state')||!(legacyWeatherProviders as readonly unknown[]).includes(row.providerId)||!(legacyWeatherStates as readonly unknown[]).includes(row.state)||rows.some(r=>r.providerId===row.providerId))return null
  rows.push({providerId:row.providerId as LegacyWeatherProvider,state:row.state as LegacyWeatherState})
 }
 return {schemaVersion:1,cleanupAvailable:false,providers:legacyWeatherProviders.map(id=>rows.find(r=>r.providerId===id)!)}
}
// Only the local device preference portion of the legacy DTO is used. A
// retained true debug capability bit or a shared-mode false bit is NOT an
// application-service grant. Project either away; reject non-boolean values.
// The old live/air/location probes are not called or trusted on this route.
export function readLocalWeatherDevice(raw:unknown):DeviceView{
 if(!record(raw)||!Object.hasOwn(raw,'weatherRuntimeAvailable')||typeof raw.weatherRuntimeAvailable!=='boolean'||
 !Object.hasOwn(raw,'locationRuntimeAvailable')||typeof raw.locationRuntimeAvailable!=='boolean'||
 (Object.hasOwn(raw,'airRuntimeAvailable')&&typeof raw.airRuntimeAvailable!=='boolean'))throw 'app.unexpected'
 const {airRuntimeAvailable:oldAir,...local}=raw
 return parseDevice({...local,weatherRuntimeAvailable:false,locationRuntimeAvailable:false})
}
