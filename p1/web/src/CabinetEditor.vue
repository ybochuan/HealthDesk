<script setup lang="ts">
import { computed, reactive, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { localDate } from './model'
import { directions, stockPreview, validLot, type Lot, type Movement } from './cabinet'
import CabinetLot from './CabinetLot.vue'
const props = defineProps<{ lot?: Lot; stock: boolean; busy: boolean }>()
const emit = defineEmits<{ cancel: []; save: [lot: Lot | undefined, movement: Movement | undefined, reason: string] }>()
const { t } = useI18n()
const today = localDate(new Date())
const form = reactive<Lot>(props.lot ? { ...props.lot } : {
  category:'medicine', name:'', owner:'', batch:'', purchased:'', opened:'', expires:'', location:'', unit:'', balance:'0',
})
const move = reactive<Movement>({ direction:'receive', amount:'', date:today })
const reason = ref('')
const review = ref(false)
const attempted = ref(false)
// The parent only switches base after an explicit conflict comparison. Keep changed
// metadata, but never carry an obsolete balance or unit over a newer revision.
watch(()=>props.lot,(next,prev)=>{
  if(!next||!prev)return
  for(const field of Object.keys(next) as (keyof Lot)[]){
    if (props.stock || field==='unit'||field==='balance'||form[field]===prev[field]) Object.assign(form,{[field]:next[field]})
  }
  review.value=false;attempted.value=false
})
const result = computed(() => stockPreview(form,move,today))
const valid = computed(() => (!props.lot || reason.value.trim()) && (props.stock ? !!result.value :
  validLot(form,today) && (!props.lot || JSON.stringify(form) !== JSON.stringify(props.lot))))
function submit() {
  attempted.value = true
  if (!valid.value || props.busy) return
  if (!review.value) { review.value = true; return }
  emit('save', props.stock ? undefined : { ...form }, props.stock ? { ...move } : undefined, reason.value)
}
</script>

<template>
  <fieldset class="lot-form" :disabled="busy" data-test="lot-editor">
    <legend>{{ t(stock ? 'psAction_stock' : lot ? 'lotEdit' : 'lotCreate') }}</legend>
    <template v-if="review">
      <CabinetLot :lot="form" />
      <p v-if="stock && result" data-test="lot-summary">{{ move.date }} · {{ t('lot_' + move.direction) }} · {{ move.amount }} {{ form.unit }}
        <br />{{ t('lotBalance') }} <strong>{{ form.balance }} → {{ result.after }} {{ form.unit }}</strong> · {{ t('lotDiff') }} {{ result.difference }}
      </p>
      <p v-if="reason">{{ t('psReason') }} · {{ reason }}</p>
    </template>
    <template v-else>
      <template v-if="stock">
        <strong>{{ form.name }} · {{ form.batch }} · {{ form.balance }} {{ form.unit }}</strong>
        <label class="field">{{ t('lotType') }}
          <select v-model="move.direction" data-test="lot-direction">
            <option v-for="key in directions" :key="key" :value="key">{{ t('lot_' + key) }}</option>
          </select>
        </label>
        <label class="field">{{ t('lotDate') }}<input type="date" :min="form.purchased" :max="today" v-model="move.date" data-test="lot-date" /></label>
        <label class="field">{{ t(['count','correct'].includes(move.direction) ? 'lotFinal' : 'lotAmount') }} · {{ form.unit }}
          <input v-model="move.amount" inputmode="decimal" data-test="lot-amount" />
        </label>
        <small v-if="result">{{ t('lotBalance') }} {{ form.balance }} → {{ result.after }} · {{ t('lotDiff') }} {{ result.difference }}</small>
      </template>
      <template v-else>
        <label class="field">{{ t('lotName') }}<input maxlength="120" v-model="form.name" data-test="lot-name" /></label>
        <div class="lot-pair">
          <label class="field">{{ t('lotCategory') }}<select v-model="form.category" data-test="lot-category">
            <option value="medicine">{{ t('lot_medicine') }}</option><option value="supplement">{{ t('lot_supplement') }}</option>
          </select></label>
          <label class="field">{{ t('lotOwner') }}<input maxlength="120" v-model="form.owner" data-test="lot-owner" /></label>
          <label class="field">{{ t('lotBatch') }}<input maxlength="120" v-model="form.batch" data-test="lot-batch" /></label>
          <label class="field">{{ t('lotLocation') }}<input maxlength="120" v-model="form.location" data-test="lot-location" /></label>
          <label class="field">{{ t('lotPurchased') }} · {{ t('lotOptional') }}<input type="date" :max="today" v-model="form.purchased" data-test="lot-purchased" /></label>
          <label class="field">{{ t('lotOpened') }} · {{ t('lotOptional') }}<input type="date" :min="form.purchased" :max="today" v-model="form.opened" data-test="lot-opened" /></label>
          <label class="field">{{ t('lotExpiry') }}<input type="date" :min="form.purchased" v-model="form.expires" data-test="lot-expiry" /></label>
          <label class="field">{{ t('lotUnit') }}<input maxlength="24" v-model="form.unit" :disabled="!!lot" data-test="lot-unit" /></label>
        </div>
        <label v-if="!lot" class="field">{{ t('lotInitial') }}<input v-model="form.balance" inputmode="decimal" data-test="lot-initial" /></label>
      </template>
      <label v-if="lot" class="field">{{ t('psReason') }}<input v-model="reason" maxlength="120" data-test="lot-reason" /></label>
      <p v-if="attempted && !valid" role="alert" data-test="lot-invalid">{{ t(stock ? 'lotStockInvalid' : 'lotInvalid') }}</p>
    </template>
    <div class="lot-buttons">
      <button type="button" class="primary" :data-test="review ? 'lot-confirm' : 'lot-review'" @click="submit">{{ t(review ? 'psApply' : 'lotReview') }}</button>
      <button v-if="review" type="button" class="outline" @click="review=false">{{ t('lotBack') }}</button>
      <button type="button" class="link" @click="emit('cancel')">{{ t('cancel') }}</button>
    </div>
  </fieldset>
</template>

<style scoped>
.lot-form,.lot-pair { display:grid; min-width:0; gap:10px; }
.lot-form { background:var(--sub); border:0; border-radius:20px; padding:10px; margin:0; overflow-wrap:anywhere; }
.lot-form legend { font-weight:600; }
.lot-pair { grid-template-columns:repeat(auto-fit,minmax(min(155px,100%),1fr)); }
.lot-form .field,.lot-form input,.lot-form select { width:100%; min-width:0; }
.lot-buttons { display:flex; flex-wrap:wrap; gap:8px; }
</style>
