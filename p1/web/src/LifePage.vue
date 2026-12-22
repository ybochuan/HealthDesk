<script setup lang="ts">
import {computed,ref,shallowRef,onMounted,onBeforeUnmount} from 'vue'
import {useI18n} from 'vue-i18n'
import {invoke} from '@tauri-apps/api/core'
import {Plus,Settings2,FileUp} from 'lucide-vue-next'
import {localDate} from './model'
import {isLockedError,errorMessageKey,normalizeError} from './errors'
import {kinds,presets,units,parseCsv,valid,trend,split,type Action,type Book,type Template,type Kind,type Reading,type Change} from './lifestyle'
const props=defineProps<{token:string,member:string,target?:string}>()
const emit=defineEmits<{lock:[]}>()
const {t}=useI18n()
const now=()=>{const d=new Date();return localDate(d)+'T'+d.toTimeString().slice(0,5)}
const blank=():Reading=>({date:now().slice(0,10),time:now().slice(11),value:'',note:''})
const template=():Template=>({name:'',kind:'quantity',unit:'',enabled:true})
const book=shallowRef<Book>({templates:{},entries:{},events:[]})
const token=props.token
let alive=true
onBeforeUnmount(()=>{alive=false})
const busy=ref(false),ready=ref(false),error=ref(''),success=ref(false)
const metric=ref(''),action=ref<Action|''>(''),target=ref(''),reason=ref(''),operation=ref('')
const form=ref(template()),row=ref(blank()),preview=shallowRef<Reading[]>([])
const days=ref(7),end=ref(localDate(new Date())),day=ref(''),archive=ref(false),focus=ref('')
const current=computed(()=>book.value.templates[metric.value])
const unit=(a:Template)=>a.kind==='duration'?t('life_min'):a.unit
const title=(k:string)=>t('life_'+k)
const text=(r:Reading)=>r.value===null?title('unknown'):r.value+' '+unit(current.value)
const items=computed(()=>Object.entries(book.value.entries).filter(([,e])=>e.metric===metric.value).reverse().sort(([,a],[,b])=>(b.reading.date+b.reading.time).localeCompare(a.reading.date+a.reading.time)))
const active=computed(()=>items.value.filter(([,e])=>!e.voided).map(([,e])=>e.reading))
const visible=computed(()=>items.value.filter(([id,e])=>(!focus.value||focus.value===id)&&(archive.value||!e.voided)&&(!day.value||split(e.reading,current.value.kind).some(r=>r.date===day.value))))
const chart=computed(()=>trend(active.value,current.value.kind,/^\d{4}-\d{2}-\d{2}$/.test(end.value)&&end.value>='0001-01-01'?end.value:localDate(new Date()),days.value))
const peak=computed(()=>Math.max(...chart.value.map(d=>Number(d.value)))||1)
const configs=computed(()=>book.value.events.filter(e=>e.life.template&&(e.life.target||e.life.operation)===metric.value))
const batches=computed(()=>book.value.events.filter(e=>e.life.action==='import'&&e.life.target===metric.value).reverse())
const duplicate=computed(()=>{
 const key=(r:Reading)=>JSON.stringify([r.date,r.time,r.value,r.note])
 const seen=new Set(active.value.map(key))
 return preview.value.map(r=>{const found=seen.has(key(r));seen.add(key(r));return found})
})
const revision=(i:number,id:string)=>{
 const c=book.value.events[i].life
 return c.rows[c.action==='import'?Number(id.split('-')[1]):0]
}
function reset(){
 action.value='';error.value='';reason.value='';success.value=false
 preview.value=[];row.value=blank();form.value=template();target.value=''
}
function choose(id:string){
 reset();metric.value=id;day.value=focus.value='';archive.value=false
}
function begin(mode:Action,id=''){
 reset();action.value=mode;target.value=id;operation.value=crypto.randomUUID().replaceAll('-','')
 if(mode==='configure')form.value={...current.value}
 if(mode==='edit')row.value={...book.value.entries[id].reading}
}
function preset(kind:Kind,key=''){
 form.value={...template(),kind,name:key?title(key):'',unit:units[key]??(key==='smoking'?title('piece'):'')}
}
async function run(change?:Change){
 if(busy.value)return
 busy.value=true;error.value=''
 try{
  const b=await invoke<Book>(change?'save_lifestyle':'lifestyle',change?{token,change}:{token})
  if(!alive||token!==props.token)return
  book.value=b;ready.value=true
  const entry=!change&&props.target?b.entries[props.target]:undefined
  const keys=Object.keys(b.templates)
  choose(change?.action==='define'?change.operation:entry?.metric??(b.templates[metric.value]?metric.value:keys.find(k=>b.templates[k].enabled)??keys[0]??''))
  if(entry)focus.value=props.target!
  if(change){
   success.value=true
   archive.value=['void','undo'].includes(change.action)
   if(change.rows.length)end.value=change.rows.flatMap(r=>split(r,b.templates[metric.value].kind)).map(r=>r.date).sort().at(-1)!
  }
 }catch(e){
  if(!alive)return
  if(isLockedError(e)){emit('lock');return}
  error.value=normalizeError(e).code==='record.revisionConflict'?'life_conflict':errorMessageKey(e)
 }finally{busy.value=false}
}
onMounted(()=>run())
async function readFile(e:Event){
 const input=e.target as HTMLInputElement,file=input.files?.[0]
 input.value='';preview.value=[];error.value=''
 if(!file)return
 busy.value=true
 try{
  if(file.size>1048576)throw Error('input.invalid')
  const text=new TextDecoder('utf-8',{fatal:true}).decode(await file.arrayBuffer())
  if(alive&&token===props.token)preview.value=parseCsv(text,current.value.kind,now())
 }catch{if(alive)error.value='life_csvBad'}finally{busy.value=false}
}
function save(){
 const a=action.value
 if(!a||busy.value)return
 const rows=a==='import'?preview.value:a==='add'||a==='edit'?[{...row.value}]:[]
 if((a==='import'&&!rows.length)||rows.some(r=>!valid(r,current.value.kind,now()))){error.value='life_invalid';return}
 void run({action:a,operation:operation.value,target:target.value,expected:book.value.events.length,
  reason:reason.value.trim(),rows,template:a==='define'||a==='configure'?{...form.value,name:form.value.name.trim(),unit:form.value.unit.trim()}:null})
}
</script>
<template>
<section class="stack life" data-test="life-page">
 <div class="spread wrap">
  <strong>{{member}} · {{t('lifestyle')}}</strong>
  <button v-if="ready&&!action" class="primary" data-test="life-define" @click="begin('define')"><Plus :size="16"/>{{title('define')}}</button>
  <button v-if="action" class="outline" :disabled="busy" @click="reset">{{t('cancel')}}</button>
 </div>
 <div v-if="error" class="row wrap" role="alert">{{t(error)}} <button class="outline" :disabled="busy" @click="run()">{{t('reload')}}</button></div>
 <small v-if="success" role="status">{{t('success')}}</small>
 <form v-if="action" class="panel stack" autocomplete="off" @submit.prevent="save">
  <fieldset :disabled="busy" class="stack">
   <strong>{{title(action)}} <template v-if="current&&action!=='define'">· {{current.name}} {{unit(current)}}</template></strong>
   <template v-if="action==='define'||action==='configure'">
    <template v-if="action==='define'">
     <small>{{title('guide')}}</small>
     <div class="row wrap"><button v-for="k in kinds" :key="k" :class="form.kind===k?'primary':'outline'" type="button" :data-test="'kind-'+k" @click="preset(k)">{{title(k)}}</button></div>
     <div class="row wrap">
      <button v-for="k in presets[form.kind]" :key="k" type="button" class="outline" :data-test="'preset-'+k" @click="preset(form.kind,k)">{{title(k)}}</button>
      <button type="button" class="link" @click="preset(form.kind)">{{title('choose')}}</button>
     </div>
    </template>
    <div class="fields">
     <label class="field">{{title('name')}}<input v-model="form.name" maxlength="48" required data-test="life-name"/></label>
     <label v-if="form.kind==='quantity'" class="field">{{title('unit')}}<input v-model="form.unit" :disabled="action==='configure'" maxlength="16" required data-test="life-unit"/></label>
    </div>
    <label v-if="action==='configure'" class="row"><input v-model="form.enabled" data-test="life-enabled" type="checkbox"/>{{title('enabled')}}</label>
   </template>
   <template v-else-if="action==='add'||action==='edit'">
    <div class="fields">
     <label class="field">{{t('date')}}<input v-model="row.date" required type="date" :max="now().slice(0,10)" data-test="life-date"/></label>
     <label class="field">{{current.kind==='duration'?title('start'):t('time')}}<input v-model="row.time" required type="time" data-test="life-time"/></label>
     <label class="field">{{title('value')}} {{unit(current)}}<input v-if="row.value!==null" v-model="row.value" data-test="life-value" :inputmode="current.kind==='duration'?'numeric':current.kind==='quantity'?'decimal':'text'" maxlength="100" required/></label>
    </div>
    <label class="row"><input type="checkbox" data-test="life-unknown" :checked="row.value===null" @change="row.value=row.value===null?'':null"/>{{title('unknown')}}</label>
    <small v-if="current.kind==='quantity'||current.kind==='duration'">{{title(current.kind+'Hint')}}</small>
    <label class="field">{{t('note')}}<input v-model="row.note" data-test="life-note" maxlength="500"/></label>
   </template>
   <template v-else-if="action==='import'">
    <label class="field">{{title('csvHelp')}}<input type="file" accept=".csv" data-test="life-file" @change="readFile"/></label>
    <template v-if="preview.length"><b>{{title('preview')}} ({{preview.length}})</b>
     <div class="preview"><p v-for="(r,i) in preview" :key="i">{{i+1}} · {{r.date}} {{r.time}} · {{text(r)}} {{r.note}} <strong v-if="duplicate[i]">{{title('duplicate')}}</strong></p></div>
    </template>
   </template>
   <p v-else-if="action==='undo'">{{title('undoHint')}} · {{target.slice(0,8)}}</p>
   <p v-else>{{book.entries[target].reading.date}} {{book.entries[target].reading.time}} · {{text(book.entries[target].reading)}} {{book.entries[target].reading.note}}</p>
   <label v-if="!['define','add','import'].includes(action)" class="field">{{t('reason')}}<input v-model="reason" data-test="life-reason" required maxlength="200"/></label>
   <div><button class="primary" :disabled="busy||action==='import'&&!preview.length" data-test="life-save">{{title('confirm')}}</button></div>
  </fieldset>
 </form>
 <template v-else-if="ready">
  <div v-if="!current" class="panel stack"><p>{{title('intro')}}</p>
   <div class="fields"><article v-for="k in kinds" :key="k"><strong>{{title(k)}}</strong><p>{{presets[k].map(title).join(' · ')}}</p><button class="outline" @click="begin('define');preset(k)">{{title('define')}}</button></article></div>
  </div>
  <template v-else>
   <div class="row wrap"><button v-for="(m,id) in book.templates" :key="id" :class="metric===id?'primary':'outline'" :aria-pressed="metric===id" @click="choose(id)">{{m.name}} {{m.enabled?'':'· '+title('off')}}</button></div>
   <div class="panel stack">
    <div class="spread wrap"><strong>{{current.name}} · {{title(current.kind)}} {{unit(current)}}</strong>
     <div class="row wrap">
      <button class="outline" data-test="life-config" @click="begin('configure',metric)"><Settings2 :size="16"/>{{title('configure')}}</button>
      <template v-if="current.enabled">
       <button class="outline" data-test="life-import" @click="begin('import',metric)"><FileUp :size="16"/>CSV</button>
       <button class="primary" data-test="life-add" @click="begin('add',metric)"><Plus :size="16"/>{{title('add')}}</button>
      </template>
     </div>
    </div>
    <div class="spread wrap">
     <b>{{title('trend')}} · {{['state','event'].includes(current.kind)?title('count'):title('sum')}}</b>
     <div class="row wrap"><button v-for="n in [7,30,90]" :key="n" :class="days===n?'primary':'outline'" @click="days=n">{{n}} {{t('days')}}</button>
     <input type="date" :aria-label="title('from')" v-model="end" min="0001-01-01" :max="now().slice(0,10)" @change="day=focus=''"/></div>
    </div>
    <div class="series" :key="metric+days+end"><button v-for="d in [...chart].reverse()" :key="d.date" class="point" :aria-pressed="day===d.date" @click="day=d.date;focus=''" :title="d.date+' '+d.values.join(' · ')">
     <span>{{d.value??(d.unknown?'?':'—')}}{{d.unknown&&d.value!==null?' +?':''}}</span>
     <i><em v-if="d.value!==null" :style="{height:100*Number(d.value)/peak+'%'}"/></i>
     <small>{{d.date.slice(5)}}</small>
    </button></div>
    <small>— {{title('missing')}} · ? {{title('unknown')}} · {{current.kind==='duration'?title('durationHint'):unit(current)}}</small>
   </div>
   <div class="spread wrap"><strong>{{day||t('more')}} · {{visible.length}}</strong>
    <div class="row wrap"><button v-if="day||focus" class="outline" @click="day=focus=''">{{title('all')}}</button><label class="row"><input type="checkbox" v-model="archive" data-test="life-archive"/>{{title('archive')}}</label></div>
   </div>
   <p v-if="!visible.length">{{t('empty')}}</p>
   <article v-for="[id,e] in visible" :key="id" class="panel stack" data-test="life-entry">
    <div class="spread wrap">
     <strong>{{e.reading.date}} {{e.reading.time}} · {{text(e.reading)}} {{e.voided?t('voided'):''}}</strong>
     <div class="row wrap">
      <button v-if="current.enabled&&!e.voided" class="outline" data-test="life-edit" @click="begin('edit',id)">{{title('edit')}}</button>
      <button class="link" data-test="life-toggle" @click="begin(e.voided?'restore':'void',id)">{{title(e.voided?'restore':'void')}}</button>
     </div>
    </div>
    <span v-if="e.reading.note">{{e.reading.note}}</span>
    <details><summary>{{e.batch?'CSV · '+e.batch.slice(0,8):t('manual')}} · {{t('revisionLog')}} ({{e.revisions.length}})</summary>
     <p v-for="i in e.revisions" :key="i">{{book.events[i].at}} · {{title(book.events[i].life.action)}} {{book.events[i].life.reason}}
      <span v-if="revision(i,id)">{{revision(i,id).date}} {{revision(i,id).time}} · {{text(revision(i,id))}} {{revision(i,id).note}}</span>
     </p>
    </details>
   </article>
   <details v-if="batches.length" class="panel"><summary data-test="life-batches">{{title('batch')}} ({{batches.length}})</summary>
    <p v-for="b in batches" :key="b.life.operation">{{b.at}} · {{b.life.operation.slice(0,8)}} · CSV × {{b.life.rows.length}}
     <button v-if="!book.events.some(e=>e.life.action==='undo'&&e.life.target===b.life.operation)" class="outline" data-test="life-undo" @click="begin('undo',b.life.operation)">{{title('undo')}}</button>
    </p>
   </details>
   <details class="panel"><summary>{{title('history')}}</summary><p v-for="e in configs" :key="e.life.operation">{{e.at}} · {{e.life.template?.name}} {{e.life.template?.enabled?title('define'):title('off')}} {{e.life.reason}}</p></details>
  </template>
 </template>
</section>
</template>
<style scoped>
.life{overflow-wrap:anywhere;min-width:0}
fieldset{margin:0;padding:0;border:none;min-width:0}
.fields{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(190px,100%),1fr));gap:16px}
.fields article{background:var(--sub);padding:16px;border-radius:10px}
.field,input,.panel{min-width:0;max-width:100%}
input[type=checkbox]{width:17px;height:17px}
button{white-space:normal;height:auto;min-height:36px;max-width:100%}
.preview{max-height:300px;overflow:auto}
summary{cursor:pointer;padding:6px 0}
.series{display:flex;overflow-x:auto;gap:6px;padding:4px;direction:rtl}
.point{direction:ltr;flex:1 0 56px;display:grid;justify-items:center;align-items:end;gap:6px;background:var(--sub);border-radius:10px;padding:8px 2px;color:inherit}
.point[aria-pressed=true]{outline:2px solid var(--blue)}
.point i{display:flex;align-items:flex-end;width:14px;height:70px;background:var(--rule);border-radius:9px}
.point em{width:100%;background:linear-gradient(#1766da,#155dfc);border-radius:9px}
</style>
