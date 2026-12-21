import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {stripTypeScriptTypes} from 'node:module'
import {runInNewContext} from 'node:vm'
import {isErrorCode} from '../src/errors.ts'

test('successful current agenda clears a stale sync warning without hiding a new pause',async()=>{
 const view=readFileSync(new URL('../src/Desk.vue',import.meta.url),'utf8')
 const state=view.slice(view.indexOf('const todayAgendaState='),view.indexOf('function todayCalendar('))
 const load=stripTypeScriptTypes(view.slice(view.indexOf('let agendaRequest='),view.indexOf('watch([()=>alertSettings.value?.version')))
 const ref=value=>({value})
 let paused=false
 const data={
  computed:fn=>({get value(){return fn()}}),alive:true,
  props:{session:{token:'synthetic'}},agenda:ref([]),alertSettings:ref({enabled:true,follow:true}),
  alertSyncFailed:ref(true),alertLoadFailed:ref(false),agendaError:ref(false),agendaPaused:ref(true),agendaLoaded:ref(false),hasAlertCategory:ref(true),
  follows:ref([]),routines:ref([]),schedule:()=>({}),deadline:r=>r.at,
  window:{setTimeout:()=>1},clearTimeout(){},
  isErrorCode,
  async invoke(){if(paused)throw 'alert.paused';return [{key:'synthetic',kind:'follow',source:'plan',at:Date.now()+60000}]},
 }
 const {loadAgenda,todayAgendaState}=runInNewContext(state+'\n'+load+'\n;({loadAgenda,todayAgendaState})',data)
 await loadAgenda()
 assert.equal(data.agenda.value.length,1)
 assert.equal(data.alertSyncFailed.value,false)
 assert.equal(todayAgendaState.value,'ready')
 paused=true
 await loadAgenda()
 assert.equal(todayAgendaState.value,'unavailable')
})
