<script setup lang="ts">
import {useId} from 'vue'
import {useI18n} from 'vue-i18n'
import type {SettingScope} from './settings-registry'
defineProps<{title:string,scope:SettingScope}>()
const id='sc-group-'+useId()
const {t}=useI18n()
</script>
<template>
 <section class="sc-group" :aria-labelledby="id">
  <div class="sc-group-head"><h2 :id="id">{{title}}</h2><span class="sc-scope">{{t('settingsCenterScope_'+scope)}}</span></div>
  <div class="sc-group-inner"><slot/></div>
 </section>
</template>
