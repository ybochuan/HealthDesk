<script setup lang="ts">
import {computed,nextTick,onBeforeUnmount,onMounted,ref,watch} from 'vue'
import {Activity,Apple,ArrowLeft,ArrowUpRight,BookOpen,BookText,ChevronRight,Dumbbell,HeartHandshake,House,Moon,MoonStar,Search,ShieldPlus,Sun,UserRound,UsersRound,X} from 'lucide-vue-next'
import {categoryLabel} from '../src/medical-reference-copy'
import {copy,sourceNotice} from './copy'
import {match,reader,type Entry,type Library} from './catalog'
import logo from '../../../design/v2/brand-lockup.svg?inline'
import night from '../../../design/v2/brand-lockup-dark.svg?inline'
import './reader.css'

const props=defineProps<{library:Library;revoked:boolean;failRead?:()=>boolean;initialId?:string}>()
const emit=defineEmits<{privacy:[]}>()
const api=reader(props.library)
const lang=ref<'zh'|'en'>('zh'),dark=ref(false),large=ref(false)
const t=(key:keyof typeof copy)=>copy[key][lang.value==='zh'?0:1]
const icons=[Activity,ShieldPlus,Dumbbell,Apple,MoonStar,UserRound,UsersRound,HeartHandshake]
const query=ref(''),domain=ref(''),group=ref(''),sources=ref(false),failed=ref(false)
const detail=ref<Entry|null>(null),pane=ref<HTMLElement>(),search=ref<HTMLInputElement>()
const selected=computed(()=>props.library.domains.find(d=>d.id===domain.value))
const groups=computed(()=>[...new Set(props.library.entries.map(e=>e.category).filter(Boolean))])
const source=ref(''),state=ref(''),kind=ref('')
const rows=computed(()=>match(props.library.entries,query.value,domain.value).filter(e=>
  (!group.value||group.value===e.category)&&(!source.value||e.refs.includes(source.value))&&
  (!state.value||state.value===e.state)&&(!kind.value||kind.value===e.kind)))
