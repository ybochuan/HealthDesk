<script setup lang="ts">
import {isLockedError,presentError} from './errors.ts'
import {computed,onBeforeUnmount,reactive,ref,shallowRef,watch} from 'vue'
import {useI18n} from 'vue-i18n'
import {invoke} from '@tauri-apps/api/core'
import {FileSpreadsheet} from 'lucide-vue-next'
import {contexts,kinds,units,type Kind,type Entry} from './model'
import {csv,workbook,type Sheet} from './sheets'
import {parseRow,readingKey,type Columns,type Format} from './importRows'
const props=defineProps<{token:string,member:string,existing:Entry[]}>()
const emit=defineEmits<{saving:[value:boolean],done:[rows:Entry[]],cancel:[],lock:[]}>()
const {t}=useI18n()
const sheets=shallowRef<Sheet[]>([]),tab=ref(0),header=ref(1),kind=ref<Kind>('bp'),scene=ref('unknown')
const dateOrder=ref<Format>('YMD'),busy=ref(false),error=ref(''),confirmed=ref(false)
const excluded=ref(new Set<number>())
let live=true,hash='',file='',xlsx=false
onBeforeUnmount(()=>{live=false})
const sheet=computed(()=>sheets.value[tab.value])
import {localZone,clock,utcLabel,zoneList} from './dailyTime'
const zone=ref(localZone())
const zones=zoneList()
const chosen=ref<Record<number,number>>({})
const independent=ref(new Set<number>())
let batch=''
function resetReview(){
 excluded.value.clear();independent.value.clear();confirmed.value=false;batch=''
}
const map=reactive<Columns>({date:-1,time:-1,first:-1,second:-1,unit:-1,note:-1})
type Field=keyof Columns
const fields=computed<Field[]>(()=>kind.value==='bp'?['date','time','first','second','unit','note']:['date','time','first','unit','note'])
const names=computed(()=>({date:'date',time:'time',first:kind.value==='bp'?'sys':'readValue',second:'dia',unit:'labUnit',note:'note'}))
const aliases={bp:['收缩压','高压','sys','sbp','systolic'],pulse:['心率','脉搏','pulse','heartrate'],weight:['体重','weight'],glucose:['血糖','glucose'],temp:['体温','temperature','temp']}
const columns=computed(()=>{
 const rows=sheet.value?.rows||[]
 return Array.from({length:Math.max(0,...rows.map(r=>r.length))},(_,i)=>rows[header.value-1]?.[i]?.trim()||'')
})
watch(kind,k=>scene.value=contexts(k).includes('unknown')?'unknown':'')
watch(tab,()=>header.value=1)
watch([columns,kind],()=>{
 const titles=columns.value.map(s=>s.replace(/\s/g,'').toLowerCase())
 const find=(...keys:string[])=>{
  const hits=titles.flatMap((s,i)=>keys.includes(s)?[i]:[])
  return hits.length===1?hits[0]:-1
 }
 Object.assign(map,{date:find('date','日期','测量日期'),time:find('time','时间','测量时间'),first:find(...aliases[kind.value],...kind.value==='bp'?[]:['读数','数值','value','reading']),second:find('舒张压','低压','dia','dbp','diastolic'),unit:find('unit','单位'),note:find('备注','note','notes')})
})
const ready=computed(()=>{
 const selected=fields.value.map(f=>map[f]).filter(i=>i>=0)
 return selected.length===new Set(selected).size&&map.date>=0&&map.time>=0&&map.first>=0&&(kind.value!=='bp'||map.second>=0)
})
async function load(event:Event){
 if(busy.value)return
 const input=event.target as HTMLInputElement,f=input.files?.[0]
 if(!f)return
 input.value=''
 sheets.value=[];error.value='';busy.value=true
 try{
  file=''
  if(f.size>4194304||!f.size||!/[.](xlsx|csv)$/i.test(f.name))throw Error()
  const bytes=await f.arrayBuffer()
  const digest=await crypto.subtle.digest('SHA-256',bytes)
  if(!live)return
  hash=Array.from(new Uint8Array(digest).slice(0,12),b=>b.toString(16).padStart(2,'0')).join('')
  file=f.name;xlsx=/[.]xlsx$/i.test(file)
  tab.value=0;header.value=1;dateOrder.value=xlsx?'Excel':'YMD'
  sheets.value=xlsx?workbook(new Uint8Array(bytes)):[csv(new TextDecoder('utf-8',{fatal:true}).decode(bytes))]
 }catch{error.value='sheetError'}finally{busy.value=false}
}
const preview=computed(()=>{
 const result:{n:number,status:string,entry?:Entry,cells:string[],options?:number[],repeat?:boolean}[]=[]
 if(!sheet.value||!ready.value)return result
 const resolve=clock(zone.value)
 const ids=new Set(props.existing.map(e=>e.id)),seen=new Set(props.existing.map(readingKey))
 const k=kind.value,s=sheet.value
 const origin=xlsx?'XLSX · '+file+' · '+s.name+' · '+(s.epoch1904?'1904':'1900'):'CSV · '+file+' · UTF-8'
 const positions=fields.value.map(f=>f+'='+(map[f]<0?'-':map[f]+1)).join(', ')
 s.rows.slice(header.value).forEach((line,i)=>{
  if(!line.some(x=>x.trim()))return
  const n=header.value+i+1
  const cells=fields.value.map(f=>f==='unit'&&map.unit<0?units[k]:line[map[f]]||'')
  const id=hash+[tab.value,kinds.indexOf(k),n].map((x,j)=>x.toString(16).padStart(j===2?4:2,'0')).join('')
  try{
   const data=parseRow(line,map,k,scene.value,units[k],dateOrder.value,s.epoch1904,resolve)
   const options=resolve(data.date,data.time)
   if(options.length>1&&!options.includes(chosen.value[n])){
    result.push({n,cells,options,status:'d3Offset'});return
   }
   const offset=options.length>1?chosen.value[n]:options[0]
   const entry={...data,id,zone:zone.value,offset,source:[origin,n,dateOrder.value,positions].join(' · ')}
   const key=readingKey(entry)
   const duplicate=ids.has(id)||seen.has(key)
   if(!duplicate)seen.add(key)
   cells[0]=data.date;cells[1]=data.time
   result.push({n,cells,options,repeat:duplicate&&!ids.has(id),entry:ids.has(id)?undefined:entry,status:duplicate?'duplicateRow':'rowValid'})
  }catch(e){
   const msg=e instanceof Error?e.message:''
   result.push({n,cells,status:['badDate','badUnit'].includes(msg)?msg:'rowError'})
  }
 })
 return result
})
const valid=computed(()=>preview.value.filter(r=>r.entry&&!r.repeat))
const duplicates=computed(()=>preview.value.filter(r=>r.status==='duplicateRow').length)
const selected=computed(()=>preview.value.filter(r=>r.entry&&(r.repeat?independent.value.has(r.n):!excluded.value.has(r.n))).map(r=>r.entry!))
watch([map,kind,scene,tab,header,sheets,dateOrder,zone],()=>{chosen.value={};resetReview()})
watch(chosen,resetReview,{deep:true})
watch([excluded,independent],()=>{confirmed.value=false;batch=''},{deep:true})
async function save(){
 if(!confirmed.value||busy.value||!selected.value.length)return
 busy.value=true;error.value=''
 batch ||= crypto.randomUUID().replaceAll('-','')
 const rows=selected.value.map(row=>({...row,batch}))
 emit('saving',true)
 try{
  await invoke('import_daily',{token:props.token,rows})
  if(live)emit('done',rows)
 }catch(e){if(live){if(isLockedError(e))emit('lock');else error.value=presentError(e).messageKey}}
 finally{busy.value=false;emit('saving',false)}
}
</script>
<template>
<section class="card importer">
 <div class="spread"><h3 class="row"><FileSpreadsheet/>{{t('batch')}} · {{member}}</h3><button class="link" :disabled="busy" @click="emit('cancel')">{{t('cancel')}}</button></div>
 <div class="small">{{t('sheetHelp')}}</div>
 <fieldset :disabled="busy">
 <label class="picker">{{t('chooseSheet')}} · {{file||'CSV / XLSX'}}<input data-test="sheet-file" type="file" accept=".csv,.xlsx" @change="load"></label>
 <template v-if="sheet">
 <div class="grid">
 <label>{{t('d3Zone')}}<select data-test="sheet-zone" v-model="zone"><option v-for="z in zones" :key="z">{{z}}</option></select></label>
 <label v-if="xlsx">{{t('tabName')}}<select v-model="tab" data-test="sheet-tab"><option v-for="(s,i) in sheets" :key="i" :value="i">{{s.name}}</option></select></label>
 <label>{{t('headRow')}}<select v-model="header" data-test="sheet-header"><option v-for="(r,i) in sheet.rows" :key="i" :value="i+1">{{i+1}} · {{r.slice(0,4).join(' / ').slice(0,64)}}</option></select></label>
 <label>{{t('metric')}}<select v-model="kind"><option v-for="k in kinds" :key="k" :value="k">{{t(k)}} · {{units[k]}}</option></select></label>
 <label v-if="contexts(kind).length>1">{{t('context')}}<select v-model="scene"><option v-for="c in contexts(kind)" :key="c" :value="c">{{t(c)}}</option></select></label>
 <label>{{t('dateOrder')}}<select v-model="dateOrder"><option v-if="xlsx">Excel</option><option value="YMD">YYYY-MM-DD</option><option value="DMY">DD/MM/YYYY</option><option value="MDY">MM/DD/YYYY</option></select></label>
 </div>
 <b>{{t('mapping')}}</b>
 <div class="grid">
 <label v-for="f in fields" :key="f">{{t(names[f])}}<select v-model="map[f]" :data-test="'map-'+f">
 <option :value="-1">{{f==='unit'?t('fixedUnit')+' · '+units[kind]:t(f==='note'?'skipField':'chooseCol')}}</option>
 <option v-for="(c,i) in columns" :key="i" :value="i">{{i+1}} · {{c}}</option></select></label>
 </div>
 <p v-if="!ready">{{t('mapHint')}}</p>
 <p v-else-if="!preview.length">{{t('emptySheet')}}</p>
 <template v-else>
 <div class="row wrap" aria-live="polite"><b>{{t('checkedRows')}} {{selected.length}} / {{preview.length}}</b><span>{{t('duplicateRow')}} {{duplicates}}</span><span>{{t('invalidRows')}} {{preview.length-valid.length-duplicates}}</span></div>
 <small>{{t('d3Independent')}}</small>
 <div class="scroll"><table><thead><tr><th><input type="checkbox" :aria-label="t('pickAll')" :checked="!!valid.length&&!excluded.size" :indeterminate="!!excluded.size&&excluded.size<valid.length" :disabled="!valid.length" @change="excluded=excluded.size?new Set():new Set(valid.map(r=>r.n))"></th><th>{{t('rowNumber')}}</th><th>{{t('rowStatus')}}</th><th v-for="f in fields" :key="f">{{t(names[f])}}</th></tr></thead>
 <tbody><tr v-for="r in preview" :key="r.n" :data-status="r.status">
 <td><input v-if="r.repeat" type="checkbox" data-test="sheet-independent" :aria-label="t('d3Keep')+' '+r.n" :checked="independent.has(r.n)" @change="independent.has(r.n)?independent.delete(r.n):independent.add(r.n)"><input v-else type="checkbox" :disabled="!r.entry"  :aria-label="t('rowNumber')+' '+r.n" :checked="!!r.entry&&!excluded.has(r.n)" @change="excluded.has(r.n)?excluded.delete(r.n):excluded.add(r.n)"></td><td>{{r.n}}</td><td :class="{warn:!r.entry}">{{t(r.repeat?'d3Keep':r.status)}}
 <select v-if="r.options&&r.options.length>1" v-model="chosen[r.n]" :aria-label="t('d3Offset')+' '+r.n" data-test="sheet-offset">
  <option disabled :value="undefined">{{t('d3Offset')}}</option><option v-for="o in r.options" :value="o" :key="o">{{utcLabel(o)}}</option>
 </select><small v-else-if="r.entry"> · {{utcLabel(r.entry.offset)}}</small></td><td v-for="(cell,i) in r.cells" :key="i">{{cell.replaceAll('\0','⚠')||'—'}}</td>
 </tr></tbody></table></div>
 <div class="spread wrap"><label class="row"><input type="checkbox" v-model="confirmed" data-test="sheet-confirm" :disabled="!selected.length">{{t('confirmSheet')}} · {{member}} · {{units[kind]}}</label>
 <button class="primary" data-test="sheet-save" :disabled="!selected.length||!confirmed" @click="save">{{t('saveSheet')}} ({{selected.length}})</button></div>
 </template>
 </template>
 </fieldset>
 <p v-if="busy" role="status">{{t('waiting')}}</p><p v-if="error" role="alert">{{t(error)}}</p>
