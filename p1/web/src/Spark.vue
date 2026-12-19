<script setup lang="ts">
import {computed} from 'vue'
import type {Point} from './model'
const props=defineProps<{rows:Point[]}>()
const path=computed(()=>{
 const points=props.rows.slice(-15).map(r=>r.records.length?Number(r.records[0].values[0]):null)
 const values=points.filter(x=>x!==null)
 if(values.length<2)return ''
 const low=Math.min(...values),span=Math.max(...values)-low
 return points.map((v,i)=>v===null?'':(points[i-1]==null?'M':'L')+(2+i*96/(points.length-1))+','+(span?29-23*(v-low)/span:19)).join('')
})
</script>
<template><svg v-if="path" class="spark" viewBox="0 0 100 38" aria-hidden="true"><path :d="path" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round" stroke-linecap="round" fill="none"/></svg></template>