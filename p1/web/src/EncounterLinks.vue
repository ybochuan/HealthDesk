<script setup lang="ts">
import {computed,inject,type ComputedRef} from 'vue'
import {useI18n} from 'vue-i18n'
import type {EncounterRecord} from './encounter'
const props=defineProps<{relation:string,disabled?:boolean}>()
const {t,locale}=useI18n()
const context=inject<{index:ComputedRef<Map<string,EncounterRecord[]>>,open:(id:string)=>void}>('encounterLinks')
const records=computed(()=>context?.index.value.get(props.relation)??[])
</script>
<template>
<div v-if="records.length" class="row wrap">
 <small>{{t('encounter')}}</small>
 <button v-for="c in records" :key="c.id" type="button" class="link" data-test="enc-backlink" :disabled="disabled" @click="context?.open(c.id)">{{new Date(c.row.date+'T12:00Z').toLocaleDateString(locale,{timeZone:'UTC'})}} · {{c.row.hospital}} {{c.row.department}}</button>
</div>
</template>
