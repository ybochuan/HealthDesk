<script setup lang="ts">
import {computed,nextTick,onBeforeUnmount,onMounted,ref,watch} from 'vue'
import {invoke} from '@tauri-apps/api/core'
import {useI18n} from 'vue-i18n'
import {BookOpen,Bookmark,Search,FileText,ChevronLeft,ChevronRight} from 'lucide-vue-next'
import {categoryLabel,termLabel,referenceMessages,extraCopy} from './medical-reference-copy'
import {compareReading,compareReportReading,type CompareResult} from './medical-compare'
import {canLinkReading,formatBound,referenceField,sourceUrl,type ReferenceReading,type ReferenceSummary,type ReferenceInfo,type ReferenceDetail,type ReferenceResults} from './medical-reference-view'
import MedicalReferenceUpdates from './MedicalReferenceUpdates.vue'
import {referenceUpdate} from './medical-reference-update'
import {errorMessageKey} from './errors.ts'
import {NOT_PROVIDED} from './reports.ts'

const props=defineProps<{reading?:ReferenceReading|null;canOpenOriginal?:boolean}>()
const emit=defineEmits<{'open-original':[]}>()
const {t,locale}=useI18n({useScope:'local',inheritLocale:true,messages:{zh:{...referenceMessages.zh,...extraCopy.zh},en:{...referenceMessages.en,...extraCopy.en}}})
const {t:globalT}=useI18n({useScope:'global',inheritLocale:true})
const lang=(zh:string,en:string)=>locale.value.startsWith('en')?(en||zh):(zh||en)
const term=(v:string)=>termLabel(v,locale.value)
const cat=(v:string)=>categoryLabel(v,locale.value)
const initial=ref<HTMLInputElement>(), info=ref<ReferenceInfo|null>(null),query=ref(''),category=ref(''),offset=ref(0)
const surface=ref<HTMLElement>(),layout=ref<HTMLElement>(),resultList=ref<HTMLElement>(),detailPane=ref<HTMLElement>(),heading=ref<HTMLElement>(),ruleSelect=ref<HTMLSelectElement>(),browse=ref<HTMLButtonElement>()
const results=ref<ReferenceResults>({items:[],total:0}),detail=ref<ReferenceDetail|null>(null)
const busy=ref(false),loadingDetail=ref(false),searchError=ref(''),detailError=ref(''),infoError=ref('')
const lookup=ref(!props.reading),favorites=ref<ReferenceSummary[]>([])
const {availability:catalogState,version:catalogVersion}=referenceUpdate
const paused=computed(()=>catalogState.value!=='ready')
const catalogRevoked=computed(()=>referenceUpdate.status.value?.revoked===true)
const pageSize=20, pages=computed(()=>Math.max(1,Math.ceil(results.value.total/pageSize))),page=computed(()=>1+Math.floor(offset.value/pageSize))
const goalOrigin=ref(''),goalRange=ref(''),goalUnit=ref(''),goalResult=ref<CompareResult|null>(null)
function resetGoal(){goalOrigin.value='';goalRange.value='';goalUnit.value='';goalResult.value=null}
watch([goalOrigin,goalRange,goalUnit],()=>{goalResult.value=null},{flush:'sync'})
function showGoal(){const r=props.reading;if(!r||!goalOrigin.value||!goalRange.value||!goalUnit.value)return;goalResult.value=r.unit!==goalUnit.value?{state:'unavailable',reason:'differentUnit'}:compareReportReading(r.value,goalRange.value,goalUnit.value,true)}
const linked=ref(false),ruleId=ref(''),facts=ref<Record<string,string>>({}),compared=ref<CompareResult|null>(null),reportResult=ref<CompareResult|null>(null)
const comparable=computed(()=>detail.value?.rules.filter(r=>r.status==='comparable')??[])
const selected=computed(()=>comparable.value.find(r=>r.id===ruleId.value))
const missingFields=computed(()=>Object.keys(selected.value?.requiredContext??{}).filter(k=>!props.reading?.context?.[k]))
const isSaved=computed(()=>favorites.value.some(f=>f.id===detail.value?.id))
const exactMatch=computed(()=>!!props.reading&&!!detail.value&&canLinkReading(props.reading,detail.value))
let alive=true,sq=0,dq=0,iq=0,lastPicked='',debounce=0,failedOffset=0
let resultOrigin:HTMLElement|undefined
function delaySearch(e:Event){
  if((e as InputEvent).isComposing)return
  clearTimeout(debounce);++sq;discardDetail();results.value={items:[],total:0};searchError.value='';busy.value=true
  debounce=window.setTimeout(()=>void search(),160)
}
function resetComparison(){linked.value=false;ruleId.value='';facts.value={};compared.value=null}
function discardDetail(){++dq;detail.value=null;loadingDetail.value=false;detailError.value='';lastPicked='';resultOrigin=undefined;resetComparison()}
function clearCatalog(){clearTimeout(debounce);++sq;++iq;discardDetail();results.value={items:[],total:0};info.value=null;favorites.value=[];offset.value=0;busy.value=false;searchError.value='';infoError.value=''}
async function loadInfo(keepFocus=false){
  if(paused.value)return
  const token=++iq
  infoError.value=''
  if(keepFocus)void nextTick(()=>{(initial.value??browse.value)?.focus()})
  try{const value=await invoke<ReferenceInfo>('medical_reference_info');if(alive&&iq===token)info.value=value}
  catch(e){if(alive&&iq===token){infoError.value=errorMessageKey(e);info.value=null}}
}
async function search(at=0,paging=false){
  clearTimeout(debounce)
  if(!lookup.value||paused.value)return
  const token=++sq
  const target=Math.max(0,at)
  busy.value=true;searchError.value='';discardDetail()
  if(!paging)results.value={items:[],total:0}
  try{
    // Send only a user-entered query and public category. Never serialize a reading or profile.
    const value=await invoke<ReferenceResults>('medical_reference_search',{query:query.value.trim(),category:category.value||null,limit:pageSize,offset:target})
    if(alive&&sq===token){results.value=value;offset.value=target;await nextTick();if(sq===token&&resultList.value)resultList.value.scrollTop=0}
  }catch(e){if(alive&&sq===token){searchError.value=errorMessageKey(e);failedOffset=target}}
  finally{if(alive&&sq===token)busy.value=false}
}
const focusSearch=()=>initial.value?.focus()
function recoverFocus(previous:HTMLElement|undefined,target:HTMLElement|undefined,scroll=false){
  const a=document.activeElement
  if(!alive||!target||!(a===previous||a===document.body))return
  target.focus({preventScroll:!scroll})
  if(scroll)target.scrollIntoView({block:'nearest',behavior:'instant'})
}
async function choose(id:string,trigger?:HTMLElement){
  if(paused.value||busy.value)return
  const token=++dq
  if(trigger)resultOrigin=trigger
  const from=document.activeElement as HTMLElement
  lastPicked=id;resetComparison();detail.value=null;loadingDetail.value=true;detailError.value=''
  try{
    const v=await invoke<ReferenceDetail>('medical_reference_detail',{id})
    if(!alive||dq!==token||v.id!==id)return
    detail.value=v;loadingDetail.value=false
    await nextTick()
    if(dq===token&&detailPane.value)detailPane.value.scrollTop=0
    const compact=layout.value&&getComputedStyle(layout.value).getPropertyValue('--medref-stacked').trim()==='1'
    if(dq===token&&(compact||!from.isConnected))recoverFocus(from,heading.value,true)
  }
  catch(e){if(alive&&dq===token){detailError.value=errorMessageKey(e);await nextTick();recoverFocus(from,resultOrigin?.isConnected?resultOrigin:initial.value)}}
  finally{if(alive&&dq===token)loadingDetail.value=false}
}
function backToResults(){
  const target=resultOrigin?.isConnected?resultOrigin:initial.value
  target?.focus()
  target?.scrollIntoView({block:'nearest',behavior:'instant'})
}
function turnPage(direction:-1|1){
  if(busy.value||direction===-1&&page.value<=1||direction===1&&page.value>=pages.value)return
  void search(offset.value+direction*pageSize,true)
}
function retrySearch(){void search(failedOffset,!!results.value.total);void nextTick(focusSearch)}
function retryDetail(){const id=lastPicked;backToResults();void choose(id)}
function favorite(){
  const d=detail.value;if(!d)return
  if(isSaved.value)favorites.value=favorites.value.filter(f=>f.id!==d.id)
  else favorites.value=[...favorites.value,{id:d.id,category:d.category,nameZh:d.nameZh,nameEn:d.nameEn,summaryZh:d.summaryZh,summaryEn:d.summaryEn,aliases:d.aliases,unit:d.unit}]
}
// Highlight useful known aliases for discovery only; never feed this display ranking to canLinkReading.
const aliasKey=(v:string)=>v.normalize('NFKC').toLowerCase().replace(/[\s\-‐‑‒–—−]/g,'')
function resultAliases(row:ReferenceSummary){
  const own=new Set([aliasKey(row.nameZh),aliasKey(row.nameEn)])
  const seen=new Set<string>()
  const q=aliasKey(query.value)
  return row.aliases.filter(a=>{const key=aliasKey(a);if(!key||own.has(key)||seen.has(key))return false;seen.add(key);return true})
    .map((a,i)=>({a,i,rank:q&&aliasKey(a)===q?0:q&&aliasKey(a).includes(q)?1:2}))
    .sort((a,b)=>a.rank-b.rank||a.i-b.i).slice(0,3).map(x=>x.a)
}
function beginLookup(){lookup.value=true;void search();void nextTick(focusSearch)}
function refresh(){clearCatalog();if(!paused.value){void loadInfo();if(lookup.value)void search()}}
watch([catalogState,catalogVersion],([state],[previousState,previousVersion])=>{
  if(state==='ready'&&previousState==='ready'&&previousVersion===undefined)return
  const from=document.activeElement as HTMLElement
  refresh()
  void nextTick(()=>{
    if(!from.isConnected)recoverFocus(from,initial.value??surface.value?.querySelector<HTMLElement>('.med-update summary')??undefined)
  })
})
function clearFilters(){query.value='';category.value='';void search(0);void nextTick(focusSearch)}
function linkRule(){linked.value=true;void nextTick(()=>ruleSelect.value?.focus())}
function showCompare(){
  const d=detail.value,r=props.reading,rule=selected.value
  if(!r||!rule||!d||!linked.value||!exactMatch.value||rule.status!=='comparable')return
  const context={...r.context}
  for(const k of missingFields.value){if(facts.value[k]==='yes')context[k]=rule.requiredContext[k];else if(facts.value[k]==='no')context[k]='[not matched]'}
  compared.value=compareReading({indicatorId:d.id,value:r.value,unit:r.unit,context},rule,true)
}
function showReport(){const r=props.reading;if(r&&r.range)reportResult.value=compareReportReading(r.value,r.range,r.unit,true)}
function outcome(result:CompareResult){return t(result.state==='unavailable'?result.reason:result.relation)}
function copySelection(e:FocusEvent){(e.currentTarget as HTMLInputElement)?.select()}
watch(ruleId,()=>{facts.value={};compared.value=null},{flush:'sync'})
watch(facts,()=>{compared.value=null},{deep:true,flush:'sync'})
watch(()=>props.reading,()=>{lookup.value=!props.reading;query.value='';category.value='';reportResult.value=null;resetGoal();refresh()},{deep:true,flush:'sync'})
onMounted(()=>{if(!referenceUpdate.status.value&&!referenceUpdate.busy.value)void referenceUpdate.read();void loadInfo();if(lookup.value)void search()})
onBeforeUnmount(()=>{alive=false;clearCatalog();reportResult.value=null;resetGoal();facts.value={}})
defineExpose({focusSearch})
</script>
<template>
 <section ref="surface" class="medref" :aria-label="t('lib')" data-test="medical-reference">
  <div class="medref-header">
   <span class="book"><BookOpen aria-hidden="true"/></span><div><small>{{t('headingBrush')}}</small><h2>{{t('lib')}}</h2></div>
   <span v-if="info" class="edition">{{t('edition',{v:info.version})}}</span>
  </div>
  <MedicalReferenceUpdates v-if="!reading"/>
  <p class="muted intro">{{t('intro')}}</p>
  <article v-if="reading" class="surface" data-test="reference-reading">
   <h3>{{t('reading')}}</h3><strong>{{reading.metric}} · {{reading.value}} {{reading.unit}}</strong>
   <dl v-if="reading.date||reading.sourceLabel||reading.range!==undefined||reading.flag!==undefined" class="reading-fields">
    <div v-if="reading.date"><dt>{{t('readingDate')}}</dt><dd>{{reading.date}}</dd></div>
    <div v-if="reading.sourceLabel"><dt>{{t('readingSource')}}</dt><dd>{{reading.sourceLabel}}</dd></div>
    <div v-if="reading.range!==undefined"><dt>{{t('range')}}</dt><dd>{{referenceField(reading.range,locale)}}</dd></div>
    <div v-if="reading.flag!==undefined"><dt>{{t('flag')}}</dt><dd>{{referenceField(reading.flag,locale)}}</dd></div>
   </dl>
   <div class="actions">
    <button v-if="canOpenOriginal||reading.canOpenOriginal" type="button" class="link" @click="emit('open-original')"><FileText aria-hidden="true"/>{{t('original')}}</button>
    <button v-if="reading.range?.trim()&&reading.range.trim()!==NOT_PROVIDED" type="button" class="outline" @click="showReport">{{t('compareReport')}}</button>
   </div>
   <p v-if="reportResult" role="status"><strong>{{outcome(reportResult)}}</strong> · {{t('rawNote')}}</p>
   <details class="goal">
    <summary>{{t('goalTitle')}}</summary><p>{{t('goalText')}}</p>
    <div class="filters"><label><span>{{t('goalSource')}}</span><select v-model="goalOrigin"><option value="">{{t('chooseOrigin')}}</option><option value="user">{{t('ownGoal')}}</option><option value="clinician">{{t('clinicianGoal')}}</option></select></label>
    <label><span>{{t('goalRange')}}</span><input v-model="goalRange" maxlength="96" autocomplete="off"></label>
    <label><span>{{t('goalUnit')}}</span><input v-model="goalUnit" maxlength="32" autocomplete="off"></label>
    <button class="outline" type="button" :disabled="!goalOrigin||!goalRange||!goalUnit" @click="showGoal">{{t('goalCompare')}}</button></div>
    <p v-if="goalResult" role="status"><strong>{{goalResult.state==='unavailable'&&goalResult.reason==='differentUnit'?t('goalDifferentUnit'):outcome(goalResult)}}</strong></p>
   </details>
  </article>
  <p v-if="paused" role="status">{{t(catalogRevoked?'revoked':'catalogUncertain')}}</p>
  <template v-else>
    <p v-if="infoError" role="status">{{globalT(infoError)}} <button class="link" @click="loadInfo(true)">{{t('retry')}}</button></p>
   <button v-if="reading&&!lookup" ref="browse" type="button" class="outline" data-dialog-initial-focus @click="beginLookup"><BookOpen aria-hidden="true"/>{{t('searchFor')}}</button>
   <template v-if="lookup">
    <form class="filters" @submit.prevent="search(0)">
     <label><span>{{t('search')}}</span><input ref="initial" v-model="query" type="search" maxlength="96" data-dialog-initial-focus autocomplete="off" :placeholder="t('placeholder')" @input="delaySearch" @compositionend="delaySearch"></label>
     <label><span>{{t('category')}}</span><select v-model="category" @change="search(0)"><option value="">{{t('all')}}</option><option v-for="c in info?.categories" :key="c" :value="c">{{cat(c)}}</option></select></label>
     <button type="submit" class="outline"><Search aria-hidden="true"/>{{t('find')}}</button>
     <button v-if="query||category" type="button" class="link" @click="clearFilters">{{t('clear')}}</button>
    </form>
    <div v-if="favorites.length" class="saved"><span>{{t('favOnly')}}</span><button v-for="f in favorites" :key="f.id" type="button" class="outline" @click="choose(f.id,$event.currentTarget as HTMLElement)">{{lang(f.nameZh,f.nameEn)}}</button></div>
    <div ref="layout" class="layout">
     <section class="catalog" :aria-label="t('results',{n:results.total})">
      <div class="count" role="status">{{busy?t('busy'):searchError?globalT(searchError):t('results',{n:results.total})}}</div>
      <button v-if="searchError" type="button" class="link" @click="retrySearch">{{t('retry')}}</button>
      <p v-if="!busy&&!searchError&&!results.total" class="muted">{{t('none')}}</p>
      <ul ref="resultList" class="rows" :aria-busy="busy">
       <li v-for="row in results.items" :key="row.id"><button type="button" :aria-pressed="detail?.id===row.id" :aria-disabled="busy" @click="choose(row.id,$event.currentTarget as HTMLElement)">
        <strong>{{lang(row.nameZh,row.nameEn)}}</strong><small v-if="row.nameZh!==row.nameEn" class="result-alternate">{{lang(row.nameEn,row.nameZh)}}</small><small v-if="resultAliases(row).length" class="result-aliases">{{resultAliases(row).join(" · ")}}</small><small>{{cat(row.category)}}<template v-if="row.unit"> · {{row.unit}}</template></small>
       </button></li>
      </ul>
      <div v-if="pages>1" class="pager"><button type="button" class="outline" :aria-disabled="page<=1||busy" :aria-label="t('previous')" @click="turnPage(-1)"><ChevronLeft/></button><small>{{t('page',{n:page,max:pages})}}</small><button type="button" class="outline" :aria-disabled="page>=pages||busy" :aria-label="t('next')" @click="turnPage(1)"><ChevronRight/></button></div>
     </section>
     <section ref="detailPane" class="card-detail" tabindex="0" :aria-label="t('about')" :aria-busy="loadingDetail">
      <p v-if="loadingDetail" role="status">{{t('busy')}}</p>
      <p v-else-if="detailError" role="status">{{globalT(detailError)}} <button class="link" type="button" @click="retryDetail">{{t('retry')}}</button></p>
      <div v-else-if="!detail" class="empty"><BookOpen aria-hidden="true"/><p>{{t('choose')}}</p></div>
      <template v-else>
       <div class="title"><small>{{cat(detail.category)}}</small><button type="button" class="outline save" :aria-label="t(isSaved?'unfavorite':'favorite')" :aria-pressed="isSaved" :title="t(isSaved?'unfavorite':'favorite')" @click="favorite"><Bookmark aria-hidden="true"/></button></div>
       <h3 ref="heading" class="name" tabindex="-1">{{lang(detail.nameZh,detail.nameEn)}}</h3>
       <button class="link back-results" type="button" @click="backToResults">{{t('backResults')}}</button>
       <p v-if="detail.rules.length&&!comparable.length" class="muted">{{t('infoOverview')}}</p>
       <p>{{lang(detail.summaryZh,detail.summaryEn)}}</p>
       <dl class="meta"><div v-if="detail.aliases.length"><dt>{{t('aka')}}</dt><dd>{{detail.aliases.join(' · ')}}</dd></div><div v-if="detail.unit"><dt>{{t('commonUnit')}}</dt><dd>{{detail.unit}}</dd></div></dl>
       <section v-for="s in detail.sections" :key="s.titleEn" class="section"><h4>{{lang(s.titleZh,s.titleEn)}}</h4><p>{{lang(s.bodyZh,s.bodyEn)}}</p></section>
       <section class="section"><h4>{{t('rules')}}</h4><p v-if="!detail.rules.length" class="muted">{{t('noRules')}}</p>
        <article v-for="rule in detail.rules" :key="rule.id" class="rule">
         <small>{{t(rule.status==='comparable'?'comparable':'info')}}</small><b>{{lang(rule.labelZh,rule.labelEn)}}</b>
         <code v-if="formatBound(rule,rule.unit)">{{formatBound(rule,rule.unit)}}</code>
         <p>{{lang(rule.noteZh,rule.noteEn)}}</p>
         <template v-if="Object.keys(rule.requiredContext).length"><small>{{t('conditions')}}</small><ul><li v-for="(v,k) in rule.requiredContext" :key="k">{{term(k)}}: {{term(v)}}</li></ul></template>
         <small>{{t('source')}}: {{detail.sources.find(s=>s.id===rule.sourceId)?.publisher||rule.sourceId}} · {{rule.locator}}</small>
        </article>
       </section>
       <section v-if="reading&&comparable.length" class="section compare">
        <h4>{{t('libraryData')}}</h4>
        <p v-if="!linked">{{t(exactMatch?'chooseMapping':'mismatch')}}</p>
        <button v-if="!linked&&exactMatch" type="button" class="outline" @click="linkRule">{{t('confirmMapping')}}</button>
        <template v-if="linked">
         <label><span>{{t('manual')}}</span><select ref="ruleSelect" v-model="ruleId"><option value="">{{t('selectRule')}}</option><option v-for="r in comparable" :key="r.id" :value="r.id">{{lang(r.labelZh,r.labelEn)}}</option></select></label>
         <template v-if="selected">
          <p v-if="missingFields.length" class="muted">{{t('explicit')}}</p>
          <label v-for="k in missingFields" :key="k"><span>{{term(k)}}: {{term(selected.requiredContext[k])}}</span><select :value="facts[k]||''" @change="facts[k]=($event.target as HTMLSelectElement).value"><option value="">{{t('unknown')}}</option><option value="yes">{{t('verified')}}</option><option value="no">{{t('knownOther')}}</option></select></label>
          <button type="button" class="outline" @click="showCompare">{{t('compare')}}</button>
         </template>
         <p v-if="compared" role="status"><strong>{{t(compared.state==='unavailable'?'unavailable':'compared')}}: {{outcome(compared)}}</strong><template v-if="compared.state==='unavailable'&&compared.fields?.length"> ({{compared.fields.map(term).join(' · ')}})</template></p>
        </template>
       </section>
       <section class="section"><h4>{{t('sources')}}</h4><article v-for="s in detail.sources" :key="s.id" class="source"><strong>{{lang(s.titleZh,s.titleEn)}}</strong><p>{{s.publisher}} · {{s.version}} · {{s.locator}}</p><label v-if="sourceUrl(s.url)"><span>{{t('link')}}</span><input readonly :value="sourceUrl(s.url)??''" @focus="copySelection"></label></article></section>
      </template>
     </section>
    </div>
   </template>
  </template>
  <footer><p>{{t('noDiagnosis')}}</p><small v-if="info">{{t('software',{schema:info.schemaVersion,n:info.indicatorCount,s:info.sourceCount})}}</small></footer>
 </section>
