<script setup lang="ts">
import NextReminder from './NextReminder.vue'
import {computed,ref,nextTick,onMounted,watch} from 'vue'
import {useI18n} from 'vue-i18n'
import DatePicker from 'tdesign-vue-next/es/date-picker'
import {localDate,type AlertSettings,type DoseRule} from './model'
const props=defineProps<{target?:string,settings:AlertSettings,busy:boolean,save:(patch:Partial<AlertSettings>)=>Promise<boolean>}>()
const emit=defineEmits<{editing:[editing:boolean]}>()
const {t,locale}=useI18n()
const list=ref<HTMLElement>()
function locate(){
 if(!props.target)return
 window.setTimeout(()=>{
  const row=list.value?.querySelector<HTMLElement>('.rule.located')
  row?.focus({preventScroll:true})
  row?.scrollIntoView({block:'center'})
 },100)
}
onMounted(locate)
watch(()=>props.target,locate)
const draft=ref<DoseRule>()
const removing=ref('')
watch([draft,removing],()=>emit('editing',!!draft.value||!!removing.value),{flush:'sync'})
const nameField=ref<HTMLInputElement>()
const format=computed(()=>locale.value==='zh'?'YYYY年M月D日':'MM/DD/YYYY')
const fmt=(s:string)=>new Date(s+'T12:00Z').toLocaleDateString(locale.value,{timeZone:'UTC'})
let origin:HTMLElement|null=null
function edit(rule?:DoseRule){
 origin=document.activeElement as HTMLElement
 removing.value=''
 draft.value=rule?{...rule}:{id:crypto.randomUUID().replaceAll('-',''),name:'',time:'',start:localDate(new Date()),end:'',enabled:true}
 void nextTick(()=>nameField.value?.focus())
}
function close(){
 draft.value=undefined
 void nextTick(()=>origin?.focus())
}
async function commit(){
 const r=draft.value
 if(!r||!r.name.trim()||!r.time||!r.start||(r.end&&r.end<r.start))return
 const rules=props.settings.rules.slice()
 const i=rules.findIndex(v=>v.id===r.id)
 rules[i<0?rules.length:i]={...r,name:r.name.trim()}
 if(await props.save({rules}))close()
}
async function remove(id:string){
 if(await props.save({rules:props.settings.rules.filter(r=>r.id!==id)}))removing.value=''
}
async function setMedication(e:Event,id?:string){
 const input=e.currentTarget as HTMLInputElement
 const checked=input.checked
 const patch=id?{rules:props.settings.rules.map(rule=>rule.id===id?{...rule,enabled:checked}:rule)}:{medication:checked}
 if(!await props.save(patch)){
  await nextTick()
  input.checked=id?!!props.settings.rules.find(rule=>rule.id===id)?.enabled:props.settings.medication
 }
}
</script>
<template>
<section ref="list" class="dose">
 <label class="row"><input type="checkbox" data-test="alert-medication" :checked="settings.medication" :disabled="busy" @change="setMedication($event)"/>{{t('doseCategory')}}</label>
 <small>{{t('doseHint')}}</small>
 <small v-if="!settings.enabled||!settings.medication">{{t('doseOff')}}</small>
 <div class="rule" :class="{located:r.id===target}" tabindex="-1" v-for="r in settings.rules" :key="r.id" data-test="dose-rule">
  <label class="row"><input type="checkbox" data-test="dose-toggle" :checked="r.enabled" :disabled="busy||!!draft" @change="setMedication($event,r.id)"/><strong>{{r.time}}</strong> {{r.name}}</label>
  <NextReminder kind="medication" :source="r.id"/>
  <small>{{fmt(r.start)}} – {{r.end?fmt(r.end):t('doseOpen')}}</small>
  <div v-if="removing===r.id" class="row wrap"><small>{{t('doseConfirm')}}</small><button data-test="dose-confirm" class="outline" :disabled="busy" @click="remove(r.id)">{{t('doseDelete')}}</button><button class="link" :disabled="busy" @click="removing=''">{{t('cancel')}}</button></div>
  <div v-else class="row"><button data-test="dose-edit" class="link" :disabled="busy||!!draft" @click="edit(r)">{{t('epEdit')}}</button><button class="link" data-test="dose-remove" :disabled="busy||!!draft" @click="removing=r.id">{{t('doseDelete')}}</button></div>
 </div>
 <button v-if="!draft" class="outline" data-test="dose-add" :disabled="busy||settings.rules.length>=100" @click="edit()">{{t('doseAdd')}}</button>
 <form v-else class="stack" @submit.prevent="commit" @keydown.esc.stop.prevent="!busy&&close()">
  <label class="field">{{t('doseName')}}<input ref="nameField" data-test="dose-name" required maxlength="100" v-model="draft.name"></label>
  <label class="field">{{t('doseTime')}}<input data-test="dose-time" type="time" required v-model="draft.time"></label>
  <div class="pair">
   <label class="field">{{t('doseStart')}}<DatePicker :key="locale" v-model="draft.start" :format="format" value-type="YYYY-MM-DD" :allow-input="false" :clearable="false"/></label>
   <label class="field">{{t('doseEnd')}}<DatePicker :key="locale" :value="draft.end" @change="draft.end=String($event||'')" :format="format" value-type="YYYY-MM-DD" :allow-input="false" clearable/></label>
  </div>
  <small v-if="draft.end&&draft.end<draft.start" role="alert">{{t('doseRange')}}</small>
  <div class="row"><button type="submit" class="primary" data-test="dose-save" :disabled="busy||!draft.name.trim()||!draft.time||!draft.start||!!draft.end&&draft.end<draft.start">{{t('save')}}</button><button type="button" class="outline" :disabled="busy" @click="close">{{t('cancel')}}</button></div>
 </form>
</section>
</template>
<style scoped>
.dose,.rule{display:grid;gap:8px;min-width:0;overflow-wrap:anywhere}
.dose{border-block:1px solid var(--edge);padding:12px 0}
.rule{padding:10px 12px;border-radius:10px;background:color-mix(in srgb,var(--main) 6%,transparent)}
.rule.located{outline:2px solid var(--main);outline-offset:1px}
.rule strong{font-variant-numeric:tabular-nums;color:var(--main)}
small{color:var(--muted)}
</style>
