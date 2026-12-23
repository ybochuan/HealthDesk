<script setup lang="ts">
import {useI18n} from 'vue-i18n'
import {Check} from 'lucide-vue-next'
defineProps<{theme?:'system'|'light'|'dark'}>()
const {t}=useI18n()
const modes=['system','light','dark'] as const
</script>
<template>
 <div class="sc-theme-grid" role="list" :aria-label="t('settingsCenterThemePreview')">
  <div v-for="mode in modes" :key="mode" class="sc-theme-preview" role="listitem" :data-test="'sc-theme-preview-'+mode" :data-selected="theme===mode"
   :aria-label="t('settingsCenterTheme_'+mode)+(theme===mode?' · '+t('settingsCenterSelected'):'')">
   <div class="sc-theme-mini" :class="'mode-'+mode" aria-hidden="true"><div class="sc-theme-mini-nav"><i/><i/><i/><i/></div><div class="sc-theme-mini-main"><i/><i/><div><i/><i/><i/></div></div></div>
   <span class="sc-theme-label">{{t('settingsCenterTheme_'+mode)}}<Check v-if="theme===mode" :size="16" aria-hidden="true"/></span>
  </div>
 </div>
</template>
