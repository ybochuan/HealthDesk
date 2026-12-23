<script setup lang="ts">
import {ref,computed} from 'vue'
import {useI18n} from 'vue-i18n'
import type {Source,Edit} from './body-links'
const props=defineProps<{region:number,title:string,items:Source[],links:Record<string,boolean>,busy:boolean,end:string,period:number}>()
const emit=defineEmits<{edit:[edit:Edit],open:[key:string]}>()
const {t}=useI18n()
const selected=ref(''),hidden=ref(false),all=ref(false)
const first=computed(()=>!props.end?'':new Date(Date.parse(props.end+'T00:00:00Z')-(props.period-1)*86400000).toISOString().slice(0,10))
const choices=computed(()=>props.items.filter(r=>!(r.key in props.links)))
const rows=computed(()=>props.items.filter(r=>r.key in props.links&&(hidden.value||!props.links[r.key])&&(all.value||r.date>=first.value)))
function link(){
 if(!choices.value.some(r=>r.key===selected.value))return
 emit('edit',{action:'link',region:props.region,key:selected.value})
 all.value=true;selected.value=''
}
</script>
<template>
<section class="card stack sources" data-test="body-sources">
 <div class="spread wrap"><strong>{{title}} · {{t('atlasHistory')}}</strong>
 <div class="row wrap">
  <label class="row"><input type="checkbox" v-model="all"/>{{t('atlasAll')}} · {{end}}</label>
  <label class="row"><input type="checkbox" v-model="hidden" data-test="atlas-hidden"/>{{t('atlasHidden')}}</label>
 </div></div>
 <div class="row wrap">
  <select v-model="selected" data-test="atlas-select" :aria-label="t('atlasAdd')">
   <option value="">{{t('atlasHint')}}</option>
   <option v-for="s in choices" :key="s.key" :value="s.key">{{s.date}} · {{t(s.type)}} · {{s.name}}</option>
  </select>
  <button class="primary" :disabled="busy||!selected" data-test="atlas-link" @click="link">{{t('atlasAdd')}}</button>
 </div>
 <small v-if="!rows.length">{{t('emptyRange')}}</small>
 <article v-for="s in rows" :key="s.key" class="spread wrap">
  <button class="link" data-test="atlas-open" @click="emit('open',s.key)">{{s.date}} · {{t(s.type)}} · {{s.name}}</button>
  <div class="row wrap">
   <button class="outline" data-test="atlas-hide" :disabled="busy" @click="emit('edit',{action:'hide',region,key:s.key,hidden:!links[s.key]})">{{t(links[s.key]?'atlasReveal':'atlasHide')}}</button>
   <button class="link" data-test="atlas-unlink" :disabled="busy" @click="emit('edit',{action:'unlink',region,key:s.key})">{{t('atlasUnlink')}}</button>
  </div>
 </article>
</section>
</template>
<style scoped>
.sources{margin-top:16px;min-width:0;padding:16px;overflow-wrap:anywhere}
select{flex:1 1 220px;min-width:0;max-width:100%}
input{width:16px;height:16px}
article{padding:10px;border-radius:10px;background:var(--sub)}
button{height:auto;min-height:36px;white-space:normal;text-align:left;max-width:100%}
</style>
