<script setup lang="ts">
import {computed,ref,watch,onBeforeUnmount,nextTick} from 'vue'
import {useI18n} from 'vue-i18n'
import {invoke} from '@tauri-apps/api/core'
import {ArrowLeft,ChevronLeft,ChevronRight,FileText,Scan,Check,Upload} from 'lucide-vue-next'
import DatePicker from 'tdesign-vue-next/es/date-picker'
import TInput from 'tdesign-vue-next/es/input'
import {candidates,encoded,openPdf,pageImage} from './pdf'
import {pending,currentResults,type Action,type Report,type LabRow} from './reports'
import {ocrRows,lowConfidence,unitSuspect,type OcrLine} from './ocr'
import {validNumber} from './model'
const props=defineProps<{reports:Report[],profile:string,token:string,target?:{id:string,index:number},refresh:()=>Promise<boolean>}>()
const emit=defineEmits<{update:[report:Report],lock:[]}>()
const {t,locale}=useI18n()
const id=ref(props.target?.id||''),report=computed(()=>props.reports.find(r=>r.id===id.value))
const file=ref<File>(),owner=ref(false),busy=ref(false),error=ref(''),ready=ref(false),stage=ref('')
const low=(row?:LabRow)=>!!row&&lowConfidence(row)
const unitCheck=(row?:LabRow)=>!!row&&row.confidence!==undefined&&unitSuspect(row.unit)
const flagged=(row?:LabRow)=>low(row)||unitCheck(row)
const page=ref(1),zoom=ref(100),tab=ref('review'),canvas=ref<HTMLCanvasElement>(),paper=ref<HTMLElement>()
const index=ref(-1),draft=ref<LabRow>(),pulse=ref(0),marking=ref(false)
const failedReport=ref('')
const edits=new Map<number,LabRow>()
const results=computed(()=>report.value?currentResults(report.value):[])
const current=computed(()=>results.value.find(r=>r.index===index.value))
const action=ref<Action>(),reason=ref(''),notice=ref(false)
const history=computed(()=>{
 const r=report.value
 if(!r||!current.value||current.value.skip)return []
 const pos=r.decisions.findIndex(d=>d.index===index.value)
 let row=r.decisions[pos].row
 const versions=[{at:r.audit[pos+1],row,action:'labDone',reason:'',version:1}]
 for(const {at,change:c} of r.revisions??[]){
  if(c.index!==index.value)continue
  if(c.row)row=c.row
  versions.push({at,row,action:c.action,reason:c.reason,version:c.expected+1})
 }
 return versions.reverse()
})
const rows=computed(()=>{
 const r=report.value
 if(!r)return []
 const list=r.candidates.map((row,i)=>({row,index:i,state:'labPending'}))
 for(const d of results.value)list[d.index]={row:d.row,index:d.index,state:d.skip?'labSkipped':d.voided?'voided':'labDone'}
 return list
})
const decided=computed(()=>!!rows.value[index.value]&&rows.value[index.value].state!=='labPending')
const duplicate=computed(()=>props.reports.some(r=>currentResults(r).some(d=>!d.skip&&!d.voided&&(r.id!==id.value||d.index!==index.value)&&d.row.metric===draft.value?.metric&&d.row.date===draft.value?.date)))
const fields={metric:'labName',value:'labValue',unit:'labUnit',context:'labContext',range:'labRange',flag:'labFlag'} as const
const auditFields={date:'sampleDate',...fields}
const differences=computed(()=>(Object.keys(auditFields) as (keyof typeof auditFields)[]).filter(k=>draft.value?.[k]!==current.value?.row[k]))
const readonly=computed(()=>busy.value||decided.value&&action.value!=='correct')
function startChange(next?:Action){
 action.value=next;reason.value='';notice.value=false;error.value=''
 if(current.value)draft.value={...current.value.row}
 if(next&&draft.value){marking.value=false;page.value=draft.value.page;focusAnchor()}
}
async function commitChange(){
 const d=draft.value,c=current.value
 if(!c||!action.value||!d||busy.value||!ready.value||!reason.value.trim()||page.value!==d.page)return
 if(action.value==='correct'&&(!differences.value.length||!d.date||!d.metric.trim()||!d.unit.trim()||!validNumber(d.value))){error.value='pdfInput';return}
 const change={operation:crypto.randomUUID().replaceAll('-',''),index:c.index,expected:c.version,action:action.value,reason:reason.value.trim(),row:action.value==='correct'?d:null}
 busy.value=true;error.value=''
 try{
  const result=await invoke<Report>('revise',{token:props.token,id:id.value,change})
  if(!alive)return
  emit('update',result);action.value=undefined;reason.value='';notice.value=true
 }catch(e){
  if(e==='revisionConflict')await reload(e)
  else failure(e)
 }finally{busy.value=false}
}
let task:ReturnType<typeof openPdf>|undefined,alive=true,renderId=0,start:number[]=[]
function reset(){
 action.value=undefined;reason.value='';notice.value=false
 edits.clear();start=[]
 renderId++;void task?.destroy();task=undefined;ready.value=false;draft.value=undefined
 error.value='';stage.value='';marking.value=false;page.value=1;zoom.value=100;index.value=-1
}
onBeforeUnmount(()=>{alive=false;reset()})
function failure(e:unknown){
 if(!alive)return
 if(e==='locked')emit('lock')
 else error.value=typeof e==='string'?e:'pdfInvalid'
}
// A stale decision or revision reloads the member and returns the form to the latest version.
async function reload(code:string){
 const ok=await props.refresh()
 if(!alive)return
 await nextTick()
 if(ok){
  action.value=undefined;reason.value='';notice.value=false;edits.clear()
  if(current.value)draft.value={...current.value.row,rect:[...current.value.row.rect]}
 }
 error.value=code
}
function choose(e:Event){
 file.value=(e.target as HTMLInputElement).files?.[0];owner.value=false;error.value=''
}
async function store(){
 if(!file.value||!owner.value||busy.value)return
 busy.value=true;error.value=''
 try{
  const f=file.value
  if(f.size>8388608||!f.size)throw Error()
  const data=await f.arrayBuffer()
  if(!alive)return
  task=openPdf(data.slice(0))
  const doc=await task.promise,{rows:baseRows,ocrPages}=await candidates(doc)
  if(!alive)return
  const items=[...baseRows]
  let ocrFailed=false
  // OCR only runs for pages whose text layer is missing or unusable; every result stays pending.
  for(let i=0;i<ocrPages.length;i++){
   stage.value=t('ocrRunning')+' '+(i+1)+'/'+ocrPages.length
   try{
    const png=await pageImage(doc,ocrPages[i])
    if(!alive)return
    const lines=await invoke<OcrLine[]>('ocr_page',{token:props.token,data:png})
    if(!alive)return
    items.push(...ocrRows(lines,ocrPages[i]))
   }catch(e){
    if(e==='locked')throw e
    ocrFailed=true
   }
  }
  stage.value=''
  if(!alive)return
  const r=await invoke<Report>('import_pdf',{token:props.token,name:f.name,pages:doc.numPages,data:encoded(data),candidates:items.slice(0,500)})
  if(!alive)return
  emit('update',r);file.value=undefined;owner.value=false
  await nextTick();id.value=r.id
  if(ocrFailed)failedReport.value=r.id
 }catch(e){stage.value='';failure(e)}finally{busy.value=false}
}
function focusAnchor(){
 pulse.value++
 void nextTick(()=>paper.value?.querySelector('.anchor')?.scrollIntoView({block:'nearest',inline:'nearest'}))
}
function select(i:number,source=true){
 if(action.value)return
 notice.value=false
 if(draft.value&&!decided.value)edits.set(index.value,draft.value)
 const row=edits.get(i)??rows.value[i]?.row
 if(!row)return
 marking.value=false;index.value=i;error.value=''
 draft.value={...row,rect:[...row.rect]};page.value=row.page
 tab.value=source?'source':'review';focusAnchor()
}
async function draw(){
 const seq=++renderId
 ready.value=false
 if(!task||!id.value)return
 try{
  const doc=await task.promise,p=await doc.getPage(page.value)
  if(seq!==renderId)return
  const view=p.getViewport({scale:1})
  const scale=Math.min(1750/view.width,2500/view.height)
  if(!Number.isFinite(scale)||scale<=0)throw Error()
  const viewport=p.getViewport({scale})
  const buffer=document.createElement('canvas')
  buffer.width=Math.ceil(viewport.width);buffer.height=Math.ceil(viewport.height)
  await p.render({canvas:buffer,viewport}).promise
  if(seq!==renderId||!canvas.value)return
  const c=canvas.value
  c.width=buffer.width;c.height=buffer.height;c.getContext('2d')!.drawImage(buffer,0,0)
  ready.value=true;focusAnchor()
 }catch(e){if(seq===renderId)failure(e)}
}
watch(page,draw)
watch(id,async key=>{
 reset()
 if(!key)return
 busy.value=true
 try{
  const data=await invoke<ArrayBuffer>('original_pdf',{token:props.token,id:key})
  if(!alive||key!==id.value)return
  task=openPdf(data)
  const target=props.target?.id===key?props.target.index:undefined
  const first=rows.value.find(r=>r.state==='labPending')?.index??0
  tab.value='source';select(target??first,target!==undefined)
  await nextTick()
  if(page.value===1)await draw()
 }catch(e){failure(e)}finally{busy.value=false}
},{immediate:true})
const rect=computed(()=>{
 const [x,y,w,h]=draft.value?.rect||[]
 return {left:x/10+'%',top:y/10+'%',width:w/10+'%',height:h/10+'%'}
})
function coords(e:PointerEvent){
 const box=paper.value!.getBoundingClientRect()
 return [(e.clientX-box.left)/box.width,(e.clientY-box.top)/box.height].map(v=>Math.min(999,Math.max(0,Math.round(v*1000))))
}
function begin(e:PointerEvent){
 if(!marking.value||!ready.value)return
 paper.value!.setPointerCapture(e.pointerId);start=coords(e)
}
function mark(e:PointerEvent){
 if(!marking.value||!start.length||!ready.value)return
 const [a,b]=coords(e),[x,y]=start
 const w=Math.max(12,Math.abs(x-a)),h=Math.max(12,Math.abs(y-b))
 const rect=w===12&&h===12?[Math.min(910,Math.max(0,x-45)),Math.min(956,Math.max(0,y-22)),90,44]:[Math.min(1000-w,x,a),Math.min(1000-h,y,b),w,h]
 if(draft.value&&!decided.value)edits.set(index.value,draft.value)
 start=[];marking.value=false;index.value=rows.value.length;notice.value=false
 draft.value={page:page.value,rect,metric:'',date:'',value:'',unit:'',range:'',flag:'',context:''}
 tab.value='review';focusAnchor()
}
async function decide(skip:boolean){
 const r=report.value,d=draft.value
 if(!r||!d||busy.value||decided.value||!ready.value||page.value!==d.page)return
 if(!skip&&(!d.date||!d.metric.trim()||!d.unit.trim()||!validNumber(d.value))){error.value='pdfInput';return}
 busy.value=true;error.value=''
 try{
  const decision={index:index.value,skip,row:skip?r.candidates[index.value]:d}
  const result=await invoke<Report>('review',{token:props.token,id:r.id,decision})
  if(alive){edits.delete(index.value);emit('update',result);draft.value=decision.row}
 }catch(e){
  if(e==='conflict'||e==='revisionConflict')await reload('revisionConflict')
  else failure(e)
 }finally{busy.value=false}
}
</script>
<template>
<div class="pdf-work">
 <p v-if="error" role="alert">{{t(error)}}</p>
 <template v-if="!report">
  <section class="card intake">
   <div class="file-icon"><FileText :size="32"/></div>
   <div class="stack"><h2>{{t('pdfAdd')}}</h2><p class="small">{{t('pdfHint')}}</p>
    <div class="row wrap"><button class="outline" :disabled="busy" @click="($refs.upload as HTMLInputElement).click()"><Upload/>{{t('pdfSelect')}}</button>
    <input hidden type="file" ref="upload" accept="application/pdf,.pdf" @change="choose"/>
    <strong>{{file?.name}}</strong></div>
    <label v-if="file" class="row"><input type="checkbox" v-model="owner" data-test="owner"/>{{t('owner')}} · {{profile}}</label>
    <button v-if="file" class="primary" data-test="import" :disabled="!owner||busy" @click="store">{{t(busy?'waiting':'pdfAdd')}}</button>
    <p v-if="stage" class="small" role="status" data-test="ocr-stage">{{stage}}</p>
   </div>
  </section>
  <button v-for="r in reports" :key="r.id" class="card report-file" @click="id=r.id" :disabled="busy">
   <FileText/><strong>{{r.name}}</strong><small>{{r.audit[0].slice(0,10)}} · {{r.pages}} p.</small><span class="badge" v-if="pending(r)">{{pending(r)}} {{t('labPending')}}</span><ChevronRight/>
  </button>
 </template>
 <template v-else>
  <p v-if="failedReport===report.id" role="alert">{{t('ocrFailed')}}</p>
  <div class="spread wrap pdf-title">
   <button class="link" :disabled="busy" @click="id=''"><ArrowLeft/>{{t('labReturn')}}</button>
   <strong>{{report.name}}</strong>
   <span v-if="pending(report)" class="badge">{{pending(report)}} {{t('labPending')}}</span>
   <small>{{results.filter(d=>!d.skip&&!d.voided).length}} {{t('labDone')}} · {{results.filter(d=>d.skip).length}} {{t('labSkipped')}}<template v-if="results.some(d=>d.voided)"> · {{results.filter(d=>d.voided).length}} {{t('voided')}}</template></small>
  </div>
  <div class="segment pdf-tabs">
   <button :class="{on:tab==='source'}" @click="tab='source'">{{t('sourceTab')}}</button>
   <button data-test="check-tab" :class="{on:tab==='review'}" @click="tab='review'">{{t('reviewTab')}}</button>
  </div>
  <div class="pdf-grid">
   <section class="card pdf-source" :class="{off:tab!=='source'}">
    <div class="spread wrap toolbar">
     <div class="row"><button :aria-label="t('labPage')+' -'" :disabled="page===1||busy" @click="page--"><ChevronLeft/></button>
     <span>{{page}} / {{report.pages}}</span><button :aria-label="t('labPage')+' +'" :disabled="page===report.pages||busy" @click="page++"><ChevronRight/></button></div>
     <select v-model="zoom" class="scene" :aria-label="t('labZoom')"><option v-for="z in [100,125,150,200]" :value="z">{{z}}%</option></select>
     <button class="outline" :aria-pressed="marking" :disabled="busy||!ready||!!action" @click="marking=!marking"><Scan/>{{t(marking?'cancel':'labMark')}}</button>
    </div>
    <p v-if="marking" class="small">{{t('markHint')}}</p>
    <div class="paper-scroll">
     <div class="paper" ref="paper" :style="{width:zoom+'%'}" :class="{marking}" @pointerdown="begin" @pointerup="mark" @pointercancel="start=[]">
      <canvas ref="canvas" v-show="ready"/>
      <i v-if="ready&&draft?.page===page" class="anchor" :key="pulse" :style="rect"/>
     </div>
    </div>
   </section>
   <section class="card pdf-review" :class="{off:tab!=='review'}">
    <div class="spread"><h2>{{t('reviewTab')}}</h2><small>{{report.decisions.length}} / {{rows.length}}</small></div>
    <progress :value="report.decisions.length" :max="rows.length||1"/>
    <p v-if="!rows.length&&!draft" class="small">{{t('labNoRows')}}</p>
    <div class="review-list">
     <button v-for="r in rows" :key="r.index" class="review-row" :class="{done:r.state==='labDone',chosen:r.index===index,voided:r.state==='voided'}" :disabled="busy||!!action" @click="select(r.index)">
      <span><b>{{r.row.metric}}</b><small>{{r.row.date}} · P{{r.row.page}} <em v-if="r.row.confidence!==undefined" class="ocr-tag" :class="{low:flagged(r.row)}">{{t(low(r.row)?'ocrLow':unitCheck(r.row)?'ocrUnit':'ocrTag')}} {{Math.round(r.row.confidence*100)}}%</em></small></span>
      <strong>{{r.row.value}} {{r.row.unit}}</strong><small :class="{badge:r.state==='labPending'}">{{t(r.state)}}</small>
     </button>
    </div>
    <form v-if="draft" class="pdf-form" @submit.prevent="!decided&&decide(false)">
     <label>{{t('sampleDate')}}<DatePicker :key="locale" v-model="draft.date" :disabled="readonly" value-type="YYYY-MM-DD" :format="locale==='zh'?'YYYY年M月D日':'MM/DD/YYYY'" :clearable="false"/></label>
     <label v-for="(name,k) in fields" :key="k" :data-test="k+'-field'">{{t(name)}}<TInput v-model="draft[k]" :disabled="readonly" :maxlength="96" placeholder=""/></label>
     <span class="small">PDF · P{{draft.page}}</span>
     <p v-if="draft.confidence!==undefined" class="small ocr-note" :class="{low:flagged(draft)}" data-test="ocr-note">
      {{t(low(draft)?'ocrLowHint':unitCheck(draft)?'ocrUnitHint':'ocrHint')}} · {{t('ocrTag')}} {{Math.round(draft.confidence*100)}}%<template v-if="!draft.date"> · {{t('ocrNoDate')}}</template>
     </p>
     <template v-if="!decided">
      <p class="small">{{t(duplicate?'labSame':'labCheck')}}</p>
      <div class="row wrap"><button type="button" v-if="index<report.candidates.length" :disabled="busy" class="outline" @click="decide(true)">{{t('labSkip')}}</button>
      <button v-if="draft.page===page" class="primary" data-test="confirm" :disabled="busy||!ready"><Check/>{{t('labConfirm')}}</button>
      <button v-else type="button" class="outline" @click="page=draft.page;tab='source'">{{t('sourceTab')}}</button></div>
     </template>
     <p v-else-if="report.candidates[index]" class="small">{{t('labOriginal')}} · {{report.candidates[index].metric}} · {{report.candidates[index].date}} · {{report.candidates[index].value}} {{report.candidates[index].unit}}</p>
    </form>
    <section v-if="current&&!current.skip&&draft" class="changes">
     <div v-if="!action" class="row wrap">
      <small role="status">{{notice?t('changed')+' · ':''}}v{{current.version}}</small>
      <button v-for="a in (current.voided?['reinstate']:['correct','voidResult'])" :key="a" :data-test="a" :disabled="busy" class="outline" @click="startChange(a as Action)">{{t(a)}}</button>
     </div>
     <div v-else class="change-box">
      <b>{{t(action)}} · v{{current.version}} → v{{current.version+1}}</b>
      <p>{{t(action==='correct'?'editHint':action==='voidResult'?'voidHint':'reinstateHint')}}</p>
      <template v-if="action==='correct'">
       <div v-for="key in differences" :key="key" class="delta"><small>{{t(auditFields[key])}}</small> {{current.row[key]||'—'}} → <b>{{draft[key]||'—'}}</b></div>
       <small v-if="duplicate">{{t('labSame')}}</small>
      </template>
      <label class="field" data-test="reason">{{t('reason')}}<TInput v-model="reason" placeholder="" :maxlength="200" :disabled="busy"/></label>
      <div class="row wrap">
       <button :disabled="busy" @click="startChange()">{{t('cancel')}}</button>
       <button class="primary" data-test="commit-change" :disabled="busy||!ready||!reason.trim()||page!==draft.page||action==='correct'&&!differences.length" @click="commitChange">{{t(busy?'waiting':'commitChange')}}</button>
      </div>
     </div>
     <details :key="index" class="version-log">
      <summary>{{t('revisionLog')}} · {{history.length}}</summary>
      <article v-for="v in history" :key="v.version">
       <div class="spread wrap"><b>v{{v.version}} · {{t(v.action)}}</b><small>{{new Date(v.at).toLocaleString(locale)}}</small></div>
       <div>{{v.row.date}} · {{v.row.metric}} · <strong>{{v.row.value}} {{v.row.unit}}</strong> · P{{v.row.page}}</div>
       <small v-for="k in (['context','range','flag'] as const)" :key="k" v-show="v.row[k]">{{t(fields[k])}} · {{v.row[k]}}</small>
       <div v-if="v.reason">{{t('reason')}} · {{v.reason}}</div>
      </article>
     </details>
    </section>
   </section>
  </div>
 </template>
