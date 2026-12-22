<script setup lang="ts">
import {computed,ref,shallowRef,onMounted,onBeforeUnmount,watch} from 'vue'
import {useI18n} from 'vue-i18n'
import {invoke} from '@tauri-apps/api/core'
import {Plus,Copy,Utensils,GlassWater} from 'lucide-vue-next'
import {localDate} from './model'
import {isLockedError,errorMessageKey} from './errors'
import {kinds,blankFood,timing,project,copyRow,useTemplate,parseTags,validRow,statistics,similar,
 type Row,type Book,type Item,type Change,type Action,type Origin,type Kind} from './meals'
const props=defineProps<{member:string,token:string,target?:string}>()
const emit=defineEmits<{lock:[],inspect:[key:string]}>()
const {t}=useI18n()
const label=(k:string)=>t('meal_'+k)
const now=()=>{const d=new Date();return localDate(d)+'T'+d.toTimeString().slice(0,5)}
const uid=()=>crypto.randomUUID().replaceAll('-','')
const blank=(template=false):Row=>({name:template?'':null,meal:template?null:timing(now()),kind:'breakfast',foods:[blankFood()],tags:[],source:'',note:''})
const book=shallowRef<Book>({events:[],symptoms:{},doses:{},oral:[]})
const items=computed(()=>project(book.value.events))
const templates=ref(false),archive=ref(false),focus=ref(props.target||''),day=ref(''),filter=ref<Kind|''>('')
const end=ref(now().slice(0,10)),span=ref(7)
const stats=computed(()=>statistics(items.value,/^[0-9]{4}-[0-9]{2}-[0-9]{2}$/.test(end.value)?end.value:now().slice(0,10),span.value))
const peak=computed(()=>Math.max(1,...stats.value.days.map(d=>d.times.length)))
const visible=computed(()=>items.value.filter(e=>focus.value?e.id===focus.value:
 (archive.value||!e.voided)&&templates.value===!e.row.meal&&(!filter.value||e.row.kind===filter.value)&&(!day.value||e.row.meal?.day===day.value)))
