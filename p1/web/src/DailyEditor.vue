<script setup lang="ts">
import {ref,computed,onBeforeUnmount,watch} from 'vue'
import {useI18n} from 'vue-i18n'
import DatePicker from 'tdesign-vue-next/es/date-picker'
import TInput from 'tdesign-vue-next/es/input'
import {units,contexts,validNumber,type Entry,type DailyChange} from './model'
import {errorMessageKey} from './errors.ts'
import {clock,zoneList,utcLabel} from './dailyTime'
const props=defineProps<{linked:boolean,entry:Entry,original:Entry,history:DailyChange[],busy:boolean}>()
const emit=defineEmits<{save:[edit:DailyChange['edit']],editing:[id:string,active:boolean]}>()
const {t,locale}=useI18n()
type Action=DailyChange['edit']['action']
const action=ref<Action>(),reason=ref(''),error=ref('')
const copy=()=>({...props.entry,values:[...props.entry.values]})
const draft=ref(copy())
const options=computed(()=>{
 try{return clock(draft.value.zone)(draft.value.date,draft.value.time)}catch{return []}
})
watch(()=>[draft.value.date,draft.value.time,draft.value.zone],()=>{
 if(action.value!=='correct')return
 const r=draft.value,e=props.entry
 r.offset=r.date===e.date&&r.time===e.time&&r.zone===e.zone?e.offset:options.value.length===1?options.value[0]:NaN
})
const removed=computed(()=>props.history.at(-1)?.edit.action==='voidResult')
onBeforeUnmount(()=>emit('editing',props.entry.id,false))
function begin(next?:Action){
 draft.value=copy();reason.value='';error.value='';action.value=next;emit('editing',props.entry.id,!!next)
}
function describe(e:Entry){
 return [e.date,e.time,e.zone,utcLabel(e.offset),e.context?t(e.context):'',e.values.join(' / ')+' '+units[e.kind],e.note].filter(Boolean).join(' · ')
}
function save(){
 if(!action.value||props.busy||!reason.value.trim())return
 const row=draft.value
 if(!row.values.every(validNumber)||!row.date||!row.time){error.value=errorMessageKey('input.invalid');return}
 if(action.value==='correct'&&describe(row)===describe(props.entry)){error.value='noChange';return}
 if((row.date!==props.entry.date||row.time!==props.entry.time||row.zone!==props.entry.zone||row.offset!==props.entry.offset)&&!options.value.includes(row.offset)){
  error.value=options.value.length?'d3Offset':'badDate';return
 }
 emit('save',{operation:crypto.randomUUID().replaceAll('-',''),expected:props.history.length+1,action:action.value,reason:reason.value.trim(),row})
}
</script>
<template>
<section class="daily-edit">
 <div class="spread wrap" v-if="!action">
  <small>v{{history.length+1}} · {{t(removed?'voided':'activeRecords')}}</small>
  <small v-if="linked">{{t('d3Locked')}}</small>
  <div v-else class="row wrap">
   <button v-for="a in (removed?['reinstate']:['correct','voidResult'])" :key="a" class="outline" :data-test="'daily-'+a" :disabled="busy" @click="begin(a as Action)">{{t(a)}}</button>
  </div>
 </div>
 <form v-else class="stack" @submit.prevent="save">
  <template v-if="action==='correct'">
   <div class="pair">
    <label v-for="(_,i) in draft.values" :key="i" class="field">{{t(entry.kind==='bp'?(i?'dia':'sys'):entry.kind)}} · {{units[entry.kind]}}
     <TInput v-model="draft.values[i]" placeholder="" inputmode="decimal" :disabled="busy"/>
    </label>
   </div>
   <label v-if="contexts(entry.kind).length>1" class="field">{{t('context')}}<select v-model="draft.context" :disabled="busy"><option v-for="c in contexts(entry.kind)" :value="c">{{t(c)}}</option></select></label>
   <div class="pair"><label class="field">{{t('date')}}<DatePicker v-model="draft.date" value-type="YYYY-MM-DD" :format="locale==='zh'?'YYYY年M月D日':'MM/DD/YYYY'" :clearable="false" :disabled="busy"/></label>
   <label class="field">{{t('time')}}<input type="time" required v-model="draft.time" :disabled="busy"/></label></div>
   <label class="field">{{t('d3Zone')}}<select v-model="draft.zone" :disabled="busy"><option v-for="z in zoneList()" :key="z">{{z}}</option></select></label>
   <label v-if="options.length>1" class="field">{{t('d3Offset')}}<select v-model="draft.offset" :disabled="busy"><option v-for="o in options" :key="o" :value="o">{{utcLabel(o)}}</option></select></label>
   <small v-else>{{options.length?utcLabel(options[0]):t('badDate')}}</small>
   <label class="field">{{t('note')}}<textarea v-model="draft.note" maxlength="500" rows="2" :disabled="busy"/></label>
  </template>
  <small v-else>{{t(removed?'dailyRestoreHint':'dailyVoidHint')}}</small>
  <label class="field" data-test="daily-reason">{{t('reason')}}<TInput v-model="reason" placeholder="" :maxlength="200" :disabled="busy"/></label>
  <span v-if="error" role="alert">{{t(error)}}</span>
  <div class="row"><button type="button" :disabled="busy" @click="begin()">{{t('cancel')}}</button><button data-test="daily-save" type="submit" class="primary" :disabled="busy||!reason.trim()">{{t(action==='correct'?'commitChange':action)}}</button></div>
 </form>
 <details><summary>{{t('revisionLog')}} · {{history.length+1}}</summary>
 <div class="version" v-for="{edit,at} in [...history].reverse()" :key="edit.operation">
  <b>v{{edit.expected+1}} · {{t(edit.action)}}</b> · {{new Date(at).toLocaleString(locale)}}
  <div>{{describe(edit.row)}}</div><small>{{t('reason')}} · {{edit.reason}}</small>
 </div>
 <div class="version">v1 · {{t('initialReading')}}<div>{{describe(original)}}</div></div></details>
</section>
</template>
<style scoped>
.daily-edit{margin-top:12px;overflow-wrap:anywhere}
summary{cursor:pointer;color:var(--main);padding:12px 0}
.version{padding:12px;background:var(--sub);border-radius:10px;margin-bottom:6px;white-space:pre-wrap}
.stack{gap:10px}
</style>
