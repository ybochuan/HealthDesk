export const IDLE_MS=15*60_000
export type ActivityTime={wall:number,monotonic:number}
export const activityTime=():ActivityTime=>({wall:Date.now(),monotonic:performance.now()})

export function elapsedSince(previous:ActivityTime,current:ActivityTime){
 // A backward wall-clock adjustment cannot hide monotonic elapsed time.
 // Wall time still covers sleep on platforms that stop the page clock.
 return Math.max(0,current.monotonic-previous.monotonic,current.wall-previous.wall)
}

export const idleExpired=(previous:ActivityTime,current:ActivityTime)=>elapsedSince(previous,current)>=IDLE_MS
