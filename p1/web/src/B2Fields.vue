<script setup lang="ts">
import {computed} from 'vue'
import {useI18n} from 'vue-i18n'
import {fields,metrics,unit,type Details} from './b2.ts'
const {t}=useI18n()
const props=defineProps<{section:number,choices:string[],busy:boolean}>()
defineEmits<{load:[]}>()
const d=defineModel<Details>({required:true})
const selected=computed(()=>d.value.links?.split('\n')??[])
const visible=computed(()=>Object.keys(fields).filter(k=>{
 if(!fields[k][0].includes(String(props.section))||k==='links')return false
 if(['metric','reading','unit','custom'].includes(k)){
  if(d.value.profile!=='1'||!d.value.anatomy)return false
  if(k==='metric')return d.value.anatomy!=='3'
  if(k!=='reading')return d.value.anatomy==='3'
 }
 return true
}))
function change(k:string){
 if(k==='profile'||k==='anatomy')for(const key of ['metric','custom','reading','unit'])delete d.value[key]
 if(k==='metric')delete d.value.reading
 if(unit(d.value)==='mL'&&d.value.metric)d.value.source='3'
}
function toggle(k:string,v:string){
 const sep=k==='links'?'\n':','
 const a=d.value[k]?.split(sep)??[]
 d.value[k]=(a.includes(v)?a.filter(x=>x!==v):[...a,v]).join(sep)
}
</script>
<template>
 <div class="grid">
 <template v-for="k in visible" :key="k">
  <fieldset v-if="['ways','signs'].includes(k)"><legend>{{t('b2_'+k)}}</legend>
   <label v-for="i in fields[k][1]" :key="i"><input type="checkbox" :checked="d[k]?.split(',').includes(String(i))" @change="toggle(k,String(i))"/>{{t('b2_'+k+i)}}</label>
  </fieldset>
  <label v-else class="field">{{t('b2_'+k)}} {{k==='reading'?unit(d)||'':''}}
   <select v-if="k==='metric'" v-model="d[k]" required data-test="b2-metric" @change="change(k)">
    <option value="">—</option><template v-for="(m,i) in metrics" :key="i"><option v-if="m[0]===Number(d.anatomy)" :value="String(i+1)">{{t('b2_m'+(i+1))}} · {{m[1]}}</option></template>
   </select>
   <select v-else-if="fields[k][1]" v-model="d[k]" :data-test="'b2-'+k" :required="k==='profile'||(d.profile==='1'&&['anatomy','unit','source'].includes(k))" :disabled="k==='source'&&!!d.metric&&unit(d)==='mL'" @change="change(k)">
    <option value="">—</option><option v-for="i in fields[k][1]" :key="i" :value="String(i)">{{t('b2_'+k+i)}}</option>
   </select>
   <input v-else-if="k==='reading'" v-model="d[k]" inputmode="decimal" pattern="[0-9]+([.][0-9]+)?" maxlength="24" required data-test="b2-reading"/>
   <textarea v-else-if="k==='report'" v-model="d[k]" maxlength="1000"/>
   <input v-else v-model="d[k]" :type="k==='time'?'time':'text'" :data-test="'b2-'+k" maxlength="1000" :required="k==='custom'"/>
  </label>
 </template>
 </div>
 <details><summary>{{t('b2_links')}} · {{selected.length}}</summary>
  <p>{{t('b2_snap')}}</p>
  <button type="button" class="outline" :disabled="busy" @click="$emit('load')">{{t('b2_load')}}</button>
  <label v-for="v in new Set([...choices,...selected])" :key="v" class="choice"><input type="checkbox" :checked="selected.includes(v)" @change="toggle('links',v)"/>{{v}}</label>
 </details>
</template>
<style scoped>
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(190px,100%),1fr));gap:12px}
fieldset,.field,.field>*{min-width:0;max-width:100%}
fieldset{border:0;margin:0;padding:0}
fieldset label{display:inline-flex;align-items:center;margin-right:8px}
.choice{display:flex;align-items:center;gap:8px}
input[type=checkbox]{width:16px;height:16px;flex-shrink:0}
summary{cursor:pointer;padding:8px 0}
</style>
