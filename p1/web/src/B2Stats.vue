<script setup lang="ts">
import {computed,ref} from 'vue'
import {useI18n} from 'vue-i18n'
import {stats,type Row} from './b2.ts'
import {localDate} from './model'
const props=defineProps<{rows:Row[]}>()
const {t}=useI18n()
const days=ref(30),end=ref(localDate(new Date()))
const dates=computed(()=>{
 const day=new Date((end.value||localDate(new Date()))+'T12:00:00')
 day.setDate(day.getDate()-days.value)
 return Array.from({length:days.value},()=>{day.setDate(day.getDate()+1);return localDate(day)})
})
const data=computed(()=>stats(props.rows,dates.value[0],dates.value.at(-1)!))
</script>
<template>
<div class="stack" data-test="b2-stats">
 <div class="row wrap"><label>{{t('b2_days')}} <select v-model="days"><option v-for="n in [7,30,90,365]" :key="n" :value="n">{{n}}</option></select></label><input v-model="end" type="date" :aria-label="t('b2_date')" :max="localDate(new Date())"/></div>
 <div class="tiles"><div v-for="(v,k) in data.values" :key="k"><small>{{t('b2_'+k)}} </small><strong>{{v}}</strong></div></div>
 <strong>{{t('b2_calendar')}}</strong>
 <div class="calendar"><div v-for="(d,i) in dates" :key="d" :style="{gridColumn:i?undefined:String(1+(new Date(d+'T12:00').getDay()+6)%7)}" :class="{active:data.calendar.has(d)}" :title="d"><small>{{d.slice(5)}}</small><br>{{data.calendar.get(d)??'—'}}</div></div>
 <p v-for="(e,i) in data.events" :key="i">{{e.date}} · {{t('b2_tab'+e.kind)}} · {{e.kind===4?t('b2_'+e.value):e.value}}</p>
</div>
</template>
<style scoped>
.tiles,.calendar{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(135px,100%),1fr));gap:8px}
.tiles div,.calendar div{padding:8px;background:var(--sub);border-radius:10px}
.tiles strong{display:block;font-size:20px}
.calendar{grid-template-columns:repeat(7,1fr);gap:3px;max-height:320px;overflow:auto}
.calendar div{padding:5px 0;text-align:center;font-size:13px}
.calendar .active{color:white;background:#155dfc}
</style>
