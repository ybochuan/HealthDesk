<script setup lang="ts">
import {computed,ref} from 'vue'
import {useI18n} from 'vue-i18n'
import {describeImportedRecord} from './import-record-view'
const props=defineProps<{raw:unknown;projection?:unknown}>()
const {t}=useI18n(),stageOpen=ref(false)
const row=computed(()=>describeImportedRecord(props.raw,props.projection))
function value(v:string|number|null,missing=false){return v??t(missing?'importRecord_missing':'importRecord_unavailable')}
</script>
<template>
 <article class="ir" data-test="import-record">
  <h3 class="ir-title">{{t('importRecord_'+(row.kind??'unknownType'))}}</h3>
  <div class="ir-columns">
   <section><h4>{{t('importRecord_raw')}}</h4>
    <dl><template v-for="v in row.values" :key="v.key"><dt>{{t('importRecord_'+v.key)}}</dt><dd data-test="import-original-value">{{value(v.value,v.key==='rawValue')}}</dd></template></dl>
    <div v-for="x in row.times" :key="x.key" class="ir-time"><b>{{t('importRecord_'+x.key)}}</b><dl>
     <dt>{{t('importRecord_utc')}}</dt><dd>{{value(x.utc)}}</dd>
     <dt>{{t('importRecord_tz')}}</dt><dd>{{value(x.zone)}}</dd>
     <dt>{{t('importRecord_offset')}}</dt><dd>{{value(x.offset)}}</dd>
    </dl></div>
    <template v-if="row.kind==='sleep_session'">
     <details v-if="row.stages" @toggle="stageOpen=($event.target as HTMLDetailsElement).open"><summary>{{t('importRecord_stages')}} · {{row.stages.length}}</summary>
      <ol v-if="stageOpen"><li v-for="(s,i) in row.stages" :key="i">{{t('importRecord_stage_'+s.kind)}} · {{value(s.start)}} → {{value(s.end)}}</li></ol>
     </details>
     <p v-else>{{t('importRecord_noStages')}}</p>
    </template>
   </section>
   <section><h4>{{t('importRecord_projection')}}</h4>
    <dl><template v-for="v in row.projected" :key="v.key"><dt>{{t('importRecord_'+v.key)}}</dt><dd data-test="import-projected-value">{{value(v.value,['count','kilograms'].includes(v.key))}}</dd></template></dl>
    <p v-if="!row.projected.length">{{t('importRecord_unavailable')}}</p>
   </section>
  </div>
  <details v-if="row.meta.length"><summary>{{t('importRecord_meta')}}</summary><dl><template v-for="v in row.meta" :key="v.key"><dt>{{t('importRecord_'+v.key)}}</dt><dd>{{value(v.value)}}</dd></template></dl></details>
 </article>
</template>
<style scoped>
.ir{min-width:0;padding:12px;border:1px solid var(--edge);border-radius:14px;background:var(--card);overflow-wrap:anywhere}
.ir .ir-title{margin:0;font-size:1rem;line-height:1.4;font-weight:700}.ir h4{margin:0 0 6px}.ir p,.ir dl{margin:0}.ir-columns{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,15rem),1fr));gap:10px;margin:8px 0}
.ir-columns section{min-width:0;padding:10px;border-radius:10px;background:var(--sub)}.ir dl{display:grid;grid-template-columns:minmax(5.5em,.85fr) minmax(0,1.3fr);gap:2px 8px;font-size:.9em}
.ir dt{color:var(--muted)}.ir dd{margin:0;font-variant-numeric:tabular-nums}.ir-time{margin-top:7px}.ir summary{cursor:pointer}.ir details dl,.ir details ol{margin-top:6px}
</style>
