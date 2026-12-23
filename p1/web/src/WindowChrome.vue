<script setup lang="ts">
import {computed,nextTick,onBeforeUnmount,onMounted,ref,watch} from 'vue'
import {useI18n} from 'vue-i18n'
import {BookOpen,Copy,Database,Ellipsis,LockKeyhole,Minus,Settings,Square,X} from 'lucide-vue-next'
import BrandMark from './BrandMark.vue'
const props=withDefaults(defineProps<{memberActions?:boolean,maximized?:boolean,busy?:boolean}>(),{memberActions:false,maximized:false,busy:false})
const emit=defineEmits<{drag:[];'toggle-maximize':[];minimize:[];close:[];reference:[];backup:[];preferences:[];lock:[]}>()
const {t}=useI18n({useScope:'local',messages:{
 zh:{label:'工作台窗口栏',quick:'成员快捷操作',more:'更多操作',reference:'医学参考库',backup:'加密备份',preferences:'偏好设置',lock:'锁定',min:'最小化',max:'最大化',restore:'还原',close:'关闭'},
 en:{label:'Workspace title bar',quick:'Member actions',more:'More actions',reference:'Medical reference',backup:'Encrypted backup',preferences:'Preferences',lock:'Lock',min:'Minimize',max:'Maximize',restore:'Restore',close:'Close'}
}})
const actions=[
 {key:'reference',id:'medical-reference-open',icon:BookOpen,run:()=>emit('reference')},
 {key:'backup',id:'workspace-backup',icon:Database,run:()=>emit('backup')},
 {key:'preferences',id:'workspace-settings',icon:Settings,run:()=>emit('preferences')},
 {key:'lock',id:'workspace-lock',icon:LockKeyhole,run:()=>emit('lock')}
] as const
const narrowQuery='(max-width: 760px)'
const media=typeof window==='undefined'?null:window.matchMedia(narrowQuery)
const narrow=ref(media?.matches??false),open=ref(false),more=ref<HTMLButtonElement>(),group=ref<HTMLElement>()
function resized(){narrow.value=media?.matches??false;open.value=false}
function outside(e:PointerEvent){if(!group.value?.contains(e.target as Node))open.value=false}
onMounted(()=>{media?.addEventListener('change',resized);document.addEventListener('pointerdown',outside)})
onBeforeUnmount(()=>{media?.removeEventListener('change',resized);document.removeEventListener('pointerdown',outside)})
watch(()=>props.memberActions,()=>{open.value=false},{flush:'sync'})
const maxLabel=computed(()=>t(props.maximized?'restore':'max'))
function drag(e:MouseEvent){if(e.button===0&&e.detail<=1)emit('drag')}
function toggle(){if(!props.busy)emit('toggle-maximize')}
function dismiss(){if(!open.value)return;open.value=false;more.value?.focus()}
function menuEscape(e:KeyboardEvent){if(open.value){e.stopPropagation();e.preventDefault();dismiss()}}
function choose(action:typeof actions[number]){if(!props.memberActions)return;dismiss();action.run()}
function toggleMenu(){open.value=!open.value;if(open.value)void nextTick(()=>group.value?.querySelector<HTMLButtonElement>('.quick-list button')?.focus())}
function focusOut(e:FocusEvent){if(!group.value?.contains(e.relatedTarget as Node|null))open.value=false}
</script>
<template>
 <div class="window-chrome" data-test="window-chrome" role="group" :aria-label="t('label')">
  <BrandMark class="chrome-brand"/>
  <div class="chrome-drag" data-test="chrome-drag" aria-hidden="true" @mousedown.self="drag" @dblclick.left.self="toggle"/>
  <div v-if="memberActions" ref="group" class="quick-group" @focusout="focusOut" @keydown.esc="menuEscape">
   <button v-if="narrow" ref="more" type="button" class="wc-button quick-more" data-test="chrome-more" :aria-label="t('more')" :title="t('more')" :aria-expanded="open" :aria-controls="open?'hd-chrome-actions':undefined" @click="toggleMenu"><span class="wc-glyph"><Ellipsis :size="17" aria-hidden="true"/></span></button>
   <div v-if="!narrow||open" id="hd-chrome-actions" class="quick-list" :class="{'quick-pop':narrow}" role="group" :aria-label="t('quick')">
    <button v-for="action in actions" :key="action.key" class="wc-button" type="button" :aria-label="t(action.key)" :title="t(action.key)" :data-test="action.id" @click="choose(action)">
     <span class="wc-glyph"><component :is="action.icon" :size="17" :stroke-width="1.7" aria-hidden="true"/></span><span v-if="narrow">{{t(action.key)}}</span>
    </button>
   </div>
  </div>
  <div class="system-group">
   <button class="wc-button" type="button" data-test="chrome-minimize" :title="t('min')" :aria-label="t('min')" @click="emit('minimize')"><span class="wc-glyph"><Minus :size="14" :stroke-width="1.5" aria-hidden="true"/></span></button>
   <button class="wc-button" type="button" data-test="chrome-maximize" :disabled="busy" :title="maxLabel" :aria-label="maxLabel" @click="toggle"><span class="wc-glyph max-glyph" :class="{restored:maximized}"><Square class="square" :size="12" :stroke-width="1.5" aria-hidden="true"/><Copy class="copy" :size="13" :stroke-width="1.5" aria-hidden="true"/></span></button>
   <button class="wc-button wc-close" type="button" data-test="chrome-close" :title="t('close')" :aria-label="t('close')" @click="emit('close')"><span class="wc-glyph"><X :size="14" :stroke-width="1.5" aria-hidden="true"/></span></button>
  </div>
 </div>
</template>
<style scoped src="./window-controls.css"></style>
<style scoped>
.window-chrome{box-sizing:border-box;display:flex;align-items:center;position:relative;z-index:5;flex:none;width:100%;height:var(--hd-chrome-h,36px);padding:0 5px 0 16px;background:var(--card,#fff);box-shadow:inset 0 -1px var(--rule,#ededee);user-select:none}
.chrome-brand{flex:0 1 125px;height:24px;overflow:hidden;pointer-events:none}
.chrome-brand :deep(img){width:125px;height:auto}
.chrome-drag{align-self:stretch;flex:1 1 32px;min-width:0}
.quick-group{position:relative;display:flex;align-items:center;margin-right:5px;padding-right:5px}
.quick-group:after{position:absolute;right:0;top:8px;bottom:8px;width:1px;background:var(--rule,#ddd);content:''}
.quick-list,.system-group{display:flex;align-items:center}
.quick-list .wc-button,.quick-more{width:36px;height:36px}
.system-group>.wc-button{width:46px;height:36px}
.quick-pop{position:absolute;z-index:1;top:calc(100% + 3px);right:0;width:max-content;max-width:calc(100vw - 20px);display:grid;padding:4px;background:var(--card,#fff);border:1px solid var(--edge,#ddd);border-radius:10px;box-shadow:0 4px 16px #0002}
.quick-pop .wc-button{width:100%;padding:0 10px;gap:8px;justify-content:flex-start;border-radius:6px;white-space:nowrap}
.max-glyph{position:relative;width:14px;height:14px}
.max-glyph svg{position:absolute;transition:opacity 150ms ease}
.max-glyph .copy,.max-glyph.restored .square{opacity:0}
.max-glyph.restored .copy{opacity:1}
@media(prefers-reduced-motion:reduce){.max-glyph svg{transition:none}}
@media print{.window-chrome{display:none}}
</style>
