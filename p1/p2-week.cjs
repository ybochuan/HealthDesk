// Called only after smoke.cjs has verified the random, isolated WebView2 test vault.
// Drive the same member-scoped commands and projections as the application.
const assert=require('node:assert/strict')
const {randomUUID,createHash}=require('node:crypto')
const fs=require('node:fs'),path=require('node:path')
const {cases,summary,completedDays}=require('./web/src/episode.ts')
const {encounters,relations,reverseLinks}=require('./web/src/encounter.ts')
const {medications,medLinks,medBacklinks}=require('./web/src/medication.ts')
const {calendarIndex}=require('./web/src/calendar.ts')
const {facts,scope,numbered}=require('./web/src/visit.ts')
const {schedule}=require('./web/src/routine.ts')
const {sleeping,sleepWeek,sleepSources}=require('./web/src/sleep.ts')
const {activities,activityWeek,sources}=require('./web/src/activity.ts')
const {parseSleepCsv,sleepHeader}=require('./web/src/sleepCsv.ts')
const uuid=()=>randomUUID().replaceAll('-','')
const dates=Array.from({length:8},(_,i)=>'2026-12-'+(13+i))
const [prior,mon,tue,wed,thu,fri,sat,sun]=dates
const week=dates.slice(1)
const stamp=(date,time)=>({date,time,zone:'UTC',offset:0,utc:date+'T'+time+':00Z'})
const edit=(id,row,expected=0,action='create')=>({id,row,operation:uuid(),action,expected,reason:expected?'synthetic review':''})
const planState=s=>calendarIndex({...s,events:s.follows},'plans','all').get(sat)[0].plan.state
const publicRows=s=>facts(s,k=>k,mon,sun)
// Member identity is checked explicitly; only member-scoped record collections are compared across restored copies.
const snapshot=({token,profile,member,...data})=>data

function verify(s,ids){
 const {course,point,visit,advice,med,plan,report}=ids
 assert.deepEqual(s.entries.map(e=>e.date).sort(),week)
 const courses=cases(s.episodes)
 assert.deepEqual(summary(courses,sun),{open:1,closed:1,total:2})
 assert.equal(courses[0].row.name,courses[1].row.name)
 assert.deepEqual(courses.map(c=>completedDays(c.row,sun)),[null,3])
 assert.deepEqual(courses.map(c=>c.points.length),[1,1])
 const visits=encounters(s.encounters)
 const keys=relations(s.episodes,s.reports,s.follows)
 const reverse=reverseLinks(visits)
 for(const key of ['episode:'+course,'symptom:'+point,'report:'+report,'plan:'+plan]){
  assert(keys.get(key)?.active,key)
  assert.equal(reverse.get(key)?.[0].id,visit)
 }
 const meds=medications(s.medications)
 const targets=medLinks(s.episodes,s.encounters,meds)
 const back=medBacklinks(meds)
 assert.equal(meds.filter(m=>!m.voided).length,3)
 assert.equal(meds.filter(m=>m.row.kind==='reaction'&&!m.row.links.length).length,1)
 assert(targets.get('encounter:'+visit+'@'+advice)?.active)
 assert.equal(back.get('encounter:'+visit)?.[0].id,med)
 assert.equal(back.get('medication:'+med)?.[0].row.kind,'reaction')
 assert.equal(planState(s),'finish')
 const sleeps=sleeping(s.sleeps)
 assert.equal(sleeps.length,7)
 assert.equal(sleepSources(sleeps[0]).length,2)
 assert.equal(sleeps[0].primary.source.algorithm,'v2')
 assert.deepEqual(sleepWeek(sleeps,sun).map(d=>d.night),[480,480,480,480,480,480,450])
 const review=schedule(s.routines,s.sleeps).review(sun)
 assert.deepEqual([review.valid,review.inside,review.missing],[7,6,0])
 const sport=activities(s.activities)
 assert.equal(sport.length,1)
 assert.equal(sources(sport[0]).length,2)
 assert.equal(sport[0].primary.tcx.device,'Watch B')
 const totals=activityWeek(sport,sun)
 assert.deepEqual([totals.count,totals.total,totals.km,totals.steps],[1,30,3.2,null])
 assert.deepEqual(totals.days.map(d=>d.minutes),[0,0,10,20,0,0,0])
 const calendar={...s,events:s.follows}
 assert.equal(calendarIndex(calendar,'sleep','CSV').size,7)
 assert.equal(calendarIndex(calendar,'activity','TCX').size,2)
 const rows=publicRows(s)
 const counts=Object.fromEntries(Object.entries(Object.groupBy(rows,r=>r.category)).map(([k,v])=>[k,v.length]))
 assert.deepEqual(counts,{bp:7,sleep:7,routine:7,activity:1,labs:1,plans:1,episode:4,encounter:1,medication:1,reaction:2})
 assert.equal(rows.find(r=>r.category==='labs').value,'5.30')
 assert.equal(rows.find(r=>r.category==='plans').value,'followDone')
 const full=numbered(rows,new Set())
 assert.doesNotMatch(JSON.stringify(full),/PRIVATE-|Watch [AB]|week\.csv|run\.tcx/)
 assert.equal(full.find(r=>r.category==='encounter').related.split(' · ').length,4)
 const subset=numbered(scope(facts(s,k=>k,tue,wed),tue,wed,['encounter','medication']),new Set())
 assert.equal(subset.length,2)
 assert.equal(subset.find(r=>r.category==='encounter').related,'')
 assert.equal(subset.find(r=>r.category==='medication').related,subset.find(r=>r.category==='encounter').ref)
 assert.doesNotMatch(JSON.stringify(subset),/PRIVATE-/)
 const allowed=numbered(rows,new Set([visit+'@1:doctor']))
 assert.equal(allowed.filter(r=>r.note).length,1)
 assert.match(allowed.find(r=>r.category==='encounter').note,/PRIVATE-doctor/)
 return counts
}