function clearFilters(){group.value='';source.value='';state.value='';kind.value=''}
const refs=computed(()=>props.library.sources.filter(s=>!detail.value||detail.value.refs.includes(s.id)))
const featured=computed(()=>['bp','hba1c','ldl-c'].map(id=>props.library.entries.find(e=>e.id===id)!))
const count=(id:string)=>props.library.entries.filter(e=>e.domain===id).length
let origin='',scroll=0
function close(){
  api.clear()
  detail.value=null
  failed.value=false
}
function reset(id='',showSources=false){
  close()
  query.value='';domain.value=id;clearFilters();sources.value=showSources
  origin='';scroll=0
  if(pane.value)pane.value.scrollTop=0
}
function home(){reset()}
// The IME can hold text in the native input while v-model is still empty.
// Discard the composing element and its undo stack on privacy transitions.
const inputEpoch=ref(0)
function forget(){
  if(search.value)search.value.value=''
  inputEpoch.value++
  home()
}
function filter(){
  close()
  if(!query.value||sources.value){domain.value='';clearFilters()}
  sources.value=false
  if(pane.value)pane.value.scrollTop=0
}
async function open(id:string){
  origin=id;scroll=pane.value?.scrollTop??0
  try{
    const item=await api.read(props.failRead?.()?'':id)
    if(!item||props.revoked)return
    detail.value=item
  }catch{failed.value=true}
  await nextTick()
  if(pane.value){pane.value.scrollTop=0;pane.value.querySelector<HTMLElement>('h1')?.focus()}
}
async function back(){
  if(!detail.value&&!failed.value){home();search.value?.focus();return}
  close()
  await nextTick()
  if(!pane.value||!origin)return
  pane.value.scrollTop=scroll
  pane.value.querySelector<HTMLElement>('[data-id="'+CSS.escape(origin)+'"]')?.focus({preventScroll:true})
}
function jump(i:number){
  const section=pane.value?.querySelectorAll<HTMLElement>('article section')[i]
  section?.focus({preventScroll:true});section?.scrollIntoView({block:'start'})
}
function privacy(){forget();emit('privacy')}
function hide(){if(document.hidden)privacy()}
watch(()=>props.revoked,v=>{if(v){api.withdraw();home()}},{immediate:true,flush:'sync'})
onMounted(()=>{window.addEventListener('pagehide',privacy);document.addEventListener('visibilitychange',hide);if(props.initialId&&!props.revoked)void open(props.initialId)})
onBeforeUnmount(()=>{window.removeEventListener('pagehide',privacy);document.removeEventListener('visibilitychange',hide);home()})
</script>
<template>
<div class="hk" :class="{dark,large}" :lang="lang" @keydown.esc.prevent="back">
  <header>
    <button class="logo" data-home @click="home" :aria-label="t('home')"><img :src="dark?night:logo" alt="HealthDesk"></button>
    <label v-if="!revoked"><Search/><input :key="inputEpoch" ref="search" v-model="query" @input="filter" :placeholder="t('search')" :aria-label="t('search')" autocomplete="off" autocorrect="off" spellcheck="false">
      <button v-if="query" :aria-label="t('clear')" @click="home();search?.focus()"><X/></button>
    </label>
    <div class="tools">
      <button data-sources :disabled="revoked" @click="reset('',true)" :aria-label="t('sources')"><BookText/><span>{{t('sources')}}</span></button>
      <button data-language @click="lang=lang==='zh'?'en':'zh';if(initialId)privacy()">{{lang==='zh'?'EN':'中文'}}</button>
      <button data-theme @click="dark=!dark" :aria-label="t('theme')"><Sun v-if="dark"/><Moon v-else/></button>
    </div>
  </header>
  <p v-if="revoked" role="alert">{{t('withdrawn')}}</p>
  <div v-else class="shell">
    <nav :aria-label="t('library')">
      <button @click="home" :class="{active:!domain&&!query&&!sources}"><House/>{{t('home')}}</button>
      <button v-for="(d,i) in library.domains" :key="d.id" :disabled="!count(d.id)" :class="{active:domain===d.id}" @click="reset(d.id)">
        <component :is="icons[i]"/>{{d[lang]}}
      </button>
      <small>{{t('offline')}} · HK2</small>
    </nav>
    <main ref="pane">
      <div v-if="failed" role="alert"><h1 tabindex="-1">{{t('error')}}</h1><button @click="back">{{t('back')}}</button></div>
      <template v-else-if="detail||sources">
        <div class="bar"><button @click="back"><ArrowLeft/>{{t('back')}}</button>
          <button v-if="detail" data-font :aria-pressed="large" :aria-label="t('font')" @click="large=!large">Aa</button>
        </div>
        <div class="reading">
          <article>
            <template v-if="detail">
              <small>{{detail.kind==='metric'?categoryLabel(detail.category,lang):t('faq')}} · {{t(detail.state==='hold'?'rightsHold':detail.state)}}</small>
              <h1 tabindex="-1">{{detail[lang]}}</h1>
              <p>{{detail[lang==='zh'?'en':'zh']}}</p>
              <p v-if="detail.unit">{{t('unit')}} · {{detail.unit}}</p>
              <p v-if="detail.aliases.length">{{t('aliases')}} · {{detail.aliases.join(' / ')}}</p>
              <aside>{{t('note')}}</aside>
              <p v-if="!detail.sections.length">{{t('hold')}}</p>
              <section v-for="(s,i) in detail.sections" :key="i" tabindex="-1">
                <h2>{{lang==='zh'?s.titleZh:s.titleEn}}</h2>
                <p>{{lang==='zh'?s.bodyZh:s.bodyEn}}</p>
              </section>
            </template>
            <h1 v-else>{{t('sources')}}</h1>
            <section tabindex="-1">
              <h2>{{t('reference')}} · {{refs.length}}</h2><p>{{t('scope')}}</p>
              <p v-if="!refs.length" data-source-missing>{{t('sourceMissing')}}</p>
              <details v-for="s in refs" :key="s.id" :data-citation="s.id">
                <summary>{{lang==='zh'?s.titleZh:s.titleEn}}
                  <small class="source-note" data-source-stage>{{sourceNotice(s.stage,lang).stage}} · {{t('rights')}}</small>
                  <small class="source-note" data-source-date>{{sourceNotice(s.stage,lang).originalDate}} · {{sourceNotice(s.stage,lang).checkDate}}</small>
                </summary>
                <p>{{s.publisher}} · {{t('sourceVersion')}}: {{s.version}}</p><p>{{s.locator}}</p>
                <p v-if="s.id==='cn-sleep-literacy'">{{t('draft')}}</p>
                <small>{{s.url}}</small>
              </details>
              <p v-if="sources"><small>HK1 · SHA-256 · {{library.hash}}</small></p>
              <aside data-reference-full>{{t('referenceFull')}}</aside>
            </section>
          </article>
          <aside class="toc" v-if="detail"><strong>{{t('toc')}}</strong>
            <button v-for="(s,i) in detail.sections" :key="i" @click="jump(i)">{{lang==='zh'?s.titleZh:s.titleEn}}</button>
            <button @click="jump(detail.sections.length)">{{t('reference')}}</button>
          </aside>
        </div>
      </template>
      <template v-else-if="domain||query">
        <button @click="home"><ArrowLeft/>{{t('home')}}</button>
        <h1>{{selected?.[lang]??t('results')}} · {{rows.length}}</h1>
        <div class="filters">
          <select v-if="domain==='metrics'" v-model="group" :aria-label="t('all')"><option value="">{{t('all')}}</option>
          <option v-for="g in groups" :key="g" :value="g">{{categoryLabel(g,lang)}}</option>
          </select>
          <select v-if="!domain" v-model="kind" :aria-label="t('allTypes')">
            <option value="">{{t('allTypes')}}</option>
            <option value="metric">{{t('metric')}}</option><option value="faq">{{t('faq')}}</option>
          </select>
          <select data-status-filter v-model="state" :aria-label="t('allStates')">
            <option value="">{{t('allStates')}}</option>
            <option value="pending">{{t('pending')}}</option><option value="hold">{{t('rightsHold')}}</option>
            <option v-if="!domain||domain==='sexual'" value="demo">{{t('demo')}}</option>
          </select>
          <select data-source-filter v-model="source" :aria-label="t('allSources')">
            <option value="">{{t('allSources')}}</option>
            <option v-for="s in library.sources" :key="s.id" :value="s.id">{{lang==='zh'?s.titleZh:s.titleEn}}</option>
          </select>
        </div>
        <p v-if="!rows.length" role="status">{{t('empty')}}</p>
        <button v-for="e in rows" :key="e.id" class="row" :data-id="e.id" @click="open(e.id)">
          <span>{{e[lang]}}<small>{{e[lang==='zh'?'en':'zh']}} · {{t(e.state==='hold'?'rightsHold':e.state)}}</small></span><ChevronRight/>
        </button>
      </template>
      <template v-else>
        <section class="hero"><div><small>{{t('offline')}} · HK2</small><h1>{{t('library')}}</h1><p>{{t('intro')}}</p></div><BookOpen/></section>
        <p data-reference-brief>{{t('referenceBrief')}}</p>
        <h2>{{t('title')}}</h2>
        <div class="grid">
          <button v-for="(d,i) in library.domains" :key="d.id" :data-domain="d.id" :disabled="!count(d.id)" @click="reset(d.id)">
            <component :is="icons[i]"/><strong>{{d[lang]}}</strong>
            <small>{{d.id==='metrics'?count(d.id)+' '+t('count'):count(d.id)?t('demo'):t('planned')}}</small>
          </button>
        </div>
        <h2>{{t('featured')}}</h2>
        <div class="picks"><button v-for="e in featured" :key="e.id" :data-id="e.id" @click="open(e.id)">{{e[lang]}}<ArrowUpRight/></button></div>
        <p>{{t('note')}}</p>
      </template>
    </main>
  </div>
</div>
</template>
