import type {Category,Fact} from './visit'
export type ExportFormat='print'|'csv'|'json'
export type ExportLocale='zh'|'en'
export type OptionalField='note'|'reason'|'doctor'|'diagnosis'|'advice'|'revisit'|'frequency'|'adherence'|'start'|'end'|'stop'
type PlainKind='daily'|'follow'|'sleep'|'activity'|'episode'|'symptom'|'encounter'|'medication'|'reaction'
export type RowRef={kind:PlainKind,id:string,revision:number}|{kind:'lab',reportId:string,index:number,revision:number}|{
 kind:'routine',day:string,planOperation:string,planRevision:number,sleepId:string,sleepRevision:number,selectionOperation:string|null,selectionRevision:number|null
}
export type CatalogRequest={schemaVersion:1,locale:ExportLocale,from:string,to:string}
export type CatalogFact={rowRef:RowRef,category:Category,date:string,time:string,zone:string,offset:number|null,
 metric:string,value:string,unit:string,context:string,source:string,optional:[OptionalField,string][],links:string[],linkId:string}
export type Catalog={schemaVersion:1,stamp:string,rows:CatalogFact[]}
export type SelectableFact=Fact&{rowRef:RowRef,optional:CatalogFact['optional']}
export type Selection={schemaVersion:1,locale:ExportLocale,format:ExportFormat,from:string,to:string,categories:Category[],
 selected:{ref:RowRef,optionalFields:OptionalField[]}[],includeMemberName:boolean,printQuestion?:string}
export type PrepareRequest={stamp:string,selection:Selection}
export type Preview={schemaVersion:1,permit:string,digest:string,headers:string[],rows:string[][],
 rowMeta:{category:Category,offset:number|null}[],format:ExportFormat,memberName:string|null,printQuestion:string|null,selectedCount:number,omittedCount:number}
const categories=new Set<Category>(['bp','pulse','weight','glucose','temp','labs','plans','sleep','activity','routine','episode','encounter','medication','reaction'])
const optionKeys=new Set<OptionalField>(['note','reason','doctor','diagnosis','advice','revisit','frequency','adherence','start','end','stop'])
const isId=(id:unknown)=>typeof id==='string'&&/^[0-9a-f]{32}$/.test(id)
const isDigest=(id:unknown)=>typeof id==='string'&&/^[0-9a-f]{64}$/.test(id)
const positive=(n:unknown)=>typeof n==='number'&&Number.isSafeInteger(n)&&n>0
const zeroOrMore=(n:unknown)=>typeof n==='number'&&Number.isSafeInteger(n)&&n>=0
const offset=(n:unknown)=>n===null||(typeof n==='number'&&Number.isInteger(n))
function validRef(r:RowRef):boolean{
 if(!r||typeof r!=='object')return false
 if(r.kind==='routine')return /^\d{4}-\d{2}-\d{2}$/.test(r.day)&&isId(r.planOperation)&&positive(r.planRevision)&&isId(r.sleepId)&&positive(r.sleepRevision)&&
  ((r.selectionOperation===null&&r.selectionRevision===null)||(isId(r.selectionOperation)&&positive(r.selectionRevision)))
 if(r.kind==='lab')return isId(r.reportId)&&zeroOrMore(r.index)&&positive(r.revision)
 return ['daily','follow','sleep','activity','episode','symptom','encounter','medication','reaction'].includes(r.kind)&&isId(r.id)&&positive(r.revision)
}
export function validCatalog(c:Catalog,request:CatalogRequest):boolean{
 return !!c&&c.schemaVersion===1&&isDigest(c.stamp)&&Array.isArray(c.rows)&&c.rows.length<=50000&&
  new Set(c.rows.map(r=>r.linkId)).size===c.rows.length&&c.rows.every(r=>
   categories.has(r.category)&&validRef(r.rowRef)&&typeof r.linkId==='string'&&r.linkId.length>0&&
   [r.date,r.time,r.zone,r.metric,r.value,r.unit,r.context,r.source].every(v=>typeof v==='string')&&
   r.date>=request.from&&r.date<=request.to&&offset(r.offset)&&Array.isArray(r.links)&&r.links.every(v=>typeof v==='string')&&
   Array.isArray(r.optional)&&r.optional.every(v=>Array.isArray(v)&&v.length===2&&optionKeys.has(v[0])&&typeof v[1]==='string'))
}
export function catalogFacts(rows:CatalogFact[]):SelectableFact[]{
 return rows.map(r=>{
  const clinical=['encounter','medication','reaction'].includes(r.category)
  return {id:r.linkId,rowRef:r.rowRef,optional:r.optional,category:r.category,date:r.date,time:r.time,zone:r.zone,offset:r.offset??undefined,
   metric:r.metric,value:r.value,unit:r.unit,context:r.context,source:r.source,links:r.links,
   note:clinical?'':r.optional[0]?.[1]??'',privateFields:clinical?r.optional.map(([key,text])=>({key,text})):undefined}
 })
}
export function selectRefs(rows:SelectableFact[],notes:Set<string>):Selection['selected']{
 return rows.map(r=>({ref:r.rowRef,optionalFields:r.optional.filter(([key])=>notes.has(r.privateFields?r.id+':'+key:r.id)).map(([key])=>key)}))
}
export function validPreview(p:Preview,request:PrepareRequest,eligible:number):boolean{
 const s=request.selection
 return !!p&&p.schemaVersion===1&&isId(p.permit)&&isDigest(p.digest)&&p.format===s.format&&
  p.selectedCount===s.selected.length&&p.omittedCount===eligible-p.selectedCount&&zeroOrMore(p.omittedCount)&&
  (s.includeMemberName?(typeof p.memberName==='string'&&p.memberName.length>0):p.memberName===null)&&
  p.printQuestion===(s.printQuestion??null)&&Array.isArray(p.headers)&&p.headers.length===(s.includeMemberName?12:11)&&p.headers.every(x=>typeof x==='string')&&
  Array.isArray(p.rows)&&p.rows.length===p.selectedCount&&p.rows.every((row,i)=>Array.isArray(row)&&row.length===p.headers.length&&row[0]==='#'+(i+1)&&row.every(x=>typeof x==='string')&&
   (!s.includeMemberName||row[11]===p.memberName))&&Array.isArray(p.rowMeta)&&p.rowMeta.length===p.rows.length&&p.rowMeta.every(r=>categories.has(r.category)&&offset(r.offset))
}
export function previewFacts(p:Preview):(Fact&{ref:string,related:string})[]{
 return p.rows.map((row,i)=>({id:row[0]!,ref:row[0]!,category:p.rowMeta[i]!.category,offset:p.rowMeta[i]!.offset??undefined,
  date:row[1]!,time:row[2]!,zone:row[3]!,metric:row[4]!,value:row[5]!,unit:row[6]!,context:row[7]!,source:row[8]!,related:row[9]!,note:row[10]!,links:[]}))
}
