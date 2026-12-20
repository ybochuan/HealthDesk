<script setup lang="ts">
import {trendTooltipColors} from './chart-theme'
import {ref,computed,onMounted,onBeforeUnmount,watch,nextTick} from 'vue'
import {useI18n} from 'vue-i18n'
import {FileText,ChevronRight} from 'lucide-vue-next'
import {use,init,type ECharts} from 'echarts/core'
import {ScatterChart} from 'echarts/charts'
import {GridComponent,TooltipComponent} from 'echarts/components'
import {SVGRenderer} from 'echarts/renderers'
import {pending,series,groupIndex,labGroupKey,type Report,type LabPoint} from './reports'
use([ScatterChart,GridComponent,TooltipComponent,SVGRenderer])
const props=defineProps<{reports:Report[],end:string}>()
const selection=defineModel<string>('selection',{required:true})
const emit=defineEmits<{open:[point?:{id:string,index:number}]}>()
const {t,locale}=useI18n()
const groups=computed(()=>series(props.reports).map(points=>points.filter(p=>p.date<=props.end)).filter(points=>points.length))
const count=computed(()=>props.reports.reduce((sum,r)=>sum+pending(r),0))
const group=computed({get:()=>groupIndex(groups.value,selection.value),set:(i:number)=>{const point=groups.value[i]?.[0];if(point)selection.value=labGroupKey(point)}})
const points=computed(()=>groups.value[group.value]||[])
const plot=ref<HTMLElement>()
let chart:ECharts|undefined,observer:ResizeObserver,theme:MutationObserver
const label=(p:LabPoint)=>[p.metric,p.unit,p.context].filter(Boolean).join(' · ')
function draw(){
 chart?.dispose();chart=undefined
 if(!plot.value||!points.value.length)return
 const css=getComputedStyle(document.documentElement)
 const color=(key:string)=>css.getPropertyValue('--'+key).trim()
 chart=init(plot.value,undefined,{renderer:'svg'})
 const ticks=points.value.map(p=>Date.parse(p.date+'T12:00:00Z'))
 const pad=Math.max(86400000,(ticks.at(-1)!-ticks[0])*.06)
 chart.setOption({animation:false,textStyle:{fontFamily:color('font-ui')},grid:{left:60,right:50,top:12,bottom:32},
  xAxis:{type:'time',min:ticks[0]-pad,max:ticks.at(-1)!+pad,splitNumber:5,axisLabel:{hideOverlap:true,color:color('muted'),formatter:(n:number)=>new Date(n).toLocaleDateString(locale.value,{timeZone:'UTC',year:'numeric',month:'short',day:'numeric'})}},
  yAxis:{type:'value',scale:true,splitNumber:3,axisLabel:{color:color('muted')},splitLine:{lineStyle:{color:color('edge'),type:'dashed'}}},
  tooltip:{renderMode:'richText',confine:true,transitionDuration:0,...trendTooltipColors(color),formatter:({dataIndex:i}:{dataIndex:number})=>{
   const p=points.value[i];return [p.date,p.value+' '+p.unit,p.name+' · P'+p.page].join('\n')
  }},
  series:[{type:'scatter',symbolSize:12,itemStyle:{color:color('blue')},data:points.value.map((p,i)=>[ticks[i],Number(p.value)])}]
 })
 chart.on('click',e=>emit('open',points.value[e.dataIndex]))
}
onMounted(()=>{
 observer=new ResizeObserver(()=>chart?.resize())
 if(plot.value)observer.observe(plot.value)
 theme=new MutationObserver(draw);theme.observe(document.documentElement,{attributes:true,attributeFilter:['theme-mode']})
 draw()
})
watch([points,locale],()=>nextTick(draw))
onBeforeUnmount(()=>{theme.disconnect();observer.disconnect();chart?.dispose()})
</script>
<template>
<section class="card labs">
 <div class="spread wrap">
  <h2>{{t('labTrend')}}</h2>
  <select v-if="points.length" class="scene" v-model="group" :aria-label="t('labName')"><option v-for="(g,i) in groups" :key="labGroupKey(g[0])" :value="i">{{label(g[0])}}</option></select>
  <button class="link" @click="emit('open')"><FileText/>{{t('reports')}}<span v-if="count" class="badge">{{count}} {{t('labPending')}}</span><ChevronRight/></button>
 </div>
 <p class="small">{{points.length?t('labAll',{date:end})+' · '+t('labPick'):t('labEmpty')}}</p>
 <div v-show="points.length" ref="plot" style="height:160px"></div>
 <div class="point-list"><button v-for="p in points" :key="p.id+p.index" class="lab-point" @click="emit('open',p)">
  <small>{{p.date}}</small><strong>{{p.value}} {{p.unit}}</strong><small>{{p.name}} · P{{p.page}}</small>
 </button></div>
</section>
</template>
<style scoped>
.labs{padding:16px 20px;margin-top:16px}
.labs .scene{max-width:50%;width:auto}
.point-list{display:flex;overflow:auto;gap:8px}
.lab-point{flex:none;display:grid;gap:3px;background:var(--sub);padding:10px;text-align:left;max-width:240px;overflow-wrap:anywhere}
.lab-point:hover{background:var(--tint);color:var(--main)}
.badge{color:var(--amber);background:var(--wait);padding:3px 8px;border-radius:8px}
</style>
