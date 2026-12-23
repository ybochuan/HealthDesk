<script setup lang="ts">
import {useI18n} from 'vue-i18n'
import { ChevronRight, Info, ShieldCheck, SlidersHorizontal } from 'lucide-vue-next'
import type {SettingDescriptor} from './settings-registry'
defineProps<{row:SettingDescriptor, actionable:boolean, statusKey:string, highlighted?:boolean,detailKey?:string}>()
const emit=defineEmits<{open:[id:string]}>()
const {t}=useI18n()
</script>
<template>
 <div class="sc-row" :class="{'sc-highlight':highlighted}" :data-test="'sc-row-'+row.id" tabindex="-1">
  <span class="sc-row-icon"><ShieldCheck v-if="row.scope==='private'" :size="16" aria-hidden="true"/><Info v-else-if="row.control==='status'" :size="16" aria-hidden="true"/><SlidersHorizontal v-else :size="16" aria-hidden="true"/></span>
  <div class="sc-row-label"><strong>{{t(row.labelKey)}}</strong><small v-if="detailKey">{{t(detailKey)}}</small></div>
  <div class="sc-row-control">
   <slot name="control">
    <button v-if="actionable" type="button" class="sc-action" :data-test="'sc-action-'+row.id" :aria-label="t(row.labelKey)+' · '+t('settingsCenterOpen')" @click="emit('open',row.id)">{{t('settingsCenterOpen')}}<ChevronRight :size="14" aria-hidden="true"/></button>
    <span v-else class="sc-state">{{t(statusKey)}}</span>
   </slot>
  </div>
 </div>
</template>
