// Isolated alert feed. Native bulletin timestamps are Unix seconds.
type Ref={id:string,issued_at:number}
type Bulletin=Ref & {starts_at:number,ends_at:number,issuer:string,description:string,withdrawn:boolean,supersedes:Ref|null}
export type Feed={source:'synthetic',scope:'city-point',receivedAt:number,feed:{status:'reported'|'explicit_none'|'unavailable',items:Bulletin[]}}
const seconds=(n:number)=>Number.isInteger(n)&&n>=946684800&&n<4102444800
const clean=(s:string,max:number)=>typeof s==='string'&&s.length<=max&&!!s.trim()&&!/[\u0000-\u0008\u000b\u000c\u000e-\u001f]/.test(s)
const reference=(v:Ref)=>v&&typeof v.id==='string'&&/^[a-zA-Z0-9._-]{1,128}$/.test(v.id)&&seconds(v.issued_at)
const key=(v:Ref)=>v.id+':'+v.issued_at
export function parseAlerts(v:Feed|undefined,now:number){
 if(!v||v.source!=='synthetic'||v.scope!=='city-point'||!seconds(v.receivedAt/1000)||v.receivedAt>now)return
 const data=v.feed
 if(!data||!Array.isArray(data.items)||data.items.length>64||
   !['reported','explicit_none','unavailable'].includes(data.status)||(data.status!=='reported'&&data.items.length))return
 const latest=new Map<string,Bulletin>(),removed=new Set<string>(),seen=new Set<string>()
 for(const b of data.items){
  if(!reference(b)||seen.has(key(b))||b.issued_at*1000>v.receivedAt||!seconds(b.starts_at)||!seconds(b.ends_at)||
   b.starts_at>=b.ends_at||typeof b.withdrawn!=='boolean'||!clean(b.issuer,256)||!clean(b.description,4096))return
  seen.add(key(b))
  if(b.supersedes!==null){
   if(!reference(b.supersedes)||b.supersedes.issued_at>=b.issued_at)return
   removed.add(key(b.supersedes))
  }
  if((latest.get(b.id)?.issued_at??0)<b.issued_at)latest.set(b.id,b)
 }
 const items=[...latest.values()].filter(b=>!removed.has(key(b))).sort((a,b)=>b.issued_at-a.issued_at)
 return {received:v.receivedAt,expires:v.receivedAt+900000,none:data.status==='explicit_none',items}
}
export function alertView(feed:ReturnType<typeof parseAlerts>,now:number){
 const fresh=!!feed&&now>=feed.received&&now<feed.expires
 const rows=(feed?.items??[]).map(b=>({...b,state:b.withdrawn?'withdrawn' as const:now>=b.ends_at*1000?'ended' as const:
  !fresh?'unknown' as const:now<b.starts_at*1000?'pending' as const:'active' as const}))
 return {rows,count:rows.filter(b=>b.state==='active').length,none:fresh&&feed?.none,stale:!!feed&&!fresh}
}
