export type Target={kind:'Measurement'|'Sleep'|'Activity',id:string,revision:number,day:string}
export type Item={Snapshot:{id:string,day:string,at:number,provider:string,city:string,basis:number,voided:boolean,revision:number}}|{Target:Target}|{Link:{id:string,snapshot:string,target:Target,stale:boolean,unlinked:boolean,revision:number}}
type Row=Record<string,unknown>
function check(value:unknown):asserts value{if(!value)throw Error('input.invalid')}
function row(x:unknown,keys:string):asserts x is Row{
 check(x&&typeof x==='object'&&!Array.isArray(x)&&Object.keys(x).sort().join(' ')===keys.split(' ').sort().join(' '))
}
function day(x:unknown):x is string{return typeof x==='string'&&/^\d{4}-\d\d-\d\d$/.test(x)&&Number.isFinite(Date.parse(x))&&new Date(x).toISOString().slice(0,10)===x}
export function handle(x:unknown,n=32){check(typeof x==='string'&&x.length===n&&/^[0-9a-f]+$/.test(x));return x}
function positive(x:unknown):x is number{return typeof x==='number'&&Number.isSafeInteger(x)&&x>0}
function flag(x:unknown):x is boolean{return typeof x==='boolean'}
export function settings(x:unknown){
 row(x,'enabled revision')
 check(flag(x.enabled)&&(positive(x.revision)||(!x.enabled&&x.revision===0)))
 return {enabled:x.enabled,revision:x.revision}
}
export function historyQuery(from:string,to:string,city:string,provider:string,basis:string){
 check(day(from)&&day(to)&&from<=to&&Date.parse(to)-Date.parse(from)<366*86400000)
 check((!city||/^\d{1,16}$/.test(city))&&(!provider||/^[a-z0-9-]{1,64}$/.test(provider))&&['','0','1'].includes(basis))
 return {History:{from,to,cities:city?[city]:[],provider:provider||null,basis:basis===''?null:Number(basis)}}
}
export function target(x:unknown):Target{
 row(x,'kind id day revision')
 check(typeof x.id==='string'&&/^[A-Fa-f0-9]{32}$/.test(x.id)&&day(x.day)&&positive(x.revision)&&['Measurement','Sleep','Activity'].some(k=>k===x.kind))
 return x as Target
}
const source='healthdesk-owned-fixture'
export function pageResult(x:unknown,key:'Target'|'Snapshot'|'Link'){
 check(Array.isArray(x)&&x.length===2&&Array.isArray(x[0])&&x[0].length<=50)
 const next=x[1]===null?null:handle(x[1])
 for(const item of x[0]){
  row(item,key)
  const v=item[key]
  if(key==='Snapshot'){
   row(v,'id day at provider city basis voided revision')
   check(handle(v.id)&&day(v.day)&&positive(v.at)&&v.provider===source&&typeof v.city==='string'&&/^\d{1,16}$/.test(v.city)&&(v.basis===0||v.basis===1)&&flag(v.voided)&&positive(v.revision))
  }else if(key==='Link'){
   row(v,'id snapshot target stale unlinked revision')
   check(handle(v.id)&&handle(v.snapshot)&&target(v.target)&&flag(v.stale)&&flag(v.unlinked)&&positive(v.revision))
  }else target(v)
 }
 return {items:x[0] as Item[],next}
}
export function payload(x:unknown){
 row(x,'schemaVersion providerId productId policyId termsVersion attributions sourceRevision cityId zone cityDay basis applicableAtMs sourceClockKind sourceAtMs validFromMs validUntilMs fetchedAtMs temperatureC humidityPct')
 check(x.schemaVersion===1&&x.providerId===source&&x.productId==='current'&&x.policyId==='fixture-current-v1'&&x.termsVersion==='fixture-unrestricted-v1')
 check(Array.isArray(x.attributions)&&x.attributions.length===1&&typeof x.attributions[0]==='string'&&x.attributions[0].length<=128&&typeof x.sourceRevision==='string'&&x.sourceRevision.length<=128)
 check(day(x.cityDay)&&typeof x.cityId==='string'&&/^\d{1,16}$/.test(x.cityId)&&typeof x.zone==='string'&&x.zone.length<=64)
 check(x.basis==='observation'&&x.sourceClockKind==='observationAt'||x.basis==='modelEstimate'&&(x.sourceClockKind==='modelIssuedAt'||x.sourceClockKind==='modelInitializedAt'))
 check(positive(x.applicableAtMs)&&positive(x.sourceAtMs)&&positive(x.validFromMs)&&positive(x.validUntilMs)&&positive(x.fetchedAtMs)&&x.sourceAtMs<=x.fetchedAtMs&&x.validFromMs<=x.applicableAtMs&&x.applicableAtMs<x.validUntilMs)
 const valid=(v:unknown,a:number,b:number)=>v===null||typeof v==='number'&&v>=a&&v<=b
 check(valid(x.temperatureC,-150,150)&&valid(x.humidityPct,0,100)&&(x.temperatureC!==null||x.humidityPct!==null))
 return {cityId:x.cityId,basis:x.basis,sourceAtMs:x.sourceAtMs,fetchedAtMs:x.fetchedAtMs,validFromMs:x.validFromMs,validUntilMs:x.validUntilMs,providerId:x.providerId,sourceRevision:x.sourceRevision,cityDay:x.cityDay,zone:x.zone,at:x.applicableAtMs,temperature:x.temperatureC,humidity:x.humidityPct,credit:x.attributions[0] as string}
}