module.exports=async function runWeek(page,pass,backupPass){
 const call=async(command,args={})=>{
  const response=await page.evaluate(async({command,args})=>{
   try{
    const value=await window.__TAURI_INTERNALS__.invoke(command,args)
    return {value:command==='original_pdf'?Array.from(new Uint8Array(value)):value}
   }
   catch(error){return {error:typeof error?.code==="string"?error.code:"unexpected"}}
  },{command,args})
  if(response.error)throw Object.assign(Error(command+' '+response.error),{code:response.error})
  return response.value
 }
 let family=await call('authenticate',{username:'Lin',pass,register:true})
 const enter=i=>call('enter',{token:family.token,member:family.members[i].id})
 const member=await enter(0)
 assert.equal(member.member.id,family.selfMemberId)
 const token=member.token
 const invoke=(command,args)=>call(command,{token,...args})
 const state=()=>invoke('refresh_session')
 const daily=(date,n)=>({id:uuid(),kind:'bp',date,time:'07:30',zone:'UTC',offset:0,values:[String(n),'78'],context:'left',note:'PRIVATE-bp'})
 const entries=week.map((d,i)=>daily(d,120+i))
 for(const entry of entries)await invoke('add',{entry})
 const sleepCsv=[sleepHeader,...week.map((d,i)=>['Watch A','v1','s'+i,'night',dates[i]+'T23:00:00Z',d+'T07:00:00Z'].join(',')),
  ['Watch A','v2','s6','night',sat+'T23:30:00Z',sun+'T07:00:00Z'].join(',')].join('\n')
 const nights=week.map(uuid)
 const choices=parseSleepCsv(sleepCsv,'week.csv').map(({source},i)=>({target:nights[Math.min(i,6)],attach:i===7,source}))
 const sleepEvents=await invoke('change_sleep_sources',{expected:0,request:{action:'Import',choices}})
 const target={bed:'23:00',wake:'07:00',window:15}
 const routineOperation=uuid()
 await invoke('save_routine',{change:{operation:routineOperation,expected:0,date:mon,rule:{kind:'plan',weekday:target,weekend:target}}})
 assert.equal(schedule((await state()).routines,sleepEvents).review(sun).inside,7)
 await invoke('change_sleep_sources',{expected:8,request:{action:'Select',target:nights[6],operation:sleepEvents[7].edit.operation}})
 const run=uuid()
 const exercise=['Watch A','Watch B'].map((device,i)=>({target:run,attach:i===1,source:{
  device,file:'run.tcx',index:i+1,hash:createHash('sha256').update('synthetic exercise').digest('hex'),id:'r1',sport:'Running',
  laps:[{start:wed+'T23:50:00Z',seconds:i?'1800':'1200',metres:i?'3200.00':'2200.00',steps:''}]
 }}))
 const activity=await invoke('change_tcx',{expected:0,request:{action:'Import',choices:exercise}})
 await invoke('change_tcx',{expected:2,request:{action:'Select',target:run,operation:activity[1].edit.operation}})
 const ids={course:uuid(),point:uuid(),visit:uuid(),med:uuid(),plan:uuid()}
 const {course,point,visit,med,plan}=ids
 const save=(kind,change)=>invoke('save_'+kind,{change})
 const secondCourse=uuid(),secondPoint=uuid()
 for(const [id,symptom,start,end] of [[course,point,mon,wed],[secondCourse,secondPoint,fri,null]]){
  await save('episode',edit(id,{kind:'course',name:'Synthetic recurrence',source:'self',start,end,note:'PRIVATE-course'}))
  await save('episode',edit(symptom,{kind:'symptom',parent:id,name:'Synthetic point',level:'mild',...stamp(start,'08:15'),note:'PRIVATE-symptom'}))
 }
 const row={page:1,rect:[300,605,46,40],metric:'Synthetic lab',date:sat,value:'5.20',unit:'mmol/L',context:'',range:'',flag:''}
 const data=fs.readFileSync(path.join(__dirname,'../p0/fixtures/sample.pdf')).toString('base64')
 const report=await invoke('import_pdf',{name:'synthetic.pdf',pages:3,data,candidates:[row]})
 ids.report=report.id
 const follow=(action,expected,link='')=>invoke('follow_up',{edit:{plan,operation:uuid(),action,expected,link,
  due:expected?'':sat,reason:expected?'':'Synthetic follow'}})
 await follow('create',0,entries[0].id+'@1')
 const visitEdit=edit(visit,{date:tue,hospital:'Synthetic clinic',department:'Synthetic',doctor:'PRIVATE-doctor',reason:'Synthetic visit',diagnosis:'PRIVATE-diagnosis',advice:'PRIVATE-advice',revisit:'PRIVATE-revisit',note:'PRIVATE-visit',links:['episode:'+course,'symptom:'+point,'report:'+report.id,'plan:'+plan]})
 ids.advice=visitEdit.operation
 await save('encounter',visitEdit)
 const reaction={kind:'reaction',name:'Synthetic observation',...stamp(wed,'10:00'),dose:'',frequency:'',start:'',end:'',adherence:'',stop:'',note:'PRIVATE-reaction',links:[]}
 await save('medication',edit(med,{...reaction,kind:'medication',name:'Synthetic use',...stamp(tue,'10:00'),dose:'Test unit',frequency:'PRIVATE-frequency',adherence:'yes',links:['episode:'+course,'encounter:'+visit+'@'+ids.advice]}))
 const reaction1=uuid(),reaction2=uuid()
 await save('medication',edit(reaction1,{...reaction,links:['medication:'+med]}))
 await save('medication',edit(reaction2,{...reaction,...stamp(sun,'11:00')}))
 // Keep the original relationship while a target is inactive. New references must fail.
 await save('episode',edit(point,null,1,'voidResult'))
 const lost=await state()
 assert.equal(relations(lost.episodes,lost.reports,lost.follows).get('symptom:'+point).active,false)
 assert.equal(publicRows(lost).find(r=>r.category==='encounter').links.length,2)
 await assert.rejects(save('encounter',edit(uuid(),visitEdit.row)),{code:'record.linkLost'})
 await save('episode',edit(point,null,2,'reinstate'))
 const key=version=>report.id+':0@'+version
 assert(!publicRows(await state()).some(r=>r.category==='labs'))
 await assert.rejects(follow('finish',1,key(1)),{code:'record.stateConflict'})
 await invoke('review',{id:report.id,decision:{index:0,row,skip:false}})
 await follow('finish',1,key(1))
 assert.equal(planState(await state()),'finish')
 for(const [expected,action] of [[1,'correct'],[2,'voidResult'],[3,'reinstate']]){
  await invoke('revise',{id:report.id,change:{index:0,operation:uuid(),expected,action,reason:'Synthetic review',row:expected===1?{...row,value:'5.30'}:null}})
  const current=await state()
  assert.equal(planState(current),'review')
  assert.equal(publicRows(current).filter(r=>r.category==='labs').length,expected===2?0:1)
 }
 await follow('restore',2)
 await assert.rejects(follow('finish',3,key(1)),{code:'record.revisionConflict'})
 await follow('finish',3,key(4))
 const settings=(await invoke('save_alerts',{value:{...await invoke('read_alerts'),enabled:true,inAppOnly:true,follow:true,medication:true,routine:true,
  rules:[{id:uuid(),name:'Synthetic dose',start:mon,end:sun,time:'09:00',enabled:true}]}})).settings
 assert(settings.enabled)
 const original=await state()
 const counts=verify(original,ids)
 // Exercise the real replacement for the retired export_snapshot IPC. Expect
 // exact typed identities/revisions from the fixture writes, not from another
 // refresh_session call or a second projection of the native catalog.
 const catalogRequest={schemaVersion:1,locale:'en',from:mon,to:sun}
 const catalog=token=>call('ordinary_export_catalog',{token,request:catalogRequest})
 const ref=(category,date,kind,id,revision)=>({category,date,rowRef:{kind,id,revision}})
 const expectedCatalog=[
  ...entries.map(e=>ref('bp',e.date,'daily',e.id,1)),
  ...week.map((day,i)=>ref('sleep',day,'sleep',nights[i],i===6?3:1)),
  ...week.map((day,i)=>({category:'routine',date:day,rowRef:{kind:'routine',day,planOperation:routineOperation,planRevision:1,
   sleepId:nights[i],sleepRevision:i===6?3:1,selectionOperation:null,selectionRevision:null}})),
  ref('activity',wed,'activity',run,3),
  {category:'labs',date:sat,rowRef:{kind:'lab',reportId:report.id,index:0,revision:4}},
  ref('plans',sat,'follow',plan,4),
  ref('episode',mon,'episode',course,1),ref('episode',mon,'symptom',point,3),
  ref('episode',fri,'episode',secondCourse,1),ref('episode',fri,'symptom',secondPoint,1),
  ref('encounter',tue,'encounter',visit,1),ref('medication',tue,'medication',med,1),
  ref('reaction',wed,'reaction',reaction1,1),ref('reaction',sun,'reaction',reaction2,1),
 ]
 const rowKey=r=>r.rowRef.kind+':'+(r.rowRef.id??r.rowRef.reportId??r.rowRef.day)
 const sorted=rows=>rows.slice().sort((a,b)=>rowKey(a).localeCompare(rowKey(b)))
 async function verifyCatalog(token){
  const c=await catalog(token)
  assert.equal(c.schemaVersion,1)
  assert.match(c.stamp,/^[0-9a-f]{64}$/)
  assert.deepEqual(Object.fromEntries(Object.entries(Object.groupBy(c.rows,r=>r.category)).map(([k,v])=>[k,v.length])),counts)
  assert.deepEqual(sorted(c.rows.map(({category,date,rowRef})=>({category,date,rowRef}))),sorted(expectedCatalog))
  assert.equal(c.rows.find(r=>r.category==='labs').value,'5.30')
  assert.equal(c.rows.find(r=>r.category==='plans').value,'Completed')
  assert.equal(c.rows.find(r=>r.category==='sleep'&&r.date===sun).value,'450')
  assert.equal(c.rows.find(r=>r.category==='activity').value,'30')
  assert.doesNotMatch(JSON.stringify(c.rows.map(({optional,...publicFields})=>publicFields)),/PRIVATE-|Watch [AB]|week\.csv|run\.tcx/)
 }
 await verifyCatalog(token)
 const source=await invoke('backup',{pass:backupPass})
 family=await invoke('leave')
 const add=(name,role,source='',pass='')=>call('add_member',{token:family.token,name,role,source,pass})
 family=await add('Second','child')
 const other=await enter(1)
 assert.equal(other.member.id,family.members[1].id)
 assert.notEqual(other.member.id,member.member.id)
 assert(Object.values(snapshot(other)).every(rows=>rows.length===0))
 assert.deepEqual((await catalog(other.token)).rows,[])
 await assert.rejects(catalog(token),{code:'session.locked'})
 await assert.rejects(state(),{code:'session.locked'})
 await assert.rejects(invoke('add',{entry:daily(mon,140)}),{code:'session.locked'})
 await assert.rejects(call('save_encounter',{token:other.token,change:edit(uuid(),visitEdit.row)}),{code:'record.linkLost'})
 await assert.rejects(call('original_pdf',{token:other.token,id:report.id}),{code:'input.invalid'})
 const secondRow={...row,value:'4.60'}
 const secondReport=await call('import_pdf',{token:other.token,name:report.name,pages:3,data,candidates:[secondRow]})
 assert.notEqual(secondReport.id,report.id)
 await call('review',{token:other.token,id:secondReport.id,decision:{index:0,row:secondRow,skip:false}})
 for(const date of week)await call('add',{token:other.token,entry:daily(date,110)})
 family=await call('leave',{token:other.token})
 await assert.rejects(add('Wrong password','restore',source,'Invalid-test-pass!'))
 family=await call('refresh_family',{token:family.token})
 assert.equal(family.members.length,2)
 family=await add('Restored','restore',source,backupPass)
 assert.equal(new Set(family.members.map(m=>m.id)).size,3)
 const restored=await enter(2)
 assert.equal(restored.member.id,family.members[2].id)
 assert.notEqual(restored.member.id,member.member.id)
 assert.equal(restored.member.creationOrigin,'restore')
 assert.notEqual(restored.profile,original.profile)
 assert.deepEqual(snapshot(restored),snapshot(original))
 assert.deepEqual(verify(restored,ids),counts)
 await verifyCatalog(restored.token)
 const restoredBytes=await call('original_pdf',{token:restored.token,id:report.id})
 assert(Buffer.from(restoredBytes).equals(Buffer.from(data,'base64')))
 await assert.rejects(call('original_pdf',{token:restored.token,id:secondReport.id}),{code:'input.invalid'})
 assert.deepEqual(await call('read_alerts',{token:restored.token}),{...settings,enabled:false})
 assert.deepEqual(await call('reminder_agenda',{token:restored.token}),[])
 // These changes are confined to the restored profile.
 const copy=()=>call('refresh_session',{token:restored.token})
 const update=(kind,change)=>call('save_'+kind,{token:restored.token,change})
 await update('medication',edit(med,null,1,'voidResult'))
 const orphan=await copy()
 const reactions=publicRows(orphan).filter(r=>r.category==='reaction')
 assert.equal(reactions.length,2)
 assert(reactions.every(r=>r.links.length===0))
 await update('medication',edit(med,null,2,'reinstate'))
 assert(publicRows(await copy()).some(r=>r.category==='reaction'&&r.links.includes(med+'@3')))
 await update('encounter',edit(visit,{...visitEdit.row,advice:'PRIVATE-revised'},1,'correct'))
 const revised=await copy()
 const oldAdvice=medLinks(revised.episodes,revised.encounters,medications(revised.medications)).get('encounter:'+visit+'@'+ids.advice)
 assert.equal(oldAdvice.active,false)
 assert.match(oldAdvice.label,/PRIVATE-advice/)
 assert(!publicRows(revised).find(r=>r.category==='medication').links.some(k=>k.startsWith(visit)))
 await call('add',{token:restored.token,entry:daily(prior,109)})
 family=await call('leave',{token:restored.token})
 const second=await enter(1)
 assert.equal(second.entries.length,7)
 assert(second.entries.every(e=>e.values[0]==='110'))
 assert.equal(second.reports.length,1)
 assert.equal(second.reports[0].id,secondReport.id)
 assert.equal(publicRows(second).find(r=>r.category==='labs').value,'4.60')
 assert.equal(second.medications.length+second.sleeps.length+second.activities.length+second.episodes.length+second.follows.length,0)
 family=await call('leave',{token:second.token})
 const first=await enter(0)
 assert.deepEqual(snapshot(first),snapshot(original))
 assert.deepEqual(await call('read_alerts',{token:first.token}),settings)
 await call('logout')
 console.log('PASS: P2 week, two members and restored copy, revision links, alert isolation, summary counts',counts)
}
