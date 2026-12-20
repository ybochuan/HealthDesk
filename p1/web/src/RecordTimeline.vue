<script setup lang="ts">
import {useI18n} from 'vue-i18n'
defineProps<{rows:{id:string,date:string,name:string,detail:string}[],current?:string}>()
const emit=defineEmits<{select:[string]}>()
const {t}=useI18n()
</script>
<template>
<section v-if="rows.length" class="card timeline">
 <h3>{{t('v2Timeline')}}</h3>
 <div class="rail">
  <button v-for="row in rows" :key="row.id" :aria-pressed="current===row.id" @click="emit('select',row.id)">
   <small>{{row.date}}</small><i/><b>{{row.name}}</b><small>{{row.detail}}</small>
  </button>
 </div>
</section>
</template>
<style scoped>
.timeline{padding:10px;display:grid;grid-template-columns:minmax(0,1fr);gap:8px}
.timeline h3{padding:4px 6px}.rail{background:var(--card);border-radius:10px;display:flex;overflow:auto;padding:4px;scrollbar-width:thin}
.rail button{display:grid;flex:1 0 182px;max-width:320px;min-width:0;text-align:left;align-content:start;justify-content:stretch;padding:8px 0}
.rail :is(small,b){padding-inline:14px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font-weight:500}
.rail i{height:2px;background:var(--track);position:relative;margin:4px 0}
.rail i:after{content:'';position:absolute;top:-4px;left:16px;width:10px;height:10px;border-radius:50%;background:var(--iris)}
.rail [aria-pressed=true]{color:var(--main)}
.rail [aria-pressed=true] i:after{background:var(--main);box-shadow:0 0 0 5px var(--tint)}
</style>
