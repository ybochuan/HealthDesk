<script setup lang="ts">
import {Minus, X} from 'lucide-vue-next'
import {useI18n} from 'vue-i18n'
const {t}=useI18n({useScope:'local',messages:{zh:{label:'窗口控制',min:'最小化',close:'关闭'},en:{label:'Window controls',min:'Minimize',close:'Close'}}})
const emit=defineEmits<{drag:[],minimize:[],close:[]}>()
// Explicit primary press: Tauri's automatic drag region also handles double-click,
// which would maximize the login surface. Buttons are siblings, never drag targets.
function drag(event:MouseEvent){if(event.button===0&&event.detail<=1)emit('drag')}
</script>
<template>
 <div class="auth-window-bar" role="group" :aria-label="t('label')" data-test="auth-window-bar">
  <div class="auth-drag" data-test="auth-drag" aria-hidden="true" @mousedown.self="drag"/>
  <button class="wc-button" type="button" data-test="auth-minimize" :title="t('min')" :aria-label="t('min')" @click="emit('minimize')"><span class="wc-glyph"><Minus :size="14" :stroke-width="1.5" aria-hidden="true"/></span></button>
  <button class="wc-button wc-close" type="button" data-test="auth-close" :title="t('close')" :aria-label="t('close')" @click="emit('close')"><span class="wc-glyph"><X :size="14" :stroke-width="1.5" aria-hidden="true"/></span></button>
 </div>
</template>
<style scoped src="./window-controls.css"></style>
<style scoped>
.auth-window-bar{display:flex;align-items:center;width:100%;height:32px;flex:none;background:var(--card,#fff);user-select:none}
.auth-drag{height:100%;min-width:0;flex:1}
.wc-button{width:40px;height:32px}
@media print{.auth-window-bar{display:none}}
</style>
