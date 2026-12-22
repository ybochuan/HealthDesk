<script setup lang="ts">
import {isLockedError,errorMessageKey,isErrorCode} from './errors.ts'
import NextReminder from './NextReminder.vue'
import EncounterLinks from './EncounterLinks.vue'
import {computed,ref,onBeforeUnmount,watch,nextTick,useId} from 'vue'
import {keepModalTab} from './modal-focus'
import {useI18n} from 'vue-i18n'
import {invoke} from '@tauri-apps/api/core'
import {CalendarClock,ChevronRight,Plus} from 'lucide-vue-next'
import Drawer from 'tdesign-vue-next/es/drawer'
import DatePicker from 'tdesign-vue-next/es/date-picker'
import TInput from 'tdesign-vue-next/es/input'
import {localDate,units,type Entry,type DailyChange} from './model'
import {currentResults,type Report} from './reports'
import {daysUntil,plans,type FollowEvent,type Action,type Plan} from './follow'
const props=defineProps<{drawerOnly?:boolean,events:FollowEvent[],entries:Entry[],changes:DailyChange[],reports:Report[],token:string,member:string,refresh:()=>Promise<boolean>}>()
const emit=defineEmits<{created:[id:string],update:[events:FollowEvent[],synced:boolean],daily:[entry:Entry],report:[target:{id:string,index:number}],lock:[]}>()
const {t,locale}=useI18n()
const today=ref(localDate(new Date()))
const tick=()=>today.value=localDate(new Date())
const timer=window.setInterval(tick,30000)
window.addEventListener('focus',tick)
let live=true,origin:HTMLElement|null=null
onBeforeUnmount(()=>{live=false;clearInterval(timer);window.removeEventListener('focus',tick)})
const fmt=(date:string)=>new Date(date+'T12:00').toLocaleDateString(locale.value==='zh'?'zh-CN':'en-US')
type RecordLink={key:string,date:string,label:string,daily?:Entry,report?:{id:string,index:number}}
const records=computed(()=>{
 const versions=new Map(props.changes.map(({edit:e})=>[e.row.id,e.expected+1]))
 const list:RecordLink[]=props.entries.map(e=>({key:e.id+'@'+(versions.get(e.id)||1),date:e.date,daily:e,label:[fmt(e.date),e.time,t(e.kind),e.context?t(e.context):'',e.values.join('/'),units[e.kind]].filter(Boolean).join(' ')}))
 for(const r of props.reports)for(const {index,row,version,skip,voided} of currentResults(r)){
  if(!skip&&!voided)list.push({key:r.id+':'+index+'@'+version,date:row.date,report:{id:r.id,index},label:[fmt(row.date),row.metric,row.value,row.unit,row.context,r.name,'#'+(index+1)].join(' ')})
 }
 return list.sort((a,b)=>b.date.localeCompare(a.date))
})
const key=(link:string)=>link.split('@')[0]
const byId=computed(()=>new Map(records.value.map(r=>[key(r.key),r])))
const find=(link:string)=>byId.value.get(key(link))
const all=computed(()=>plans(props.events,new Set(records.value.map(r=>r.key))))
const pending=computed(()=>all.value.filter(p=>p.state==='open'||p.state==='review'))
const history=computed(()=>all.value.filter(p=>p.state==='finish'||p.state==='dismiss').reverse())
const labels={create:'followNew',postpone:'followPostpone',finish:'followFinish',dismiss:'followDismiss',restore:'followRestore'}
function status(p:Plan){
 const n=daysUntil(today.value,p.due)
 if(p.state!=='open')return t(({review:'followReview',finish:'followDone',dismiss:'followIgnored'})[p.state])
 if(Math.abs(n)===1)return t(n===1?'followTomorrow':'followYesterday')
 return n===0?t('followToday'):t(n>0?'followFuture':'followPast',{n:Math.abs(n)})
}
const visible=ref(false),archive=ref(false),busy=ref(false),error=ref('')
const chosen=ref(''),action=ref<Action|''>(''),due=ref(''),reason=ref(''),link=ref('')
const plan=computed(()=>all.value.find(p=>p.id===chosen.value))
const choices=computed(()=>{
 const source=plan.value?.source
 if(!source)return records.value
 const start=find(source)
 return start?records.value.filter(r=>key(r.key)!==key(source)&&r.date>=start.date):[]
})
const closeButton=ref<HTMLButtonElement>()
const titleId='follow-title-'+useId()
let drawerHasFocus=false
function focusDrawer(){
 const drawer=closeButton.value?.closest<HTMLElement>('.t-drawer--open')
 if(!visible.value||!drawer)return
 if(drawer.contains(document.activeElement)){drawerHasFocus=true;return}
 const input=drawer.querySelector<HTMLInputElement>('[data-test=plan-reason] input, input[data-test=plan-reason]')
 ;(input??closeButton.value)?.focus({preventScroll:true})
 if(!drawer.contains(document.activeElement))drawer.focus({preventScroll:true})
 drawerHasFocus=drawer.contains(document.activeElement)
}
function keepFollowFocus(event:KeyboardEvent){
 if(visible.value&&event.currentTarget instanceof HTMLElement)keepModalTab(event.currentTarget,event)
}
// TDesign mounts the drawer before marking it open.
watch(closeButton,(button,_,cleanup)=>{
 const drawer=button?.closest('.t-drawer')
 if(!drawer)return
 const observer=new MutationObserver(()=>{
  if(!drawer.classList.contains('t-drawer--open'))return
  observer.disconnect()
  focusDrawer()
 })
 observer.observe(drawer,{attributes:true,attributeFilter:['class']})
 cleanup(()=>observer.disconnect())
 focusDrawer()
},{flush:'post'})
function escapeDetail(e:KeyboardEvent){
 if(e.key!=='Escape'||!visible.value||action.value||!chosen.value)return
 e.preventDefault()
 e.stopPropagation()
 close()
}
watch(visible,(open,_,cleanup)=>{
 if(!open)return
 function guardOpeningTab(event:KeyboardEvent){
  if(drawerHasFocus||event.key!=='Tab'||event.defaultPrevented)return
  focusDrawer()
  event.preventDefault()
 }
 window.addEventListener('keydown',guardOpeningTab,true)
 window.addEventListener('keydown',escapeDetail,true)
 cleanup(()=>{
  window.removeEventListener('keydown',guardOpeningTab,true)
  window.removeEventListener('keydown',escapeDetail,true)
 })
},{flush:'post'})
function show(id='',mode:Action|''=''){
 if(busy.value)return
 if(!visible.value){origin=document.activeElement as HTMLElement;archive.value=false;drawerHasFocus=false}
 visible.value=true;chosen.value=id;action.value=mode;error.value=''
 reason.value='';link.value='';due.value=plan.value?.due||today.value
 void nextTick(focusDrawer)
}
defineExpose({show,close})
function close(restoreFocus=true){
 if(busy.value||!visible.value)return
 visible.value=false
 const trigger=origin
 if(restoreFocus)void nextTick(()=>{
  if(live&&!visible.value&&trigger?.isConnected&&trigger.getClientRects().length)trigger.focus({preventScroll:true})
 })
}
function inspect(r?:RecordLink){
 if(!r||busy.value)return
 close(false)
 if(r.daily)emit('daily',r.daily)
 if(r.report)emit('report',r.report)
}
const dated=computed(()=>action.value==='postpone'||action.value==='create')
const valid=computed(()=>dated.value?!!reason.value.trim()&&!!due.value&&(!plan.value||due.value>plan.value.due):action.value!=='finish'||choices.value.some(r=>r.key===link.value))
const uuid=()=>crypto.randomUUID().replaceAll('-','')
async function commit(){
 if(busy.value||!action.value||!valid.value)return
 busy.value=true;error.value=''
 const edit={operation:uuid(),plan:chosen.value||uuid(),expected:plan.value?.history.length||0,action:action.value,due:dated.value?due.value:'',reason:reason.value.trim(),link:link.value}
 try{
  const saved=await invoke<{events:FollowEvent[],remindersSynced:boolean}>('follow_up',{token:props.token,edit})
  if(!live)return
  emit('update',saved.events,saved.remindersSynced)
  if(edit.action==='create')emit('created',edit.plan)
  busy.value=false;close()
 }catch(e){
  if(!live)return
  if(isLockedError(e))emit('lock')
  else if(isErrorCode(e,'record.revisionConflict')||isErrorCode(e,'record.stateConflict')){await props.refresh();action.value='';error.value=errorMessageKey(e)}
  else error.value=errorMessageKey(e)
 }finally{busy.value=false}
}
</script>
<template>
<div v-if="!drawerOnly" class="reminders">
 <div class="spread wrap">
 <button class="row manage" data-test="plans" @click="show()"><CalendarClock :size="17"/>{{t('followTitle')}} · {{pending.length}}<ChevronRight :size="15"/></button>
 <small>{{t('followClock')}} · {{fmt(today)}}</small>
 <button class="link" data-test="new-plan" @click="show('','create')"><Plus :size="15"/>{{t('followNew')}}</button>
 </div>
 <button v-for="p in pending.slice(0,3)" :key="p.id" class="reminder" data-test="reminder" :data-state="p.state" @click="show(p.id)">
 <b>{{p.reason}}</b><time>{{fmt(p.due)}}</time><strong :class="{attention:p.state==='review'||p.due<=today}">{{status(p)}}</strong><ChevronRight :size="16"/>
 </button>