const labels=computed(()=>{
 const links=new Map<string,string>()
 for(const [id,name] of Object.entries(book.value.symptoms))links.set('symptom:'+id,name)
 for(const [id,name] of Object.entries(book.value.doses))links.set('dose:'+id,name)
 for(const r of book.value.oral)links.set('oral:'+r.id,r.date+' '+r.time+' · '+t('oral_'+r.kind))
 return links
})
const choices=computed(()=>['symptom','dose','oral'].map(group=>({group,options:[...labels.value].filter(([k])=>k.startsWith(group+':')).sort((a,b)=>b[1].localeCompare(a[1]))})))
const linksOf=(r:Row)=>r.meal?.links.filter(key=>labels.value.has(key))??[]
function origin(o:Origin){
 const template=items.value.find(e=>e.id===o.id)
 const v=template?.history.slice(0,o.revision).reverse().find(h=>h.food.row)
 return (v?.food.row?.name??'')+' · '+label('version')+' '+o.revision
}
const busy=ref(false),ready=ref(false),error=ref(''),saved=ref(false)
const action=ref<Action|''>(''),id=ref(''),operation=ref(''),reason=ref(''),tags=ref('')
const form=ref<Row>(blank()),adjust=ref(false),allowDuplicate=ref(false)
const matching=computed(()=>items.value.find(e=>e.id===id.value))
const editing=computed(()=>action.value==='create'||action.value==='edit')
const duplicate=computed(()=>editing.value&&similar(items.value.filter(e=>e.id!==id.value),form.value))
watch(form,()=>{allowDuplicate.value=false},{deep:true})
function reset(){
 form.value=blank();action.value='';adjust.value=allowDuplicate.value=saved.value=false
 reason.value=error.value=id.value=tags.value=operation.value=''
}
function browse(isTemplate:boolean){
 templates.value=isTemplate;day.value=focus.value=filter.value='';archive.value=false
}
function start(a:Action,item?:Item,asTemplate=false){
 reset();action.value=a;operation.value=uid()
 id.value=a==='create'?uid():item!.id
 if(item&&a!=='create')form.value=copyRow(item.row)
 else if(item&&asTemplate)form.value={...copyRow(item.row),name:'',meal:null}
 else if(item)form.value=useTemplate(item,now())
 else form.value=blank(templates.value)
 const m=form.value.meal
 if(m){
  adjust.value=m.day!==m.start.slice(0,10)
  m.links=linksOf(form.value)
 }
 tags.value=form.value.tags.join(', ')
}
function changeDate(){
 const m=form.value.meal
 if(m&&!adjust.value)m.day=m.start.slice(0,10)
}
const token=props.token
let alive=true
onBeforeUnmount(()=>{alive=false})
async function run(change?:Change){
 if(busy.value)return
 busy.value=true;error.value=''
 try{
  const next=await invoke<Book>('meal_records',{token,change:change??null})
  if(!alive||token!==props.token)return
  book.value=next;ready.value=true
  if(change){
   browse(!form.value.meal)
   if(form.value.meal)end.value=form.value.meal.day
   archive.value=change.action==='void'
   reset();saved.value=true
  }
 }catch(e){
  if(!alive)return
  if(isLockedError(e))emit('lock')
  else error.value=errorMessageKey(e)
 }finally{busy.value=false}
}
onMounted(()=>run())
function save(){
 if(!action.value||busy.value||duplicate.value&&!allowDuplicate.value)return
 const r=copyRow(form.value)
 r.tags=parseTags(tags.value)
 if(r.meal){
  if(!adjust.value)r.meal.day=r.meal.start.slice(0,10)
  if(!r.meal.end)r.meal.end=null
 }
 for(const f of r.foods){
  f.name=f.name.trim();f.unit=f.unit.trim()
  if(f.amount==='')f.amount=null
 }
 if(editing.value&&!validRow(r,now())){error.value='meal_invalid';return}
 void run({action:action.value,operation:operation.value,id:id.value,expected:matching.value?.history.length??0,reason:reason.value.trim(),row:editing.value?r:null})
}
</script>
<template>
<section class="stack meals" data-test="meal-page">
 <div class="spread wrap">
  <strong>{{member}} · {{t('meals')}}</strong>
  <button v-if="action" class="outline" :disabled="busy" @click="reset">{{t('cancel')}}</button>
  <button v-else-if="ready" class="primary" data-test="meal-add" @click="start('create')"><Plus :size="16"/>{{label(templates?'addTemplate':'create')}}</button>
 </div>
 <div v-if="error" role="alert">{{t(error)}} <button v-if="!action" class="link" @click="run()">{{t('reload')}}</button></div>
 <small v-if="saved" role="status">{{t('success')}}</small>
 <form v-if="action" class="panel stack" autocomplete="off" @submit.prevent="save">
  <fieldset :disabled="busy" class="stack">
   <strong>{{label(action==='create'&&!form.meal?'addTemplate':action)}}</strong>
   <template v-if="editing">
    <div class="grid">
     <label v-if="!form.meal" class="field">{{label('templateName')}}<input v-model="form.name" data-test="meal-template-name" maxlength="60" required/></label>
     <label class="field">{{label('type')}}<select v-model="form.kind" data-test="meal-kind"><option v-for="k in kinds" :key="k" :value="k">{{label(k)}}</option></select></label>
     <template v-if="form.meal">
      <label class="field">{{label('start')}}<input type="datetime-local" required :max="now()" v-model="form.meal.start" data-test="meal-start" @input="changeDate"/></label>
      <label class="field">{{label('end')}}<input type="datetime-local" :min="form.meal.start" :max="now()" v-model="form.meal.end" data-test="meal-end"/></label>
     </template>
    </div>
    <template v-if="form.meal">
     <div class="row wrap">
      <label class="row"><input type="checkbox" v-model="adjust" data-test="meal-adjust" @change="changeDate"/>{{label('adjust')}}</label>
      <input v-if="adjust" v-model="form.meal.day" type="date" :aria-label="label('day')" :max="now().slice(0,10)" required data-test="meal-day"/>
      <small>{{label('rule')}}</small>
     </div>
     <small v-if="form.meal.origin">{{label('sourceTemplate')}} · {{origin(form.meal.origin)}}</small>
    </template>
    <small v-else>{{label('pin')}}</small>
    <div v-for="(f,i) in form.foods" :key="i" class="grid food" data-test="meal-food">
     <label class="field">{{label('type')}} {{i+1}}<select v-model="f.drink"><option :value="false">{{label('food')}}</option><option :value="true">{{label('drink')}}</option></select></label>
     <label class="field">{{label('name')}}<input required maxlength="100" v-model="f.name" data-test="meal-name"/></label>
     <label class="field">{{label('amount')}}<input inputmode="decimal" maxlength="19" v-model="f.amount" data-test="meal-amount"/></label>
     <label class="field">{{label('unit')}}<input list="meal-units" maxlength="20" :required="!!f.amount" v-model="f.unit" data-test="meal-unit"/></label>
     <button type="button" class="link" :disabled="form.foods.length===1" @click="form.foods.splice(i,1)">{{label('remove')}}</button>
    </div>
    <datalist id="meal-units"><option v-for="u in ['g','kg','mL','L','oz']" :key="u">{{u}}</option></datalist>
    <div class="row wrap">
     <button type="button" class="outline" :disabled="form.foods.length>=40" data-test="meal-add-food" @click="form.foods.push(blankFood())"><Utensils :size="16"/>{{label('addFood')}}</button>
     <button type="button" class="outline" :disabled="form.foods.length>=40" data-test="meal-add-drink" @click="form.foods.push(blankFood(true))"><GlassWater :size="16"/>{{label('addDrink')}}</button>
     <small>{{label('portion')}}</small>
    </div>
    <div class="grid">
     <label class="field">{{label('tags')}}<input v-model="tags" data-test="meal-tags" maxlength="680"/></label>
     <label class="field">{{label('source')}}<input v-model="form.source" maxlength="100" data-test="meal-source"/></label>
    </div>
    <label class="field">{{t('note')}}<input v-model="form.note" maxlength="1000" data-test="meal-note"/></label>
    <details v-if="form.meal">
     <summary data-test="meal-links">{{label('links')}} · {{form.meal.links.length}}</summary>
     <p>{{label('context')}} {{label('limit')}}</p>
     <div class="grid">
      <div v-for="group in choices" :key="group.group" class="options">
       <strong>{{label(group.group)}}</strong>
       <p v-if="!group.options.length">{{t('empty')}}</p>
       <label v-for="[key,name] in group.options" :key="key" class="row"><input type="checkbox" :value="key" v-model="form.meal.links" :data-test="'meal-link-'+group.group" :disabled="form.meal.links.length>=30&&!form.meal.links.includes(key)"/>{{name}}</label>
      </div>
     </div>
    </details>
    <div v-if="duplicate"><p>{{label('duplicate')}}</p><label class="row"><input type="checkbox" v-model="allowDuplicate" data-test="meal-duplicate"/>{{label('confirmDup')}}</label></div>
   </template>
   <p v-else>{{form.name||form.meal?.start}} · {{label(form.kind)}}</p>
   <label v-if="action!=='create'" class="field">{{t('reason')}}<input v-model="reason" required maxlength="200" data-test="meal-reason"/></label>
   <div><button class="primary" data-test="meal-save" :disabled="duplicate&&!allowDuplicate">{{t(action==='create'?'save':'commitChange')}}</button></div>
  </fieldset>
 </form>
 <template v-else-if="ready">
  <div class="row wrap">
   <button v-for="v in [false,true]" :key="Number(v)" :class="v===templates?'primary':'outline'" :data-test="v?'meal-templates':'meal-records'" @click="browse(v)">{{label(v?'template':'records')}}</button>
  </div>
  <small v-if="templates">{{label('pin')}}</small>
  <div v-else-if="!focus" class="panel stack">
   <div class="spread wrap">
    <strong>{{label('stats')}}</strong>
    <div class="row wrap"><button v-for="n in [7,30,90]" :key="n" :class="span===n?'primary':'outline'" @click="span=n;day=''">{{n}} {{t('days')}}</button>
     <input type="date" v-model="end" :aria-label="label('through')" :max="now().slice(0,10)" @change="day=''"/>
    </div>
   </div>
   <div class="grid numbers">
    <div>{{label('records')}}<b data-test="meal-count">{{stats.count}}</b></div>
    <div>{{label('logged')}}<b>{{stats.logged}} / {{span}}</b></div>
    <div>{{label('drinks')}}<b>{{stats.drinks}}</b></div>
   </div>
   <strong>{{label('daily')}}</strong>
   <div class="points" :key="span+end">
    <button v-for="d in [...stats.days].reverse()" :key="d.date" :aria-pressed="day===d.date" :title="d.date+' '+d.times.join(' · ')" @click="day=d.date;filter=''">
     {{d.times.length||'—'}}<i><em v-if="d.times.length" :style="{height:100*d.times.length/peak+'%'}"/></i><small>{{d.date.slice(5)}}</small>
    </button>
   </div>
   <small>{{label('empty')}}</small>
   <details><summary>{{label('range')}}</summary>
    <div class="grid"><div v-for="b in stats.byKind" :key="b.kind">{{label(b.kind)}} · {{b.count}}<p>{{b.first??'—'}} {{b.last&&b.first!==b.last?'– '+b.last:''}}</p></div></div>
   </details>
  </div>
  <div class="spread wrap">
   <strong>{{day||label(templates?'template':'records')}} · {{visible.length}}</strong>
   <div class="row wrap">
    <button v-if="focus||day||filter" class="link" data-test="meal-clear" @click="browse(templates)">{{label('show')}}</button>
    <template v-if="!focus">
     <select v-model="filter" :aria-label="label('type')"><option value="">{{t('all')}}</option><option v-for="k in kinds" :key="k" :value="k">{{label(k)}}</option></select>
     <label class="row"><input v-model="archive" data-test="meal-archive" type="checkbox"/>{{label('archive')}}</label>
    </template>
   </div>
  </div>
  <p v-if="!visible.length">{{t('empty')}}</p>
  <article v-for="e in visible" :key="e.id" class="panel stack" data-test="meal-row">
   <div class="spread wrap">
    <strong>{{e.row.name||e.row.meal?.start.replace('T',' ')}} · {{label(e.row.kind)}} {{e.voided?t('voided'):''}}</strong>
    <div class="row wrap">
     <template v-if="!e.voided">
      <button v-if="e.row.name" class="primary" data-test="meal-use" @click="start('create',e)">{{label('use')}}</button>
      <button v-else class="outline" data-test="meal-copy" @click="start('create',e,true)"><Copy :size="16"/>{{label('saveAs')}}</button>
      <button class="outline" data-test="meal-edit" @click="start('edit',e)">{{label('edit')}}</button>
     </template>
     <button class="link" data-test="meal-toggle" @click="start(e.voided?'restore':'void',e)">{{label(e.voided?'restore':'void')}}</button>
    </div>
   </div>
   <small v-if="e.row.meal&&e.row.meal.day!==e.row.meal.start.slice(0,10)">{{label('day')}} · {{e.row.meal.day}}</small>
   <details :open="focus===e.id">
    <summary data-test="meal-details">{{label('detail')}} · {{e.row.foods.length}} {{label('items')}}</summary>
    <div class="stack">
     <p v-if="e.row.meal">{{e.row.meal.start.replace('T',' ')}} {{e.row.meal.end?' → '+e.row.meal.end.replace('T',' '):''}}</p>
     <p v-for="(f,i) in e.row.foods" :key="i">{{label(f.drink?'drink':'food')}} · {{f.name}} · {{f.amount??label('missing')}} {{f.unit}}</p>
     <p>{{e.row.tags.join(' · ')}} {{e.row.source}} {{e.row.note}}</p>
     <small v-if="e.row.meal?.origin">{{label('sourceTemplate')}} · {{origin(e.row.meal.origin)}} · {{label('snapshot')}}</small>
     <div class="row wrap" v-if="!e.voided">
      <button v-for="key in linksOf(e.row)" :key="key" class="outline" data-test="meal-inspect" @click="emit('inspect',key)">{{label(key.split(':')[0])}} · {{labels.get(key)}}</button>
     </div>
    </div>
   </details>
   <details><summary data-test="meal-history">{{t('revisionLog')}} · {{e.history.length}}</summary>
    <div v-for="{food:c,at} in e.history" :key="c.operation" class="version">
     <strong>{{at}} · {{label(c.action)}} {{c.reason}}</strong>
     <template v-if="c.row">
      <p>{{c.row.name||c.row.meal?.start}} {{c.row.meal?.end}} · {{label(c.row.kind)}} {{c.row.meal?.day}}</p>
      <p v-for="(f,i) in c.row.foods" :key="i">{{label(f.drink?'drink':'food')}} · {{f.name}} {{f.amount??label('missing')}} {{f.unit}}</p>
      <p>{{c.row.tags.join(' · ')}} {{c.row.source}} {{c.row.note}}</p>
      <p v-for="k in linksOf(c.row)" :key="k">{{label(k.split(':')[0])}} · {{labels.get(k)}}</p>
     </template>
    </div>
   </details>
  </article>
 </template>
