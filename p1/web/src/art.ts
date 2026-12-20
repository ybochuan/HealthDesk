export function landscape(wide=false){
 let seed=33;const r=()=>((seed=seed*16807%2147483647)/2147483647)
 let art='<circle cx="140" cy="67" r="22" opacity=".10"/>'
 for(let l=0;l<5;l++){
  let p='M-2 290',trees=''
  for(let x=-2;x<=224;x+=2){
   const y=105+l*22+Math.sin(x/42+l*2)*20+Math.sin(x/14+l*3)*3+r()*3
   p+='L'+x+' '+y
   if(l>=2&&r()>.44){
    const h=(r()*10+3)*(l-1)*(1+Math.cos(x/35)*.5)
    trees+=`M${x} ${y-h}l${-h*.13} ${h+2}h${h*.26}z`
   }
  }
  art+=`<path fill="currentColor" opacity="${.055+l*.026}" d="${p}V290Z${trees}"/>`
 }
 return `<div class="scenery"><svg viewBox="${wide?'0 25 220 190':'0 0 220 268'}" preserveAspectRatio="${wide?'xMidYMid slice':'xMidYMid meet'}" aria-hidden="true" fill="currentColor"><defs><linearGradient id="fade" x2="0" y2="1"><stop offset=".56" stop-color="white"/><stop offset="1" stop-color="white" stop-opacity="0"/></linearGradient><mask id="mist"><rect width="220" height="268" fill="url(#fade)"/></mask></defs><g mask="url(#mist)">${art}<path d="M55 65q4 0 6 3q1-4 6-5m4-10q4 0 6 3q2-4 6-4m5 12q3 0 5 2q1-3 4-3" stroke="currentColor" stroke-width="1.3" opacity=".48" fill="none"/></g></svg></div>`
}
