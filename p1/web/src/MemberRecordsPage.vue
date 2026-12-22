<script setup lang="ts">
import {computed,ref,onBeforeUnmount} from 'vue'
import {useI18n} from 'vue-i18n'
import {invoke} from '@tauri-apps/api/core'
import {localDate} from './model'
import {errorMessageKey,isLockedError,normalizeError} from './errors'
import {cycleStats,duration,covers,type Period} from './cycle'
type Action='create'|'edit'|'void'|'restore'|'link'|'unlink'
type Fields={period?:Period;target?:string}
type Entry={id:string;voided:boolean;period:Period;links:string[];history:{at:string;edit:Fields&{operation:string;action:Action;reason:string}}[]}
const props=defineProps<{member:string;token:string}>()
const emit=defineEmits<{lock:[]}>()
const {t}=useI18n()
const today=ref(localDate(new Date()))
const timer=setInterval(()=>today.value=localDate(new Date()),30000)
const book=ref<{items:Entry[];targets:Record<string,string>}>({items:[],targets:{}})
const busy=ref(false),error=ref(''),filter=ref(''),day=ref(''),voided=ref(false)
const action=ref<Action>(),selected=ref<Entry>(),target=ref(''),reason=ref('')
const mode=ref('ongoing')
const blank=():Period=>({start:today.value,end:null,confirmed:false,gap:'uncertain',summary:'',notes:''})
const period=ref(blank())
const stats=computed(()=>cycleStats(book.value.items))
const rows=computed(()=>{
  const list=book.value.items.filter(r=>r.voided===voided.value&&(!filter.value||r.links.includes(filter.value))&&
    (!day.value||!r.period||covers(r.period,day.value,today.value)))
  return list.sort((a,b)=>b.period!.start.localeCompare(a.period!.start))
})
const label=(key:string)=>book.value.targets[key]?t(key.startsWith('dose:')?'lotDose':key.startsWith('symptom:')?'episode':'encounter')+' · '+book.value.targets[key]:t('mrUnavailable')
const range=(p:Period)=>p.start+' – '+(p.end??t('cyOngoing'))+' · '+t('cyDays',{n:duration(p,today.value)})
const uuid=()=>crypto.randomUUID().replaceAll('-','')
let alive=true
onBeforeUnmount(()=>{alive=false;clearInterval(timer)})
async function run(task:()=>Promise<void>){
  if(busy.value)return
  busy.value=true
  error.value=''
  try{await task()}catch(e){
    if(!alive)return
    if(isLockedError(e)){emit('lock');return}
    error.value=normalizeError(e).code==='record.stateConflict'?'cyInvalid':errorMessageKey(e)
  }finally{busy.value=false}
}
run(async()=>{
  const data=await invoke<typeof book.value>('member_book',{token:props.token,kind:'cycle'})
  if(alive)book.value=data
})
function open(next?:Action,row?:Entry,key=''){
  action.value=next
  selected.value=row
  target.value=key
  reason.value=error.value=''
  period.value=row?.period?{...row.period}:blank()
  mode.value=!period.value.end?'ongoing':period.value.end===period.value.start?'single':'range'
}
function save(fields:Fields={},why=reason.value){
  const row=selected.value,op=action.value
  if(!op)return
  run(async()=>{
    if(op!=='create'&&!why.trim()){error.value='psReason';return}
    const change={collection:'cycle',operation:uuid(),action:op,id:row?.id??uuid(),expected:row?.history.length??0,
      reason:why,target:target.value||undefined,...fields}
    const updated=await invoke<typeof book.value>('save_member_record',{token:props.token,change})
    if(alive){book.value=updated;open();voided.value=op==='void';day.value=filter.value=''}
  })
}
function savePeriod(){
  const p={...period.value}
  if(mode.value==='single')p.end=p.start
  if(mode.value==='ongoing')p.end=null
  if(!p.start||p.start>today.value||(mode.value==='range'&&(!p.end||p.end<p.start||p.end>today.value))){
    error.value='cyInvalid';return
  }
  save({period:p})
}
</script>
<template>
<section class="stack mr" data-test="member-records">
 <div class="spread wrap">
  <strong>{{ member }} · {{ t('womenHealth') }}</strong>
  <button v-if="!action" class="primary" data-test="cy-create" :disabled="busy" @click="open('create')">{{t('cyAdd')}}</button>
  <button v-else class="outline" :disabled="busy" @click="open()">{{t('cancel')}}</button>
 </div>
 <p v-if="error" role="alert">{{t(error)}}</p>
 <template v-if="action">
  <small v-if="action==='create'">{{t('mrUpgrade')}}</small>
  <template v-if="action==='create'||action==='edit'">
   <form class="panel stack" @submit.prevent="savePeriod">
    <div class="fields">
     <label class="field">{{t('cyStart')}}<input v-model="period.start" data-test="cy-start" required type="date" :max="today"/></label>
     <label class="field">{{t('cyMode')}}<select v-model="mode" data-test="cy-mode">
      <option value="ongoing">{{t('cyOngoing')}}</option><option value="single">{{t('cySingle')}}</option><option value="range">{{t('cyRange')}}</option>
     </select></label>
     <label v-if="mode==='range'" class="field">{{t('cyEnd')}}<input v-model="period.end" data-test="cy-end" type="date" required :min="period.start" :max="today"/></label>
     <label class="field">{{t('cyGap')}}<select v-model="period.gap" data-test="cy-gap">
      <option value="complete">{{t('cyComplete')}}</option><option value="missing">{{t('cyMissing')}}</option><option value="uncertain">{{t('cyUncertain')}}</option>
     </select></label>
    </div>
    <label><input v-model="period.confirmed" type="checkbox" data-test="cy-confirmed"/> {{t('cyConfirmed')}}</label>
    <label class="field">{{t('cyNotes')}}<textarea v-model="period.notes" maxlength="1000" data-test="cy-notes"/></label>
    <label class="field">{{t('cySummary')}}<textarea v-model="period.summary" maxlength="1000"/></label>
    <label v-if="selected" class="field">{{t('psReason')}}<input v-model="reason" required maxlength="200" data-test="mr-reason"/></label>
    <button :disabled="busy" class="primary" data-test="cy-save">{{t('psApply')}}</button>
   </form>
  </template>
  <form v-else-if="selected" class="panel stack" @submit.prevent="save()">
   <strong>{{t('psAction_'+action)}}</strong><span>{{range(selected.period)}}</span>
    <label v-if="action==='link'" class="field">{{t('psEndpoint')}}<select v-model="target" required>
     <option value="">{{t('psChoose')}}</option>
     <option v-for="key in Object.keys(book.targets).filter(k=>!selected?.links.includes(k))" :value="key" :key="key">{{label(key)}}</option>
    </select></label>
    <span v-if="action==='unlink'">{{label(target)}}</span>
    <label class="field">{{t('psReason')}}<input v-model="reason" required maxlength="200" data-test="mr-reason"/></label>
   <button class="primary" data-test="mr-apply" :disabled="busy">{{t('psApply')}}</button>
  </form>
 </template>
 <template v-else>
  <div class="panel stack">
   <div class="spread wrap" data-test="cy-stats">
    <strong>{{t('cyAverage')}} · {{stats.average===null?'—':t('cyDays',{n:stats.average})}}</strong>
    <span>{{t('cyCount',{n:stats.count,total:stats.intervals.length})}}</span>
   </div>
   <details>
    <summary>{{t('cyRule')}}</summary>
    <div v-for="iv in stats.intervals" :key="iv.from">{{iv.from}} → {{iv.to}} · {{iv.excluded?t(iv.excluded):t('cyDays',{n:iv.days})}}</div>
   </details>
  </div>
  <div class="fields">
   <label class="field">{{t('cyDay')}}<input v-model="day" type="date" :max="today"/></label>
   <label v-if="Object.keys(book.targets).length" class="field">{{t('mrSource')}}<select v-model="filter">
    <option value="">{{t('mrAll')}}</option><option v-for="key in Object.keys(book.targets)" :value="key" :key="key">{{label(key)}}</option>
   </select></label>
   <div class="row wrap">
    <button class="outline" :aria-pressed="voided" data-test="mr-voided" @click="voided=!voided">{{t(voided?'mrActive':'psVoided')}}</button>
    <button v-if="day||filter" class="link" @click="day=filter=''">{{t('cyClear')}}</button>
   </div>
  </div>
  <p v-if="!rows.length&&!busy">{{t('mrEmpty')}}</p>
  <article v-for="r in rows" :key="r.id" class="stack panel" data-test="mr-row">
   <strong v-if="r.voided">{{t('psVoided')}}</strong>
   <template v-if="r.period">
    <strong>{{range(r.period)}}</strong>
    <small>{{t(r.period.confirmed?'cyConfirmed':'cyUnknown')}} · {{t('cyGap')}} · {{t(r.period.gap==='complete'?'cyComplete':r.period.gap==='missing'?'cyMissing':'cyUncertain')}}</small>
    <p v-if="r.period.notes">{{t('cyNotes')}} · {{r.period.notes}}</p>
    <p v-if="r.period.summary">{{t('cySummary')}} · {{r.period.summary}}</p>
   </template>
   <div class="row wrap">
    <button v-if="r.voided" class="outline" data-test="mr-restore" :disabled="busy" @click="open('restore',r)">{{t('psAction_restore')}}</button>
    <template v-else>
     <button class="outline" data-test="mr-edit" :disabled="busy" @click="open('edit',r)">{{t('psAction_edit')}}</button>
     <button v-if="Object.keys(book.targets).some(k=>!r.links.includes(k))" class="outline" :disabled="busy" @click="open('link',r)">{{t('psAction_link')}}</button>
     <button class="link" data-test="mr-void" :disabled="busy" @click="open('void',r)">{{t('psAction_void')}}</button>
    </template>
   </div>
   <div v-for="key in r.links" :key="key" class="row wrap">{{label(key)}}
    <button v-if="!r.voided" class="link" :disabled="busy" @click="open('unlink',r,key)">{{t('psAction_unlink')}}</button>
   </div>
   <details>
    <summary>{{t('psHistory')}} · {{r.history.length}}</summary>
    <div v-for="{at,edit} in r.history" :key="edit.operation" class="revision">
     <strong>{{t('psAction_'+edit.action)}} · {{new Date(at).toLocaleString()}}</strong>
     <p v-if="edit.reason">{{edit.reason}}</p>
     <template v-if="edit.period">
      <p>{{range(edit.period)}} · {{t(edit.period.confirmed?'cyConfirmed':'cyUnknown')}} · {{t(edit.period.gap==='complete'?'cyComplete':edit.period.gap==='missing'?'cyMissing':'cyUncertain')}}</p>
      <p>{{edit.period.notes}}</p><p>{{edit.period.summary}}</p>
     </template>
     <p v-if="edit.target&&(edit.action==='link'||edit.action==='unlink')">{{label(edit.target)}}</p>
    </div>
   </details>
  </article>
 </template>
</section>
</template>

<style scoped>
.mr,.mr>*{min-width:0;overflow-wrap:anywhere}
.mr .panel{background:var(--sub);border-radius:20px;padding:10px;min-width:0}
.fields{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(205px,100%),1fr));align-items:end;gap:10px}
.mr .field,.mr .field>*{min-width:0;width:100%}
.mr p{white-space:pre-wrap;margin:0}
.mr img{max-width:100%;max-height:44vh;object-fit:contain}
.mr summary{cursor:pointer;padding:8px 0}
.revision{padding:10px 0;border-top:1px solid var(--line)}
.mr button{height:auto;min-height:36px;white-space:normal;max-width:100%}
</style>
