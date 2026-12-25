<script setup lang="ts">
import {computed,ref,onMounted,onBeforeUnmount,nextTick} from 'vue'
import {invoke} from '@tauri-apps/api/core'
import {useI18n} from 'vue-i18n'
import {presentError} from './errors'
import {historyWords} from './p4-weather-history-messages'
import {historyQuery,pageResult,handle,payload,target,settings,type Item,type Target} from './p4-weather-history'
const props=defineProps<{token:string,authorized:()=>boolean,synthetic:boolean,timeline:boolean,initial?:string,initialTarget?:Target}>()
const emit=defineEmits<{lock:[],record:[target:Target,snapshot:string]}>()
const {locale,t}=useI18n()
const w=computed(()=>historyWords[locale.value==='zh'?'zh':'en'])
const date=(offset=0)=>{const d=new Date();d.setDate(d.getDate()+offset);return new Date(+d-d.getTimezoneOffset()*60000).toISOString().slice(0,10)}
const from=ref(date(-29)),to=ref(date()),city=ref(''),provider=ref(''),basis=ref('')
const policy=ref({enabled:false,revision:0}),ready=ref(false),busy=ref(false),error=ref(''),notice=ref('')
const list=ref<Item[]>([]),cursor=ref<string|null>(null),selected=ref<Target[]>([])
const fact=ref<ReturnType<typeof payload>>(),snapshot=ref(''),receipt=ref(''),revision=ref(0),dead=ref(false),count=ref(0)
const permit=ref(''),action=ref(''),heading=ref<HTMLElement>(),context=ref<Target>()
const mode=ref<'history'|'targets'|'detail'|'links'|'reverse'|'pick'>('history')
let view='',alive=true,query:unknown,kind:'Target'|'Snapshot'|'Link'='Snapshot'
function valid(){return alive&&props.authorized()}
async function call(request:unknown){
 if(!valid())throw Error()
 if(!view){
  const opened=handle(await invoke('p4_weather_history',{token:props.token,view:null,request:'Open'}))
  if(!valid()){
   void invoke('p4_weather_history',{token:props.token,view:opened,request:'Close'}).catch(()=>{})
   throw Error()
  }
  view=opened
 }
 const x=await invoke<unknown>('p4_weather_history',{token:props.token,view,request})
 if(!valid())throw Error()
 return x
}
function reset(){
 list.value=[];cursor.value=null;fact.value=undefined;snapshot.value=receipt.value=permit.value=action.value=''
 context.value=undefined;selected.value=[];dead.value=false;revision.value=count.value=0
}
function closeView(){
 const old=view
 view=''
 if(old)void invoke('p4_weather_history',{token:props.token,view:old,request:'Close'}).catch(()=>{})
}
onBeforeUnmount(()=>{alive=false;closeView();reset()})
async function run(work:()=>Promise<void>){
 if(!valid()||busy.value)return
 busy.value=true;error.value=notice.value=''
 try{await work()}
 catch(e){
  if(!valid())return
  const info=presentError(e)
  closeView();reset();ready.value=false
  if(info.ui==='lock')emit('lock')
  else error.value=t(info.messageKey)
 }finally{
  if(valid()){busy.value=false;await nextTick();heading.value?.focus()}
 }
}
async function page(next:string|null=null){
 const result=pageResult(await call({Page:{query,cursor:next,limit:20}}),kind)
 list.value=result.items;cursor.value=result.next
}
async function browse(){
 reset()
 policy.value=settings(await call('Settings'));ready.value=true
 mode.value=props.timeline?'targets':'history'
 query=props.timeline?{Targets:to.value}:historyQuery(from.value,to.value,city.value,provider.value,basis.value)
 kind=props.timeline?'Target':'Snapshot'
 await page()
}
onMounted(()=>run(async()=>{
 if(props.initialTarget&&props.timeline){
  policy.value=settings(await call('Settings'));ready.value=true;to.value=props.initialTarget.day
  await related('reverse',props.initialTarget)
 }else if(props.initial&&!props.timeline){policy.value=settings(await call('Settings'));ready.value=true;await detail(props.initial)}
 else await browse()
}))
async function detail(id:string){
 const x=await call({Detail:id})
 if(!Array.isArray(x)||x.length!==4||typeof x[1]!=='boolean'||!Number.isSafeInteger(x[2])||x[2]<1||!Number.isSafeInteger(x[3])||x[3]<0)throw Error()
 reset();fact.value=payload(x[0]);snapshot.value=id;dead.value=x[1];revision.value=x[2];count.value=x[3];mode.value='detail'
}
async function receive(){
 if(await call({Activate:{expected:policy.value.revision}})!==true)throw Error()
 const x=await call('Receive')
 if(!Array.isArray(x)||x.length!==2)throw Error()
 reset();receipt.value=handle(x[0],64);fact.value=payload(x[1]);mode.value='detail'
}
async function related(view:'pick'|'links'|'reverse',v?:Target){
 mode.value=view;context.value=v
 kind=view==='pick'?'Target':'Link'
 query=view==='pick'?{Targets:fact.value!.cityDay}:v?{Reverse:v}:{Links:snapshot.value}
 await page()
}
function same(a:unknown,b:unknown):boolean{
 if(a===b)return true
 if(!a||!b||typeof a!=='object'||typeof b!=='object'||Array.isArray(a)!==Array.isArray(b))return false
 const keys=Object.keys(a)
 return keys.length===Object.keys(b).length&&keys.every(k=>Object.hasOwn(b,k)&&same(Reflect.get(a,k),Reflect.get(b,k)))
}
async function preview(label:string,change?:unknown){
 if(change&&typeof change==='object'&&('Link' in change||'Revive' in change)){
  if(await call({Activate:{expected:policy.value.revision}})!==true)throw Error()
 }
 const x=await call(change?{Change:change}:{Prepare:{receipt:receipt.value,targets:selected.value}})
 if(!Array.isArray(x)||x.length!==(change?2:3))throw Error()
 if(change){
  if(!same(change,x[1]))throw Error()
 }else{
  const reviewed=payload(x[1])
  if(!same(reviewed,fact.value)||!same(x[2],selected.value))throw Error()
  fact.value=reviewed
 }
 permit.value=handle(x[0]);action.value=label
}
async function finish(confirm:boolean){
 const id=permit.value
 permit.value=''
 const saving=!!receipt.value
 const result=await call(confirm?{Confirm:id}:{Cancel:id})
 if(!confirm){if(result!==true)throw Error();action.value='';return}
 if(saving){
  if(!Array.isArray(result)||result.length!==2||typeof result[1]!=='boolean')throw Error()
  await detail(handle(result[0]));notice.value=result[1]?w.value.done:w.value.duplicate
 }else{
  if(result!==true)throw Error()
  if(snapshot.value)await detail(snapshot.value)
  else await browse()
  notice.value=w.value.done
 }
}
function describe(v:Target){return [v.day,w.value[v.kind],v.id.slice(0,8),w.value.revision,v.revision].join(' · ')}
function time(ms:unknown){return new Date(Number(ms)).toLocaleString(locale.value,{timeZone:fact.value?.zone||'Asia/Shanghai',hour12:false})}
async function toggle(){
 const enabled=!policy.value.enabled
 const after=settings(await call({Set:{expected:policy.value.revision,enabled}}))
 if(after.enabled!==enabled||after.revision<=policy.value.revision)throw Error()
 await browse()
}
</script>
<template>
 <section class="history" data-test="w12-panel" :aria-busy="busy">
  <h2 ref="heading" tabindex="-1">{{timeline?w.timeline:w.history}}</h2>
  <p>{{w.note}}</p>
  <p v-if="busy" role="status">{{w.loading}}</p>
  <p v-if="error" role="alert">{{error}} {{w.failed}}</p>
  <p v-if="notice" role="status" data-test="w12-result">{{notice}}</p>
  <fieldset :disabled="busy">
   <template v-if="error"><button class="outline" @click="run(browse)">{{w.search}}</button></template>
   <template v-else-if="ready">
    <template v-if="mode==='history'||mode==='targets'">
     <div v-if="!timeline" class="tools">
      <button class="outline" v-if="synthetic||policy.enabled" data-test="w12-toggle" @click="run(toggle)">{{policy.enabled?w.disable:w.enable}}</button>
      <span v-if="!policy.enabled">{{w.disabled}}</span>
      <template v-if="synthetic&&policy.enabled"><button class="primary" data-test="w12-receive" @click="run(receive)">{{w.fixture}}</button><small>{{w.device}}</small></template>
     </div>
     <form class="tools" @submit.prevent="run(browse)">
      <label v-if="!timeline">{{w.from}}<input type="date" required v-model="from"></label>
      <label>{{timeline?w.day:w.to}}<input type="date" required v-model="to"></label>
      <template v-if="!timeline">
       <label>{{w.city}}<input inputmode="numeric" maxlength="16" pattern="[0-9]*" v-model="city"></label>
       <label>{{w.provider}}<select v-model="provider"><option value="">{{w.all}}</option><option value="healthdesk-owned-fixture">{{w.fixture}}</option></select></label>
       <label>{{w.basis}}<select v-model="basis"><option value="">{{w.all}}</option><option value="0">{{w.observed}}</option><option value="1">{{w.model}}</option></select></label>
      </template>
      <button class="outline" data-test="w12-search">{{w.search}}</button>
     </form>
    </template>
    <button v-else-if="!permit" class="outline" data-test="w12-back" @click="run(async()=>{if(mode==='pick'||mode==='links'){mode='detail';context=undefined}else await browse()})">{{w.back}}</button>
    <article v-if="fact" data-test="w12-fact">
     <strong>{{w.source}} · {{fact.cityId==='101'?w.shenzhen:fact.cityId}} · {{fact.cityDay}} · {{fact.zone}}</strong>
     <p>{{fact.basis==='observation'?w.observed:w.model}} · {{w.temperature}} {{fact.temperature??'—'}} °C · {{w.humidity}} {{fact.humidity??'—'}} %</p>
     <p>{{w.current}} {{time(fact.at)}} · {{w.time}} {{time(fact.sourceAtMs)}} · {{w.fetch}} {{time(fact.fetchedAtMs)}}</p>
     <p>{{w.valid}} {{time(fact.validFromMs)}} – {{time(fact.validUntilMs)}}</p>
     <small>{{fact.providerId}} · {{fact.sourceRevision}} · {{fact.credit}}</small>
     <p v-if="snapshot">{{w.count}} {{count}} · {{w.revision}} {{revision}} {{dead?w.dead:''}}</p>
    </article>
    <p v-if="context">{{w.target}} · {{describe(context)}}</p>
    <template v-if="permit">
     <strong>{{action}}</strong>
     <p v-for="v in selected" :key="v.kind+v.id">{{describe(v)}}</p>
     <p>{{w.tip}}</p>
     <div class="tools"><button class="outline" data-test="w12-cancel" @click="run(()=>finish(false))">{{w.cancel}}</button><button class="primary" data-test="w12-confirm" @click="run(()=>finish(true))">{{w.confirm}}</button></div>
    </template>
    <template v-else>
     <div class="tools" v-if="mode==='detail'||mode==='pick'">
      <button class="outline" data-test="w12-pick" v-if="mode==='detail'&&!dead&&synthetic&&policy.enabled" @click="run(()=>related('pick'))">{{w.link}}</button>
      <button class="outline" data-test="w12-links" v-if="snapshot&&mode==='detail'" @click="run(()=>related('links'))">{{w.links}}</button>
      <button class="outline" v-if="snapshot&&mode==='detail'&&(!dead||synthetic&&policy.enabled)" data-test="w12-state" @click="run(()=>preview(dead?w.revive:w.void,{[dead?'Revive':'Void']:{id:snapshot,revision}}))">{{dead?w.revive:w.void}}</button>
      <button class="primary" v-if="receipt" data-test="w12-prepare" @click="run(()=>preview(w.save))">{{w.save}} ({{selected.length}})</button>
      <button class="primary" v-else-if="mode==='pick'&&selected.length" @click="run(()=>preview(w.link,{Link:{snapshot,revision,targets:selected}}))">{{w.link}} ({{selected.length}})</button>
     </div>
     <template v-if="mode!=='detail'">
      <p v-if="mode==='pick'">{{w.select}}</p>
      <p v-if="!list.length&&!busy" data-test="w12-empty">{{w.empty}}</p>
      <div class="records">
       <div v-for="item in list" :key="'Target' in item?item.Target.kind+item.Target.id:'Snapshot' in item?item.Snapshot.id:item.Link.id">
        <button class="outline" v-if="'Snapshot' in item" data-test="w12-row" @click="run(()=>detail(item.Snapshot.id))">{{item.Snapshot.day}} · {{item.Snapshot.city}} · {{time(item.Snapshot.at)}} · {{item.Snapshot.basis?w.model:w.observed}} · {{item.Snapshot.provider}} {{item.Snapshot.voided?w.dead:''}}</button>
        <template v-else-if="'Target' in item">
         <label v-if="mode==='pick'"><input type="checkbox" v-model="selected" :value="item.Target" :disabled="selected.length>=16&&!selected.some(v=>v.id===item.Target.id&&v.kind===item.Target.kind)">{{describe(item.Target)}}</label>
         <button v-else class="outline" @click="run(()=>related('reverse',item.Target))">{{describe(item.Target)}} · {{w.reverse}}</button>
        </template>
        <div v-else class="tools">
         <span>{{describe(item.Link.target)}} {{item.Link.unlinked?w.removed:item.Link.stale?w.stale:''}}</span>
         <button v-if="mode==='reverse'" class="outline" @click="run(()=>detail(item.Link.snapshot))">{{w.history}} · {{item.Link.snapshot.slice(0,8)}}</button>
         <button data-test="w12-resolve" v-else-if="!item.Link.unlinked&&!item.Link.stale&&!dead" class="outline" @click="run(async()=>{context=target(await call({Resolve:{id:item.Link.id,revision:item.Link.revision}}));emit('record',context,snapshot)})">{{w.open}}</button>
         <button data-test="w12-unlink" v-if="mode!=='reverse'&&!item.Link.unlinked" class="outline" @click="run(()=>preview(w.unlink+' · '+describe(item.Link.target),{Unlink:{id:item.Link.id,revision:item.Link.revision}}))">{{w.unlink}}</button>
        </div>
       </div>
      </div>
      <button class="outline" v-if="cursor" @click="run(()=>page(cursor))">{{w.more}}</button>
     </template>
    </template>
   </template>
  </fieldset>
 </section>
</template>
<style scoped>
.history,fieldset,.records{display:grid;min-width:0;gap:12px;overflow-wrap:anywhere}
fieldset{border:0;margin:0;padding:0;grid-template-columns:minmax(0,1fr)}
.history h2,.history p{margin:0}
.tools{display:flex;flex-wrap:wrap;align-items:end;gap:10px}
.history :is(input,select,button){font:inherit;max-width:100%;min-width:0;min-height:36px;height:auto;white-space:normal;overflow-wrap:anywhere}
.history :is(input,select){display:block;color:inherit;background:var(--card);border:1px solid var(--line);border-radius:10px;padding:6px}
.history label{min-width:0;max-width:100%}
.history input[type=checkbox]{display:inline;vertical-align:middle;margin-inline-end:8px}
.records{max-height:48vh;overflow:auto;padding:4px}
article{background:var(--card);border:1px solid var(--line);border-radius:10px;padding:14px;display:grid;gap:8px}
.history :focus-visible{outline:2px solid var(--main);outline-offset:2px}
@media print{.history{display:none}}
</style>
