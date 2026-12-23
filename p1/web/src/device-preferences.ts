import {kinds,type Kind} from './model.ts'
import {parseCardCache} from './cards.ts'
import {decodeNavigation,type NavigationPreferences} from './navigation-preferences.ts'
export const devicePreferenceKey='hd.device-preferences.v1'
export type DevicePreferences={v:2;restoreWindow:boolean;density:'standard'|'compact';textScale:90|100|110|125;motion:'system'|'reduce';startPage:'overview'|'history'|'calendar'}
export const deviceDefaults:Readonly<DevicePreferences>=Object.freeze({v:2,restoreWindow:false,density:'standard',textScale:100,motion:'system',startPage:'overview'})
function isDisplay(v:unknown):v is Omit<DevicePreferences,'v'|'restoreWindow'>{
 if(!v||typeof v!=='object'||Array.isArray(v))return false
 const p=v as DevicePreferences
 return ['standard','compact'].includes(p.density)&&[90,100,110,125].includes(p.textScale)&&['system','reduce'].includes(p.motion)&&['overview','history','calendar'].includes(p.startPage)
}
function isDevice(v:unknown):v is DevicePreferences{
 if(!isDisplay(v))return false
 const p=v as DevicePreferences
 return Object.keys(v).length===6&&p.v===2&&typeof p.restoreWindow==='boolean'
}
export function decodeDevicePreferences(raw:string|null):DevicePreferences{
 try{
  const value=JSON.parse(raw??'null')
  if(isDevice(value))return {...value}
  if(isDisplay(value)&&(value as {v?:unknown}).v===1&&Object.keys(value).length===5&&Object.hasOwn(value,'density')&&Object.hasOwn(value,'textScale')&&Object.hasOwn(value,'motion')&&Object.hasOwn(value,'startPage'))
   return {...deviceDefaults,density:value.density,textScale:value.textScale,motion:value.motion,startPage:value.startPage}
 }catch{}
 return {...deviceDefaults}
}
export function readDevicePreferences(storage:Pick<Storage,'getItem'>):DevicePreferences{
 try{return decodeDevicePreferences(storage.getItem(devicePreferenceKey))}catch{return {...deviceDefaults}}
}
export function writeDevicePreferences(storage:Pick<Storage,'setItem'|'getItem'>,value:DevicePreferences):boolean{
 if(!isDevice(value))return false
 try{const raw=JSON.stringify(value);storage.setItem(devicePreferenceKey,raw);return storage.getItem(devicePreferenceKey)===raw}catch{return false}
}
export type OverviewView='trend'|'body'|'activity'
export type WorkspacePreferences={revision:number;view:OverviewView;cards:Kind[];navigation:NavigationPreferences|null}
export const workspaceDefaults={view:'trend' as OverviewView,cards:['bp','pulse','weight','glucose'] as Kind[]}
export function decodeWorkspacePreferences(value:unknown):WorkspacePreferences|null{
 if(!value||typeof value!=='object'||Array.isArray(value))return null
 const v=value as WorkspacePreferences
 if(!Number.isSafeInteger(v.revision)||v.revision<0||!['trend','body','activity'].includes(v.view))return null
 const cards=parseCardCache(v.cards,kinds)
 const navigation=v.navigation===undefined?null:decodeNavigation(v.navigation)
 if(v.navigation!==undefined&&!navigation)return null
 return cards?{revision:v.revision,view:v.view,cards:[...cards] as Kind[],navigation}:null
}
export function motionReduced():boolean{
 return document.documentElement.dataset.hdMotion==='reduce'||matchMedia('(prefers-reduced-motion: reduce)').matches
}
