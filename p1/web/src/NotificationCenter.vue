<script setup lang="ts">
import {computed,nextTick,ref,watch} from 'vue'
import {useI18n} from 'vue-i18n'
import {Bell,Check,Settings2,X,ChevronRight,CalendarDays} from 'lucide-vue-next'
import type {PendingAlert} from './model'

import {agendaDays,deadline,reminderTitles,type AgendaRow,type Period} from './agenda'
const props=defineProps<{bannerOpen:number,agenda:AgendaRow[],agendaError:boolean,items:PendingAlert[],token?:string,privateMode:boolean,pendingState?:'loading'|'ready'|'error',pendingLoaded?:boolean,actionBlocked?:boolean,actionError?:string,acknowledgeBatch?:(keys:string[])=>Promise<boolean>}>()
const emit=defineEmits<{locate:[item:AgendaRow],refresh:[],settings:[],close:[],retryAgenda:[]}>()
const {t,locale}=useI18n()
const periods=['agendaInbox','today','agendaTomorrow','agendaWeek'] as const
const period=ref<Period|'agendaInbox'>('agendaInbox')
const days=computed(()=>period.value==='agendaInbox'?[]:agendaDays(props.agenda.filter(matches),period.value,Date.now()))
const dayText=(date:string)=>new Date(date+'T12:00').toLocaleDateString(locale.value,{weekday:'short',month:'short',day:'numeric'})
const timeText=(item:AgendaRow)=>new Date(deadline(item)).toLocaleTimeString(locale.value,{hour:'2-digit',minute:'2-digit'})
const categories=['allAlerts','follow','medication','routine'] as const
const titles={allAlerts:'allAlerts',follow:'alertFollow',medication:'doseCategory',routine:'routineAlerts'}
const filter=ref<typeof categories[number]>('allAlerts')
const heading=ref<HTMLElement>()
watch(()=>props.bannerOpen,(value,previous)=>{
 if(!value||value===previous)return
 period.value='agendaInbox';filter.value='allAlerts'
 void nextTick(()=>heading.value?.focus({preventScroll:true}))
},{immediate:true})
const selected=ref<string[]>([])
const busy=ref(false)
function matches(p:PendingAlert){return filter.value==='allAlerts'||filter.value===(p.kind==='bed'||p.kind==='wake'?'routine':p.kind)}
const visible=computed(()=>props.items.filter(matches))
const ready=computed(()=>visible.value.filter(p=>!p.until))
const groups=computed(()=>[
 {name:'pendingAlerts',rows:ready.value},
 {name:'deferredAlerts',rows:visible.value.filter(p=>p.until).sort((a,b)=>a.until!-b.until!)}
])
watch([filter,period],()=>{selected.value=[]})
watch(ready,rows=>{
 const keys=new Set(rows.map(p=>p.key))
 selected.value=selected.value.filter(key=>keys.has(key))
})
async function acknowledge(){
 if(busy.value||props.actionBlocked||!selected.value.length||!props.acknowledgeBatch)return
 busy.value=true
 try{if(await props.acknowledgeBatch([...selected.value]))selected.value=[]}
 finally{busy.value=false}
}
</script>
<template>
 <section id="notification-center" class="card alert-inbox" data-test="pending-alerts" :aria-label="t('notificationCenter')" @keydown.esc.stop="emit('close')">
  <div class="spread wrap">
   <h3 ref="heading" tabindex="-1" class="row"><Bell :size="18"/>{{t('notificationCenter')}}</h3>
   <div class="row wrap">
    <small v-if="privateMode" data-test="center-private-status">{{t('inAppOnly')}}</small>
    <button class="link" data-test="center-settings" @click="emit('settings')"><Settings2 :size="16"/>{{t('alertSettings')}}</button>
    <button class="ico" :aria-label="t('close')" @click="emit('close')"><X/></button>
   </div>
  </div>
  <div class="row wrap periods" role="group" :aria-label="t('agendaTitle')">
   <CalendarDays :size="17"/>
   <button v-for="p in periods" :key="p" :aria-pressed="period===p" :data-test="'period-'+p" @click="period=p">{{t(p)}}</button>
  </div>
  <div class="filters row wrap" role="group" :aria-label="t('notificationCenter')">
   <button v-for="c in categories" :key="c" :data-test="'filter-'+c" :aria-pressed="filter===c" @click="filter=c">{{t(titles[c])}}</button>
  </div>
  <template v-if="period!=='agendaInbox'">
   <div v-if="agendaError" class="row wrap"><p role="alert">{{t('agendaError')}}</p><button class="link" type="button" @click="emit('retryAgenda')">{{t('routineSyncRetry')}}</button></div>
   <p v-else-if="!days.length" class="small" role="status">{{t('agendaEmpty')}}</p>
   <p v-else class="small">{{t('agendaDays')}}</p>
   <div v-for="[day,rows] in days" :key="day" class="inbox-group" data-test="agenda-day">
    <b>{{dayText(day)}} · {{rows.length}}</b>
    <button v-for="row in rows" :key="row.key" class="scheduled" data-test="agenda-row" :data-kind="row.kind" @click="emit('locate',row)">
     <time>{{timeText(row)}}</time>
     <span>{{t(reminderTitles[row.kind])}}<template v-if="row.label"> · {{row.label}}</template></span>
     <small v-if="row.until">{{t('deferredAlerts')}}</small><ChevronRight :size="15"/>
    </button>
   </div>
  </template>
  <template v-else>
  <div v-if="pendingState==='error'" class="row wrap">
   <p class="small" role="status" data-test="pending-read-error">{{t(pendingLoaded?'pendingReadStale':'pendingReadFailed')}}</p>
   <button class="link" type="button" data-test="pending-read-retry" @click="emit('refresh')">{{t('routineSyncRetry')}}</button>
  </div>
  <p v-else-if="pendingState==='loading'" class="small" role="status">{{t('pendingReadLoading')}}</p>
  <p v-else-if="!visible.length" class="small" role="status">{{t(items.length?'emptyCategory':'emptyCenter')}}</p>
  <p v-if="visible.length" class="small">{{t('centerHint')}}</p>
  <p v-if="actionError" role="alert">{{t(actionError)}}</p>
  <template v-for="group in groups" :key="group.name">
   <div v-if="group.rows.length" :data-test="group.name" class="inbox-group">
    <div class="spread wrap">
     <b>{{t(group.name)}} · {{group.rows.length}}</b>
     <div v-if="group.name==='pendingAlerts'" class="row wrap">
      <label class="row"><input type="checkbox" data-test="select-visible" :checked="selected.length===ready.length" :indeterminate="selected.length>0&&selected.length<ready.length" :disabled="busy||actionBlocked" @change="selected=selected.length===ready.length?[]:ready.map(p=>p.key)"/>{{t('selectVisible')}}</label>
      <button class="link" data-test="batch-ack" :disabled="busy||actionBlocked||!selected.length" @click="acknowledge"><Check :size="16"/>{{t('batchAck',{n:selected.length})}}</button>
     </div>
    </div>
    <div v-for="p in group.rows" :key="p.key" class="alert-entry">
     <input v-if="!p.until" type="checkbox" data-test="select-alert" :aria-labelledby="'item-'+p.key" :value="p.key" v-model="selected" :disabled="busy||actionBlocked"/>
     <slot :item="p"/>
     <p v-if="p.bannerFailed" class="small" role="status" data-test="banner-failed">{{t('bannerFailed')}}</p>
    </div>
   </div>
  </template>
  </template>
 </section>
</template>
<style scoped>
.periods{gap:6px;margin-top:6px}
.periods button{border-radius:8px;padding:6px 12px}
.periods button[aria-pressed=true]{color:var(--card);background:var(--main)}
.scheduled{display:flex;width:100%;gap:14px;min-height:38px;text-align:left;padding:7px 10px;border-radius:8px}
.scheduled:hover{background:var(--tint)}
.scheduled time{font-variant-numeric:tabular-nums;color:var(--main);min-width:74px}
.scheduled span{flex:1;overflow-wrap:anywhere}
.filters{margin:8px 0;gap:4px}
.filters button{padding:6px 12px;color:var(--muted);border-radius:9px}
.filters button[aria-pressed=true]{background:var(--tint);color:var(--main);font-weight:600}
.inbox-group{margin-top:10px;border-top:1px solid var(--edge);padding-top:10px;font-size:14px}
.alert-entry input{flex:none}
.alert-entry [data-test=banner-failed]{flex:1 0 100%;margin:2px 0;color:var(--muted)}
.alert-entry{display:flex;align-items:center;gap:4px 10px;flex-wrap:wrap}
.link:disabled{color:var(--muted);opacity:.7}
.alert-inbox{max-height:55dvh;overflow:auto}
</style>
