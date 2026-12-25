<script setup lang="ts">
import {computed,nextTick,onBeforeUnmount,ref,shallowRef,watch} from 'vue'
import {invoke} from '@tauri-apps/api/core'
import {useI18n} from 'vue-i18n'
import {MapPin} from 'lucide-vue-next'
import {presentError} from './errors'
import {ticketOf} from './p4-weather-live'
import {parseLocationPreview,parseLocationProposal,type LocationPreview,type LocationProposal} from './p4-location-proposal'
const props=defineProps<{token:string,revision:number,readGeneration:()=>number,eligible:boolean}>()
const emit=defineEmits<{lock:[],propose:[city:NonNullable<LocationProposal['city']>]}>()
const {locale,t}=useI18n()
const w=computed(()=>locale.value==='zh'?{
 title:'Windows 定位 · 城市建议',candidate:'Windows 实机验证前的开发候选。',unknown:'尚未请求系统定位，权限未知。',gate:'先保存天气与定位偏好并解除 P4 联网暂停；未保存的设置须先处理。仍可手动选择城市。',
 prepare:'获取城市建议',disclosure:'仅本次请求 Windows 系统定位。Windows 可能使用自身联网定位服务；HealthDesk 不向天气供应商发送设备精确位置、不记录坐标或位置轨迹。仅在接近两个已核对的公开城市代表点时提供城市建议，不代表全市覆盖。',
 settling:'上一次定位仍在结束，结束后才能重新发起。',prepareState:'正在本地准备…',review:'确认本次系统定位',confirm:'允许请求一次',cancel:'取消',pending:'正在等待 Windows 权限及城市定位结果…',reviewExpiry:'确认时限已过，请重新发起。',timeout:'本次定位超时，仍可手动选择。',permissionDenied:'Windows 定位权限被拒绝或关闭，请在系统设置核对权限，也可手动选择。',unavailable:'系统定位服务当前不可用，可以手动选择。',unsupportedVicinity:'未取得两个公共参考点附近的可靠定位，无法给出城市建议。',proposed:'本次系统返回城市建议',accept:'采用为城市草稿',manual:'保持手动城市',draft:'这里只填入待保存的城市，不会自动保存、改变开关、获取天气或进行后续定位。'
}:{
 title:'Windows location · City suggestion',candidate:'Development candidate pending physical Windows verification.',unknown:'System location not requested; permission unknown.',gate:'Save weather and location preferences first and lift the P4 network pause. Resolve unsaved changes first. Manual city selection remains available.',
 prepare:'Get city suggestion',disclosure:'Requests Windows location once. Windows may use its own network location services. HealthDesk does not send precise device location to weather providers, save coordinates or keep a trail. Suggestions cover proximity to only two reviewed public city reference points, not their entire city areas.',
 settling:'The previous location request is still settling. Wait before starting another.',prepareState:'Preparing locally…',review:'Confirm this system location request',confirm:'Allow one request',cancel:'Cancel',pending:'Waiting for Windows permission and city result…',reviewExpiry:'The review period expired; start a new request.',timeout:'This location request timed out. Manual selection remains available.',permissionDenied:'Windows location permission denied or disabled. Check system settings or select manually.',unavailable:'System location is currently unavailable. Select manually.',unsupportedVicinity:'No reliable position near either public reference point was found; no city suggestion.',proposed:'System city suggestion for this request',accept:'Use as city draft',manual:'Keep manual city',draft:'This only fills the unsaved city draft. It never saves automatically, changes switches, fetches weather or requests further location.'
})
const stage=ref<'idle'|'prepare'|'review'|'locate'|'done'>('idle'),preview=shallowRef<LocationPreview|null>(null),proposal=shallowRef<LocationProposal|null>(null),error=ref(''),notice=ref<'reviewExpiry'|'timeout'|null>(null)
const prepareInFlight=ref(false),startInFlight=ref(false),settling=computed(()=>prepareInFlight.value||startInFlight.value)
const prepareBtn=ref<HTMLButtonElement>(),reviewTitle=ref<HTMLElement>(),resultTitle=ref<HTMLElement>()
let alive=true,seq=0,timer:number|undefined,reviewDeadline=0,taskDeadline=0
const token=props.token,generation=props.readGeneration(),revision=props.revision
const owns=(id:number)=>alive&&id===seq&&props.eligible&&props.token===token&&props.readGeneration()===generation&&props.revision===revision
function retire(ticket:string|null){if(ticket)void invoke('cancel_p4_location',{token,ticket}).catch(()=>{})}
function reset(){
 ++seq;window.clearTimeout(timer);timer=undefined;reviewDeadline=0;taskDeadline=0
 const ticket=preview.value?.ticket??null
 preview.value=null;proposal.value=null;stage.value='idle';error.value='';notice.value=null;retire(ticket)
}
function timedOut(which:'reviewExpiry'|'timeout'){reset();notice.value=which}
function fail(e:unknown){const info=presentError(e);reset();error.value=info.messageKey;if(info.ui==='lock')emit('lock')}
async function cancel(){reset();await nextTick();prepareBtn.value?.focus()}
async function prepare(){
 if(stage.value!=='idle'||!owns(seq)||settling.value)return
 reset();const n=seq;prepareInFlight.value=true;stage.value='prepare';reviewDeadline=performance.now()+15000;taskDeadline=performance.now()+90000
 timer=window.setTimeout(()=>{if(owns(n))timedOut('reviewExpiry')},15000)
 let issued:string|null=null
 try{
  const raw=await invoke('prepare_p4_location',{token,expectedRevision:revision});issued=ticketOf(raw)
  if(!owns(n)){retire(issued);return}
  preview.value=parseLocationPreview(raw,revision)
  const left=reviewDeadline-performance.now()
  if(left<=0){timedOut('reviewExpiry');return}
  stage.value='review';window.clearTimeout(timer);timer=window.setTimeout(()=>{if(owns(n))timedOut('reviewExpiry')},left)
  await nextTick();if(owns(n))reviewTitle.value?.focus()
 }catch(e){retire(issued);if(owns(n))fail(e)}finally{prepareInFlight.value=false}
}
async function locate(){
 const p=preview.value,n=seq
 if(stage.value!=='review'||!p||!owns(n))return
 if(performance.now()>=reviewDeadline){timedOut('reviewExpiry');return}
 window.clearTimeout(timer)
 startInFlight.value=true;stage.value='locate'
 timer=window.setTimeout(()=>{if(owns(n))timedOut('timeout')},Math.max(0,taskDeadline-performance.now()))
 try{
  const raw=await invoke('start_p4_location',{token,ticket:p.ticket,confirmed:true})
  if(!owns(n))return
  if(performance.now()>=taskDeadline){timedOut('timeout');return}
  const accepted=parseLocationProposal(raw,revision)
  window.clearTimeout(timer);preview.value=null;proposal.value=accepted;stage.value='done'
  await nextTick();if(owns(n))resultTitle.value?.focus()
 }catch(e){if(owns(n))fail(e)}finally{startInFlight.value=false}
}
function accept(){
 const p=proposal.value
 if(!owns(seq)||stage.value!=='done'||p?.status!=='proposed'||p.city===null)return
 const city=p.city;reset();emit('propose',city)
}
watch(()=>[props.eligible,props.revision,props.token,props.readGeneration()] as const,reset,{flush:'sync'})
onBeforeUnmount(()=>{alive=false;reset()})
</script>
<template>
 <section class="location-panel" data-test="location-panel" :aria-label="w.title">
  <h3><MapPin aria-hidden="true"/>{{w.title}}</h3><p>{{w.candidate}}</p>
  <p v-if="!eligible">{{w.gate}}</p>
  <template v-else>
   <p v-if="stage==='idle'&&!settling&&!notice&&!error">{{w.unknown}}</p>
   <button v-if="stage==='idle'&&!settling" type="button" ref="prepareBtn" class="sc-action" data-test="location-prepare" @click="prepare">{{w.prepare}}</button>
   <p v-if="stage==='idle'&&settling" role="status">{{w.settling}}</p>
   <p v-if="error" role="alert">{{t(error)}}</p>
   <p v-if="notice" role="status">{{w[notice]}}</p>
   <p v-if="stage==='prepare'||stage==='locate'" role="status">{{stage==='prepare'?w.prepareState:w.pending}}</p>
   <div v-if="stage==='review'&&preview" class="location-review" data-test="location-review">
    <h4 ref="reviewTitle" tabindex="-1">{{w.review}}</h4>
    <p>{{w.disclosure}}</p><p>{{w.draft}}</p>
    <button type="button" class="sc-action" data-test="location-confirm" @click="locate">{{w.confirm}}</button>
   </div>
   <button v-if="stage!=='idle'&&stage!=='done'" class="sc-action" type="button" data-test="location-cancel" @click="cancel">{{w.cancel}}</button>
   <div v-if="stage==='done'&&proposal" class="location-review" data-test="location-result" :data-status="proposal.status">
    <h4 ref="resultTitle" tabindex="-1">{{w[proposal.status]}}</h4>
    <template v-if="proposal.status==='proposed'&&proposal.city">
     <strong>{{t('p4City_'+proposal.city)}}</strong><p>{{w.draft}}</p>
     <button class="sc-action" type="button" data-test="location-accept" @click="accept">{{w.accept}}</button>
    </template>
    <button class="sc-action" type="button" data-test="location-manual" @click="cancel">{{w.manual}}</button>
   </div>
  </template>
 </section>
</template>
<style scoped>
.location-panel,.location-review{display:grid;min-width:0;gap:8px;align-content:start;overflow-wrap:anywhere}
.location-panel{border-top:1px solid var(--edge);padding-top:12px}
h3,h4,p{margin:0}
h3{display:flex;gap:6px;align-items:center}
h3 svg{width:1.1em;height:1.1em;color:var(--main)}
p{color:var(--muted);line-height:1.5}
.location-review{padding:10px;border:1px solid var(--edge);border-radius:10px;background:var(--card)}
button{width:fit-content;max-width:100%;white-space:normal}
</style>
