<script setup lang="ts">
import {useI18n} from 'vue-i18n'
import {Bell,CalendarDays,ChevronRight,Clock3} from 'lucide-vue-next'
import {deadline,reminderTitles,type AgendaRow} from './agenda'
const props=defineProps<{
 rows:AgendaRow[]
 pendingCount:number
 state:'loading'|'unavailable'|'disabled'|'ready'
}>()
const emit=defineEmits<{calendar:[],inbox:[],locate:[row:AgendaRow],retry:[]}>()
const {t,locale}=useI18n()
const timeText=(row:AgendaRow)=>new Date(deadline(row)).toLocaleTimeString(locale.value==='zh'?'zh-CN':'en-US',{hour:'2-digit',minute:'2-digit'})
</script>
<template>
 <section class="today-agenda stack" aria-labelledby="today-agenda-title" data-test="today-agenda">
  <div class="spread wrap">
   <h4 id="today-agenda-title" class="row"><CalendarDays :size="18" aria-hidden="true"/>{{t('todaySchedule')}}</h4>
   <button type="button" class="link" data-test="today-calendar" @click="emit('calendar')">{{t('todayOpenCalendar')}}<ChevronRight :size="16" aria-hidden="true"/></button>
  </div>
  <template v-if="props.state==='ready'&&props.rows[0]">
   <p class="small">{{t('todayRemaining',{n:props.rows.length})}}</p>
   <button type="button" class="pending-review next" data-test="today-next" @click="emit('locate',props.rows[0])">
    <Clock3 :size="17" aria-hidden="true"/>
    <span><span class="next-label">{{t('todayNext')}}</span><br/>
     {{t(reminderTitles[props.rows[0].kind])}}<template v-if="props.rows[0].label"> · {{props.rows[0].label}}</template>
    </span>
    <strong>{{timeText(props.rows[0])}}</strong>
   </button>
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
.today-agenda .inbox{align-self:flex-start}
</style>