</section>
</template>
<style scoped>
.meals{min-width:0;overflow-wrap:anywhere}
fieldset{margin:0;padding:0;border:none;min-width:0}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(168px,100%),1fr));gap:16px}
.food{grid-template-columns:repeat(auto-fit,minmax(min(135px,100%),1fr));align-items:end}
.grid>div,.food,.version{background:var(--sub);padding:12px;border-radius:10px}
.options{max-height:220px;overflow:auto}
.options label{padding:6px 0}
.numbers b{display:block;margin-top:6px;font-size:22px}
.field,.field>*,.grid,.panel,.points,input,select{min-width:0;max-width:100%}
input[type=checkbox]{width:17px;height:17px;flex-shrink:0}
button{white-space:normal;height:auto;min-height:36px;max-width:100%}
summary{cursor:pointer;padding:6px 0}
.points{display:flex;gap:6px;padding:4px;overflow:auto;direction:rtl}
.points button{direction:ltr;flex:1 0 52px;display:grid;justify-items:center;gap:4px;color:inherit;background:var(--sub);border-radius:10px;padding:6px}
.points button[aria-pressed=true]{outline:2px solid var(--blue)}
.points i{height:52px;display:flex;align-items:end;background:var(--rule);border-radius:9px;width:12px}
.points em{width:100%;background:linear-gradient(#1766da,#155dfc);border-radius:9px}
.version{margin-top:8px}
p{margin:0}
</style>
