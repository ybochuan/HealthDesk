// D5 synthetic week through real Tauri IPC; account and restored member have isolated vaults.
const assert=require('node:assert/strict')
const {randomUUID}=require('node:crypto')
const {dailyState,daily,latest}=require('./web/src/model.ts')
const {calendarIndex}=require('./web/src/calendar.ts')
const {facts}=require('./web/src/visit.ts')
const runBusiness=require('./d5-business.cjs')
const uid=()=>randomUUID().replaceAll('-','')
const week=Array.from({length:7},(_,i)=>'2026-12-'+(14+i))
const [mon,,,,,,sun]=week
const snapshot=({token,profile,member,...data})=>data

module.exports=async function run(page,pass,backupPass){
 const call=async(command,args={})=>{
  const r=await page.evaluate(async({command,args})=>{
   try{return {value:await window.__TAURI_INTERNALS__.invoke(command,args)}}
   catch(e){return {error:typeof e?.code==='string'?e.code:'unexpected'}}
  },{command,args})
  if(r.error)throw Object.assign(Error(command+' '+r.error),{code:r.error})
  return r.value
 }
 const family=await call('authenticate',{username:'D5 synthetic household',pass,register:true})
 const original=await call('enter',{token:family.token,member:family.selfMemberId})
 assert.equal(original.member.id,family.selfMemberId)
 const token=original.token
 const invoke=(command,args={})=>call(command,{token,...args})
 const batch=uid(),removedBatch=uid()
 const rows=week.map((date,i)=>({id:uid(),kind:'bp',date,time:'07:30',zone:'UTC',offset:0,values:[String(120+i),'78'],context:'left',note:'D5 synthetic daily',source:'CSV · D5 virtual import row '+(i+1),batch}))
 await invoke('import_daily',{rows})
 await invoke('import_daily',{rows})
 const removed={...rows[6],id:uid(),batch:removedBatch,time:'19:30',values:['130','79']}
 await invoke('import_daily',{rows:[removed]})
 const before=await invoke('refresh_session')
 assert.equal(before.entries.length,8)
 assert.equal(latest(daily(dailyState(before.entries,before.changes).active,'bp','left',sun,7)).id,removed.id)
 await invoke('group_daily',{group:{operation:uid(),reason:'D5 synthetic undo',action:{kind:'undo',batch:removedBatch}}})
 const check=s=>{
  const state=dailyState(s.entries,s.changes)
  assert.deepEqual(state.active.map(r=>r.id).sort(),rows.map(r=>r.id).sort())
  assert.deepEqual(state.removed.map(r=>r.id),[removed.id])
  assert.deepEqual(daily(state.active,'bp','left',sun,7).map(p=>p.records[0]?.values[0]),rows.map(r=>r.values[0]))
  assert.equal(latest(daily(state.active,'bp','left',sun,7)).id,rows[6].id)
  const cal=calendarIndex({...s,events:s.follows},'bp','CSV')
  assert.deepEqual([...cal.keys()].sort(),week)
  assert.equal([...cal.values()].flat().filter(x=>x.type==='daily').length,7)
  assert.equal(facts(s,k=>k,mon,sun).filter(r=>r.category==='bp').length,7)
 }
 check(await invoke('refresh_session'))
 const ids=await runBusiness({call,token})
 const data=await invoke('refresh_session')
 check(data)
 const source=await invoke('backup',{pass:backupPass})
 let roster=await invoke('leave')
 roster=await call('add_member',{token:roster.token,name:'D5 restored',role:'restore',source,pass:backupPass})
 const restoredMember=roster.members.find(m=>m.creationOrigin==='restore')
 assert(restoredMember)
 const restored=await call('enter',{token:roster.token,member:restoredMember.id})
 assert.notEqual(restored.member.id,original.member.id)
 assert.equal(restored.member.id,restoredMember.id)
 await assert.rejects(invoke('refresh_session'),{code:'session.locked'})
 assert.deepEqual(snapshot(restored),snapshot(data))
 check(restored)
 await runBusiness.verify({call,token:restored.token},ids)
 await call('logout')
 console.log('PASS D5 native IPC seven-day daily undo, C1-C4 projections and isolated member restore')
}
