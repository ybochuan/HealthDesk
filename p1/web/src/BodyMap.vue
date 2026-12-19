<script setup lang="ts">
import {computed} from 'vue'
import {useI18n} from 'vue-i18n'
import {bodyAnchors,figureSvg} from './figure'
import {units,type Entry} from './model'
const props=defineProps<{region:number,readings:(Entry|undefined)[]}>()
const emit=defineEmits<{select:[n:number]}>()
const {t}=useI18n()
const regions=['head','chest','arm','finger','whole']
const art=computed(()=>figureSvg(props.region))
function choose(e:MouseEvent){
 const a=(e.target as Element).closest('[data-a]')?.getAttribute('data-a')
 if(a?.startsWith('zone:'))emit('select',Number(a.slice(5)))
}
</script>
<template><div class="card canvas-map">
 <div class="atlas"><div @click="choose" v-html="art"/>
 <template v-for="([x,y,u,v],i) in bodyAnchors" :key="i">
 <button class="pin" :aria-pressed="region===i" :aria-label="t(regions[i])" :style="{left:x/4+'%',top:y/5.8+'%'}" @click="emit('select',i)"><i/></button>
 <button class="part" :class="u<200?'left':'right'" tabindex="-1" :aria-pressed="region===i" :style="{left:u/4+'%',top:v/5.8+'%'}" @click="emit('select',i)">{{t(regions[i])}}
 <b v-if="readings[i]">{{readings[i]!.values.join('/')}} <small>{{units[readings[i]!.kind]}}</small></b></button>
 </template>
 </div>
</div></template>