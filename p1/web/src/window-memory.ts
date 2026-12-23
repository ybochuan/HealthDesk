import type {Remembered} from './window-geometry.ts'
export const windowMemoryKey='hd.workspace-window.v1'
export interface WindowMemory {read():Remembered|null;write(value:Remembered):boolean;clear():boolean}
export function validNormalBounds(value:unknown):Remembered|null{
 if(!value||typeof value!=='object'||Array.isArray(value))return null
 const r=value as Remembered
 if(Object.keys(r).length!==5||!Number.isInteger(r.x)||!Number.isInteger(r.y)||Math.abs(r.x)>262144||Math.abs(r.y)>262144||
  !Number.isInteger(r.width)||!Number.isInteger(r.height)||r.width<100||r.height<100||r.width>32768||r.height>32768||
  !Number.isFinite(r.scale)||r.scale!<.5||r.scale!>8)return null
 return {x:r.x,y:r.y,width:r.width,height:r.height,scale:r.scale}
}
export function localWindowMemory(storage:Pick<Storage,'getItem'|'setItem'|'removeItem'>):WindowMemory{
 return {
  read(){try{return validNormalBounds(JSON.parse(storage.getItem(windowMemoryKey)??'null'))}catch{return null}},
  write(value){const r=validNormalBounds(value);if(!r)return false;try{const raw=JSON.stringify(r);storage.setItem(windowMemoryKey,raw);return storage.getItem(windowMemoryKey)===raw}catch{return false}},
  clear(){try{storage.removeItem(windowMemoryKey);return storage.getItem(windowMemoryKey)===null}catch{return false}},
 }
}
