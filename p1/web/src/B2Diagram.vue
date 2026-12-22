<script setup lang="ts">
import {computed,ref} from 'vue'
import {useI18n} from 'vue-i18n'
import {name,unit,type Row} from './b2.ts'
const props=defineProps<{rows:Row[]}>()
const {t}=useI18n()
const side=ref(false),index=ref(0)
const readings=computed(()=>props.rows.filter(r=>r.section===9&&r.details.reading))
const chosen=computed(()=>readings.value[index.value]?.details??readings.value[0]?.details)
const series=computed(()=>readings.value.filter(({details:d})=>d.metric===chosen.value.metric&&d.custom===chosen.value.custom&&unit(d)===unit(chosen.value)).slice(0,20))
const max=computed(()=>Math.max(...series.value.map(r=>Number(r.details.reading)))||1)
const width=computed(()=>140*Number(chosen.value.reading)/max.value)
</script>
<template>
<div v-if="chosen" class="stack">
 <label class="field">{{t('b2_metric')}}<select v-model="index"><option v-for="(r,i) in readings" :key="i" :value="i">{{r.date}} {{r.details.time}} · {{name(r.details,t)}} · {{r.details.reading}} {{unit(r.details)}}</option></select></label>
 <div class="row wrap"><button v-for="s in [false,true]" :key="String(s)" type="button" :aria-pressed="side===s" :class="side===s?'primary':'outline'" @click="side=s">{{t(s?'b2_side':'b2_front')}}</button></div>
 <svg viewBox="0 0 320 145" role="img" :aria-label="t('b2_chart')">
  <g stroke="currentColor" stroke-dasharray="3 3" fill="none" opacity=".65">
   <path v-if="side" d="M137 9 Q111 45 133 68 L138 118 M176 9 C166 40 220 56 181 89 L185 118 M133 68 Q145 87 181 89"/>
   <path v-else d="M108 9 C117 39 76 56 111 118 M212 9 C203 39 244 56 209 118 M99 55 Q160 98 221 55 M146 118 L151 87 Q160 81 169 87 L174 118"/>
   <g v-if="chosen.anatomy==='2'" :transform="side?'translate(82 0) scale(.5 1)':''"><path d="M151 78 C151 60 127 39 160 39 C193 39 169 60 169 78 Z M144 45 Q120 25 119 50 M176 45 Q200 25 201 50"/><ellipse v-for="x in [119,201]" :key="x" :cx="x" cy="53" rx="9" ry="5"/></g>
   <g v-if="chosen.anatomy==='1'"><ellipse v-for="x in (side?[164]:[150,170])" :key="x" :cx="x" cy="83" rx="8" ry="12"/><path d="M150 72 Q130 32 160 32 Q190 32 170 72"/></g>
  </g>
  <path :d="'M'+(160-width/2)+' 103v10m0 -5h'+width+'m0 -5v10'" stroke="#1766da" stroke-width="2"/>
  <text fill="currentColor" x="160" y="138" text-anchor="middle">{{chosen.reading}} {{unit(chosen)}}</text>
 </svg>
 <small>{{t('b2_chart')}} · {{t('b2_trend')}}</small>
 <div v-for="(r,i) in series" :key="i">{{r.date}} {{r.details.time}} · {{r.details.reading}} {{unit(r.details)}} · {{t('b2_source'+r.details.source)}}<div class="track"><i :style="{left:98*Number(r.details.reading)/max+'%'}"/></div></div>
</div>
</template>
<style scoped>
svg{width:100%;max-height:210px}
.track{position:relative;height:5px;background:var(--rule);margin:7px}
i{position:absolute;top:-3px;background:#1766da;width:11px;height:11px;border-radius:50%}
</style>
