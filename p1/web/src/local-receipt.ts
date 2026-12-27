export type Counts={inserted:number;revised:number;unchanged:number}
type Input={bindingId:string;generation:string;sourceInstance:string;batchId:string;digest:string}
const token=/^[a-zA-Z0-9][a-zA-Z0-9:._-]{0,95}$/
export function receiptQuery(input:Input){
 const {bindingId,generation,sourceInstance,batchId,digest}=input
 if(!/^[0-9a-f]{32}$/.test(bindingId)||!/^[1-9][0-9]{0,9}$/.test(generation)||Number(generation)>4294967295||
    !token.test(sourceInstance)||!token.test(batchId)||!/^[0-9a-f]{64}$/.test(digest))return null
 return {bindingId,generation:Number(generation),sourceInstance,batchId,digest}
}
export function localCounts(value:unknown,batch:string):Counts|null{
 if(!value||typeof value!=='object')return null
 const {batchId,inserted,revised,unchanged}=value as Counts&{batchId:string}
 if(batchId!==batch||![inserted,revised,unchanged].every(n=>Number.isSafeInteger(n)&&n>=0))return null
 const size=inserted+revised+unchanged
 return size>0&&size<=100?{inserted,revised,unchanged}:null
}
