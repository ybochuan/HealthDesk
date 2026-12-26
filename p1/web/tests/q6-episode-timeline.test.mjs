import test from 'node:test'
import assert from 'node:assert/strict'
import {cases} from '../src/episode.ts'

const event=(id,row,action='create')=>({edit:{id,row,action},at:'2026-11-03T00:00:00Z'})
const course=event('course',{kind:'course',name:'Synthetic course',start:'2026-11-01',end:'2026-11-02',source:'self',note:''})
function symptom(id,date,time,offset,utc,zone='America/New_York'){
 return event(id,{kind:'symptom',parent:'course',name:id,date,time,zone,offset,utc,level:'unknown',note:''})
}
const ordered=events=>cases([course,...events])[0].points.map(p=>p.id)
const first=symptom('first','2026-11-01','01:50',-240,'2026-11-01T05:50:00.000Z')
const second=symptom('second','2026-11-01','01:10',-300,'2026-11-01T06:10:00.000Z')

test('symptom timeline follows frozen absolute minutes when local clocks move backward',()=>{
 assert.deepEqual(ordered([second,first]),['first','second'])
 assert.deepEqual(ordered([first,second]),['first','second'])
})
test('same wall clock during a repeated hour remains ordered and individually identifiable',()=>{
 const earlier=symptom('before','2026-11-01','01:30',-240,'2026-11-01T05:30:00.000Z')
 const later=symptom('after','2026-11-01','01:30',-300,'2026-11-01T06:30:00.000Z')
 assert.deepEqual(ordered([later,earlier]),['before','after'])
 assert.equal(cases([course,later,earlier])[0].points.length,2)
})
test('record local-day ownership is preserved across time zones and equal instants have a stable identifier order',()=>{
 const localDayOne=symptom('local-one','2026-11-01','23:55',-480,'2026-11-02T07:55:00.000Z','America/Los_Angeles')
 const localDayTwo=symptom('local-two','2026-11-02','00:10',540,'2026-11-01T15:10:00.000Z','Asia/Tokyo')
 assert.deepEqual(ordered([localDayTwo,localDayOne]),['local-one','local-two'])
 const tieZ=symptom('z','2026-11-01','01:30',-240,'2026-11-01T05:30:00.000Z')
 const tieA=symptom('a','2026-11-01','01:30',-240,'2026-11-01T05:30:00.000Z')
 assert.deepEqual(ordered([tieZ,tieA]),['a','z'])
 assert.deepEqual(ordered([tieA,tieZ]),['a','z'])
})

test('rendered symptom timeline shows both offsets for repeated wall-clock readings in both languages',async()=>{
 const [{createServer},{computed,createSSRApp,h},{renderToString},{createI18n},{fileURLToPath}]=await Promise.all([
  import('vite'),import('vue'),import('vue/server-renderer'),import('vue-i18n'),import('node:url')
 ])
 const root=fileURLToPath(new URL('..',import.meta.url))
 const server=await createServer({root,ssr:{noExternal:['tdesign-vue-next']},server:{middlewareMode:true,hmr:false},optimizeDeps:{noDiscovery:true,include:[]},appType:'custom'})
 try{
  const [{default:Page},{messages}]=await Promise.all([server.ssrLoadModule('/src/EpisodePage.vue'),server.ssrLoadModule('/src/messages.ts')])
  const after=symptom('later-reading','2026-11-01','01:30',-300,'2026-11-01T06:30:00.000Z')
  const before=symptom('earlier-reading','2026-11-01','01:30',-240,'2026-11-01T05:30:00.000Z')
  for(const locale of ['zh','en']){
   const app=createSSRApp({render:()=>h(Page,{events:[course,after,before],date:'2026-11-02',member:'Synthetic member',token:'synthetic',refresh:async()=>false})})
   app.provide('medLinks',{index:computed(()=>new Map()),open:()=>{}})
   app.provide('encounterLinks',{index:computed(()=>new Map()),open:()=>{}})
   app.use(createI18n({legacy:false,locale,messages}))
   const html=await renderToString(app)
   const points=html.split('data-test="ep-point"').slice(1)
   assert.equal(points.length,2)
   assert.match(points[0],/UTC-04:00/)
   assert.match(points[0],/earlier-reading/)
   assert.match(points[1],/UTC-05:00/)
   assert.match(points[1],/later-reading/)
  }
 }finally{await server.close()}
})
