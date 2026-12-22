export const IDLE_MS=15*60_000
export type ActivityTime={wall:number,monotonic:number}
export const activityTime=():ActivityTime=>({wall:Date.now(),monotonic:performance.now()})

export function elapsedSince(previous:ActivityTime,current:ActivityTime){
 // A backward wall-clock adjustment cannot hide monotonic elapsed time.
 // Wall time still covers sleep on platforms that stop the page clock.
 return Math.max(0,current.monotonic-previous.monotonic,current.wall-previous.wall)
}

export const idleExpired=(previous:ActivityTime,current:ActivityTime)=>elapsedSince(previous,current)>=IDLE_MS

// UI visibility/focus is an extra filter, not a substitute for the native idle deadline.
export const activityEvents=['pointerdown','keydown','wheel'] as const
export function canRenewFromInput(event:{type:string,isTrusted:boolean,repeat?:boolean},visible:boolean,focused:boolean){
 return visible&&focused&&event.isTrusted&&event.repeat!==true&&activityEvents.some(type=>type===event.type)
}
