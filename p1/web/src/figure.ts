export const bodyAnchors=[[200,66,298,54],[214,168,298,146],[136,181,94,154],[99,331,84,291],[200,264,302,260]]
export function figureSvg(region:number){
 const half='M200 34C180 34 171 48 173 68Q169 65 171 74Q172 80 176 81Q178 90 185 97L185 106C182 113 167 118 151 122C136 124 130 135 128 153L122 193L116 216C108 235 106 255 101 273L98 286C91 294 84 300 81 308Q80 313 85 309L92 301L86 322Q85 329 89 326L96 311L92 332Q93 337 96 333L101 313L99 336Q101 340 104 333L107 314L107 329Q110 333 112 326L116 303L115 287C122 266 137 243 139 224L146 205L155 177C163 208 165 218 158 241C151 266 148 282 150 311C150 335 160 375 161 397C154 425 161 447 165 470L171 507L168 524L157 537Q150 545 161 546L180 546Q192 546 188 531L185 509L188 464Q194 442 190 409L192 390L200 302'
 const contours='M185 97Q193 103 200 104M184 105L198 139Q176 126 150 133M147 136Q136 145 136 163L123 217L107 282M151 128Q157 146 155 177M156 172Q173 191 198 178M158 183Q183 211 200 195M158 243Q174 258 200 271M153 262Q182 268 195 301M155 290Q167 356 176 387Q190 338 182 292M161 399Q174 412 190 402M174 413Q165 432 178 488M164 524Q179 517 188 531'
 const mirror='translate(400 0) scale(-1 1)'
 let lines=''
 for(let y=35;y<544;y+=9)lines+=`M70 ${y}q65 ${9*Math.cos(y/41)} 130 0t130 0`
 for(let x=85;x<=315;x+=9)lines+=`M${x} 29q${(x-200)*.34} 65 0 150t0 130t0 112t0 130`
 return `<svg class="figure" viewBox="0 0 400 580" aria-hidden="true">
 <defs>
 <linearGradient id="volume"><stop stop-color="currentColor" stop-opacity=".54"/><stop offset=".34" stop-color="currentColor" stop-opacity=".20"/><stop offset=".52" stop-color="currentColor" stop-opacity=".08"/><stop offset=".74" stop-color="currentColor" stop-opacity=".28"/><stop offset="1" stop-color="currentColor" stop-opacity=".58"/></linearGradient>
 <clipPath id="form"><path d="${half}Z"/><path transform="${mirror}" d="${half}Z"/></clipPath>
 </defs>
 <g fill="none" stroke="currentColor" opacity=".14"><circle cx="200" cy="256" r="145"/><circle cx="200" cy="256" r="181" stroke-dasharray="3 6"/><path d="M200 12V566 M22 256H378" stroke-dasharray="3 5"/></g>
 <ellipse cx="200" cy="550" rx="66" ry="6" fill="currentColor" opacity=".09"/>
 <g clip-path="url(#form)"><rect width="400" height="580" fill="var(--card)"/><rect width="400" height="580" fill="url(#volume)"/><path d="${lines}" fill="none" stroke="currentColor" stroke-width=".6" opacity=".17"/></g>
 <g fill="none" stroke="currentColor"><g opacity=".8"><path d="${half}"/><path transform="${mirror}" d="${half}"/></g>
 <g opacity=".26"><path d="${contours}"/><path transform="${mirror}" d="${contours}"/></g></g>
 ${bodyAnchors.map(([x,y,u,v],i)=>`<path d="M${x} ${y} L${(x+u)/2} ${v} H${u}" fill="none" stroke="currentColor" opacity="${region===i?1:.55}" stroke-width="${region===i?1.8:1}"/>`).join('')}
 <g class="hit-regions" clip-path="url(#form)" fill="transparent">
  <rect data-a="zone:4" width="400" height="580"/>
  <rect data-a="zone:0" x="162" y="30" width="76" height="79"/>
  <rect data-a="zone:1" x="155" y="110" width="90" height="97"/>
  <path data-a="zone:2" d="M115 120H155V227H115ZM245 120H285V227H245Z"/>
  <path data-a="zone:3" d="M72 278H122V344H72ZM278 278H328V344H278Z"/>
 </g>
 </svg>`
}
