export type Action='create'|'postpone'|'finish'|'dismiss'|'restore'
export type Follow={plan:string,operation:string,expected:number,action:Action,due:string,reason:string,link:string}
export type FollowEvent={edit:Follow,at:string}
export type Plan={id:string,due:string,reason:string,source:string,result:string,state:'open'|'finish'|'review'|'dismiss',history:FollowEvent[]}
export const daysUntil=(today:string,due:string)=>(Date.parse(due)-Date.parse(today))/86400000
export function plans(events:FollowEvent[],active:Set<string>){
 const items=new Map<string,Plan>()
 for(const event of events){
  const e=event.edit
  if(e.action==='create')items.set(e.plan,{id:e.plan,due:e.due,reason:e.reason,source:e.link,result:'',state:'open',history:[]})
  const p=items.get(e.plan)!
  p.history.push(event)
  if(e.action==='postpone')p.due=e.due
  if(e.action==='finish'){p.result=e.link;p.state=active.has(e.link)?'finish':'review'}
  if(e.action==='dismiss')p.state='dismiss'
  if(e.action==='restore'){p.state='open';p.result=''}
 }
 const rank={review:0,open:1,finish:2,dismiss:3}
 return [...items.values()].sort((a,b)=>rank[a.state]-rank[b.state]||a.due.localeCompare(b.due))
}
