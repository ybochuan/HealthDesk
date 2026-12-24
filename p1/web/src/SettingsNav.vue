<script setup lang="ts">
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { ArrowLeft, Search, X, Settings2, Palette, UsersRound, ShieldCheck, Bell, DatabaseBackup, Smartphone, BookOpen, RefreshCw, Info, CloudSun, Cpu } from 'lucide-vue-next'
import { type SettingsSection,type SettingSectionId } from './settings-registry'
const props=defineProps<{sections:readonly SettingsSection[];active:SettingSectionId,query:string;blocked?:boolean}>()
const emit=defineEmits<{back:[]; select:[id:SettingSectionId]; 'update:query':[query:string]; 'search-enter':[]}>()
const {t}=useI18n()
const search=ref<HTMLInputElement>()
const icons={general:Settings2,appearance:Palette,family:UsersRound,privacy:ShieldCheck,notifications:Bell,data:DatabaseBackup,devices:Smartphone,reference:BookOpen,update:RefreshCw,about:Info,weather:CloudSun,ai:Cpu}
const groups=computed(()=>['application','account','data','support'].map(group=>({group,sections:props.sections.filter(s=>s.group===group)})))
function clear(){emit('update:query','');search.value?.focus()}
function select(e:Event){const id=(e.target as HTMLSelectElement).value;const match=props.sections.find(s=>s.id===id);if(match)emit('select',match.id)}
defineExpose({focusSearch:()=>search.value?.focus({preventScroll:true})})
</script>
<template>
 <div class="sc-sidebar">
  <button type="button" class="sc-back" data-test="sc-back" :disabled="blocked" @click="emit('back')"><ArrowLeft :size="16" aria-hidden="true"/>{{t('settingsCenterBack')}}</button>
  <div class="sc-nav-title">{{t('settingsCenterTitle')}}</div>
  <div class="sc-search">
   <Search :size="16" aria-hidden="true"/>
   <input ref="search" type="search" data-test="sc-search" :disabled="blocked" autocomplete="off" :aria-label="t('settingsCenterSearch')" :placeholder="t('settingsCenterSearch')" :value="query"
    @input="emit('update:query',($event.target as HTMLInputElement).value)" @keydown.esc.stop.prevent="clear" @keydown.enter.prevent="emit('search-enter')">
   <button v-if="query" :disabled="blocked" class="sc-clear" type="button" :aria-label="t('settingsCenterClear')" :title="t('settingsCenterClear')" @click="clear"><X :size="15" aria-hidden="true"/></button>
  </div>
  <select class="sc-mobile-category" data-test="sc-mobile-category" :disabled="blocked" :aria-label="t('settingsCenterCategory')" :value="active" @change="select">
   <option v-for="section in sections" :key="section.id" :value="section.id">{{t(section.labelKey)}}</option>
  </select>
  <nav class="sc-nav" :aria-label="t('settingsCenterSettingsNav')">
   <template v-for="group in groups" :key="group.group">
    <div class="sc-nav-group">{{t('settingsCenterGroup_'+group.group)}}</div>
    <button v-for="section in group.sections" :key="section.id" type="button" class="sc-nav-button" :disabled="blocked" :class="{active:active===section.id&&!query.trim()}" :aria-current="active===section.id&&!query.trim()?'page':undefined" :data-test="'sc-nav-'+section.id" @click="emit('select',section.id)">
     <component :is="icons[section.id]" :size="18" aria-hidden="true"/><span>{{t(section.labelKey)}}</span>
    </button>
   </template>
  </nav>
 </div>
</template>
