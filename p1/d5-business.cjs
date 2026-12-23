// Real native IPC on an isolated, synthetic member. The smoke runner owns the vault.
// Entry point: await run({call,token}); after restore: await run.verify({call,token}, ids).
const assert = require('node:assert/strict')
const {randomUUID} = require('node:crypto')
const life = require('./web/src/lifestyle.ts')
const oral = require('./web/src/oral.ts')
const meals = require('./web/src/meals.ts')
const atlas = require('./web/src/body-links.ts')
const {encounters} = require('./web/src/encounter.ts')
const {calendarIndex} = require('./web/src/calendar.ts')
const {facts} = require('./web/src/visit.ts')

const week = Array.from({length:7}, (_, i) => '2026-12-' + (14+i))
const [mon,tue,wed,thu,fri,sat,sun] = week
const uid = () => randomUUID().replaceAll('-','')
const bind = ({call,token}) => (command,args={}) => call(command,{token,...args})
const record = (id,row,expected=0,action='create') => ({
  id,row,expected,action,operation:uid(),reason:expected ? 'Synthetic D5 review' : ''
})
const values = ['0',null,'100.25',null,'200','50.00','70.5']
const oralRow = (date,seconds) => ({kind:'brush',date,time:'07:10',seconds,teeth:[],product:'',
  detail:'',note:'D5-ORAL-DETAIL',lot:null,visit:null,plan:null})
const mealRow = (ids) => ({kind:'dinner',foods:[{name:'D5-FOOD-NAME',drink:false,amount:null,unit:''}],
  tags:[],source:'',note:'D5-MEAL-DETAIL',name:null,
  meal:{start:wed+'T23:50',end:thu+'T00:15',day:thu,origin:null,links:['oral:'+ids.oral[0],'symptom:'+ids.point]}})
const pointRow = (course) => ({kind:'symptom',parent:course,name:'D5 ordinary point',level:'mild',
  date:tue,time:'08:00',zone:'UTC',offset:0,utc:tue+'T08:00:00Z',note:''})

async function verify(ctx,ids) {
  const invoke = bind(ctx)
  // Use the same data sources and projections as the real pages, not fixture-computed results.
  const l = await invoke('lifestyle')
  const lifeRows = life.calendarRows(l).filter(r=>l.entries[r.id].metric===ids.metric)
  const trend = life.trend(lifeRows,'quantity',sun,7)
  assert.equal(lifeRows.length,6) // Thursday: no event; Tuesday: explicitly unmeasured.
  assert.deepEqual(trend.map(r=>[r.date,r.value,r.unknown]),week.map((d,i)=>[d,i===5?'50':values[i],i===1?1:0]))
  assert.equal(l.entries[ids.revisedLife].revisions.length,2)
  const lifeHistory = l.entries[ids.revisedLife].revisions.map(i=>l.events[i].life.rows[0].value)
  assert.deepEqual(lifeHistory,['30.00','50.00'])

  const o = await invoke('oral_records',{change:null})
  const oralItems = oral.project(o.events).filter(r=>ids.oral.includes(r.id))
  const oralSummary = oral.stats(oralItems,sun,7)
  assert.deepEqual([oralSummary.brushes,oralSummary.timed,oralSummary.seconds],[2,1,125])
  assert.deepEqual(oralSummary.days.map(d=>d.count),[1,undefined,undefined,undefined,1,undefined,undefined])
  assert.deepEqual(oralItems.find(i=>i.id===ids.oral[0]).history.map(r=>r.change.action),['create','edit','void','restore'])

  const m = await invoke('meal_records',{change:null})
  const mealItems = meals.project(m.events).filter(r=>r.id===ids.meal)
  assert.equal(mealItems.length,1)
  assert.deepEqual(mealItems[0].history.map(r=>r.food.action),['create','edit'])
  const mealSummary = meals.statistics(mealItems,sun,7)
  assert.equal(mealSummary.logged,1)
  assert.equal(mealSummary.count,1)
  assert.deepEqual(mealSummary.days.map(d=>d.times),[[],[],[],['23:50'],[],[],[]])
  assert.deepEqual(mealItems[0].row.meal.links,['oral:'+ids.oral[0],'symptom:'+ids.point])
  assert(m.oral.some(r=>r.id===ids.oral[0]) && Object.hasOwn(m.symptoms,ids.point))
  assert.equal(mealItems[0].row.meal.end,thu+'T00:15')

  const oralDays = (await invoke('oral_calendar')).filter(r=>ids.oral.includes(r.id))
  const mealDays = (await invoke('meal_calendar')).filter(r=>r.id===ids.meal)
  assert.equal(oralDays.length,2)
  assert.equal(mealDays.length,1)
  for (const r of [...oralDays,...mealDays]) assert.deepEqual(Object.keys(r).sort(),['date','id','kind','time'])
  const s = await invoke('refresh_session')
  const cal = calendarIndex({...s,events:s.follows,oral:oralDays,meals:mealDays,life:lifeRows},'all','all')
  const dayFor = (type,id) => [...cal].flatMap(([d,rows])=>rows.filter(r=>r.type===type &&
    (r.meal||r.oral||r.life)?.id===id).map(()=>d))
  assert.deepEqual(dayFor('meals',ids.meal),[thu])
  assert.deepEqual(dayFor('oralHealth',ids.oral[0]),[mon])
  assert.deepEqual(dayFor('oralHealth',ids.oral[1]),[fri])
  assert.deepEqual(dayFor('lifestyle',ids.revisedLife),[sat])

  const body = await invoke('body_links',{change:null})
  const key = 'symptom:'+ids.point
  assert.equal(body.links[7]?.[key],false)
  assert(atlas.sources(s.episodes,encounters(s.encounters),s.reports,sun).some(r=>r.key===key && r.date===tue))
  const summary = facts(s,k=>k,mon,sun)
  const point = summary.find(r=>r.id===ids.point+'@3' && r.category==='episode')
  assert(point,'ordinary weekly summary should include reinstated symptom')
  assert.deepEqual(point.links,[ids.course+'@1'])
  assert.equal(point.metric,'D5 ordinary point')
  assert.doesNotMatch(JSON.stringify(summary),/D5-ORAL-DETAIL|D5-MEAL-DETAIL|D5-FOOD-NAME/,
    'ordinary visit summary must not pull note/ingredient details through contextual links')
  return {days:7,lifeReadings:lifeRows.length,oralBrushes:oralSummary.brushes,meals:mealSummary.count,bodySource:'ordinary symptom'}
}

