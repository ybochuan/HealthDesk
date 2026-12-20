<template>
<div class="welcome-art" aria-hidden="true">
 <svg viewBox="0 0 290 182" fill="none">
  <g transform="rotate(-8 104 97)">
   <rect x="15" y="28" width="160" height="128" rx="19" fill="var(--card)" stroke="var(--edge)"/>
   <rect x="30" y="43" width="45" height="8" rx="4" fill="var(--track)"/>
   <g v-for="(h,i) in [45,29,54,42,71,57,39]" :key="i">
    <rect :x="30+i*19" y="66" width="13" height="72" rx="6.5" fill="var(--track)"/>
    <rect :x="30+i*19" :y="138-h" width="13" :height="h" rx="6.5" fill="#00cdb6"/>
   </g>
  </g>
  <g transform="rotate(9 205 99)">
   <rect x="137" y="43" width="130" height="130" rx="22" fill="var(--card)" stroke="var(--edge)"/>
   <g v-for="(color,i) in ['#fb64b6','#9ade00','#00bcff']" :key="color" :stroke="color" stroke-width="10">
    <circle cx="202" cy="108" :r="46-i*14" opacity=".15"/>
    <circle cx="202" cy="108" :r="46-i*14" transform="rotate(-90 202 108)" pathLength="100" :stroke-dasharray="(80-14*i)+' 100'" stroke-linecap="round"/>
   </g>
  </g>
 </svg>
</div>
</template>
<style scoped>
.welcome-art{margin:auto 0 18px;padding-top:12px}
.welcome-art svg{width:100%;max-height:200px;filter:drop-shadow(0 6px 12px #1028610b)}
@media(max-height:610px){.welcome-art svg{max-height:110px}}
@media(max-width:719px){.welcome-art{display:none}}
</style>