</template>
<style scoped>
.medref{min-width:0;color:var(--ink);overflow-wrap:anywhere}.medref-header,.title,.actions,.pager,.saved{display:flex;align-items:center;gap:10px}.medref-header h2,.medref h3,.medref h4{margin:0;line-height:1.4}.book,.empty>svg{color:var(--main)}.book{display:grid;place-items:center;width:42px;height:42px;border-radius:12px;background:var(--tint)}.medref small,.muted,.medref dt,.count,footer{color:var(--muted)}.medref p{line-height:1.55;margin:6px 0 10px}.edition{margin-inline-start:auto;border:1px solid var(--edge);padding:4px 9px;border-radius:20px;font-size:12px}.filters,.saved,.actions,.pager{flex-wrap:wrap}.filters{display:flex;gap:8px;align-items:flex-end;margin:12px 0}.filters label:first-child{flex:1 1 15em}.filters label:nth-child(2){flex:1 1 8em}.medref label{display:grid;gap:5px;min-width:0}.medref label>span,.count,.meta dt,.reading-fields dt{font-size:12px;color:var(--muted)}.medref :is(select,input){max-width:100%;width:100%;min-width:0;box-sizing:border-box;background:var(--card);color:var(--ink);border:1px solid var(--edge);border-radius:var(--control-radius,10px);min-height:36px;padding:6px 9px}.medref :is(button,input,select):focus-visible{outline:2px solid var(--main);outline-offset:-2px}.medref button{white-space:normal;overflow-wrap:anywhere}.medref button svg{width:16px;height:16px;flex:none}.layout{display:grid;grid-template-columns:minmax(9em,1fr) minmax(0,2.2fr);gap:12px;align-items:start}.catalog,.card-detail,.surface{border-radius:16px;background:var(--sub);padding:10px;min-width:0}.catalog .count{margin:4px 5px}.rows{display:grid;gap:3px;list-style:none;margin:0;padding:0;max-height:min(42vh,420px);overflow:auto;scrollbar-width:thin}.rows button{width:100%;height:auto;min-height:42px;display:grid;gap:2px;justify-content:stretch;align-content:center;text-align:start;background:var(--card);color:var(--ink);padding:7px 9px;border-radius:9px;border:1px solid transparent}.rows button:hover,.rows button[aria-pressed=true]{background:var(--tint);border-color:var(--main)}.pager{justify-content:space-between;margin-top:8px;gap:4px}.pager button,.save{min-width:34px;padding:5px}.medref button[aria-disabled=true]{opacity:.55;cursor:default}.back-results{display:none}.name:focus-visible{outline:2px solid var(--main);outline-offset:2px}.card-detail{padding:14px}.title{justify-content:space-between}.name{font-size:20px}.meta,.reading-fields{display:flex;gap:8px 24px;flex-wrap:wrap;margin:8px 0}.meta dd,.reading-fields dd{margin:1px 0;white-space:pre-wrap}.section{border-top:1px solid var(--edge);margin-top:12px;padding-top:12px}.rule,.source,.compare{padding:10px;background:var(--card);border-radius:10px;margin-top:8px}.rule b,.rule code{display:block}.rule ul{margin:4px 0 6px;padding-inline-start:20px}.rule code{color:var(--ink);font-family:var(--font-ui);font-variant-numeric:tabular-nums}.source label input{font-size:12px}.empty{display:grid;justify-items:center;text-align:center;padding:28px 12px;color:var(--muted)}.compare label,.compare button{margin-top:8px}.saved{margin:6px 0 12px;font-size:13px}.saved button{min-height:30px}.surface{margin-bottom:12px}.goal{margin-top:12px;padding-top:8px;border-top:1px solid var(--edge)}.goal summary{cursor:pointer;font-size:13px;color:var(--ink);font-weight:500}.goal summary:focus-visible{outline:2px solid var(--main);outline-offset:2px}.intro{font-size:13px}.medref footer{font-size:12px;margin-top:14px}.medref{container-type:inline-size}@container(max-width:580px){.layout{--medref-stacked:1;grid-template-columns:minmax(0,1fr)}.back-results{display:inline-flex;margin-top:6px}.rows{max-height:180px}.filters label:first-child{flex-basis:100%}.actions button{max-width:100%}}

