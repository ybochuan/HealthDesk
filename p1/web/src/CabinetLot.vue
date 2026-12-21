<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import type { Lot, Movement } from './cabinet'
import { localDate } from './model'
defineProps<{ lot: Lot; movement?: Movement }>()
const { t } = useI18n()
</script>

<template>
  <section class="lot" data-test="lot-view">
    <div class="lot-head">
      <div>
        <strong>{{ lot.name }}</strong>
        <p>{{ t('lot_' + lot.category) }} · {{ lot.owner }}</p>
      </div>
      <div class="lot-qty">
        <span>{{ t('lotBalance') }}</span>
        <strong data-test="lot-balance">{{ lot.balance }} {{ lot.unit }}</strong>
      </div>
    </div>
    <dl>
      <div><dt>{{ t('lotBatch') }}</dt><dd>{{ lot.batch }}</dd></div>
      <div><dt>{{ t('lotLocation') }}</dt><dd>{{ lot.location }}</dd></div>
      <div><dt>{{ t('lotPurchased') }}</dt><dd>{{ lot.purchased || '—' }}</dd></div>
      <div><dt>{{ t('lotOpened') }}</dt><dd>{{ lot.opened || '—' }}</dd></div>
      <div><dt>{{ t('lotExpiry') }}</dt><dd>{{ lot.expires }}
        <b v-if="lot.expires < localDate(new Date())">{{ t('lotExpired') }}</b>
      </dd></div>
    </dl>
    <p v-if="movement">{{ movement.date }} · {{ t('lot_' + movement.direction) }} · {{ movement.amount }} {{ lot.unit }}</p>
  </section>
</template>

<style scoped>
.lot { background:var(--sub); border-radius:20px; padding:10px; display:grid; gap:10px; overflow-wrap:anywhere; min-width:0; }
.lot-head { display:flex; justify-content:space-between; flex-wrap:wrap; gap:10px; padding:4px; }
.lot strong { font-size:16px; }
.lot p,.lot dl,.lot dd { margin:0; }
.lot dl { display:grid; grid-template-columns:repeat(auto-fit,minmax(min(130px,100%),1fr)); gap:10px; background:var(--card); padding:10px; border-radius:10px; }
.lot dt,.lot span,.lot-head p { color:var(--muted); font-size:12px; }
.lot-qty { display:grid; text-align:end; font-variant-numeric:tabular-nums; }
.lot b { margin-inline-start:4px; }
</style>
