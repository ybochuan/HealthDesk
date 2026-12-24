<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import {useI18n} from 'vue-i18n'
import {Search,ChevronRight,RefreshCw} from 'lucide-vue-next'
import SettingsNav from './SettingsNav.vue'
import SettingsGroup from './SettingsGroup.vue'
import SettingsRow from './SettingsRow.vue'
import SettingsThemePreview from './SettingsThemePreview.vue'
import copy from './settings-center-messages.ts'
import {availableSettingsSections,visibleSettings,findSettings,canOpenExisting,normalizeSettingsQuery,type SettingSectionId,type SettingDescriptor,type SettingCapability,type SettingScope} from './settings-registry'
import './settings-center.css'

const props=withDefaults(defineProps<{
 capabilities:SettingCapability
 contextEpoch:number
 initialSection?:SettingSectionId
 compact?:boolean
 theme?:'system'|'light'|'dark'
 currentVersion?:string
 programLastCheck?:import('./program-update').CheckReceipt|null
 connectedTargets?:readonly string[]
 controlledRows?:readonly string[]
 navigationBlocked?:boolean
 interactiveTheme?:boolean
}>(),{initialSection:'general',compact:false,connectedTargets:()=>[],controlledRows:()=>[],navigationBlocked:false,interactiveTheme:false})
const emit=defineEmits<{back:[];'open-existing':[id:string];'update:theme':[theme:'system'|'light'|'dark'];'section-change':[section:SettingSectionId]}>()
const {t,locale}=useI18n()
const query=ref(''),active=ref<SettingSectionId>(props.initialSection),highlight=ref('')
const content=ref<HTMLElement>(),title=ref<HTMLElement>(),nav=ref<InstanceType<typeof SettingsNav>>()
const rows=computed(()=>visibleSettings(props.capabilities))
const matches=computed(()=>findSettings(query.value,locale.value==='en'?'en':'zh',props.capabilities))
const searching=computed(()=>normalizeSettingsQuery(query.value)!=='')
const sections=computed(()=>availableSettingsSections(props.capabilities))
const section=computed(()=>sections.value.find(s=>s.id===active.value)??sections.value[0])
const groupDefs:Record<SettingSectionId,readonly [string,SettingScope,readonly string[]][]>={
 general:[['basic','local',['language','startPage']],['window','local',['restoreWindow','autoStart','closeBehavior']]],
 appearance:[['theme','local',['theme']],['display','local',['density','textScale','reducedMotion']],['workspace','member',['memberView','memberCards','bodyVisible','navOrder']]],
 family:[['account','account',['accountInfo','password']],['household','account',['members','cabinet']]],
 privacy:[['lock','local',['autoLock','osLock']],['private','private',['privatePolicy','privateCredentials']],['network','local',['networkOverview','p4Pause']]],
 notifications:[['delivery','member',['master','inAppOnly']],['reminders','member',['follow','followTime','routine','routineMode','doseRules']],['reminderStatus','member',['preview','retry']]],
 data:[['memberData','member',['memberBackup','memberExport','lastBackup']],['familyData','account',['familyBackup','cabinetBackup','recovery','storage','verifyBackup']],['storage','local',['clearCache']]],
 devices:[['importing','account',['offlineImport','bindings']],['importing','member',['receipts']],['ocr','local',['ocrStatus','ocrAccel','ocrTest']]],
 reference:[['referenceInfo','local',['browse','status']],['referenceUpdate','local',['check','install','rollback']]],
 update:[['programInfo','local',['version','channel','lastAttempt']],['programActions','local',['check','download','install']]],
 weather:[['publicWeather','local',['preferences']]],
 ai:[['modelConfig','account',['services']]],
 about:[['identity','local',['identity','project']],['notice','local',['privacy','terms','medical','notices']],['diagnostics','local',['selfTest','errors','diagnostics']]],
}
const groups=computed(()=>groupDefs[active.value].map(([key,scope,suffixes],index)=>({
 key:key+'-'+index,title:'settingsCenterBlock_'+key,scope,
 rows:suffixes.map(suffix=>rows.value.find(row=>row.id===active.value+'.'+suffix)).filter((r):r is SettingDescriptor=>r!==undefined)
})).filter(g=>g.rows.length))
function detail(row:SettingDescriptor){const key='settingsCenterDetails_'+row.id.replaceAll('.','_');return copy[key]?key:undefined}
function actionable(row:SettingDescriptor){return props.connectedTargets.includes(row.id)&&canOpenExisting(row,props.capabilities)}
function status(row:SettingDescriptor){
 if(row.status==='reserved')return 'settingsCenterReserved'
 if(row.status==='new'||row.status==='existing-rework')return 'settingsCenterPending'
 if(row.control==='status'||row.status==='policy')return 'settingsCenterReadOnly'
 if(row.scope==='account'&&!props.capabilities.familyReady)return 'settingsCenterNeedFamily'
 if(row.gate.startsWith('signed-out')&&(props.capabilities.signedIn||props.capabilities.familyReady))return 'settingsCenterSignOut'
 return 'settingsCenterPending'
}
function open(id:string){const target=rows.value.find(r=>r.id===id);if(target&&actionable(target))emit('open-existing',id)}
function changeQuery(value:string){if(props.navigationBlocked)return;query.value=value;highlight.value='';if(value.trim())content.value?.scrollTo({top:0})}
function select(id:SettingSectionId){if(props.navigationBlocked||!sections.value.some(s=>s.id===id))return;active.value=id;query.value='';highlight.value='';void nextTick(()=>{content.value?.scrollTo({top:0});title.value?.focus({preventScroll:true})})}
function choose(row:SettingDescriptor){if(props.navigationBlocked||!rows.value.includes(row))return
 active.value=row.section;query.value='';highlight.value=row.id
 void nextTick(()=>{
  // Descendant only: never focus a stale result in another workspace.
  if(highlight.value!==row.id||!rows.value.includes(row))return
  const target=content.value?.querySelector<HTMLElement>('[data-test="sc-row-'+row.id+'"]')
  if(target){target.scrollIntoView({block:'nearest'});target.focus({preventScroll:true})}
  else title.value?.focus({preventScroll:true})
 })
}
function enterSearch(){const first=matches.value[0];if(first)choose(first)}
function resetContext(){query.value='';highlight.value='';active.value=props.initialSection;void nextTick(()=>content.value?.scrollTo({top:0}))}
watch(()=>props.contextEpoch,resetContext,{flush:'sync'})
watch(()=>[props.capabilities.signedIn,props.capabilities.familyReady],(now,before)=>{
 if(now.some((value,index)=>value!==before[index]))resetContext()
},{flush:'sync'})
// A local capability refresh is not an account transition. Keep the active
// section (especially an update-status read failure), but never retain a
// now-unauthorized highlighted result or focus target.
watch(rows,next=>{
 if(!sections.value.some(s=>s.id===active.value))active.value='general'
 if(highlight.value&&!next.some(r=>r.id===highlight.value)){
  highlight.value='';void nextTick(()=>title.value?.focus({preventScroll:true}))
 }
},{flush:'sync'})
watch([active,searching],([id,search])=>{if(!search)emit('section-change',id)},{flush:'post',immediate:true})
watch(()=>props.initialSection,id=>select(id),{flush:'post'})
defineExpose({focusTitle:()=>title.value?.focus({preventScroll:true})})
</script>
<template>
 <section class="hd-settings" :class="{'sc-compact':compact}" data-test="settings-center" :aria-label="t('settingsCenterTitle')">
  <div class="sc-layout">
   <SettingsNav ref="nav" :sections="sections" :active="active" :query="query" :blocked="navigationBlocked" @back="emit('back')" @select="select" @update:query="changeQuery" @search-enter="enterSearch"/>
   <div ref="content" class="sc-scroll" data-test="sc-content" role="region" :aria-label="t('settingsCenterTitle')">
    <div class="sc-page">
     <template v-if="searching">
      <h1 ref="title" tabindex="-1" data-test="sc-title">{{t('settingsCenterSearchResults')}}</h1>
      <div v-if="matches.length" class="sc-results">
       <button v-for="row in matches" :key="row.id" type="button" class="sc-result" :data-test="'sc-result-'+row.id" @click="choose(row)">
        <Search :size="16" aria-hidden="true"/><span><strong>{{t(row.labelKey)}}</strong><small>{{t('settingsCenterSection_'+row.section)}} · {{t('settingsCenterScope_'+row.scope)}}</small></span><ChevronRight :size="15" aria-hidden="true"/>
       </button>
      </div><p v-else class="sc-empty" data-test="sc-no-results" role="status">{{t('settingsCenterNoResults')}}</p>
     </template>
     <template v-else>
      <div class="sc-page-head" :data-test="'sc-section-'+section.id">
       <h1 ref="title" tabindex="-1" data-test="sc-title">{{t(section.labelKey)}}</h1>
       <p>{{t('settingsCenterIntro_'+section.id)}}</p>
      </div>
      <slot name="section-intro" :section="section.id"/>
      <div v-if="section.id==='update'" class="sc-update-card" data-test="sc-update-status" :data-enabled="capabilities.programUpdates">
       <span class="sc-update-icon"><RefreshCw :size="22" aria-hidden="true"/></span>
       <div class="sc-update-copy"><small>{{t('settingsCenterCurrentVersion')}}</small><strong>{{currentVersion||t('settingsCenterVersionUnavailable')}}</strong>
        <p>{{t(!currentVersion?'settingsCenterUpdateUnknownNote':!capabilities.programUpdates?'settingsCenterUpdateDisabledNote':capabilities.signedIn||capabilities.familyReady?'settingsCenterUpdateSignOutNote':'settingsCenterUpdateReadyNote')}}</p>
        <p v-if="programLastCheck" class="sc-update-meta" data-test="sc-program-last-check">{{t('appUpdateCheckThisRun')}} · {{new Date(programLastCheck.at).toLocaleString(locale==='zh'?'zh-CN':'en-US')}} · {{t('appUpdateCheckOutcome_'+programLastCheck.outcome)}}</p></div>
       <span class="sc-update-badge">{{t(!currentVersion?'settingsCenterVersionUnavailable':capabilities.programUpdates?'settingsCenterUpdateEnabled':'settingsCenterUpdateDisabled')}}</span>
      </div>
      <SettingsGroup v-for="group in groups" :key="group.key" :title="t(group.title)" :scope="group.scope">
       <template v-for="row in group.rows" :key="row.id">
        <SettingsRow :row="row" :actionable="actionable(row)" :status-key="status(row)" :detail-key="detail(row)" :highlighted="highlight===row.id" @open="open">
         <template v-if="controlledRows.includes(row.id)" #control><slot name="row-control" :row="row"/></template>
        </SettingsRow>
        <slot name="row-extra" :row="row"/>
        <SettingsThemePreview v-if="row.id==='appearance.theme'" :theme="theme" :interactive="interactiveTheme" @choose="emit('update:theme',$event)"/>
       </template>
      </SettingsGroup>
      <slot name="section-footer" :section="section.id"/>
      <p v-if="!groups.length" class="sc-empty" role="status">{{t('settingsCenterReserved')}}</p>
     </template>
    </div>
   </div>
  </div>
 </section>
</template>
