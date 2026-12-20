<script setup lang="ts">
defineProps<{ collapsible?: boolean; iconOnly?: boolean }>()
const asset = import.meta.env.BASE_URL + 'brand/'
</script>

<template>
 <span class="brand-mark" :class="{'brand-mark--collapsible': collapsible, 'brand-mark--icon-only': iconOnly}" role="img" aria-label="HealthDesk">
  <img class="brand-mark__light" :src="asset + 'brand-lockup.svg'" alt="" width="172" height="34" draggable="false">
  <img class="brand-mark__dark" :src="asset + 'brand-lockup-dark.svg'" alt="" width="172" height="34" draggable="false">
  <img v-if="collapsible || iconOnly" class="brand-mark__compact" :src="asset + 'brand-heart.svg'" alt="" width="34" height="29" draggable="false">
 </span>
</template>

<style>
.brand-mark{display:inline-flex;align-items:center;min-width:0;max-width:100%;height:35px}
.brand-mark img{width:clamp(125px,14vw,166px);height:auto;max-width:100%;object-fit:contain}
.brand-mark .brand-mark__dark,.brand-mark .brand-mark__compact{display:none}
:root[theme-mode=dark] .brand-mark .brand-mark__light{display:none}
:root[theme-mode=dark] .brand-mark:not(.brand-mark--icon-only) .brand-mark__dark{display:block}
#app.fold .brand-mark--collapsible :is(.brand-mark__light,.brand-mark__dark){display:none}
#app.fold .brand-mark--collapsible .brand-mark__compact{display:block;width:34px}
.brand-mark.brand-mark--icon-only{height:26px;flex:none}
.brand-mark.brand-mark--icon-only :is(.brand-mark__light,.brand-mark__dark){display:none}
.brand-mark.brand-mark--icon-only .brand-mark__compact{display:block;width:26px}
</style>
