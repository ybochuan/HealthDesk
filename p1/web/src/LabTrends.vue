<script setup lang="ts">
import {trendTooltipColors} from './chart-theme'
import {chartHostSize} from './chart-host'
import {ref,computed,onMounted,onBeforeUnmount,watch,nextTick} from 'vue'
import {useI18n} from 'vue-i18n'
import {FileText,ChevronRight} from 'lucide-vue-next'
import {use,init,type ECharts} from 'echarts/core'
import {ScatterChart} from 'echarts/charts'
import {GridComponent,TooltipComponent} from 'echarts/components'
import {SVGRenderer} from 'echarts/renderers'
import {pending,series,groupIndex,labGroupKey,fieldState,type Report,type LabPoint} from './reports'
use([ScatterChart,GridComponent,TooltipComponent,SVGRenderer])
const props=defineProps<{reports:Report[],end:string}>()
const selection=defineModel<string>('selection',{required:true})
const emit=defineEmits<{open:[point?:{id:string,index:number}],reference:[point:LabPoint]}>()
const {t,locale}=useI18n()
const groups=computed(()=>series(props.reports).map(points=>points.filter(p=>p.date<=props.end)).filter(points=>points.length))
const count=computed(()=>props.reports.reduce((sum,r)=>sum+pending(r),0))
const group=computed({get:()=>groupIndex(groups.value,selection.value),set:(i:number)=>{const point=groups.value[i]?.[0];if(point)selection.value=labGroupKey(point)}})
const points=computed(()=>groups.value[group.value]||[])
const activeIndex=ref(-1)
const activePoint=computed(()=>points.value[activeIndex.value])
watch(group,()=>{activeIndex.value=-1})
watch(points,list=>{
 if(!list.length){activeIndex.value=-1;return}
 if(activeIndex.value<0||activeIndex.value>=list.length)activeIndex.value=list.length-1
},{immediate:true})
const plot=ref<HTMLElement>()
let chart:ECharts|undefined,observer:ResizeObserver,theme:MutationObserver
const label=(p:LabPoint)=>[p.metric,p.unit,p.context].filter(Boolean).join(' · ')
function displayField(value:string){const state=fieldState(value);return state==='recorded'?value.trim():t(state==='notProvided'?'labRangeNotProvided':'labRangeNotRecorded')}
function pick(i:number){if(points.value[i])activeIndex.value=i}
function step(delta:number){const total=points.value.length;if(!total)return;const i=activeIndex.value<0?total-1:activeIndex.value;activeIndex.value=Math.max(0,Math.min(total-1,i+delta))}
function openPoint(p:{id:string,index:number}|undefined=activePoint.value){if(p)emit('open',{id:p.id,index:p.index})}
function draw(){
 chart?.dispose();chart=undefined
 const host=plot.value,size=chartHostSize(host)
 if(!host||!size||!points.value.length)return
 const css=getComputedStyle(document.documentElement)
 const color=(key:string)=>css.getPropertyValue('--'+key).trim()
 chart=init(host,undefined,{renderer:'svg',...size})
 const ticks=points.value.map(p=>Date.parse(p.date+'T12:00:00Z'))
 const pad=Math.max(86400000,(ticks.at(-1)!-ticks[0])*.06)
 chart.setOption({animation:false,textStyle:{fontFamily:color('font-ui')},grid:{left:60,right:50,top:12,bottom:32},
  xAxis:{type:'time',min:ticks[0]-pad,max:ticks.at(-1)!+pad,splitNumber:5,axisLabel:{hideOverlap:true,color:color('muted'),formatter:(n:number)=>new Date(n).toLocaleDateString(locale.value,{timeZone:'UTC',year:'numeric',month:'short',day:'numeric'})}},
  yAxis:{type:'value',scale:true,splitNumber:3,axisLabel:{color:color('muted')},splitLine:{lineStyle:{color:color('edge'),type:'dashed'}}},
  tooltip:{renderMode:'richText',confine:true,transitionDuration:0,...trendTooltipColors(color),formatter:({dataIndex:i}:{dataIndex:number})=>{
   const p=points.value[i];return [p.date,p.value+' '+p.unit,p.name+' · P'+p.page,t('labRange')+' '+displayField(p.range),t('labFlag')+' '+displayField(p.flag)].join('\n')
  }},
  series:[{type:'scatter',symbolSize:12,itemStyle:{color:color('blue')},data:points.value.map((p,i)=>[ticks[i],Number(p.value)])}]
 })
 chart.on('click',e=>emit('open',points.value[e.dataIndex]))
}
function fitChart(){
 const size=chartHostSize(plot.value)
 if(!size)return
 if(chart)chart.resize(size)
 else if(points.value.length)draw()
}
onMounted(()=>{
 observer=new ResizeObserver(fitChart)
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
 <div v-show="points.length" ref="plot" class="hd-chart-host" style="height:160px" tabindex="0" :aria-label="t('labKeyboard')" @focus="pick(points.length-1)" @keydown.left.prevent="step(-1)" @keydown.right.prevent="step(1)" @keydown.enter.prevent="openPoint()"></div>
 <div v-if="activePoint" class="lab-detail" data-test="lab-detail" :aria-label="t('labReadingDetail')" aria-live="polite">
  <span class="lab-detail-title">{{t('labReadingDetail')}}</span>
  <span class="lab-detail-head"><strong>{{activePoint.metric}} · {{activePoint.value}} {{activePoint.unit}}</strong><small>{{activePoint.date}} · P{{activePoint.page}}<template v-if="activePoint.context"> · {{activePoint.context}}</template></small></span>
  <span class="lab-detail-field"><small>{{t('labRange')}}</small><b data-test="lab-range" :class="{missing:fieldState(activePoint.range)!=='recorded'}">{{displayField(activePoint.range)}}</b></span>
  <span class="lab-detail-field"><small>{{t('labFlag')}}</small><b data-test="lab-flag" :class="{missing:fieldState(activePoint.flag)!=='recorded'}">{{displayField(activePoint.flag)}}</b></span>
  <button type="button" class="outline" data-test="lab-reference" @click="emit('reference',activePoint)">{{locale==='zh'?'说明与比对':'Explain and compare'}}</button>
  <button type="button" class="link" data-test="lab-report-link" @click="openPoint(activePoint)">{{t('labViewReport')}}<ChevronRight/></button>
 </div>
 <div class="point-list"><button v-for="(p,i) in points" :key="p.id+p.index" class="lab-point" :class="{chosen:i===activeIndex}" :aria-pressed="i===activeIndex" :data-lab-id="p.id" :data-lab-index="p.index" @focus="pick(i)" @click="pick(i);emit('open',p)">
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
.lab-point.chosen{background:var(--tint);color:var(--main);outline:1px solid var(--main)}
.lab-point:focus-visible{outline:2px solid var(--main);outline-offset:-2px}
.lab-detail{display:flex;flex-wrap:wrap;align-items:center;gap:8px 16px;margin-top:10px;padding:10px 12px;border:1px solid var(--edge);border-radius:10px;background:var(--sub)}
.lab-detail-title{flex-basis:100%;font-size:12px;color:var(--muted)}
.lab-detail-head{display:grid;gap:2px;min-width:180px}
.lab-detail-field{display:grid;gap:2px;min-width:0;max-width:300px}
.lab-detail-field small{font-size:12px;color:var(--muted)}
.lab-detail-field b{font-weight:600;overflow-wrap:anywhere}
.lab-detail-field b.missing{font-weight:400;color:var(--muted)}
.lab-detail .link{margin-left:auto}
.badge{color:var(--amber);background:var(--wait);padding:3px 8px;border-radius:8px}
</style>
