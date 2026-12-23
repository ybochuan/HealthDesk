// Resolve a civil minute by checking candidates against the WebView's offline time zone rules.
export const localZone=()=>Intl.DateTimeFormat().resolvedOptions().timeZone||'UTC'
const available=Intl as typeof Intl & {supportedValuesOf?:(key:'timeZone')=>string[]}
const zones=[...new Set([localZone(),'UTC',...available.supportedValuesOf?.('timeZone')??[]])]
export function zoneList(){return zones}
export function clock(zone:string){
 const formatter=new Intl.DateTimeFormat('en-CA',{timeZone:zone,hourCycle:'h23',year:'numeric',month:'2-digit',day:'2-digit',hour:'2-digit',minute:'2-digit',second:'2-digit'})
 function civil(ms:number){
  const parts=Object.fromEntries(formatter.formatToParts(ms).map(p=>[p.type,p.value]))
  return Date.parse(parts.year.padStart(4,'0')+'-'+parts.month+'-'+parts.day+'T'+parts.hour+':'+parts.minute+':'+parts.second+'Z')
 }
 return (date:string,time:string)=>{
  const wall=Date.parse(date+'T'+time+':00Z')
  if(!Number.isFinite(wall))return []
  const offsets=new Set<number>()
  for(const h of [-24,0,24]){
   const instant=wall+h*3600000
   const minutes=(civil(instant)-instant)/60000
   if(Number.isInteger(minutes)&&Math.abs(minutes)<=840&&civil(wall-minutes*60000)===wall)offsets.add(minutes)
  }
  return [...offsets].sort((a,b)=>b-a)
 }
}
export function utcLabel(m:number){
 return 'UTC'+(m<0?'-':'+')+String(Math.floor(Math.abs(m)/60)).padStart(2,'0')+':'+String(Math.abs(m)%60).padStart(2,'0')
}
