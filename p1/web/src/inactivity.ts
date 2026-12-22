export const IDLE_MS=15*60_000
export type ActivityTime={wall:number,monotonic:number}
export const activityTime=():ActivityTime=>({wall:Date.now(),monotonic:performance.now()})

export function elapsedSince(previous:ActivityTime,current:ActivityTime){
 // A backward wall-clock adjustment cannot hide monotonic elapsed time.
 // Wall time still covers sleep on platforms that stop the page clock.
 return Math.max(0,current.monotonic-previous.monotonic,current.wall-previous.wall)
}

export const idleExpired=(previous:ActivityTime,current:ActivityTime)=>current.monotonic-previous.monotonic>=IDLE_MS

// UI visibility/focus is an extra filter, not a substitute for the native idle deadline.
export const activityEvents=['pointerdown','keydown','wheel'] as const
export function canRenewFromInput(event:{type:string,isTrusted:boolean,repeat?:boolean},visible:boolean,focused:boolean){
 return visible&&focused&&event.isTrusted&&event.repeat!==true&&activityEvents.some(type=>type===event.type)
}

// At most one IPC in flight and one latest input per live session. A coalesced
// input retains its age: completing an earlier request is not a new gesture.
export function inputPublisher(clock:()=>number,send:(ageMs:number)=>Promise<unknown>,current:()=>boolean,failed:()=>void){
 let running=false,latest:number|undefined
 async function drain(){
  running=true
  try{
   while(current()&&latest!==undefined){
    const observed=latest;latest=undefined
    const age=Math.max(0,Math.ceil(clock()-observed))
    if(age>=IDLE_MS)break
    await send(age)
   }
  }catch{if(current())failed()}
  finally{latest=undefined;running=false}
 }
 return (observed:number)=>{latest=observed;if(!running)void drain()}
}
