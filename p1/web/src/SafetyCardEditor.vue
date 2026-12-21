<script setup lang="ts">
import { computed, reactive, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { cardDraft, validCard, type CardEvidence, type SafetyCard } from './safetyCard'
const props = defineProps<{ card?: SafetyCard; evidence: CardEvidence[]; busy: boolean }>()
const emit = defineEmits<{ save: [card: SafetyCard, reason: string]; cancel: [] }>()
const { t } = useI18n()
const form = reactive(cardDraft(props.card))
const reason = ref('')
const attempted = ref(false)
const unchanged = computed(() => !!props.card && JSON.stringify(form) === JSON.stringify(cardDraft(props.card)))
function save() {
  attempted.value = true
  if (!validCard(form) || (props.card && (!reason.value.trim() || unchanged.value))) return
  emit('save', cardDraft(form), reason.value)
}
</script>

<template>
  <fieldset class="sc-editor" :disabled="busy" data-test="sc-editor">
    <legend>{{ t('scTitle') }}</legend>
    <div class="sc-row">
      <strong>{{ t('scContacts') }}</strong>
      <button type="button" class="outline" data-test="sc-add-contact" :disabled="form.contacts.length >= 10"
        @click="form.contacts.push({ name:'', relationship:'', phone:'' })">{{ t('scAddContact') }}</button>
    </div>
    <div v-for="(c,i) in form.contacts" :key="i" class="sc-entry">
      <label class="field">{{ t('scName') }}<input v-model="c.name" maxlength="80" data-test="sc-name" /></label>
      <label class="field">{{ t('scRelation') }}<input v-model="c.relationship" maxlength="60" /></label>
      <label class="field">{{ t('scPhone') }}<input v-model="c.phone" type="tel" maxlength="48" data-test="sc-phone" /></label>
      <button type="button" class="link" @click="form.contacts.splice(i,1)">{{ t('scRemoveContact') }}</button>
    </div>
    <div class="sc-row">
      <strong>{{ t('scAllergies') }}</strong>
      <button type="button" class="outline" data-test="sc-add-allergy" :disabled="form.allergies.length >= 32"
        @click="form.allergies.push({substance:'',source:'',evidence:'',confirmed:false})">{{ t('scAddAllergy') }}</button>
    </div>
    <small>{{ t('scManual') }}</small>
    <div v-for="(a,i) in form.allergies" :key="i" class="sc-entry">
      <label class="field">{{ t('scSubstance') }}<input v-model="a.substance" maxlength="120" data-test="sc-substance" @input="a.confirmed=false" /></label>
      <label class="field">{{ t('scSource') }}<input v-model="a.source" maxlength="240" data-test="sc-source" @input="a.confirmed=false" /></label>
      <label v-if="evidence.length || a.evidence" class="field">{{ t('scEvidence') }}
        <select v-model="a.evidence" data-test="sc-evidence" @change="a.confirmed=false">
          <option value="">{{ t('scNoFile') }}</option>
          <option v-if="a.evidence && !evidence.some(f => f.id === a.evidence)" :value="a.evidence">{{ t('scUnavailable') }}</option>
          <option v-for="f in evidence.filter(f => f.current || f.id === a.evidence)" :key="f.id" :value="f.id">
            {{ f.current ? '' : t('scArchived') }} {{ f.name }} · {{ f.digest.slice(0,10) }}
          </option>
        </select>
      </label>
      <label><input type="checkbox" v-model="a.confirmed" data-test="sc-confirmed" /> {{ t('scConfirmed') }}</label>
      <button type="button" class="link" @click="form.allergies.splice(i,1)">{{ t('scRemoveAllergy') }}</button>
    </div>
    <label class="field">{{ t('scNotes') }}<textarea v-model="form.notes" data-test="sc-notes" maxlength="1000" rows="3" /></label>
    <label v-if="card" class="field">{{ t('psReason') }}<input v-model="reason" data-test="sc-reason" maxlength="120" /></label>
    <p v-if="attempted && (!validCard(form) || (card && (!reason.trim() || unchanged)))" role="alert" data-test="sc-invalid">
      {{ t(unchanged ? 'psInvalid' : 'scInvalid') }}
    </p>
    <div class="sc-row">
      <button type="button" class="primary" data-test="sc-save" @click="save">{{ t('psApply') }}</button>
      <button type="button" class="link" @click="emit('cancel')">{{ t('cancel') }}</button>
    </div>
  </fieldset>
</template>

<style scoped>
.sc-editor,.sc-entry { display:grid; gap:10px; min-width:0; padding:10px; }
.sc-editor { background:var(--sub); border:0; border-radius:20px; margin:0; }
.sc-entry { border-radius:10px; background:var(--card); }
.sc-row { display:flex; flex-wrap:wrap; align-items:center; justify-content:space-between; gap:8px; }
.sc-editor input[type="checkbox"] { width:16px; height:16px; vertical-align:middle; }
.sc-editor select { width:100%; min-width:0; }
.sc-editor small { color:var(--muted); }
</style>