</div>
<Drawer v-if="visible" :visible="true" role="dialog" aria-modal="true" :aria-labelledby="titleId" :tabindex="-1" size="min(460px, 95vw)" :footer="false" destroy-on-close :close-on-overlay-click="false" @keydown.tab="keepFollowFocus" @close="close()">
 <template #header><span :id="titleId">{{t('followTitle')}} · {{member}}</span></template>
 <div class="stack follow">
 <div class="spread wrap">
 <button v-if="plan||action" class="link" :disabled="busy" @click="show()">{{t('followAll')}}</button>
 <button v-else class="outline" @click="show('','create')">{{t('followNew')}}</button>
 <button ref="closeButton" class="link" :disabled="busy" @click="close()">{{t('close')}}</button>
 </div>
 <div v-if="error" class="attention" role="alert">{{t(error)}}</div>
 <template v-if="!plan&&!action">
 <div class="segment"><button :class="{on:!archive}" @click="archive=false">{{t('followOpen')}} · {{pending.length}}</button><button data-test="plan-history" :class="{on:archive}" @click="archive=true">{{t('followHistory')}} · {{history.length}}</button></div>
 <p v-if="!(archive?history:pending).length" class="small">{{t('followEmpty')}}</p>
 <button class="item-plan stack" data-test="plan-item" v-for="p in (archive?history:pending)" :key="p.id" @click="show(p.id)"><b>{{p.reason}}</b><span>{{fmt(p.due)}} · {{status(p)}}</span><NextReminder kind="follow" :source="p.id"/></button>
 </template>
 <template v-if="plan">
 <div class="stack item-plan">
 <NextReminder kind="follow" :source="plan.id"/>
 <h3>{{plan.reason}}</h3><EncounterLinks :relation="'plan:'+plan.id" :disabled="busy||!!action"/><div>{{t('followDate')}} · {{fmt(plan.due)}} · {{status(plan)}}</div>
 <div v-for="field in (['source','result'] as const)" :key="field" v-show="field==='source'||plan.result">
 <small>{{t(field==='source'?'followSource':'followLinked')}}</small>
 <div v-if="!plan[field]">{{field==='source'?t('followManual'):'—'}}</div>
 <template v-else-if="find(plan[field])">
 <button class="record" @click="inspect(find(plan[field]))">{{find(plan[field])?.label}}</button>
 <small v-if="field==='source'&&find(plan.source)?.key!==plan.source">{{t('followChanged')}}</small>
 </template>
 <div v-else class="attention">{{t('followLost')}}</div>
 </div>
 <div v-if="plan.state==='review'" class="attention">{{t('followStale')}}</div>
 </div>
 <div v-if="!action" class="row wrap">
 <template v-if="plan.state==='open'">
 <button class="primary" data-test="plan-finish" @click="show(plan.id,'finish')">{{t('followResult')}}</button>
 <button class="outline" data-test="plan-postpone" @click="show(plan.id,'postpone')">{{t('followPostpone')}}</button>
 <button class="link" data-test="plan-dismiss" @click="show(plan.id,'dismiss')">{{t('followDismiss')}}</button>
 </template>
 <button v-else class="primary" data-test="plan-restore" @click="show(plan.id,'restore')">{{t('followRestore')}}</button>
 </div>
 </template>
 <form v-if="action" class="stack" @submit.prevent="commit">
 <template v-if="dated">
 <label class="field">{{t(plan?'followWhy':'followReason')}}<TInput v-model="reason" data-test="plan-reason" :maxlength="200"/></label>
 <label class="field">{{t('followDate')}}<DatePicker v-model="due" :key="locale" :clearable="false" value-type="YYYY-MM-DD" :format="locale==='zh'?'YYYY年M月D日':'MM/DD/YYYY'"/></label>
 <small v-if="plan&&due<=plan.due">{{t('followLater')}}</small>
 </template>
 <template v-if="action==='create'||action==='finish'">
 <label class="field">{{t(plan?'followResult':'followSource')}}<select v-model="link" data-test="plan-link">
 <option value="">{{t(plan?'followChoose':'followManual')}}</option>
 <option v-for="r in choices" :key="r.key" :value="r.key">{{r.label}}</option></select></label>
 <small v-if="plan&&!choices.length">{{t('followMissing')}}</small>
 <small>{{t('followHint')}}</small>
 </template>
 <div class="row wrap">
 <button type="submit" class="primary" data-test="plan-save" :disabled="busy||!valid">{{t(action==='create'?'followAdd':labels[action])}}</button>
 <button type="button" class="outline" :disabled="busy" @click="show(chosen)">{{t('cancel')}}</button>
 </div>
 </form>
 <template v-if="plan">
 <b>{{t('revisionLog')}}</b>
 <div v-for="{edit,at} in [...plan.history].reverse()" :key="edit.operation" class="log">
 <small>{{new Date(at).toLocaleString(locale)}} · {{t(labels[edit.action])}}</small>
 <div v-if="edit.due">{{fmt(edit.due)}} · {{edit.reason}}</div>
 <div v-if="edit.link">{{find(edit.link)?.key===edit.link?find(edit.link)?.label:t('followReview')}}</div>
 </div>
 </template>
 </div>
</Drawer>
</template>
<style scoped>
.reminders{background:var(--sub);border-radius:12px;padding:5px 12px;margin:5px 0 8px;font-size:13px}
.manage,.record{color:var(--main);background:transparent;font-weight:600;padding:4px 0}
small,time{color:var(--muted)}
.reminder{display:grid;grid-template-columns:minmax(0,1fr) auto auto auto;align-items:center;text-align:left;gap:14px;width:100%;background:transparent;border-top:1px solid var(--rule);padding:9px 0}
.reminder b{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.reminder:hover,.reminder strong{color:var(--main)}
.reminder .attention,.attention{color:var(--amber)}
.follow,.follow form,.field{min-width:0;grid-template-columns:minmax(0,1fr);overflow-wrap:anywhere}
.follow .item-plan,.log{text-align:left;padding:14px;border-radius:12px;background:var(--sub);gap:9px}
.record{display:block;white-space:normal;text-align:left;overflow-wrap:anywhere}
button.item-plan:hover{background:var(--tint)}
</style>
