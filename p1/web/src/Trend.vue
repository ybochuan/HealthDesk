<script setup lang="ts">
import {motionReduced} from './device-preferences'
import {trendTooltipColors} from './chart-theme'
import {chartHostSize} from './chart-host'
import {computed,ref,onMounted,onBeforeUnmount,watch,nextTick} from 'vue'
import {useI18n} from 'vue-i18n'
import {init,use,type ECharts} from 'echarts/core'
import {LineChart} from 'echarts/charts'
import {TooltipComponent,GridComponent} from 'echarts/components'
import {SVGRenderer} from 'echarts/renderers'
import {animate} from 'motion'
import {units,latest,contexts,type Kind,type Point,type Entry} from './model'
use([LineChart,TooltipComponent,GridComponent,SVGRenderer])
const {t,locale}=useI18n()
const props=defineProps<{rows:Point[],kind:Kind,period:number,scene:string,dark:boolean}>()
const emit=defineEmits<{period:[n:number],scene:[s:string],detail:[rows:Entry[]],quick:[]}>()
const element=ref<HTMLElement>(),last=computed(()=>latest(props.rows)),unit=computed(()=>units[props.kind])
let chart:ECharts|undefined,observer:ResizeObserver|undefined,index=0
const announced=ref('')
const singlePoint=computed(()=>props.rows.filter(point=>point.records.length>0).length===1)
const short=(s:string)=>new Date(s+'T12:00:00').toLocaleDateString(locale.value,{month:'short',day:'numeric'})
function info(k:number){
 const p=props.rows[k],r=p?.records[0]
 return r?[r.date,r.time,r.values.join(' / '),unit.value,r.source?.split(' · ')[0]||t('manual'),p.records.length+t('times')].join(' · '):''
}
function inspect(k:number){if(props.rows[k]?.records.length)emit('detail',props.rows[k].records)}
function move(step:number){
 let k=index+step
 while(props.rows[k]&&!props.rows[k].records.length)k+=step
 if(!props.rows[k])return
 index=k
 announced.value=info(k)
 chart?.dispatchAction({type:'showTip',seriesIndex:0,dataIndex:k})
}
function draw(){
 chart?.dispose();chart=undefined
 const host=element.value,dimensions=chartHostSize(host)
 if(!host||!dimensions||!last.value)return
 chart=init(host,undefined,{renderer:'svg',...dimensions})
 const css=(name:string)=>getComputedStyle(document.documentElement).getPropertyValue('--'+name).trim()
 const series=props.kind==='bp'?[0,1]:[0],len=props.rows.length
 const vals=props.rows.flatMap(x=>x.records[0]?.values.map(Number)||[])
 const low=Math.min(...vals),high=Math.max(...vals)
 const size=props.kind==='bp'||props.kind==='pulse'?10:props.kind==='weight'?1:0.5
 const pad=Math.max(size*.5,(high-low)*.1)
 const min=Math.floor((low-pad)/size)*size,max=Math.ceil((high+pad)/size)*size
 index=props.rows.map(p=>p.records.length>0).lastIndexOf(true)
 chart.setOption({
 animation:false,grid:{top:18,bottom:35,left:52,right:34},
 textStyle:{fontFamily:css('font-ui')},
 xAxis:{type:'category',boundaryGap:false,data:props.rows.map(x=>x.date),axisTick:{show:false},axisLine:{show:false},axisLabel:{color:css('muted'),margin:14,formatter:short,interval:(_i:number)=>_i===len-1||_i<len-2&&_i%Math.ceil(len/(element.value!.clientWidth>650?7:5))===0,hideOverlap:true}},
 yAxis:{type:'value',scale:true,min,max,interval:(max-min)/size>5?size*Math.ceil((max-min)/size/5):size,splitNumber:4,axisLabel:{color:css('muted'),hideOverlap:true},splitLine:{lineStyle:{color:css('edge'),type:'dashed'}}},
 tooltip:{trigger:'axis',renderMode:'richText',confine:true,transitionDuration:0,formatter:(p:{dataIndex:number}[])=>info(p[0]?.dataIndex),...trendTooltipColors(css)},
 series:series.map(i=>{
 const color=css(i?'blue':'main')
 return {name:props.kind==='bp'?t(i?'dia':'sys'):t(props.kind),type:'line',symbol:i?'roundRect':'circle',symbolSize:vals.length===series.length?11:len===90?5:8,showAllSymbol:true,connectNulls:false,clip:false,
 data:props.rows.map(p=>p.records.length?Number(p.records[0].values[i]):null),
 lineStyle:{color,width:2.4,type:i?'dashed':'solid'},itemStyle:{color:css('card'),borderColor:color,borderWidth:2},
 areaStyle:{color:{type:'linear',x:0,y:0,x2:0,y2:1,colorStops:[{offset:0,color:color+'2b'},{offset:1,color:color+'00'}]}}}
 })
 })
 chart.on('click',e=>inspect(e.dataIndex))
 if(!motionReduced())animate(element.value,{opacity:[.4,1]},{duration:.19})
}
function fitChart(){
 const size=chartHostSize(element.value)
 if(!size)return // Settings may hide the still-mounted workbench.
 if(chart)chart.resize(size)
 else if(last.value)draw()
}
onMounted(()=>{observer=new ResizeObserver(fitChart);observer.observe(element.value!);draw()})
watch(()=>[props.rows,props.dark,locale.value],()=>nextTick(draw))
onBeforeUnmount(()=>{observer?.disconnect();chart?.dispose()})
</script>
<template>
<section class="card hero" :class="{'hero--single':singlePoint}">
 <div class="spread wrap"><div class="row wrap"><h2>{{t(kind)}}</h2>
 <select v-if="contexts(kind).length>1" class="scene" :aria-label="t('context')" :value="scene" @change="emit('scene',($event.target as HTMLSelectElement).value)">
 <option v-for="s in contexts(kind)" :key="s" :value="s">{{t(s)}}</option></select></div>
 <div class="segment"><button v-for="n in [7,30,90]" :key="n" :class="{on:period===n}" :aria-pressed="period===n" @click="emit('period',n)">{{n}} {{t('days')}}</button></div></div>
 <div class="spread reading" v-if="last"><div class="data"><span class="value">{{last.values.join(' / ')}}<span class="unit">{{unit}}</span></span><span class="small">{{last.date}} {{last.time}} · {{last.source?.split(' · ')[0]||t('manual')}}</span></div>
 <div v-if="kind==='bp'" class="legend"><span class="row"><i/>{{t('sys')}}</span><span class="row"><i class="second"/>{{t('dia')}}</span></div></div>
 <div id="plot" :tabindex="last?0:-1" :aria-label="t('keyboard')" @focus="move(0)" @blur="chart?.dispatchAction({type:'hideTip'})" @keydown.left.prevent="move(-1)" @keydown.right.prevent="move(1)" @keydown.enter.prevent="inspect(index)">
 <!-- ECharts owns its entire host and clears it on dispose. -->
 <div ref="element" class="hd-chart-host" v-show="last" style="height:100%"></div>
 <div class="empty" v-if="!last"><p>{{t('emptyRange')}}</p><button class="outline" @click="emit('quick')">{{t('quick')}}</button></div>
 </div><span class="sr" aria-live="polite">{{announced}}</span>
</section>
</template>
