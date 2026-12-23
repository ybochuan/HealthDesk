<script setup lang="ts">
import {motionReduced} from './device-preferences'
import {isLockedError,errorMessageKey,isErrorCode} from './errors.ts'
import {computed,ref,onMounted,onBeforeUnmount,watchEffect} from 'vue'
import {invoke} from '@tauri-apps/api/core'
import {useI18n} from 'vue-i18n'
import {Ruler} from 'lucide-vue-next'
import {anatomy,proportions,renderWireframe,type BodyProfile} from './figure'
import {units,type Entry} from './model'
const props=defineProps<{region:number,readings:(Entry|undefined)[],weight?:Entry,token:string,dark:boolean}>()
const emit=defineEmits<{select:[n:number],lock:[],weight:[]}>()
const {t}=useI18n()
import {regions} from './body-links'
const labels=['bodyChest','bodyWaist','bodyHips','bodyHeight','weight']
const fields=['chest','waist','hips','height'] as const
const colors=['#2880ff','#00ae99','#9562ed','#8191a8','#f24781']
const profile=ref<BodyProfile>({revision:0,sex:'',height:'',chest:'',waist:'',hips:''})
const draft=ref({...profile.value}),error=ref(''),busy=ref(false),loaded=ref(false)
const sizes=ref(false),angle=ref(0),canvas=ref<HTMLCanvasElement>(),editor=ref<HTMLDialogElement>()
let live=true,frame=0
async function sync(change:BodyProfile|null=null){
 if(busy.value)return
 busy.value=true;error.value=''
 try{
  const data=await invoke<BodyProfile>('body_profile',{token:props.token,change})
  if(!live)return
  profile.value=data;loaded.value=true;editor.value?.close()
 }catch(e){
  if(!live)return
  if(isLockedError(e))emit('lock')
  else {error.value=errorMessageKey(e);if(isErrorCode(e,'record.revisionConflict')||isErrorCode(e,'record.stateConflict'))loaded.value=false}
 }finally{busy.value=false}
}
async function edit(){
 if(!loaded.value)await sync()
 if(!live||!loaded.value)return
 error.value='';draft.value={...profile.value};editor.value?.showModal()
}
onMounted(()=>sync())
onBeforeUnmount(()=>{live=false;cancelAnimationFrame(frame);editor.value?.close()})
const shape=computed(()=>proportions(profile.value,props.weight?.values[0]))
const parts=computed(()=>anatomy(shape.value))
const rotation=computed(()=>({c:Math.cos(angle.value*Math.PI/180),s:Math.sin(angle.value*Math.PI/180)}))
watchEffect(()=>{
 const ctx=canvas.value?.getContext('2d')
 if(ctx)renderWireframe(ctx,parts.value,rotation.value.c,rotation.value.s,props.dark)
})
const marks=computed(()=>{
 const {c,s}=rotation.value,{size,male,mass,axes,levels}=shape.value
 const X=(x:number,z:number)=>250+(x*c+z*s)*size,Y=(y:number)=>534-(534-y)*size
 const arm=(male?8:0)+Math.max(0,axes[2][0]-54)*.65
 const anchors=[[0,34,24],[12,132,34],[-61-arm-(mass-1)*25,151,11],[-98-arm-(mass-1)*28,288,12],[0,223,31]]
 if(!sizes.value)anchors.push([0,84,18],[0,195,30],[0,150,-28],[0,273,20],[30,405,0],[32,519,15])
 return anchors.map(([x,y,z],i)=>{
  let px=X(x,z),py=Y(y),right=[true,true,false,false,false,false,true,false,true,false,true][i],ty=[45,137,130,365,285,48,225,208,318,464,490][i]
  let band='',extra=''
  const row=props.readings[i]
  let text=row?row.values.join('/')+' '+units[row.kind]:'—'
  if(sizes.value){
   right=i!==1&&i!==3
   const value=i===4?props.weight?.values[0]:profile.value[fields[i]]
   text=value?value+(i===4?' kg':' cm'):'—'
   if(i<3){
    const [,cx,cz,a,b]=parts.value.torso.find(r=>r[0]===levels[i]*2)!
    const radius=Math.hypot(a*c,b*s)*size,center=X(cx,cz)
    px=center+(right?radius:-radius);py=Y(levels[i]);ty=py+[-35,0,38][i]+11*s
    band='M'+(center-radius)+' '+py+'a'+radius+' 8 0 0 0 '+radius*2+' 0'
   }else if(i===3){
    const top=Y(12)
    px=122-8*Math.abs(s);py=ty=top+37
    extra='M'+px+' '+top+'V534M'+(px-6)+' '+top+'H250M'+(px-6)+' 534H250M'+(px-4)+' '+(top+8)+'l4 -8 4 8M'+(px-4)+' 526l4 8 4 -8'
   }else{px=X(40,12);py=534;ty=460}
  }
  const tx=right?439-4*Math.abs(s):61+4*Math.abs(s)
  const bend=sizes.value&&i===4?'374 534L402 460':sizes.value&&i===3?tx+' '+ty:(tx+(right?-78:78))+' '+ty
  return {px,py,tx,ty,band,text,path:'M'+px+' '+py+'L'+bend+'H'+tx+extra}
 })
})
let start=0,startY=0,initial=0
function hit(e:PointerEvent){
 const box=canvas.value?.parentElement?.getBoundingClientRect()
 if(!box||sizes.value||Math.hypot(e.clientX-start,e.clientY-startY)>5)return
 const x=(e.clientX-box.left)*500/box.width,y=(e.clientY-box.top)*550/box.height
 const distances=marks.value.map(p=>Math.hypot(p.px-x,p.py-y))
 const min=Math.min(...distances)
 if(min<18)emit('select',distances.indexOf(min))
}
function drag(e:PointerEvent){
 cancelAnimationFrame(frame);start=e.clientX;startY=e.clientY;initial=angle.value
 canvas.value?.setPointerCapture(e.pointerId)
}
function move(e:PointerEvent){
 if(canvas.value?.hasPointerCapture(e.pointerId))angle.value=initial+(e.clientX-start)*1.35
}
function rotate(target:number){
 cancelAnimationFrame(frame)
 const now=performance.now(),from=angle.value,delta=((target-from)%360+540)%360-180
 function tick(time:number){
  const f=motionReduced()?1:Math.max(0,Math.min(1,(time-now)/390))
  angle.value=from+delta*(1-(1-f)**3)
  if(f<1)frame=requestAnimationFrame(tick)
 }
 frame=requestAnimationFrame(tick)
}
const degrees=computed(()=>Math.round((angle.value%360+360)%360)%360)
</script>
<template>
<section class="card body-panel">
 <div class="spread wrap">
  <div class="segment"><button v-for="(key,i) in ['bodySize','bodyHealth']" :key="key" :aria-pressed="sizes===(i===0)" :class="{on:sizes===(i===0)}" @click="sizes=i===0">{{t(key)}}</button></div>
  <button class="outline" data-test="body-edit" :disabled="busy" @click="edit"><Ruler/>{{t('bodyEdit')}}</button>
 </div>
 <div class="drawing">
  <div class="spread small"><span>{{t(profile.sex==='male'?'bodyMale':profile.sex==='female'?'bodyFemale':'bodyUnset')}}</span>{{degrees}}°</div>
  <div class="wire atlas">
   <canvas ref="canvas" width="800" height="1100" :style="{transform:'scale('+shape.size+')'}" :aria-label="t('bodyHint')" tabindex="0" @pointerdown="drag" @pointermove="move" @pointerup="hit" @keydown.left.prevent="rotate(angle-15)" @keydown.right.prevent="rotate(angle+15)" @keydown.home.prevent="rotate(0)"/>
   <svg viewBox="0 0 500 550" fill="none" aria-hidden="true"><g v-for="(mark,i) in marks" :key="i" :stroke="sizes?colors[i]:'var(--main)'">
    <path :d="mark.path" stroke-width="1.3"/><path v-if="mark.band" :d="mark.band" stroke-width="2.6"/>
    <circle :cx="mark.px" :cy="mark.py" :r="sizes?3:region===i?10:6" stroke="white" :fill="sizes?colors[i]:'var(--main)'"/>
   </g></svg>
   <button v-for="(mark,i) in marks" :key="i" class="mark" :data-test="sizes?undefined:'atlas-mark-'+i" :aria-pressed="sizes?undefined:region===i"  :class="{selected:!sizes&&i===region}" :style="{left:mark.tx/5+'%',top:mark.ty/5.5+'%'}" @click="!sizes?emit('select',i):i===4?emit('weight'):edit()">{{t((sizes?labels:regions)[i])}}<b>{{mark.text}}</b></button>
  </div>
  <div class="segment"><button v-for="(key,i) in ['bodyFront','bodySide','bodyBack']" :key="key" :class="{on:degrees===i*90}" :aria-pressed="degrees===i*90" @click="rotate(i*90)">{{t(key)}}</button></div>
  <small>{{t('bodyHint')}}</small>
 </div>
 <p v-if="error&&!editor?.open" role="alert">{{t(error)}}</p>
 <dialog ref="editor" :aria-label="t('bodyEdit')" @cancel="busy&&$event.preventDefault()">
  <form class="inside stack" @submit.prevent="sync(draft)">
   <h2>{{t('bodyEdit')}}</h2><small>{{t('bodyNote')}}</small>
   <label class="field">{{t('bodySex')}}<select v-model="draft.sex"><option value="">{{t('bodyUnset')}}</option><option value="female">{{t('bodyFemale')}}</option><option value="male">{{t('bodyMale')}}</option></select></label>
   <div class="pair"><label v-for="(field,i) in fields" :key="field" class="field">{{t(labels[i])}} (cm)<input v-model.trim="draft[field]" inputmode="decimal" maxlength="11" autocomplete="off"></label></div>
   <p v-if="error" role="alert">{{t(error)}}</p>
   <div class="row"><button type="button" :disabled="busy" @click="editor?.close()">{{t('cancel')}}</button><button class="primary" :disabled="busy||!loaded">{{t('save')}}</button></div>
  </form>
 </dialog>
</section>
</template>
<style scoped>
.body-panel{padding:10px;display:grid;align-content:start;gap:10px}
.segment button,.outline{padding:0 9px;font-size:13px}
.drawing{background:var(--card);border-radius:12px;padding:10px 0;text-align:center}
.drawing>.spread{padding:0 14px}
.drawing small{display:block;margin-top:5px}
.wire.atlas{width:100%;position:relative;aspect-ratio:500/550;max-width:475px;margin:auto;background:radial-gradient(ellipse,var(--tint),transparent 68%)}
.wire canvas,.wire svg{position:absolute;inset:0;width:100%;height:100%}
.wire canvas{left:10%;width:80%;transform-origin:50% 97.09%;touch-action:none;cursor:grab}
.wire svg{pointer-events:none}
.mark{position:absolute;translate:-50% -50%;width:23%;padding:5px 1px;display:grid;gap:1px;background:var(--card);box-shadow:var(--shadow);border:1px solid var(--edge);font-size:12px;overflow-wrap:anywhere;text-align:center;line-height:16px}
.mark b{color:var(--main);font-weight:500}
.selected{border-color:var(--main)}
@media(max-width:1100px){.mark{font-size:11px;line-height:14px}}
</style>
