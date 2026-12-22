// Display authenticated, strictly parsed native output. Do not validate/convert a
// package in WebView, infer times from the host, or reinterpret a missing value.
type Scalar=string|number|null
export type Field={key:string;value:Scalar}
const object=(v:unknown):Record<string,unknown>=>v!==null&&typeof v==='object'&&!Array.isArray(v)?v as Record<string,unknown>:{}
const scalar=(v:unknown):Scalar=>typeof v==='string'||(typeof v==='number'&&Number.isFinite(v))?v:null
const field=(key:string,v:unknown):Field=>({key,value:scalar(v)})
const has=(o:Record<string,unknown>,k:string)=>Object.prototype.hasOwnProperty.call(o,k)
export function describeImportedRecord(event:unknown,projection:unknown){
 const e=object(event),p=object(e.payload),o=object(e.origin),i=object(e.identity),w=object(projection),v=object(w.view)
 const kind=typeof p.kind==='string'&&['weight','daily_steps','sleep_session'].includes(p.kind)?p.kind:null
 const values:Field[]=[],projected:Field[]=[],meta:Field[]=[]
 if(has(p,'value'))values.push(field('rawValue',p.value));if(has(p,'unit'))values.push(field('unit',p.unit));if(has(p,'date'))values.push(field('recordDate',p.date))
 const times=(['at','start','end'] as const).filter(k=>has(p,k)).map(k=>{const m=object(p[k]);return {key:k,utc:scalar(m.utc),offset:scalar(m.offset_min),zone:scalar(m.zone)}})
 const stages=Array.isArray(p.stages)?p.stages.map(s=>{const a=object(s);return {kind:scalar(a.kind),start:scalar(a.start),end:scalar(a.end)}}):null
 for(const [f,key] of [['kilograms','kilograms'],['count','count'],['date','recordDate'],['elapsed_minutes','elapsedMinutes'],['staged_minutes','stagedMinutes']] as const)if(has(v,f))projected.push(field(key,v[f]))
 for(const [f,key] of [['elapsed_ms','elapsedMs'],['staged_ms','stagedMs']] as const)if(has(w,f)&&w[f]!=null)projected.push(field(key,w[f]))
 if(has(e,'revision'))meta.push(field('sourceRevision',e.revision));if(has(e,'source_modified_utc'))meta.push(field('sourceModified',e.source_modified_utc))
 if(has(o,'app'))meta.push(field('sourceApp',o.app));if(has(o,'device'))meta.push(field('sourceDevice',o.device))
 for(const [f,key] of [['external_id','sourceId'],['file_sha256','fileHash'],['locator','sourceLocator']] as const)if(has(i,f))meta.push(field(key,i[f]))
 if(has(w,'projection_version'))meta.push(field('projectionVersion',w.projection_version));if(has(w,'iana_tzdb'))meta.push(field('tzdb',w.iana_tzdb))
 return {kind,values,times,stages,meta,projected}
}
