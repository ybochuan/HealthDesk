<script setup lang="ts">
import {computed,ref,watch} from 'vue'
import {useI18n} from 'vue-i18n'
import {units,type Entry,type GroupAction,type DailyGroup} from './model'
import type {dailyGroups} from './dailyGroups'
import {utcLabel} from './dailyTime'
const props=defineProps<{book:ReturnType<typeof dailyGroups>,busy:boolean,error:string}>()
const emit=defineEmits<{save:[group:DailyGroup],reset:[]}>()
const {t,locale}=useI18n()
const expanded=ref(false)
const mode=ref<'undo'|'merge'|'split'>('undo')
const batch=ref(''),primary=ref(''),secondary=ref(''),reason=ref('')
const members=computed(()=>props.book.batches.get(batch.value)??[])
const available=computed(()=>props.book.duplicates.find(list=>list.some(r=>r.id===primary.value))??[])
const second=computed(()=>mode.value==='merge'?secondary.value:props.book.pairs.get(primary.value)??'')
const preview=computed(()=>mode.value==='undo'?members.value:[primary.value,second.value].map(id=>props.book.rows.get(id)).filter((e):e is Entry=>!!e))
const conflicts=computed(()=>mode.value==='undo'?members.value.filter(props.book.blocked):[])
const ready=computed(()=>mode.value==='undo'?!!members.value.length&&!conflicts.value.length:preview.value.length===2&&primary.value!==second.value)
function clear(){batch.value='';primary.value='';secondary.value='';reason.value=''}
watch(()=>props.book,clear)
watch(mode,()=>{clear();emit('reset')})
watch(primary,()=>{secondary.value=''})
watch([primary,secondary,batch],()=>{reason.value=''})
function label(r:Entry){
 return [r.date,r.time,utcLabel(r.offset),r.zone,t(r.kind),r.context?t(r.context):'',r.values.join(' / '),units[r.kind],r.note,r.source||t('d3Manual'),'#'+r.id.slice(-8)].filter(Boolean).join(' · ')
}
function save(){
 if(props.busy||!ready.value||!reason.value.trim())return
 const action:GroupAction=mode.value==='undo'?{kind:'undo',batch:batch.value}:
  {kind:mode.value,primary:primary.value,secondary:second.value,version:props.book.version(primary.value),expected:props.book.version(second.value)}
 emit('save',{action,reason:reason.value.trim(),operation:crypto.randomUUID().replaceAll('-','')})
}
const names={undo:'d3Undo',merge:'d3Merge',split:'d3Split'}
</script>
<template>
<details class="review" data-test="d3-review" @toggle="expanded=($event.target as HTMLDetailsElement).open">
 <summary>{{t('d3Review')}} · {{book.batches.size}} / {{book.duplicates.length}} / {{book.pairs.size}}</summary>
 <fieldset v-if="expanded" class="stack" :disabled="busy">
  <div class="row wrap"><button v-for="(name,k) in names" :key="k" :data-test="'d3-'+k" :aria-pressed="mode===k" :class="mode===k?'primary':'outline'" @click="mode=k">{{t(name)}}</button></div>
  <template v-if="mode==='undo'">
   <small>{{t('d3UndoHint')}}</small>
   <select data-test="d3-batch" v-model="batch" :aria-label="t('d3Undo')"><option value="">{{t('d3ChooseBatch')}}</option>
    <option v-for="[id,list] in book.batches" :key="id" :value="id">#{{id.slice(0,8)}} · {{list.length}} · {{list[0].source}}</option>
   </select>
  </template>
  <template v-else>
   <small>{{t(mode==='merge'?'d3MergeHint':'d3SplitHint')}}</small>
   <label class="field">{{t('d3Primary')}}<select data-test="d3-primary" v-model="primary"><option value="">—</option>
    <option v-for="r in mode==='merge'?book.duplicates.flat():[...book.pairs.keys()].map(id=>book.rows.get(id)!)" :key="r.id" :value="r.id">{{label(r)}}</option>
   </select></label>
   <label v-if="mode==='merge'&&primary" class="field">{{t('d3Secondary')}}<select data-test="d3-secondary" v-model="secondary"><option value="">—</option>
    <option v-for="r in available.filter(r=>r.id!==primary)" :key="r.id" :value="r.id">{{label(r)}}</option>
   </select></label>
  </template>
  <small v-if="preview.length">{{t('d3Preview',{n:preview.length})}}</small>
  <strong v-if="conflicts.length" role="status" data-test="d3-conflict">{{t('d3Conflict',{n:conflicts.length})}}</strong>
  <div v-if="preview.length" class="rows" tabindex="0">
   <p v-for="r in preview" :key="r.id"><b>v{{book.version(r.id)}} · {{book.linked.has(r.id)?t('d3Linked'):book.latest.has(r.id)?t(book.latest.get(r.id)!.action):t('activeRecords')}}</b> · {{label(r)}}</p>
  </div>
  <template v-if="ready">
   <label class="field">{{t('d3Reason')}}<input data-test="d3-reason" v-model="reason" maxlength="200" autocomplete="off"></label>
   <button class="primary" data-test="d3-save" :disabled="!reason.trim()" @click="save">{{t(names[mode])}} · {{preview.length}}</button>
  </template>
  <p v-if="error" role="alert">{{t(error)}}</p>
  <details v-if="book.history.length"><summary>{{t('revisionLog')}} · {{book.history.length}}</summary>
   <p v-for="c in book.history" :key="c.group!.operation">{{new Date(c.at).toLocaleString(locale)}} · {{t(names[c.group!.action.kind])}} · {{c.group!.action.kind==='undo'?c.group!.action.batch.slice(0,8):c.group!.action.primary.slice(-8)+' / '+c.group!.action.secondary.slice(-8)}} · {{c.edit.reason}}</p>
  </details>
 </fieldset>
</details>
</template>
<style scoped>
.review{margin:12px 0;padding:12px;background:var(--sub);border-radius:10px;min-width:0;overflow-wrap:anywhere}
summary{cursor:pointer;padding:6px 0;font-weight:600}
fieldset{border:0;padding:8px 0 0;margin:0;min-width:0;grid-template-columns:minmax(0,1fr)}
select,input{width:100%;min-width:0;max-width:100%}
.rows{max-height:28vh;overflow:auto}
p{padding:8px 0;border-bottom:1px solid var(--rule)}
</style>
