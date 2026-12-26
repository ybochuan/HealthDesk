<script setup lang="ts">
import {ref,watch,onBeforeUpdate,onUpdated} from 'vue'
import {useI18n} from 'vue-i18n'
import {Bell,CalendarDays,ChevronDown,ChevronRight,Clock3,AlarmClock,Pill,CalendarClock} from 'lucide-vue-next'
import {deadline,reminderTitles,type AgendaRow} from './agenda'
const props=defineProps<{
 rows:AgendaRow[]
 pendingCount:number
 state:'loading'|'unavailable'|'disabled'|'ready'
}>()
const emit=defineEmits<{calendar:[],inbox:[],locate:[row:AgendaRow],retry:[]}>()
const {t,locale}=useI18n()
const expanded=ref(false),agendaRoot=ref<HTMLElement>()
let focusedBefore:HTMLElement|null=null
onBeforeUpdate(()=>{
 const active=document.activeElement
 focusedBefore=active instanceof HTMLElement&&agendaRoot.value?.contains(active)?active:null
})
onUpdated(()=>{
 const previous=focusedBefore,active=document.activeElement
 focusedBefore=null
 if(!previous||previous.isConnected||active&&active!==document.body||!agendaRoot.value?.isConnected)return
 const fallback=agendaRoot.value.querySelector<HTMLElement>('[data-test=today-next], [data-test=today-retry]')??calendarButton.value
 fallback?.focus({preventScroll:true})
})
const toggle=ref<HTMLButtonElement>()
const calendarButton=ref<HTMLButtonElement>()
defineExpose({focusCalendar:()=>calendarButton.value?.focus()})
watch(()=>props.state==='ready'&&props.rows.length>1,available=>{
 if(!available)expanded.value=false
})
function collapse(){
 if(!expanded.value)return
 expanded.value=false
 toggle.value?.focus()
}
const timeText=(row:AgendaRow)=>new Date(deadline(row)).toLocaleTimeString(locale.value==='zh'?'zh-CN':'en-US',{hour:'2-digit',minute:'2-digit'})
</script>
<template>
 <section ref="agendaRoot" class="today-agenda stack" aria-labelledby="today-agenda-title" data-test="today-agenda">
  <div class="spread wrap">
   <h4 id="today-agenda-title" class="row"><CalendarDays :size="18" aria-hidden="true"/>{{t('todaySchedule')}}</h4>
   <button type="button" class="link" ref="calendarButton" data-test="today-calendar" @click="emit('calendar')">{{t('todayOpenCalendar')}}<ChevronRight :size="16" aria-hidden="true"/></button>
  </div>
  <template v-if="props.state==='ready'&&props.rows[0]">
   <div class="spread wrap">
    <p class="small">{{t('todayRemaining',{n:props.rows.length})}}</p>
    <button v-if="props.rows.length>1" ref="toggle" type="button" class="link toggle" data-test="today-toggle"
     aria-controls="today-list" :aria-expanded="expanded" @click="expanded=!expanded" @keydown.esc="collapse">
     {{t(expanded?'todayCollapse':'todayExpand')}}<ChevronDown :size="16" aria-hidden="true"/>
    </button>
   </div>
   <div id="today-list" @keydown.esc="collapse">
    <button v-for="(row,i) in (expanded?props.rows:props.rows.slice(0,1))" :key="row.key" type="button"
     class="pending-review next" :data-test="i?'today-row':'today-next'" :data-kind="row.kind" @click="emit('locate',row)">
     <component :is="!i?Clock3:row.kind==='medication'?Pill:row.kind==='follow'?CalendarClock:AlarmClock" :size="17" aria-hidden="true"/>
     <span>
      <span v-if="!i||row.until" class="next-label">{{!i?t('todayNext'):''}}{{!i&&row.until?' · ':''}}{{row.until?t('deferredAlerts'):''}}</span>
      {{t(reminderTitles[row.kind])}}<template v-if="row.label"> · {{row.label}}</template>
     </span>
     <strong>{{timeText(row)}}</strong>
    </button>
   </div>
  </template>
  <div v-else class="row wrap">
   <p role="status" class="small">{{t(props.state==='loading'?'todayLoading':props.state==='unavailable'?'todayUnavailable':props.state==='disabled'?'todayDisabled':'todayEmpty')}}</p>
   <button v-if="props.state==='unavailable'" type="button" class="link" data-test="today-retry" @click="emit('retry')">{{t('routineSyncRetry')}}</button>
  </div>
  <button v-if="props.pendingCount" type="button" class="link inbox" data-test="today-inbox" @click="emit('inbox')"><Bell :size="16" aria-hidden="true"/>{{t('pendingCount',{n:props.pendingCount})}}</button>
 </section>
</template>
<style scoped>
.today-agenda{gap:7px;padding:12px 0;border-bottom:1px solid var(--edge);min-width:0}
.today-agenda h4,.today-agenda p{margin:0}
.today-agenda h4{color:var(--ink);font-size:1rem;gap:6px}
.today-agenda .next{width:100%;display:grid;grid-template-columns:auto minmax(0,1fr) auto;text-align:left;gap:8px;align-items:center;overflow-wrap:anywhere}
.today-agenda .next-label,.today-agenda .small{color:var(--muted)}
.today-agenda .next strong{font-variant-numeric:tabular-nums;white-space:nowrap}
.next-label{display:block;font-size:13px}
#today-list{max-height:clamp(168px,32dvh,320px);overflow:auto;padding:3px}
.next+.next{border-top:1px solid var(--edge)}
.next:hover,.next:focus-visible{background:var(--tint);border-radius:8px}
.next>svg,.next strong{color:var(--main)}
.toggle svg{transition:transform var(--fast) var(--ease)}
.toggle[aria-expanded=true] svg{transform:rotate(180deg)}
.today-agenda .inbox{align-self:flex-start}
</style>