</div>
</template>
<style scoped>
.pdf-work{overflow-wrap:anywhere}
.review-row.voided strong{text-decoration:line-through;color:var(--muted)}
.changes{margin-top:12px;padding-top:12px;border-top:1px solid var(--edge)}
.changes .row{justify-content:flex-end}
.changes [role=status]{margin-right:auto;color:var(--main)}
.change-box,.version-log article{display:grid;gap:8px;background:var(--sub);padding:12px;border-radius:10px}
.change-box p,.delta,.version-log{font-size:13px;line-height:1.55}
.delta small{margin-right:8px}
.version-log summary{color:var(--main);cursor:pointer;padding:12px 0 3px;font-weight:600}
.version-log article{margin-top:8px;gap:4px}
.intake,.report-file{display:flex;align-items:center;gap:18px;padding:24px}
.intake .stack{max-width:660px;gap:14px;justify-items:start}
.file-icon{align-self:start;display:grid;place-items:center;color:var(--main);background:var(--tint);border-radius:16px;width:64px;height:64px;flex:none}
.report-file{margin-top:12px;width:100%;padding:18px}
.report-file strong{margin-right:auto}
.pdf-title{gap:10px;padding:0 0 14px}
.pdf-title strong{margin-right:auto}
.pdf-grid{display:grid;grid-template-columns:minmax(0,1.32fr) minmax(390px,1fr);gap:16px}
.pdf-source,.pdf-review{max-height:calc(100dvh - 180px);min-height:360px}
.pdf-source{display:flex;flex-direction:column;overflow:hidden}
.toolbar{padding:10px;gap:8px}
.toolbar .scene{width:auto}
.toolbar button[aria-pressed=true]{color:var(--main);background:var(--tint)}
.pdf-source p{padding:0 16px 10px}
.paper-scroll{overflow:auto;flex:1;background:var(--sub);padding:16px}
.paper{position:relative;background:white;box-shadow:0 2px 12px #0001}
.paper canvas{width:100%;display:block}
.paper.marking{touch-action:none;cursor:crosshair}
.anchor{position:absolute;outline:2px solid #176b5d;background:#62cbb636;border-radius:3px;pointer-events:none;animation:focus-box 210ms ease-out}
@keyframes focus-box{from{box-shadow:0 0 0 8px #62cbb65c}}
.pdf-review{overflow:auto;padding:18px}
progress{width:100%;height:6px;accent-color:var(--main);margin:12px 0}
.review-list{max-height:23vh;overflow:auto}
.review-row{display:flex;width:100%;gap:12px;padding:10px 12px;border:1px solid transparent}
.review-row span{margin-right:auto;display:grid;gap:4px}
.review-row.chosen{background:var(--tint);border-color:var(--main)}
.badge{font-size:12px;padding:4px 9px;background:var(--wait);color:var(--amber);border-radius:8px}
.ocr-tag{font-style:normal;font-size:11px;margin-left:4px;padding:1px 6px;border-radius:6px;background:var(--sub);color:var(--muted)}
.ocr-tag.low,.ocr-note.low{color:var(--amber);background:var(--wait)}
.pdf-form .ocr-note{grid-column:1/-1;justify-content:start;padding:8px 10px;border-radius:8px;background:var(--sub)}
.pdf-form .ocr-note.low{background:var(--wait)}
.pdf-form{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:10px 14px;margin-top:16px}
.pdf-form label{display:grid;gap:5px;min-width:0;font-size:13px;color:var(--muted)}
.pdf-form :deep(.t-date-picker){width:100%;min-width:0}
.pdf-form :deep(.t-input.t-is-disabled){background:var(--sub);border-color:var(--edge)}
.pdf-form :deep(.t-input.t-is-disabled input){color:var(--ink);-webkit-text-fill-color:var(--ink)}
.pdf-form .row,.pdf-form p{grid-column:1/-1;justify-content:end}
.pdf-form span.small{align-self:end}
.pdf-tabs{display:none}
@media(max-width:959px){
 .pdf-grid{display:block}
 .pdf-tabs{display:flex;margin-bottom:10px}
 .pdf-tabs button{flex:1}
 .pdf-title{padding-bottom:8px}
 .pdf-grid .off{display:none}
 .pdf-review,.pdf-source{max-height:none;min-height:0}
 .pdf-review{padding:12px 16px}
 .pdf-source{min-height:calc(100dvh - 170px)}
 .paper-scroll{padding:10px}
 .pdf-form{grid-template-columns:repeat(4,minmax(0,1fr))}
 .pdf-form .row,.pdf-form p{grid-column:span 2}
 .intake{padding:14px}
}
@media(prefers-reduced-motion:reduce){.anchor{animation:none}}
</style>
