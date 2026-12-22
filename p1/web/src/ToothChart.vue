<script setup lang="ts">
import {computed,ref,watch} from 'vue'
import {useI18n} from 'vue-i18n'
import {arches} from './oral'
const props=defineProps<{selected:number[],marked:Set<number>,multiple?:boolean}>()
const emit=defineEmits<{change:[numbers:number[]]}>()
const {t}=useI18n()
const primary=ref((props.selected[0]??0)>48)
watch(()=>props.selected,numbers=>{if(!props.multiple&&numbers.length)primary.value=numbers[0]>48})
function switchJaw(p:boolean){
 if(!props.multiple&&primary.value!==p&&props.selected.length)emit('change',[])
 primary.value=p
}
const jaws=computed(()=>arches(primary.value))
const grid=ref<HTMLElement>()
function select(n:number){
 const list=props.selected.includes(n)?props.selected.filter(v=>v!==n):props.multiple?[...props.selected,n]:[n]
 emit('change',list.sort((a,b)=>a-b))
}
function move(e:KeyboardEvent,index:number){
 const span=jaws.value[0].length
 const step=({ArrowLeft:-1,ArrowRight:1,ArrowUp:-span,ArrowDown:span} as Record<string,number>)[e.key]
 if(!step)return
 e.preventDefault()
 grid.value?.querySelectorAll<HTMLButtonElement>('button')[index+step]?.focus()
}
const type=(n:number)=>n%10<=2?0:n%10===3?1:n>48||n%10>=6?3:2
const shapes=[
 'M5 9 Q16 5 27 9 L25 20 Q16 28 7 20Z',
 'M16 4 Q28 9 26 17 Q25 26 16 28 Q7 26 6 17 Q4 9 16 4Z',
 'M6 9 Q16 0 26 9 Q31 19 23 26 Q16 31 9 26 Q1 19 6 9Z',
 'M3 9 Q4 3 12 4 Q16 6 21 4 Q30 3 29 13 L28 23 Q26 30 17 27 Q6 31 4 23Z'
]
</script>
<template>
<div class="stack chart">
 <div class="spread wrap">
  <strong>{{t('oral_map')}} · FDI</strong>
  <div class="row wrap">
   <button v-for="p in [false,true]" :key="Number(p)" type="button" :class="primary===p?'primary':'outline'" :aria-pressed="primary===p" :data-test="p?'oral-primary':'oral-permanent'" @click="switchJaw(p)">{{t(p?'oral_primary':'oral_permanent')}}</button>
  </div>
 </div>
 <small>{{t(multiple?'oral_multiple':'oral_select')}}</small>
 <div ref="grid" class="scroll">
  <div class="arches" :style="{minWidth:(primary?360:560)+'px',maxWidth:(primary?570:880)+'px'}">
   <div class="spread"><small>{{t('oral_right')}}</small><small>{{t('oral_left')}}</small></div>
   <div v-for="(jaw,j) in jaws" :key="j" class="jaw" :class="{lower:j===1}">
    <strong>{{t(j?'oral_lower':'oral_upper')}}</strong>
    <button v-for="(n,i) in jaw" :key="n" type="button" class="tooth" :style="{top:(j?1:-1)*Math.round(38*(1-((i-(jaw.length-1)/2)/(jaw.length/2))**2))+'px'}" :aria-label="t('oral_tooth')+' '+n+(marked.has(n)?' · '+t('oral_hasEntry'):'')" :aria-pressed="selected.includes(n)" :data-test="'tooth-'+n" @click="select(n)" @keydown="move($event,j*jaw.length+i)">
     <svg viewBox="0 0 32 32" aria-hidden="true">
      <path :d="shapes[type(n)]" fill="currentColor" fill-opacity=".09" stroke="currentColor" stroke-width="1.5"/>
      <path :d="['M9 12 Q16 10 23 12','M9 15 L16 11 L23 15 M16 11 V23','M8 13 Q16 19 24 13 M16 16 V23','M8 9 L14 15 L9 23 M14 15 L20 16 L24 10 M20 16 L23 22'][type(n)]" fill="none" stroke="currentColor" opacity=".65"/>
     </svg>
     <span>{{n}}</span><i v-if="marked.has(n)"/>
    </button>
   </div>
  </div>
 </div>
 <div class="row wrap">
  <b>{{selected.length?t('oral_tooth')+' '+selected.join(' · '):t(multiple?'oral_whole':'oral_all')}}</b>
  <button v-if="selected.length" class="link" type="button" @click="emit('change',[])">{{t('oral_clear')}}</button>
 </div>
</div>
</template>
<style scoped>
.chart{min-width:0}
.scroll{overflow-x:auto;background:var(--sub);border-radius:10px;padding:10px}
.arches{margin:auto;padding:2px 6px}
.jaw{display:flex;justify-content:center;position:relative;margin-top:42px;gap:2px}
.lower{margin:10px 0 42px}
.jaw strong{position:absolute;bottom:5px;font-size:13px}
.lower strong{bottom:auto;top:5px}
.tooth{min-width:0;position:relative;display:flex;flex:1;flex-direction:column;align-items:center;justify-content:center;gap:0;height:62px;padding:2px;background:transparent;color:inherit;border-radius:10px;border:1px solid transparent;font-size:13px}
.lower .tooth{flex-direction:column-reverse}
.lower svg{transform:rotate(180deg)}
.tooth:hover{border-color:var(--blue)}
.tooth[aria-pressed=true]{color:white;background:linear-gradient(#1766da,#155dfc)}
svg{width:100%;max-width:33px}
i{position:absolute;width:6px;height:6px;background:var(--blue);right:2px;top:3px;border-radius:50%}
[aria-pressed=true] i{background:white}
</style>
