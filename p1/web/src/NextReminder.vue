<script setup lang="ts">
import {computed,inject,type Ref} from 'vue'
import {useI18n} from 'vue-i18n'
import {deadline,nextScheduled,reminderTitles,type AgendaRow} from './agenda'
const props=defineProps<{kind:string,source:string}>()
const rows=inject<Ref<AgendaRow[]>>('agenda')!
const {t,locale}=useI18n()
const next=computed(()=>nextScheduled(rows.value,props.kind,props.source))
const format=(at:number)=>new Date(at).toLocaleString(locale.value,{year:'numeric',month:'short',day:'numeric',hour:'2-digit',minute:'2-digit'})
</script>
<template>
 <small v-if="next" data-test="next-reminder" :data-kind="kind">
  {{t('agendaNext')}} · <template v-if="kind==='bed'||kind==='wake'">{{t(reminderTitles[kind])}} · </template>{{format(deadline(next))}}<template v-if="next.until"> · {{t('deferredAlerts')}}</template>
 </small>
</template>
<style scoped>
small{color:var(--main);font-variant-numeric:tabular-nums;overflow-wrap:anywhere}
</style>
