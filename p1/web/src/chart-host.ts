// Only visible, positive content dimensions may initialize or resize an SVG chart.
export function chartHostSize(host:Pick<HTMLElement,'clientWidth'|'clientHeight'>|undefined|null){
 if(!host||!Number.isFinite(host.clientWidth)||!Number.isFinite(host.clientHeight)||host.clientWidth<=0||host.clientHeight<=0)return null
 return {width:host.clientWidth,height:host.clientHeight}
}
