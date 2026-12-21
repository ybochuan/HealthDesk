<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import type { CardEvidence, SafetyCard } from './safetyCard'
const props = defineProps<{ card: SafetyCard; evidence?: CardEvidence[] }>()
const emit = defineEmits<{ preview: [item: CardEvidence] }>()
const { t } = useI18n()
function original(id: string) {
  return props.evidence?.filter(f => f.id === id) ?? []
}
</script>

<template>
  <div class="safety-summary" data-test="sc-view">
    <section v-if="card.contacts.length">
      <strong>{{ t('scContacts') }}</strong>
      <p v-for="(c,i) in card.contacts" :key="i">{{ c.name }}<span v-if="c.relationship"> · {{ c.relationship }}</span> · <bdi>{{ c.phone }}</bdi></p>
    </section>
    <section v-if="card.allergies.length">
      <strong>{{ t('scAllergies') }}</strong>
      <div v-for="(a,i) in card.allergies" :key="i">
        <p>{{ a.substance }} · {{ a.source }}</p>
        <template v-if="a.evidence && evidence">
          <button v-for="file in original(a.evidence)" :key="file.id" type="button" class="link" data-test="sc-evidence-open" @click="emit('preview',file)">
            {{ t(file.current ? 'pvPreview' : 'scArchived') }} · {{ file.name }} · {{ file.digest.slice(0, 10) }}
          </button>
          <span class="small" v-if="!original(a.evidence).length">{{ t('scUnavailable') }}</span>
        </template>
      </div>
    </section>
    <section v-if="card.notes"><strong>{{ t('scNotes') }}</strong><p>{{ card.notes }}</p></section>
  </div>
</template>

<style scoped>
.safety-summary { display:grid; gap:10px; padding:10px; border-radius:20px; background:var(--sub); overflow-wrap:anywhere; }
.safety-summary section { padding:10px; border-radius:10px; background:var(--card); min-width:0; }
.safety-summary p { white-space:pre-wrap; margin:4px 0 0; }
.safety-summary button { text-align:start; white-space:normal; overflow-wrap:anywhere; height:auto; }
</style>
