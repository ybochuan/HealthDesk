// An isolated *synthetic* UI contract. No native commands, provider calls,
// credential targets, real service authorization or health archive operations.
import {providerIds,type WeatherProvider} from './p4-weather-providers.ts'
import {cities,refreshes} from './p4-settings.ts'
export {providerIds,cities,refreshes}
export type WeatherSettingsCity=typeof cities[number]
export type WeatherSettingsRefresh=typeof refreshes[number]
export type WeatherServicePreferences={
 provider:WeatherProvider,city:WeatherSettingsCity|null,favorites:WeatherSettingsCity[],
 weatherEnabled:boolean,autoLocate:boolean,notifyAlerts:boolean,refresh:WeatherSettingsRefresh
}
export const serviceStates=['not-connected','awaiting-license','offline','quota-exhausted','rate-limited','circuit-open','source-unavailable','permission-revoked','available'] as const
export type WeatherServiceState=typeof serviceStates[number]
export type WeatherPreviewStatus=WeatherServiceState|'invalid'|'unsaved'|'paused'|'disabled'|'no-city'
type SyntheticService={provider:WeatherProvider,city:WeatherSettingsCity|null,state:WeatherServiceState,checkedAt:string|null,retryAt:string|null}
type SyntheticReceipt={provider:WeatherProvider,city:WeatherSettingsCity,sourceAt:string,receivedAt:string,expiresAt:string,attribution:'Fixture provider',licenseRevision:string}
export type WeatherServicePreview={
 schemaVersion:1,mode:'synthetic-preview',revision:number,now:string,preferences:WeatherServicePreferences,
 networkPaused:boolean,service:SyntheticService,receipt:SyntheticReceipt|null,
 publicCachePresent:boolean,legacyWeatherConfig:'none'|'recognized'|'unknown'
}
const mode='synthetic-preview' as const
const record=(raw:unknown):raw is Record<string,unknown>=>typeof raw==='object'&&raw!==null&&!Array.isArray(raw)
const exact=(raw:Record<string,unknown>,expected:string)=>{const fields=expected.split(' ');return fields.length===Object.keys(raw).length&&fields.every(k=>Object.hasOwn(raw,k))}
const oneOf=<T>(list:readonly T[],x:unknown):x is T=>list.includes(x as T)
const validRevision=(x:unknown):x is number=>typeof x==='number'&&Number.isSafeInteger(x)&&x>=0&&x<Number.MAX_SAFE_INTEGER
const validInstant=(x:unknown):x is string=>typeof x==='string'&&/^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z$/.test(x)&&Number.isFinite(Date.parse(x))&&new Date(x).toISOString().replace('.000Z','Z')===x
const nullableInstant=(x:unknown):x is string|null=>x===null||validInstant(x)
const nullableCity=(x:unknown):x is WeatherSettingsCity|null=>x===null||oneOf(cities,x)
function preferences(raw:unknown):WeatherServicePreferences|null{
 if(!record(raw)||!exact(raw,'provider city favorites weatherEnabled autoLocate notifyAlerts refresh')||
 !oneOf(providerIds,raw.provider)||!nullableCity(raw.city)||!Array.isArray(raw.favorites)||
 !raw.favorites.every(c=>oneOf(cities,c))||new Set(raw.favorites).size!==raw.favorites.length||
 typeof raw.weatherEnabled!=='boolean'||typeof raw.autoLocate!=='boolean'||typeof raw.notifyAlerts!=='boolean'||!oneOf(refreshes,raw.refresh))return null
 return {provider:raw.provider,city:raw.city,favorites:cities.filter(c=>(raw.favorites as unknown[]).includes(c)),weatherEnabled:raw.weatherEnabled,autoLocate:raw.autoLocate,notifyAlerts:raw.notifyAlerts,refresh:raw.refresh}
}
export function sameWeatherPreferences(a:WeatherServicePreferences,b:WeatherServicePreferences){
 return a.provider===b.provider&&a.city===b.city&&a.weatherEnabled===b.weatherEnabled&&a.autoLocate===b.autoLocate&&a.notifyAlerts===b.notifyAlerts&&a.refresh===b.refresh&&a.favorites.length===b.favorites.length&&a.favorites.every(c=>b.favorites.includes(c))
}
export function parseWeatherServicePreview(raw:unknown):WeatherServicePreview|null{
 if(!record(raw)||!exact(raw,'schemaVersion mode revision now preferences networkPaused service receipt publicCachePresent legacyWeatherConfig')||
 raw.schemaVersion!==1||raw.mode!==mode||!validRevision(raw.revision)||!validInstant(raw.now)||typeof raw.networkPaused!=='boolean'||
 typeof raw.publicCachePresent!=='boolean'||!oneOf(['none','recognized','unknown'] as const,raw.legacyWeatherConfig))return null
 const pref=preferences(raw.preferences),svc=raw.service,now=Date.parse(raw.now)
 if(!pref||!record(svc)||!exact(svc,'provider city state checkedAt retryAt')||
 svc.provider!==pref.provider||svc.city!==pref.city||!oneOf(serviceStates,svc.state)||
 !nullableInstant(svc.checkedAt)||!nullableInstant(svc.retryAt)||(svc.checkedAt!==null&&Date.parse(svc.checkedAt)>now))return null
 if(svc.retryAt!==null&&!oneOf(['quota-exhausted','rate-limited','circuit-open','source-unavailable'] as const,svc.state))return null
 let receipt:SyntheticReceipt|null=null
 const source=raw.receipt
 if(source!==null){
  if(!raw.publicCachePresent||!record(source)||!exact(source,'provider city sourceAt receivedAt expiresAt attribution licenseRevision')||
   source.provider!==pref.provider||!oneOf(cities,source.city)||source.city!==pref.city||!validInstant(source.sourceAt)||
   !validInstant(source.receivedAt)||!validInstant(source.expiresAt)||source.attribution!=='Fixture provider'||
   typeof source.licenseRevision!=='string'||!/^fixture-license-[a-z0-9-]{1,32}$/.test(source.licenseRevision))return null
  const sourceTime=Date.parse(source.sourceAt),received=Date.parse(source.receivedAt),expires=Date.parse(source.expiresAt)
  if(sourceTime>received||received>now||received>=expires||expires>received+900000)return null
  receipt={provider:pref.provider,city:source.city,sourceAt:source.sourceAt,receivedAt:source.receivedAt,expiresAt:source.expiresAt,attribution:source.attribution,licenseRevision:source.licenseRevision}
 }
 return {schemaVersion:1,mode,revision:raw.revision,now:raw.now,preferences:pref,networkPaused:raw.networkPaused,service:{provider:pref.provider,city:pref.city,state:svc.state,checkedAt:svc.checkedAt,retryAt:svc.retryAt},receipt,publicCachePresent:raw.publicCachePresent,legacyWeatherConfig:raw.legacyWeatherConfig}
}
type PreviewProjection={
 status:WeatherPreviewStatus,actualAuthorization:false,dirty:boolean,checkedAt:string|null,retryAt:string|null,
 receipt:(SyntheticReceipt&{freshness:'sample-only'|'expired'})|null,canSave:boolean,canCheck:boolean,canClearCache:boolean,canCleanLegacy:boolean
}
const failed:PreviewProjection={status:'invalid',actualAuthorization:false,dirty:false,checkedAt:null,retryAt:null,receipt:null,canSave:false,canCheck:false,canClearCache:false,canCleanLegacy:false}
export function projectWeatherServiceSettings(raw:unknown,draftRaw:unknown):PreviewProjection{
 const preview=parseWeatherServicePreview(raw),draft=preferences(draftRaw)
 if(!preview||!draft)return {...failed}
 const dirty=!sameWeatherPreferences(preview.preferences,draft)
 const status:WeatherPreviewStatus=dirty?'unsaved':preview.networkPaused?'paused':!draft.weatherEnabled?'disabled':draft.city===null?'no-city':preview.service.state
 const showFacts=!dirty
 const canShowReceipt=showFacts&&preview.service.state!=='permission-revoked'&&preview.service.state!=='awaiting-license'
 const receipt=canShowReceipt&&preview.receipt?{...preview.receipt,freshness:Date.parse(preview.now)>=Date.parse(preview.receipt.expiresAt)?'expired' as const:'sample-only' as const}:null
 const retryAt=showFacts&&status===preview.service.state&&preview.service.retryAt&&Date.parse(preview.service.retryAt)>Date.parse(preview.now)?preview.service.retryAt:null
 return {status,actualAuthorization:false,dirty,checkedAt:showFacts?preview.service.checkedAt:null,retryAt,receipt,canSave:dirty,canCheck:!dirty,canClearCache:!dirty&&preview.publicCachePresent,canCleanLegacy:!dirty&&preview.legacyWeatherConfig==='recognized'}
}
type ConfirmationKind='clear-public-cache'|'clear-known-legacy-weather'
type Stamp={mode:typeof mode,expectedRevision:number,contextEpoch:number}
type SaveAction=Stamp&{kind:'save-preferences',preferences:WeatherServicePreferences}
type CheckAction=Stamp&{kind:'check-service'}
export type WeatherPreviewConfirmation=Stamp&{kind:ConfirmationKind}
type CleanupAction=WeatherPreviewConfirmation&{confirmed:true}
export type WeatherPreviewAction=SaveAction|CheckAction|CleanupAction
function stamp(preview:WeatherServicePreview,contextEpoch:number):Stamp{return {mode,expectedRevision:preview.revision,contextEpoch}}
export function requestPreviewAction(raw:unknown,draftRaw:unknown,contextEpoch:number,kind:'save-preferences'|'check-service'):WeatherPreviewAction|null{
 const model=parseWeatherServicePreview(raw),draft=preferences(draftRaw)
 if(!model||!draft||!validRevision(contextEpoch))return null
 const projected=projectWeatherServiceSettings(model,draft)
 if(kind==='save-preferences'&&projected.canSave)return {...stamp(model,contextEpoch),kind,preferences:draft}
 if(kind==='check-service'&&projected.canCheck)return {...stamp(model,contextEpoch),kind}
 return null
}
export function beginPreviewConfirmation(raw:unknown,draftRaw:unknown,contextEpoch:number,kind:ConfirmationKind):WeatherPreviewConfirmation|null{
 const model=parseWeatherServicePreview(raw)
 if(!model||!validRevision(contextEpoch))return null
 const view=projectWeatherServiceSettings(model,draftRaw)
 if(kind==='clear-public-cache'&&view.canClearCache||kind==='clear-known-legacy-weather'&&view.canCleanLegacy)return {...stamp(model,contextEpoch),kind}
 return null
}
export function confirmPreviewAction(raw:unknown,draftRaw:unknown,contextEpoch:number,confirmation:unknown):WeatherPreviewAction|null{
 if(!record(confirmation)||!exact(confirmation,'mode expectedRevision contextEpoch kind')||confirmation.mode!==mode||confirmation.contextEpoch!==contextEpoch||
 !oneOf(['clear-public-cache','clear-known-legacy-weather'] as const,confirmation.kind))return null
 const current=beginPreviewConfirmation(raw,draftRaw,contextEpoch,confirmation.kind)
 if(!current||current.expectedRevision!==confirmation.expectedRevision)return null
 return {...current,confirmed:true}
}
// Only a deterministic test-fixture reducer; actual settings persistence and
// native cleanup require separate reviewed authorization/receipt paths.
export function applyPreviewAction(raw:unknown,action:unknown,contextEpoch:number):WeatherServicePreview|null{
 const model=parseWeatherServicePreview(raw)
 if(!model||!validRevision(contextEpoch)||!record(action)||action.mode!==mode||action.expectedRevision!==model.revision||action.contextEpoch!==contextEpoch)return null
 if(action.kind==='check-service'&&exact(action,'mode expectedRevision contextEpoch kind'))return model
 if(!validRevision(model.revision+1))return null
 const revision=model.revision+1
 if(action.kind==='save-preferences'&&exact(action,'mode expectedRevision contextEpoch kind preferences')){
  const draft=preferences(action.preferences)
  if(!draft||sameWeatherPreferences(draft,model.preferences))return null
  const changedScope=draft.provider!==model.preferences.provider||draft.city!==model.preferences.city
  return {...model,revision,preferences:draft,...changedScope?{service:{provider:draft.provider,city:draft.city,state:'not-connected',checkedAt:null,retryAt:null},receipt:null}:{}}
 }
 if(!exact(action,'mode expectedRevision contextEpoch kind confirmed')||action.confirmed!==true)return null
 if(action.kind==='clear-public-cache'&&model.publicCachePresent)return {...model,revision,receipt:null,publicCachePresent:false}
 if(action.kind==='clear-known-legacy-weather'&&model.legacyWeatherConfig==='recognized')return {...model,revision,legacyWeatherConfig:'none'}
 return null
}
