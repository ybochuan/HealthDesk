<script setup lang="ts">
import {isLockedError,errorMessageKey,isErrorCode} from './errors.ts'
import EncounterLinks from './EncounterLinks.vue'
import {computed,ref,watch,onBeforeUnmount,nextTick} from 'vue'
import {useI18n} from 'vue-i18n'
import {invoke} from '@tauri-apps/api/core'
import {ArrowLeft,ChevronLeft,ChevronRight,FileText,Scan,Check,Upload,Clock3,AlertTriangle} from 'lucide-vue-next'
import DatePicker from 'tdesign-vue-next/es/date-picker'
import TInput from 'tdesign-vue-next/es/input'
import {candidates,encoded,openPdf,pageImage,rotateScan} from './pdf'
import {pending,currentResults,fieldState,NOT_PROVIDED,MAX_CANDIDATES,type Action,type Report,type LabRow,type OcrPageIssue} from './reports'
import {ocrRows,lowConfidence,ocrUnitIssue,deskewAngle,recoverDeskewRows,type OcrLine} from './ocr'
import {validNumber} from './model'
import {inScope,scopes,correctedCount,changedFields,type Scope} from './reportReview'
const props=defineProps<{reports:Report[],profile:string,token:string,target?:{id:string,index:number},refresh:()=>Promise<boolean>,write:(operation:(token:string)=>Promise<Report>)=>Promise<Report|undefined>}>()
const emit=defineEmits<{lock:[],reference:[row:LabRow,source:{id:string,index:number,open:()=>void}]}>()
const {t,locale}=useI18n()
const id=ref(props.target?.id||''),report=computed(()=>props.reports.find(r=>r.id===id.value))
const file=ref<File>(),owner=ref(false),busy=ref(false),error=ref(''),ready=ref(false),stage=ref('')
const low=(row?:LabRow)=>!!row&&lowConfidence(row)
const unitCheck=(row?:LabRow)=>row?ocrUnitIssue(row):undefined
const flagged=(row?:LabRow)=>low(row)||!!unitCheck(row)
const unitHint=(row:LabRow)=>unitCheck(row)==='mismatch'?'ocrUnitMismatchHint':'ocrUnitHint'
const page=ref(1),zoom=ref(100),tab=ref('review'),canvas=ref<HTMLCanvasElement>(),paper=ref<HTMLElement>()
const sourcePanel=ref<HTMLElement>(),reviewPanel=ref<HTMLElement>(),reviewList=ref<HTMLElement>(),reviewHeading=ref<HTMLElement>()
const reviewFeedback=ref('')
const index=ref(-1),draft=ref<LabRow>(),pulse=ref(0),marking=ref(false)
type MarkPoint=[number,number]
const markOrigin=ref<MarkPoint>(),markCursor=ref<MarkPoint>([500,500])
const markToggle=ref<HTMLButtonElement>(),markGuide=ref<HTMLElement>()
const ocrIssues=computed(()=>Object.entries(report.value?.ocr_issues??{}).map(([p,status])=>({page:Number(p),status})).sort((a,b)=>a.page-b.page))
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
const canAppend=computed(()=>rows.value.length<MAX_CANDIDATES)
const scope=ref<Scope>('all')
const scopeNames={all:'d4All',pending:'labPending',attention:'d4Attention',date:'d4Date',page:'d4Page'}
const filtered=computed(()=>rows.value.filter(item=>inScope(item,scope.value,page.value)))
const counts=computed(()=>scopes.map(key=>({key,count:rows.value.filter(item=>inScope(item,key,page.value)).length})))
const adjusted=computed(()=>report.value?correctedCount(report.value):0)
const original=computed(()=>report.value?.candidates[index.value])
const modified=computed(()=>draft.value&&original.value?changedFields(original.value,draft.value):[])
function switchScope(){
 const first=filtered.value[0]
 if(first&&!filtered.value.some(item=>item.index===index.value))select(first.index,false)
 void nextTick(()=>reviewList.value?.querySelector('.chosen')?.scrollIntoView({block:'nearest'}))
}
const decided=computed(()=>!!rows.value[index.value]&&rows.value[index.value].state!=='labPending')
const duplicate=computed(()=>props.reports.some(r=>currentResults(r).some(d=>!d.skip&&!d.voided&&(r.id!==id.value||d.index!==index.value)&&d.row.metric===draft.value?.metric&&d.row.date===draft.value?.date)))
const fields={metric:'labName',value:'labValue',unit:'labUnit',context:'labContext',range:'labRange',flag:'labFlag'} as const
const auditFields={date:'sampleDate',...fields}
function fieldText(value:string|undefined){const state=fieldState(value);return state==='recorded'?(value??'').trim():t(state==='notProvided'?'labRangeNotProvided':'labRangeNotRecorded')}
function markNotProvided(k:'range'|'flag'){if(draft.value)draft.value[k]=NOT_PROVIDED}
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
 if(action.value==='correct'&&(!differences.value.length||!d.date||!d.metric.trim()||!d.unit.trim()||!validNumber(d.value))){error.value=errorMessageKey('report.pdfInputInvalid');return}
 const change={operation:crypto.randomUUID().replaceAll('-',''),index:c.index,expected:c.version,action:action.value,reason:reason.value.trim(),row:action.value==='correct'?d:null}
 busy.value=true;error.value=''
 try{
  const result=await props.write(token=>invoke<Report>('revise',{token,id:id.value,change}))
  if(!alive||!result)return
  action.value=undefined;reason.value='';notice.value=true
 }catch(e){
   if(isErrorCode(e,'record.revisionConflict')||isErrorCode(e,'record.stateConflict')||isErrorCode(e,'operation.conflict'))await reload(e)
  else failure(e)
 }finally{busy.value=false}
}
let task:ReturnType<typeof openPdf>|undefined,alive=true,renderId=0,start:number[]=[]
function discardTask(){void task?.destroy().catch(()=>{});task=undefined}
function reset(){
 scope.value='all'
 action.value=undefined;reason.value='';notice.value=false;reviewFeedback.value=''
 edits.clear();start=[]
 renderId++;void task?.destroy();task=undefined;ready.value=false;draft.value=undefined
 error.value='';stage.value='';clearMarking();page.value=1;zoom.value=100;index.value=-1
}
onBeforeUnmount(()=>{alive=false;reset()})
function failure(e:unknown){
 if(!alive)return
 if(isLockedError(e))emit('lock')
  else error.value=errorMessageKey(e)
}
// A stale decision or revision reloads the member and returns the form to the latest version.
async function reload(code:unknown){
 const ok=await props.refresh()
 if(!alive)return
 await nextTick()
 if(ok){
  action.value=undefined;reason.value='';notice.value=false;edits.clear()
  if(current.value)draft.value={...current.value.row,rect:[...current.value.row.rect]}
 }
  error.value=errorMessageKey(code)
}
function choose(e:Event){
 file.value=(e.target as HTMLInputElement).files?.[0];owner.value=false;error.value=''
}
async function store(){
 if(!file.value||!owner.value||busy.value)return
 const f=file.value
 if(!f.size){error.value=errorMessageKey('report.pdfInvalid');return}
 if(f.size>8388608){error.value='pdfFileTooLarge';return}
 busy.value=true;error.value=''
 try{
  const data=await f.arrayBuffer()
  if(!alive)return
  task=openPdf(data.slice(0))
  const doc=await task.promise.catch(()=>null)
  if(!doc){
   if(alive)error.value=errorMessageKey('report.pdfInvalid')
   discardTask()
   return
  }
  if(!alive)return
  if(doc.numPages>40){error.value='pdfTooManyPages';discardTask();return}
  const {rows:baseRows,ocrPages,unrecognizedPages}=await candidates(doc)
  if(!alive)return
  if(baseRows.length>MAX_CANDIDATES){error.value='pdfTooManyRows';discardTask();return}
  const items=[...baseRows]
  const ocrIssues:Record<number,OcrPageIssue>={}
  for(const p of unrecognizedPages)ocrIssues[p]='noCandidates'
  // OCR only runs for pages whose text layer is missing or unusable; every result stays pending.
  for(let i=0;i<ocrPages.length;i++){
   stage.value=t('ocrRunning')+' '+(i+1)+'/'+ocrPages.length
   try{
    const {canvas,png}=await pageImage(doc,ocrPages[i])
    if(!alive)return
    const lines=await invoke<OcrLine[]>('ocr_page',{token:props.token,data:png})
    if(!alive)return
    let rows=ocrRows(lines,ocrPages[i])
    if(!rows.length){
     const angle=deskewAngle(lines,canvas.width,canvas.height)
     if(angle!==null){
      const retry=await rotateScan(canvas,angle)
      if(!alive)return
      const aligned=await invoke<OcrLine[]>('ocr_page',{token:props.token,data:retry})
      if(!alive)return
      rows=recoverDeskewRows(lines,aligned,ocrPages[i],angle,canvas.width,canvas.height)
     }
    }
    if(rows.length)items.push(...rows)
    else ocrIssues[ocrPages[i]]='noCandidates'
   }catch(e){
    if(isLockedError(e))throw e
    ocrIssues[ocrPages[i]]='failed'
   }
  }
  stage.value=''
  if(!alive)return
  if(items.length>MAX_CANDIDATES){error.value='pdfTooManyRows';discardTask();return}
  const r=await props.write(token=>invoke<Report>('import_pdf',{token,name:f.name,pages:doc.numPages,data:encoded(data),candidates:items,ocrIssues}))
  if(!alive||!r)return
  file.value=undefined;owner.value=false
  await nextTick();id.value=r.id
 }catch(e){stage.value='';failure(e)}finally{busy.value=false}
}
function openOcrPage(target:number){
 if(busy.value||action.value)return
 scope.value='all'
 clearMarking()
 page.value=target
 tab.value='source'
 void nextTick(()=>sourcePanel.value?.focus())
}
function showDraftSource(){
 if(!draft.value)return
 clearMarking()
 page.value=draft.value.page
 tab.value='source'
 focusAnchor()
 focusPane('source')
}
function compareCurrent(){
 const reportId=report.value?.id,result=current.value
 if(!reportId||!result||result.skip||result.voided||busy.value||action.value)return
 const {row,index:rowIndex}=result
 emit('reference',row,{id:reportId,index:rowIndex,open:()=>{
  if(!alive||id.value!==reportId||index.value!==rowIndex||busy.value||action.value)return
  showDraftSource()
  void nextTick(()=>sourcePanel.value?.focus({preventScroll:true}))
 }})
}
function focusAnchor(){
 pulse.value++
 void nextTick(()=>paper.value?.querySelector('.anchor')?.scrollIntoView({block:'nearest',inline:'nearest'}))
}
function focusPane(p:'source'|'review'){
 if(!matchMedia('(max-width:959px)').matches)return
 void nextTick(()=>{
  if(tab.value!==p)return
  const panel=p==='source'?sourcePanel.value:reviewPanel.value
  const row=p==='review'?panel?.querySelector<HTMLButtonElement>('.review-row.chosen:enabled'):undefined
  const focusTarget=row??panel
  focusTarget?.focus({preventScroll:p==='source'})
 })
}
// Opening a report may render the PDF after the review pane is already visible.
// If the chosen row was disabled at pane entry, transfer focus once it is enabled.
// Never steal focus if the user moved elsewhere while waiting.
watch(busy,(now,was)=>{
 if(now||!was)return
 void nextTick(()=>{
  if(!alive||tab.value!=='review'||!matchMedia('(max-width:959px)').matches||document.activeElement!==reviewPanel.value)return
  reviewPanel.value?.querySelector<HTMLButtonElement>('.review-row.chosen:enabled')?.focus({preventScroll:true})
 })
})
function switchPane(p:'source'|'review'){if(p!=='source')clearMarking();tab.value=p;focusPane(p)}
function select(i:number,source=true,moveFocus=false){
 if(action.value)return
 notice.value=false
 if(draft.value&&!decided.value)edits.set(index.value,draft.value)
 const row=edits.get(i)??rows.value[i]?.row
 if(!row)return
 clearMarking();index.value=i;error.value=''
 draft.value={...row,rect:[...row.rect]};page.value=row.page
 tab.value=source?'source':'review';focusAnchor()
 if(moveFocus)focusPane('source')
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
watch(page,()=>{
 if(marking.value)clearMarking()
 if(scope.value==='page'&&draft.value?.page!==page.value)scope.value='all'
 void draw()
})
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
// Render only from the current PDF canvas, without encoding or storing a second copy.
const strip=ref<HTMLCanvasElement>()
watch([strip,ready,page,()=>draft.value?.rect],()=>{
 const src=canvas.value,dest=strip.value,row=draft.value
 if(!src||!dest||!ready.value||row?.page!==page.value)return
 const [x,y,w,h]=row.rect
 const margin=Math.max(10,h*.45)
 const top=Math.max(0,Math.floor((y-margin)*src.height/1000))
 const bottom=Math.min(src.height,Math.ceil((y+h+margin)*src.height/1000))
 dest.width=src.width;dest.height=Math.max(1,bottom-top)
 const ctx=dest.getContext('2d')
 if(!ctx)return
 ctx.drawImage(src,0,top,src.width,dest.height,0,0,dest.width,dest.height)
 ctx.lineWidth=Math.max(2,src.width/550)
 ctx.strokeStyle='#1766DA'
 ctx.strokeRect(x*src.width/1000-2,y*src.height/1000-top-2,w*src.width/1000+4,h*src.height/1000+4)
},{flush:'post'})
const markerStyle=computed(()=>({left:markCursor.value[0]/10+'%',top:markCursor.value[1]/10+'%'}))
const markerBox=computed(()=>{
 const a=markOrigin.value
 if(!a)return undefined
 const b=markCursor.value
 return {left:Math.min(a[0],b[0])/10+'%',top:Math.min(a[1],b[1])/10+'%',
  width:Math.abs(a[0]-b[0])/10+'%',height:Math.abs(a[1]-b[1])/10+'%'}
})
function clearMarking(){
 marking.value=false;markOrigin.value=undefined;start=[]
}
function toggleMarking(){
 if(marking.value){clearMarking();return}
 if(!ready.value||busy.value||action.value||!canAppend.value)return
 start=[];markOrigin.value=undefined;markCursor.value=[500,500];marking.value=true
 void nextTick(()=>paper.value?.focus({preventScroll:true}))
}
function confirmMark(rect:number[],keyboard=false){
 if(!marking.value||!ready.value||!canAppend.value)return
 if(draft.value&&!decided.value)edits.set(index.value,draft.value)
 scope.value='all';clearMarking();index.value=rows.value.length;notice.value=false
 draft.value={page:page.value,rect,metric:'',date:'',value:'',unit:'',range:'',flag:'',context:''}
 tab.value='review';focusAnchor()
 if(keyboard)void nextTick(()=>reviewPanel.value?.querySelector<HTMLInputElement>('[data-test=metric-field] input')?.focus())
}
function markKey(e:KeyboardEvent){
 if(!marking.value||e.target!==paper.value||e.ctrlKey||e.metaKey||e.altKey)return
 if(e.key==='Escape'){
  e.preventDefault();e.stopPropagation();clearMarking();markToggle.value?.focus();return
 }
 const moves:Record<string,MarkPoint>={ArrowLeft:[-1,0],ArrowRight:[1,0],ArrowUp:[0,-1],ArrowDown:[0,1]}
 if(Object.hasOwn(moves,e.key)){
  e.preventDefault()
  const [dx,dy]=moves[e.key],[x,y]=markCursor.value,step=e.shiftKey?48:16
  const clamp=(n:number)=>Math.min(1000,Math.max(0,n))
  markCursor.value=[clamp(x+dx*step),clamp(y+dy*step)]
  void nextTick(()=>markGuide.value?.scrollIntoView({block:'nearest',inline:'nearest'}))
 }else if(e.key==='Enter'||e.key===' '){
  e.preventDefault()
  if(!ready.value||e.repeat)return
  const [x,y]=markCursor.value,a=markOrigin.value
  if(!a){markOrigin.value=[x,y];return}
  const w=Math.abs(x-a[0]),h=Math.abs(y-a[1])
  if(w>=12&&h>=12)confirmMark([Math.min(x,a[0]),Math.min(y,a[1]),w,h],true)
 }
}
function coords(e:PointerEvent){
 const box=paper.value!.getBoundingClientRect()
 return [(e.clientX-box.left)/box.width,(e.clientY-box.top)/box.height].map(v=>Math.min(999,Math.max(0,Math.round(v*1000))))
}
function begin(e:PointerEvent){
 if(!marking.value||!ready.value)return
 markOrigin.value=undefined;paper.value!.setPointerCapture(e.pointerId);start=coords(e)
}
function mark(e:PointerEvent){
 if(!marking.value||!start.length||!ready.value)return
 const [a,b]=coords(e),[x,y]=start
 const w=Math.max(12,Math.abs(x-a)),h=Math.max(12,Math.abs(y-b))
 const rect=w===12&&h===12?[Math.min(910,Math.max(0,x-45)),Math.min(956,Math.max(0,y-22)),90,44]:[Math.min(1000-w,x,a),Math.min(1000-h,y,b),w,h]
 confirmMark(rect)
}
function advanceReview(result:Report,finished:number,skip:boolean){
 const remaining=result.candidates.map((_,i)=>i).filter(i=>!result.decisions.some(d=>d.index===i))
 const sameScope=remaining.filter(i=>inScope({row:result.candidates[i],index:i,state:'labPending'},scope.value,page.value))
 if(!sameScope.length)scope.value='all'
 const queue=sameScope.length?sameScope:remaining
 const next=queue.find(i=>i>finished)??queue[0]
 reviewFeedback.value=next===undefined?'reviewAllDone':skip?'reviewSkippedNext':'reviewSavedNext'
 void nextTick(()=>{
  if(!alive||id.value!==result.id||(tab.value!=='review'&&matchMedia('(max-width:959px)').matches))return
  const target=next===undefined?reviewHeading.value:
   reviewList.value?.querySelector<HTMLButtonElement>('[data-review-index="'+next+'"]:enabled')
  target?.focus({preventScroll:true})
  target?.scrollIntoView({block:'nearest',inline:'nearest'})
 })
}
async function decide(skip:boolean){
 const r=report.value,d=draft.value
 if(!r||!d||busy.value||decided.value||!ready.value||page.value!==d.page)return
 if(index.value>=r.candidates.length&&!canAppend.value){error.value='pdfManualRowLimit';return}
 if(!skip&&(!d.date||!d.metric.trim()||!d.unit.trim()||!validNumber(d.value))){error.value=errorMessageKey('report.pdfInputInvalid');return}
 busy.value=true;error.value=''
 try{
  const finished=index.value
  const decision={index:finished,skip,row:skip?r.candidates[finished]:d}
  const result=await props.write(token=>invoke<Report>('review',{token,id:r.id,decision}))
  if(alive&&result&&id.value===r.id){
   edits.delete(finished);draft.value=decision.row
   advanceReview(result,finished,skip)
  }
 }catch(e){
   if(isErrorCode(e,'record.revisionConflict')||isErrorCode(e,'record.stateConflict')||isErrorCode(e,'operation.conflict')||isErrorCode(e,'profile.exists')||isErrorCode(e,'file.alreadyExists')||isErrorCode(e,'restore.conflict'))await reload(e)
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
  <div class="spread wrap pdf-title">
   <button class="link" :disabled="busy" @click="id=''"><ArrowLeft/>{{t('labReturn')}}</button>
   <strong>{{report.name}}</strong>
   <EncounterLinks :relation="'report:'+report.id" :disabled="busy||!!action"/>
   <span v-if="pending(report)" class="badge">{{pending(report)}} {{t('labPending')}}</span>
   <small>{{results.filter(d=>!d.skip&&!d.voided).length}} {{t('labDone')}} · {{results.filter(d=>d.skip).length}} {{t('labSkipped')}}<template v-if="results.some(d=>d.voided)"> · {{results.filter(d=>d.voided).length}} {{t('voided')}}</template></small>
  </div>
  <details v-if="ocrIssues.length" class="ocr-coverage" open>
   <summary>{{t('ocrCoverage',{count:ocrIssues.length})}}</summary>
   <p class="small">{{t('ocrCoverageHint')}}</p>
   <div class="row wrap">
    <button v-for="issue in ocrIssues" :key="issue.page" class="outline" data-test="ocr-page-issue"
     :data-page="issue.page" :data-status="issue.status" :disabled="busy||!!action"
     @click="openOcrPage(issue.page)">{{t(issue.status==='failed'?'ocrPageFailed':'ocrPageEmpty',{page:issue.page})}}<ChevronRight/></button>
   </div>
  </details>
  <div class="segment pdf-tabs">
   <button :class="{on:tab==='source'}" :aria-pressed="tab==='source'" @click="switchPane('source')">{{t('sourceTab')}}</button>
   <button data-test="check-tab" :class="{on:tab==='review'}" :aria-pressed="tab==='review'" @click="switchPane('review')">{{t('reviewTab')}}</button>
  </div>
  <div class="pdf-grid">
   <section ref="sourcePanel" class="card pdf-source" tabindex="-1" :aria-label="t('sourceTab')" :class="{off:tab!=='source'}">
    <div class="spread wrap toolbar">
     <div class="row"><button :aria-label="t('labPage')+' -'" :disabled="page===1||busy" @click="page--"><ChevronLeft/></button>
     <span>{{page}} / {{report.pages}}</span><button :aria-label="t('labPage')+' +'" :disabled="page===report.pages||busy" @click="page++"><ChevronRight/></button></div>
     <select v-model="zoom" class="scene" :aria-label="t('labZoom')"><option v-for="z in [100,125,150,200]" :value="z">{{z}}%</option></select>
     <button ref="markToggle" class="outline" :aria-pressed="marking" :disabled="busy||!ready||!!action||!canAppend" @click="toggleMarking"><Scan/>{{t(marking?'cancel':'labMark')}}</button>
    </div>
    <p v-if="!canAppend" class="small" role="status">{{t('pdfManualRowLimit')}}</p>
    <p v-if="marking" id="mark-help" class="small">{{t('markHint')}} {{t('markKeyboard')}}</p>
    <p v-if="marking&&markOrigin" class="sr" role="status">{{t('markCornerSet')}}</p>
    <div class="paper-scroll">
     <div class="paper" ref="paper" :tabindex="marking?0:undefined" :aria-label="marking?t('sourceTab'):undefined" :aria-describedby="marking?'mark-help':undefined" :style="{width:zoom+'%'}" :class="{marking}" @keydown="markKey" @pointerdown="begin" @pointerup="mark" @pointercancel="start=[]">
      <canvas ref="canvas" v-show="ready"/>
      <i v-if="marking&&markerBox" class="keyboard-box" :style="markerBox" aria-hidden="true"/>
      <i v-if="marking" ref="markGuide" class="keyboard-cursor" :style="markerStyle" aria-hidden="true"/>
      <i v-if="ready&&draft?.page===page" class="anchor" :key="pulse" :style="rect"/>
     </div>
    </div>
   </section>
   <section ref="reviewPanel" class="card pdf-review" tabindex="-1" :aria-label="t('reviewTab')" :class="{off:tab!=='review'}">
    <header class="review-header" data-test="review-progress">
     <div class="spread"><h2 ref="reviewHeading" tabindex="-1">{{t('reviewTab')}}</h2>
      <small>{{t('reviewProgress',{done:report.decisions.length,total:rows.length})}}</small></div>
     <progress :value="report.decisions.length" :max="rows.length||1" :aria-label="t('reviewTab')"/>
     <div v-if="rows.length" class="review-counts">
      <span class="review-state pending"><Clock3 aria-hidden="true"/>{{pending(report)}} {{t('labPending')}}</span>
      <span class="review-state confirmed"><Check aria-hidden="true"/>{{results.filter(r=>!r.skip&&!r.voided).length}} {{t('labDone')}}</span>
     </div>
     <p v-if="reviewFeedback" class="sr" role="status">{{t(reviewFeedback)}}</p>
    </header>
    <div class="review-tools" v-if="rows.length">
     <select v-model="scope" data-test="review-scope" :aria-label="t('d4Filter')" :disabled="busy||!!action||marking||index>=rows.length" @change="switchScope">
      <option v-for="item in counts" :key="item.key" :value="item.key" :disabled="!item.count">{{t(scopeNames[item.key],{page})}} · {{item.count}}</option>
     </select>
     <small data-test="review-adjusted">{{t('d4Edited',{n:adjusted})}}</small>
    </div>
    <p v-if="rows.length&&!filtered.length" role="status" class="small">{{t('d4None')}}</p>
    <p v-if="!rows.length&&!draft" class="small">{{t('labNoRows')}}</p>
    <div ref="reviewList" class="review-list" :aria-label="t('reviewTab')">
     <button v-for="r in filtered" :key="r.index" class="review-row" :class="{done:r.state==='labDone',chosen:r.index===index,voided:r.state==='voided'}"
      :data-review-index="r.index" :data-state="r.state" :aria-pressed="r.index===index" :disabled="busy||!!action" @click="select(r.index,true,true)">
      <span class="review-test"><b>{{r.row.metric}}</b><small>{{r.row.date||t('reviewNoDate')}} · P{{r.row.page}}</small></span>
      <span class="review-reading"><strong>{{r.row.value}} {{r.row.unit}}</strong>
       <small class="review-state" :class="{pending:r.state==='labPending',confirmed:r.state==='labDone'}">
        <Clock3 v-if="r.state==='labPending'" aria-hidden="true"/><Check v-else-if="r.state==='labDone'" aria-hidden="true"/>{{t(r.state)}}</small>
      </span>
      <span class="review-reference" data-test="review-reference">
       <small data-test="review-range"><span>{{t('labRange')}}</span> · <b :class="{missing:fieldState(r.row.range)!=='recorded'}">{{fieldText(r.row.range)}}</b></small>
       <small data-test="review-flag"><span>{{t('labFlag')}}</span> · <b :class="{missing:fieldState(r.row.flag)!=='recorded'}">{{fieldText(r.row.flag)}}</b></small>
       <span class="review-report">{{t('labViewReport')}}<ChevronRight aria-hidden="true"/></span>
      </span>
      <span v-if="r.row.confidence!==undefined" class="ocr-tag" :class="{low:flagged(r.row)}" :data-unit-issue="unitCheck(r.row)">
       <small class="ocr-score">OCR {{Math.round(r.row.confidence*100)}}%</small>
       <small v-if="unitCheck(r.row)" class="review-issue unit"><AlertTriangle aria-hidden="true"/>{{t(unitCheck(r.row)==='mismatch'?'ocrUnitMismatch':'ocrUnit')}}</small>
       <small v-if="low(r.row)" class="review-issue confidence">{{t('ocrLow')}}</small>
      </span>
     </button>
    </div>
    <form v-if="draft" class="pdf-form" @submit.prevent="!decided&&decide(false)">
     <button v-if="ready&&draft.page===page" type="button" data-test="source-strip" class="source-strip" :disabled="busy" @click="showDraftSource">
      <span>{{t('d4Source',{page})}}</span>
      <canvas ref="strip" aria-hidden="true"/>
     </button>
     <div v-if="original&&modified.length"  class="review-changes" data-test="review-changes">
      <strong>{{t('d4Changes')}}</strong>
      <div v-for="k in modified" :key="k">{{t(auditFields[k])}} · {{original[k]||'—'}} → {{draft[k]||'—'}}</div>
     </div>
     <label>{{t('sampleDate')}}<DatePicker :key="locale" v-model="draft.date" :disabled="readonly" value-type="YYYY-MM-DD" :format="locale==='zh'?'YYYY年M月D日':'MM/DD/YYYY'" :clearable="false"/></label>
     <label v-for="(name,k) in fields" :key="k" :data-test="k+'-field'">
       <span class="field-label">{{t(name)}}<button v-if="(k==='range'||k==='flag')&&!readonly&&fieldState(draft[k])==='notRecorded'" type="button" class="link field-provide" :data-test="k+'-not-provided'" @click.prevent="markNotProvided(k as 'range'|'flag')">{{t('labRangeNotProvided')}}</button></span>
      <TInput v-model="draft[k]" :disabled="readonly" :maxlength="96" :placeholder="k==='range'||k==='flag'?t('labRangeNotRecorded'):''"/>
     </label>
     <span class="small">PDF · P{{draft.page}}</span>
     <p v-if="draft.confidence!==undefined" class="small ocr-note" :class="{low:flagged(draft)}" data-test="ocr-note">
      <template v-if="unitCheck(draft)">{{t(unitHint(draft))}}</template>
      <template v-else>{{t(low(draft)?'ocrLowHint':'ocrHint')}}</template>
      <template v-if="unitCheck(draft)&&low(draft)"> · {{t('ocrLow')}}</template>
      · {{t('ocrTag')}} {{Math.round(draft.confidence*100)}}%<template v-if="!draft.date"> · {{t('ocrNoDate')}}</template>
      <button v-if="unitCheck(draft)" type="button" class="link" data-test="ocr-unit-source" :disabled="busy||!!action" @click="showDraftSource">{{t('ocrUnitSource')}}</button>
     </p>
     <template v-if="!decided">
      <p class="small">{{t(duplicate?'labSame':'labCheck')}}</p>
      <div class="row wrap"><button type="button" v-if="index<report.candidates.length" :disabled="busy" class="outline" @click="decide(true)">{{t('labSkip')}}</button>
      <button v-if="draft.page===page" class="primary" data-test="confirm" :disabled="busy||!ready"><Check/>{{t('labConfirm')}}</button>
      <button v-else type="button" class="outline" @click="page=draft.page;switchPane('source')">{{t('sourceTab')}}</button></div>
     </template>
     <p v-else-if="report.candidates[index]" class="small">{{t('labOriginal')}} · {{report.candidates[index].metric}} · {{report.candidates[index].date}} · {{report.candidates[index].value}} {{report.candidates[index].unit}}</p>
    </form>
    <section v-if="current&&!current.skip&&draft" class="changes">
     <div v-if="!action" class="row wrap">
      <small role="status">{{notice?t('changed')+' · ':''}}v{{current.version}}</small>
      <button v-if="!current.voided" type="button" class="outline" data-test="report-reference" :disabled="busy" @click="compareCurrent">{{locale==='zh'?'说明与比对':'Explain and compare'}}</button>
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
.ocr-coverage{padding:10px 12px;margin-bottom:12px;border:1px solid var(--edge);border-radius:10px;background:var(--wait)}
.ocr-coverage summary{cursor:pointer;font-weight:600;color:var(--amber)}
.ocr-coverage p{margin:6px 0 8px}
.ocr-coverage .row{max-height:112px;overflow:auto;padding:2px;gap:8px}
.ocr-coverage button{background:var(--bg)}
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
.keyboard-box,.keyboard-cursor{position:absolute;pointer-events:none;z-index:2}
.keyboard-box{border:2px dashed #176b5d;background:#62cbb633}
.keyboard-cursor{width:14px;height:14px;border:2px solid #176b5d;border-radius:50%;background:#fff;transform:translate(-50%,-50%);scroll-margin:58px}
.anchor{position:absolute;outline:2px solid #176b5d;background:#62cbb636;border-radius:3px;pointer-events:none;animation:focus-box 210ms ease-out}
@keyframes focus-box{from{box-shadow:0 0 0 8px #62cbb65c}}
.pdf-review{overflow:auto;padding:18px}
progress{width:100%;height:6px;accent-color:var(--main);margin:12px 0}
.review-header{display:grid;gap:4px;padding-bottom:10px}
.review-header h2{font-size:18px}
.review-header progress{margin:4px 0}
.review-counts{display:flex;flex-wrap:wrap;gap:6px}
.review-tools{display:flex;gap:8px;flex-wrap:wrap;align-items:center;justify-content:space-between;margin-bottom:8px}
.review-tools select{min-width:0;max-width:100%;width:auto;flex:1 1 165px}
.source-strip{grid-column:1/-1;display:grid;justify-content:stretch;gap:5px;padding:8px;text-align:left;height:auto;min-width:0;white-space:normal;font-size:12px;color:var(--main);background:var(--sub)}
.source-strip canvas{width:100%;max-height:130px;object-fit:contain;background:white}
.review-changes{grid-column:1/-1;background:var(--sub);padding:10px;border-radius:10px;overflow-wrap:anywhere;font-size:13px}
.review-list{max-height:clamp(138px,35vh,252px);overflow:auto;display:grid;align-content:start;gap:5px;padding:2px}
.review-row{display:grid;grid-template-columns:minmax(0,1fr) minmax(0,max-content);align-items:start;text-align:left;width:100%;
 gap:5px 12px;padding:9px 10px;border:1px solid var(--edge);border-radius:10px;background:var(--card)}
.review-test,.review-reading{display:grid;gap:4px;min-width:0;overflow-wrap:anywhere}
.review-reading{justify-items:end;text-align:right;max-width:180px}
.review-state{display:inline-flex;align-items:center;justify-self:start;gap:4px;color:var(--muted);background:var(--sub);
 border-radius:6px;padding:2px 6px;font-size:12px;line-height:1.35}
.review-reading .review-state{justify-self:end}
.review-reference{grid-column:1/-1;display:flex;flex-wrap:wrap;align-items:center;gap:3px 12px;text-align:left;font-size:12px;color:var(--muted)}
.review-reference small{display:inline-flex;align-items:baseline;gap:4px}
.review-reference b{font-weight:600;color:var(--ink);overflow-wrap:anywhere}
.review-reference b.missing{font-weight:400;color:var(--muted)}
.review-report{margin-left:auto;display:inline-flex;align-items:center;gap:2px;color:var(--main);font-weight:600}
.review-reference svg{width:12px;height:12px}
.review-state svg,.review-issue svg{width:12px;height:12px;flex:none}
.review-state.pending{color:var(--ink);border:1px solid var(--edge)}
.review-state.confirmed{background:var(--tint);color:var(--main)}
.review-row.chosen{background:var(--tint);border-color:var(--main)}
.review-row:focus-visible{outline:2px solid var(--main);outline-offset:-3px}
.badge{font-size:12px;padding:4px 9px;background:var(--wait);color:var(--amber);border-radius:8px}
.ocr-tag{grid-column:1/-1;display:flex;align-items:center;flex-wrap:wrap;gap:4px 6px;text-align:left}
.ocr-score{color:var(--muted);font-size:12px}
.review-issue{display:inline-flex;align-items:center;gap:4px;padding:2px 6px;border-radius:6px;font-size:12px}
.review-issue.unit,.ocr-note.low{color:var(--amber);background:var(--wait)}
.review-issue.confidence{color:var(--muted);border:1px dashed var(--edge);background:var(--sub)}
.pdf-form .ocr-note{grid-column:1/-1;justify-content:start;padding:8px 10px;border-radius:8px;background:var(--sub)}
.pdf-form .ocr-note.low{background:var(--wait)}
.ocr-note .link{display:inline-flex;margin-inline-start:4px}
.pdf-form{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:10px 14px;margin-top:16px}
.pdf-form label{display:grid;gap:5px;min-width:0;font-size:13px;color:var(--muted)}
.field-label{display:flex;align-items:center;justify-content:space-between;gap:8px}
.field-provide{font-size:12px;padding:0;flex:none}
.pdf-form :deep(.t-date-picker){width:100%;min-width:0}
.pdf-form :deep(.t-input.t-is-disabled){background:var(--sub);border-color:var(--edge)}
.pdf-form :deep(.t-input.t-is-disabled input){color:var(--ink);-webkit-text-fill-color:var(--ink)}
.pdf-form .row,.pdf-form p{grid-column:1/-1;justify-content:end}
.pdf-form span.small{align-self:end}
.pdf-tabs{display:none}
@media(max-width:959px){
 .pdf-grid{display:block}
 .pdf-tabs{display:flex;position:sticky;top:0;z-index:4;margin-bottom:10px;border:1px solid var(--edge);background:var(--bg)}
 .anchor,.review-row{scroll-margin-top:52px}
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