</section>
</template>
<style scoped>
.importer,fieldset{display:grid;gap:14px;min-width:0;grid-template-columns:minmax(0,1fr)}
.importer{padding:20px;overflow-wrap:anywhere}
fieldset{border:0;padding:0;margin:0}
.grid{display:grid;gap:12px;grid-template-columns:repeat(auto-fit,minmax(136px,1fr))}
label{font-size:13px;min-width:0}
select{display:block;margin-top:6px}
.picker{position:relative;border:1px dashed var(--main);background:var(--tint);border-radius:10px;padding:12px;text-align:center;color:var(--main)}
.picker:focus-within{outline:2px solid var(--main)}
.picker input{position:absolute;inset:0;opacity:0;height:100%;cursor:pointer}
.scroll{overflow:auto;max-height:36vh;border:1px solid var(--rule);border-radius:10px}
table{border-collapse:collapse;width:100%;font-size:13px;text-align:left;font-variant-numeric:tabular-nums}
th,td{padding:8px;white-space:nowrap;border-bottom:1px solid var(--rule)}
td:last-child{white-space:pre-wrap;max-width:260px}
th{position:sticky;top:0;background:var(--sub);z-index:1}
.warn,[role=alert]{color:var(--amber)}
.wrap{flex-wrap:wrap;gap:12px}
</style>
