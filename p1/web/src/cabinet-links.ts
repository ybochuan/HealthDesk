// The native projection already applies account/member authority. A relationship is
// presentable only while both endpoints are present in this same current snapshot.
export type Choice={id:string;label:string}
export type Pair={doseId:string;lotId:string;linked:boolean;revision:number}
export type LinkBook={choices:Choice[];doses:Choice[];links:Pair[]}
export type LinkChange={operation:string;doseId:string;lotId:string;expected:number;linked:boolean;reason:string}
function choices(x:unknown):x is Choice[]{return Array.isArray(x)&&x.every(o=>o&&typeof o.id==='string'&&o.id&&typeof o.label==='string')&&new Set(x.map(o=>o.id)).size===x.length}
export function parseLinkBook(input:unknown):LinkBook|null{
 if(!input||typeof input!=='object')return null
 const b=input as LinkBook
 if(!choices(b.choices)||!choices(b.doses)||!Array.isArray(b.links)||!b.links.every(e=>e&&typeof e.doseId==='string'&&typeof e.lotId==='string'&&typeof e.linked==='boolean'&&Number.isSafeInteger(e.revision)&&e.revision>0))return null
 if(new Set(b.links.map(e=>JSON.stringify([e.doseId,e.lotId]))).size!==b.links.length)return null
 return b
}
export function visiblePairs(b:LinkBook|null){
 if(!b)return []
 const ds=new Set(b.doses.map(d=>d.id)),ls=new Set(b.choices.map(l=>l.id))
 return b.links.filter(e=>e.linked&&ds.has(e.doseId)&&ls.has(e.lotId))
}
export function pairState(b:LinkBook|null,doseId:string,lotId:string){
 if(!b?.doses.some(d=>d.id===doseId)||!b.choices.some(l=>l.id===lotId))return null
 const p=b.links.find(e=>e.doseId===doseId&&e.lotId===lotId)
 return {linked:p?.linked??false,expected:p?.revision??0}
}
