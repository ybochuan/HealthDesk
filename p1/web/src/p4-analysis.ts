import {currentResults,type Report,type LabRow} from './reports.ts'
export type Scope='singleReport'|'compareReports'
export type RowKey={reportId:string,index:number,expectedRevision:number}
export type LocalRow=RowKey & {row:LabRow}
export type Selection={scope:Scope,rows:RowKey[]}
export function activeEvidenceReports(reports:Report[]){
 return reports.map(r=>({id:r.id,name:r.name,rows:currentResults(r).filter(d=>!d.skip&&!d.voided).map(d=>({reportId:r.id,index:d.index,expectedRevision:d.version,row:d.row}))})).filter(r=>r.rows.length)
}
export function makeSelection(scope:Scope,rows:RowKey[]):Selection{return {scope,rows:rows.map(({reportId,index,expectedRevision})=>({reportId,index,expectedRevision}))}}
export function canPreview(scope:Scope,rows:RowKey[]){
 const key=(r:RowKey)=>r.reportId+':'+r.index
 return rows.length>0&&rows.length<=32&&new Set(rows.map(key)).size===rows.length&&new Set(rows.map(r=>r.reportId)).size===(scope==='compareReports'?2:1)
}

type Omitted={reason:'unsupportedMetric'|'unsupportedUnit',count:number}
type Origin={evidenceId:string,reportId:string,index:number,revision:number,page:number,rect:number[]}
type Fact={evidenceId:string,sourceAlias:string,metricCode:string,date:string,value:string,unit:string}
const routes=['namedService','aggregatorNeedsUpstream','loopbackMayForward','unknownUpstream'] as const
export type Preview={canConfirm:boolean,routeDisclosure:typeof routes[number],previewId:string|null,digest:string,recipient:string,modelId:string,referenceVersion:number,expiresInSeconds:number,payloadJson:string,origins:Origin[],omitted:Omitted[]}
function fail():never{throw 'app.unexpected'}
function record(v:unknown):v is Record<string,unknown>{return !!v&&typeof v==='object'&&!Array.isArray(v)}
function exact(v:unknown,fields:string):v is Record<string,unknown>{
 if(!record(v))return false
 const keys=fields.split(' ')
 return Object.keys(v).length===keys.length&&keys.every(k=>Object.hasOwn(v,k))
}
const hex=(v:unknown,len:number)=>typeof v==='string'&&v.length===len&&/^[0-9a-f]+$/.test(v)
const bounded=(v:unknown,low:number,high:number):v is number=>Number.isSafeInteger(v)&&Number(v)>=low&&Number(v)<=high
export const previewTicket=(raw:unknown)=>record(raw)&&hex(raw.previewId,32)?raw.previewId as string:null
export function confirmedLocally(raw:unknown){return exact(raw,'state networkUsed')&&raw.state==='verifiedLocally'&&raw.networkUsed===false}
// Data displayed as exact serialized facts must never fall back to rendering an unvalidated IPC object.
// Native owns the metric catalogue and minimization; this checks the display envelope and exact local sources.
export function parsePreview(raw:unknown,scope:Scope,selected:LocalRow[],recipient:string,modelId:string):Preview{
 if(!exact(raw,'previewId canConfirm digest recipient modelId routeDisclosure payloadJson referenceVersion expiresInSeconds origins omitted')||typeof raw.canConfirm!=='boolean'||(raw.canConfirm?!hex(raw.previewId,32):raw.previewId!==null)||!hex(raw.digest,64)||!routes.some(r=>r===raw.routeDisclosure)||raw.recipient!==recipient||raw.modelId!==modelId||
 !bounded(raw.referenceVersion,1,Number.MAX_SAFE_INTEGER)||(raw.canConfirm?!bounded(raw.expiresInSeconds,1,120):raw.expiresInSeconds!==0)||typeof raw.payloadJson!=='string'||raw.payloadJson.length>32768||!Array.isArray(raw.origins)||!Array.isArray(raw.omitted)||raw.omitted.length>2)return fail()
 const bundle:unknown=JSON.parse(raw.payloadJson)
 if(!exact(bundle,'schema scope sources facts comparisons')||bundle.schema!==1||bundle.scope!==scope||!Array.isArray(bundle.comparisons)||bundle.comparisons.length||!Array.isArray(bundle.facts)||
 bundle.facts.length>selected.length||!Array.isArray(bundle.sources)||bundle.sources.length>(scope==='singleReport'?1:2)||raw.canConfirm!==(bundle.sources.length===(scope==='singleReport'?1:2))||JSON.stringify(bundle)!==raw.payloadJson||raw.origins.length!==bundle.facts.length)return fail()
 const aliases=new Set<string>(),facts=new Map<string,Fact>()
 for(const src of bundle.sources){if(!exact(src,'sourceAlias')||!hex(src.sourceAlias,32)||aliases.has(src.sourceAlias as string))return fail();aliases.add(src.sourceAlias as string)}
 for(const f of bundle.facts){
  if(!exact(f,'evidenceId sourceAlias metricCode date value unit')||!hex(f.evidenceId,32)||aliases.has(f.evidenceId as string)||facts.has(f.evidenceId as string)||!aliases.has(String(f.sourceAlias))||
    typeof f.metricCode!=='string'||!/^[a-z][a-z0-9-]{0,31}$/.test(f.metricCode)||typeof f.date!=='string'||!/^\d{4}-\d\d-\d\d$/.test(f.date)||typeof f.value!=='string'||!/^\d{1,6}(\.\d{1,4})?$/.test(f.value)||typeof f.unit!=='string')return fail()
  facts.set(f.evidenceId as string,f as unknown as Fact)
 }
 const seen=new Set<string>(),locators=new Set<string>(),reportMap=new Map<string,string>()
 for(const o of raw.origins){
  if(!exact(o,'evidenceId reportId index revision page rect')||typeof o.evidenceId!=='string'||seen.has(o.evidenceId))return fail()
  const fact=facts.get(o.evidenceId),selectedRow=selected.find(r=>r.reportId===o.reportId&&r.index===o.index&&r.expectedRevision===o.revision)
  if(!fact||!selectedRow)return fail()
  const source=selectedRow.row,key=selectedRow.reportId+':'+selectedRow.index
  if(locators.has(key)||source.page!==o.page||!Array.isArray(o.rect)||o.rect.length!==4||!o.rect.every((v,i)=>bounded(v,0,1000)&&source.rect[i]===v)||fact.date!==source.date||fact.unit!==source.unit||fact.value!==source.value)return fail()
  if(reportMap.has(selectedRow.reportId)&&reportMap.get(selectedRow.reportId)!==fact.sourceAlias)return fail()
  reportMap.set(selectedRow.reportId,fact.sourceAlias);seen.add(o.evidenceId);locators.add(key)
 }
 if(new Set(reportMap.values()).size!==aliases.size)return fail()
 let count=0;const reasons=new Set<string>()
 for(const o of raw.omitted){if(!exact(o,'reason count')||(o.reason!=='unsupportedMetric'&&o.reason!=='unsupportedUnit')||reasons.has(o.reason)||!bounded(o.count,1,32))return fail();reasons.add(o.reason);count+=o.count}
 if(count+facts.size!==selected.length)return fail()
 return raw as unknown as Preview
}
