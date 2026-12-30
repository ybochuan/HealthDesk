<script setup>
// Standalone candidate; all fixture state is invented and local to this host.
import {nextTick,onBeforeUnmount,onMounted,ref} from 'vue'
import Reader from './Reader.vue'
import {copy} from './copy.ts'
import {EntryGate,labels,syntheticLibrary} from './a2-entry.mjs'
const gate=new EntryGate(), library=syntheticLibrary()
const enabled=ref(false), selected=ref(null), publicId=ref('bp'), hint=ref(null), confirm=ref(false)
const row=Object.freeze({confirmed:true,skip:false,voided:false,metric:'LDL-C',value:'SYNTHETIC VALUE',unit:'SYNTHETIC UNIT',range:'SYNTHETIC RANGE',flag:'SYNTHETIC FLAG',context:'SYNTHETIC RAW'})
const evidence=Object.freeze({sample:'serum',method:'direct'})
const report=ref('confirmed'), packageState=ref('approved-test')
const fixtureRow=()=>({...row,confirmed:report.value==='confirmed',voided:report.value==='voided'})
const controls=[['measurement','bp'],['measurement','pulse'],['measurement','weight'],['measurement','temp'],['measurement','glucose'],['sleep','span'],['steps','daily_steps'],['activity','walk'],['activity','cycle'],['activity','other']]
const status=ref(''), origin=ref(null)
let hostEpoch=0
function invalidate(){hostEpoch++;gate.invalidate();selected.value=null;hint.value=null;confirm.value=false;status.value='';origin.value=null}
function enable(){invalidate();gate.setEnabled(enabled.value);gate.setPack('synthetic-v1',packageState.value)}
function changePack(){invalidate();gate.setPack('synthetic-v1',packageState.value)}
function focusOf(event){const el=event.currentTarget;return ()=>{if(el.isConnected)el.focus({preventScroll:true})}}
async function launch(ticket){hostEpoch++;selected.value=null;hint.value=null;confirm.value=false
  if(!ticket){status.value='未找到对应知识 / Browse public topics';return}
  await Promise.resolve()
  if(gate.accept(ticket)){selected.value=gate.selected;status.value=''}
}
function openKind(domain,kind,event){void launch(gate.beginKind(domain,kind,focusOf(event)))}
function candidate(event){invalidate();origin.value=event.currentTarget;hint.value=gate.reportHint(fixtureRow(),evidence);if(!hint.value)status.value='未找到对应知识 / Browse public topics'}
function openReport(){const el=origin.value;void launch(gate.beginReport(fixtureRow(),evidence,hint.value,confirm.value,()=>{if(el?.isConnected)el.focus({preventScroll:true})}));origin.value=null}
async function back(){const stamp=++hostEpoch;selected.value=null;await nextTick();if(stamp===hostEpoch)gate.back()}
function hide(){if(document.hidden)invalidate()}
onMounted(()=>{window.addEventListener('pagehide',invalidate);document.addEventListener('visibilitychange',hide)})
onBeforeUnmount(()=>{window.removeEventListener('pagehide',invalidate);document.removeEventListener('visibilitychange',hide);invalidate()})
</script>
<template>
  <header><strong>HK6-A2 独立合成预览 / Synthetic preview only</strong>
    <label><input type="checkbox" v-model="enabled" @change="enable"> 启用测试入口 / Enable synthetic entry</label>
    <label>包状态 / Package
      <select v-model="packageState" @change="changePack"><option>approved-test</option><option>pending</option><option>revoked</option><option>error</option></select>
    </label>
    <button v-for="event in ['lock','member','logout','locale','background']" :key="event" @click="invalidate">{{event}}</button>
  </header>
  <section v-if="enabled&&packageState==='approved-test'" v-show="!selected">
    <p data-reference-brief lang="zh">{{copy.referenceBrief[0]}}</p>
    <p data-reference-brief lang="en">{{copy.referenceBrief[1]}}</p>
    <h2>公开主题 / Public topics</h2>
    <select v-model="publicId"><option v-for="label in labels" :key="label.id" :value="label.id">{{label.zh}} · {{label.en}}</option></select>
    <button @click="launch(gate.beginPublic(publicId))">浏览 / Browse</button>
    <h2>固定日常/运动类型 / Fixed kinds</h2>
    <button v-for="[domain,kind] in controls" :key="domain+kind" @click="openKind(domain,kind,$event)">{{domain}}:{{kind}}</button>
    <h2>合成报告和趋势确认行 / Synthetic confirmed report or trend</h2>
    <select v-model="report" @change="invalidate"><option>confirmed</option><option>pending</option><option>voided</option></select>
    <p>{{row.metric}} · {{row.range}} · {{row.flag}} (unchanged fixture)</p>
    <button @click="candidate($event)">报告相关知识 / Report topic</button>
    <button @click="candidate($event)">趋势相关知识 / Trend topic</button>
    <div v-if="hint"><label><input v-model="confirm" type="checkbox"> 确认学习主题 {{hint}} / Confirm topic</label><button :disabled="!confirm" @click="openReport">打开 / Open</button></div>
    <p role="status">{{status}}</p>
  </section>
  <section v-if="selected">
    <button @click="back">关闭知识库 / Close reader</button>
    <Reader :key="selected" :initial-id="selected" :library="library" :revoked="false" @privacy="invalidate"/>
  </section>
</template>