/* A bounded desktop two-pane surface: directory/pager and detail never resize each other. */
.layout{height:clamp(200px,calc(100dvh - 450px),560px);grid-template-columns:minmax(0,1fr) minmax(0,2.1fr);align-items:stretch;min-height:0}
.catalog{min-height:0;display:flex;flex-direction:column;overflow:hidden}
.catalog .count,.catalog .pager{flex:none}.catalog .count{background:transparent;padding:0;text-align:start}
.catalog .rows{min-height:0;flex:1;max-height:none;align-content:start;overflow-y:auto;overscroll-behavior:contain;scrollbar-gutter:stable}
.catalog .rows .result-alternate{line-height:1.35}
.catalog .rows .result-aliases{font-size:11px;color:var(--main);line-height:1.4}
.card-detail{height:100%;min-height:0;overflow-y:auto;overscroll-behavior:contain;scrollbar-gutter:stable;scroll-padding-block:12px}
.card-detail:focus-visible{outline:2px solid var(--main);outline-offset:-2px}
@container(max-width:580px){.layout{height:auto;grid-template-columns:minmax(0,1fr)}.catalog{overflow:visible}.catalog .rows{min-height:0;max-height:180px;flex:initial}.card-detail{height:auto;overflow:visible;overscroll-behavior:auto;scrollbar-gutter:auto}}
</style>
