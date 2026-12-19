<script setup lang="ts">
import {computed,inject,type ComputedRef} from 'vue'
import {useI18n} from 'vue-i18n'
import type {MedicationRecord} from './medication'
const props=defineProps<{relation:string}>()
const {t,locale}=useI18n()
const context=inject<{index:ComputedRef<Map<string,MedicationRecord[]>>,open:(id:string)=>void}>('medLinks')
const records=computed(()=>context?.index.value.get(props.relation)??[])
</script>
<template>
<div v-if="records.length" class="row wrap">
 <small>{{t('medLog')}}</small>
 <button v-for="c in records" :key="c.id" type="button" class="link" data-test="med-backlink" @click="context?.open(c.id)">{{t(c.row.kind)}} · {{new Date(c.row.date+'T12:00Z').toLocaleDateString(locale,{timeZone:'UTC'})}} {{c.row.time}} · {{c.row.name}}</button>
</div>
</template>
