<script setup lang="ts">
import {inject,ref,onMounted} from 'vue'
import {useI18n} from 'vue-i18n'
import {invoke} from '@tauri-apps/api/core'
import type {Target} from './p4-weather-history'
import {historyWords} from './p4-weather-history-messages'
defineProps<{record:Target,disabled?:boolean}>()
const open=inject<((v:Target)=>void)|undefined>('weatherContext',undefined)
const {locale}=useI18n()
const available=ref(false)
onMounted(async()=>{
 if(!open)return
 try{available.value=(await invoke<{read:boolean}>('p4_weather_history_available'))?.read===true}catch{/* no capability */}
})
</script>
<template>
 <button v-if="available&&open" type="button" class="outline" data-test="w12-context" :disabled="disabled" @click="open(record)">{{historyWords[locale==='zh'?'zh':'en'].reverse}}</button>
</template>
