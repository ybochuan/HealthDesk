import fs from 'node:fs'
import assert from 'node:assert/strict'
import {pathToFileURL} from 'node:url'
const [source,dir,out]=process.argv.slice(2)
const {cases,summary,completedDays,status,levels}=await import(pathToFileURL(source))
const tbl=name=>fs.readFileSync(dir+'/'+name,'utf8').trimEnd().split('\n').slice(1).map(l=>l.split('\t'))
const ref=s=>/^\d+$/.test(s)?Number(s).toString(16).padStart(32,'0'):s
const short=s=>BigInt('0x'+s).toString()
const text=s=>s==='-'?'':s==='@nbsp'?'\u00a0':s==='@newline'?'fixture\nline':s==='@nul'?'\0':s.startsWith('@emoji')?'😀'.repeat(Number(s.slice(6))):s
const opt=s=>s==='~'?null:text(s)
const row=c=>c[1]==='course'?{kind:'course',name:text(c[2]),source:text(c[3]),start:c[4],end:opt(c[5]),note:text(c[13])}:{kind:'symptom',parent:ref(c[6]),name:text(c[2]),date:c[7],time:c[8],zone:opt(c[9]),offset:Number(c[10]),utc:text(c[11]),level:text(c[12]),note:text(c[13])}
const fields=new Map(tbl('fields.tsv').map(c=>[c[0],row(c)])),events=[],trace=[],until='2026-11-10'
function ev(id,op,expected,action,r){return {edit:{id:ref(id),operation:ref(op),expected:Number(expected),action,row:r,reason:action==='create'?'':'fixture'},at:'2026-12-29T00:00:00.000Z'}}
let n=0
for(const [step,id,action,expected,rowName,heads,active,sum] of tbl('timeline.tsv')){
 events.push(ev(id,String(100+Number(step)),expected,action,rowName==='-'?null:fields.get(rowName)))
 const actual=cases(events),all=actual.flatMap(a=>[a,...a.points]);const want=heads.split(';').map(h=>h.split(':'))
 assert.equal(all.length,want.length,step)
 for(const [key,f,rev,flag] of want){
  const x=all.find(a=>a.id===ref(key));assert.ok(x,step);assert.deepEqual(x.row,fields.get(f),step);assert.equal(x.history.length,Number(rev));assert.equal(x.voided,flag==='v');assert.deepEqual(x.history,events.filter(e=>e.edit.id===x.id),step)
 }
 const visible=actual.filter(a=>!a.voided).sort((a,b)=>a.id.localeCompare(b.id))
 const activeSig=visible.map(a=>short(a.id)+':'+(a.points.filter(p=>!p.voided).map(p=>short(p.id)).join(',')||'_')).join(';')
 assert.equal(activeSig,active,step)
 const s=summary(actual,until),closedSig=visible.filter(c=>c.row.start<=until).map(c=>short(c.id)+':'+(completedDays(c.row,until)??'_')).join(';')
 const raw=[s.open,s.closed,s.total].join(',')+'|'+closedSig
 assert.equal(raw,sum,step);trace.push(step+':'+heads+':'+activeSig+':'+raw);n++
}
// Actual UI chronological tie policy: actual instant then ID, unlike native raw UTC lexical sort.
const tie=cases([ev('1','1',0,'create',fields.get('courseOpen')),ev('2','2',0,'create',fields.get('foldEarly')),ev('3','3',0,'create',fields.get('foldEarlyZeros'))])
assert.deepEqual(tie[0].points.map(x=>short(x.id)),['2','3'])
assert.equal(tie[0].points[1].row.utc,'2026-11-01T05:30:00.000Z')
const fold=cases(events.slice(0,3))[0].points
assert.deepEqual(fold.map(p=>[short(p.id),p.row.offset]),[['2',-240],['3',-300]])
assert.deepEqual(levels,['unknown','mild','moderate','severe','gone'])
assert.equal(completedDays(fields.get('courseOpen'),until),null)
assert.equal(completedDays(fields.get('courseVisit'),until),1)
assert.equal(completedDays(fields.get('courseClosed'),until),3)
assert.equal(completedDays(fields.get('courseClosed'),'2026-11-02'),null)
const future=cases([ev('8','999',0,'create',fields.get('courseFuture'))])
assert.deepEqual(summary(future,until),{open:0,closed:0,total:0})
const hidden=cases(events.slice(0,8)).find(c=>c.id===ref('1'))
assert.ok(hidden.voided&&hidden.points.some(p=>p.id===ref('2')&&!p.voided&&p.history.length===2))
assert.equal(status(fields.get('courseNarrow'),'2026-11-01'),'epEnd')
fs.writeFileSync(out,trace.join('\n')+'\n')
console.log('Actual episode.ts timeline='+n+', tie/fold/level/duration/future/archive/status=11')
