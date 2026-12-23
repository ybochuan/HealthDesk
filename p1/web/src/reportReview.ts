import {lowConfidence,ocrUnitIssue} from './ocr.ts'
import type {LabRow,Report} from './reports.ts'
export const scopes=['all','pending','attention','date','page'] as const
export type Scope=typeof scopes[number]
export type ReviewRow={row:LabRow,index:number,state:string}
export function inScope(item:ReviewRow,scope:Scope,page:number){
 if(scope==='all')return true
 if(scope==='page')return item.row.page===page
 if(item.state!=='labPending')return false
 if(scope==='date')return !item.row.date
 if(scope==='attention')return lowConfidence(item.row)||!!ocrUnitIssue(item.row)
 return true
}
export const reviewFields=['metric','value','unit','date','range','flag','context'] as const
export function changedFields(original:LabRow,actual:LabRow){
 return reviewFields.filter(key=>original[key]!==actual[key])
}
// Compare the first confirmed version with its source, independent of later revisions.
export function correctedCount(r:Report){
 return r.decisions.filter(d=>!d.skip&&r.candidates[d.index]&&changedFields(r.candidates[d.index],d.row).length>0).length
}