async function run(ctx) {
  const invoke = bind(ctx)
  const ids = {metric:uid(),oral:[uid(),uid()],meal:uid(),course:uid(),point:uid(),revisedLife:''}
  let book = await invoke('lifestyle')
  const changeLife = async (action,target,rows=[],extra={})=>{
    const change={operation:uid(),expected:book.events.length,action,target,rows,template:null,reason:'',...extra}
    book=await invoke('save_lifestyle',{change})
    return change.operation
  }
  await changeLife('define','',[],{operation:ids.metric,template:{kind:'quantity',name:'D5 water '+ids.metric.slice(0,8),unit:'mL',enabled:true}})
  for (let i=0;i<week.length;i++){
    if(i===3)continue
    const reading={date:week[i],time:'08:30',value:i===5?'30.00':values[i],note:''}
    const op=await changeLife('add',ids.metric,[reading])
    if(i===5){
      ids.revisedLife=op+'-0'
      await changeLife('edit',ids.revisedLife,[{...reading,value:values[i]}],{reason:'Synthetic precision correction'})
    }
  }

  const episode = change=>invoke('save_episode',{change})
  await episode(record(ids.course,{kind:'course',name:'D5 ordinary course',source:'self',start:mon,end:sun,note:''}))
  await episode(record(ids.point,pointRow(ids.course)))
  const saveOral = change=>invoke('oral_records',{change})
  await saveOral(record(ids.oral[0],oralRow(mon,100)))
  await saveOral(record(ids.oral[1],oralRow(fri,null)))
  await saveOral(record(ids.oral[0],oralRow(mon,125),1,'edit'))
  const meal=mealRow(ids)
  await invoke('meal_records',{change:record(ids.meal,{...meal,meal:{...meal.meal,day:wed}})})
  await invoke('meal_records',{change:record(ids.meal,meal,1,'edit')})
  await saveOral(record(ids.oral[0],null,2,'void'))
  assert(!(await invoke('oral_calendar')).some(r=>r.id===ids.oral[0]))
  const whileVoid=await invoke('meal_records',{change:null})
  assert(!whileVoid.oral.some(r=>r.id===ids.oral[0]))
  assert(meals.project(whileVoid.events).find(i=>i.id===ids.meal).row.meal.links.includes('oral:'+ids.oral[0]))
  await saveOral(record(ids.oral[0],null,3,'restore'))

  const key='symptom:'+ids.point
  let body=await invoke('body_links',{change:null})
  const atlasEdit=async edit=>{
    body=await invoke('body_links',{change:{expected:body.revision,operation:uid(),edit:{region:7,key,...edit}}})
  }
  await atlasEdit({action:'link'})
  await atlasEdit({action:'hide',hidden:true})
  assert.equal(body.links[7]?.[key],true)
  await atlasEdit({action:'hide',hidden:false})
  await episode(record(ids.point,null,1,'voidResult'))
  assert.equal((await invoke('body_links',{change:null})).links[7]?.[key],undefined)
  await episode(record(ids.point,null,2,'reinstate'))
  console.log('D5 business week OK',await verify(ctx,ids))
  return ids
}
module.exports=run
module.exports.verify=verify