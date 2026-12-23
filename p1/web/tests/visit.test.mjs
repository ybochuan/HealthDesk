import test from 'node:test'
import assert from 'node:assert/strict'
import {facts,scope,numbered,comparisons} from '../src/visit.ts'
const e={id:'a',kind:'weight',time:'12:00',date:'2026-12-01',values:['60.00'],context:'',note:'private',zone:'Asia/Shanghai',source:'CSV · file.csv'}
const session={entries:[e,{...e,id:'b'}],changes:[{edit:{row:{...e,values:['60.50']},expected:1,action:'correct'}},{edit:{row:{...e,id:'b'},expected:1,action:'voidResult'}}],reports:[{id:'r',name:'secret.pdf',decisions:[{index:0,row:{date:e.date,metric:'test',value:'1.0',unit:'U',context:'',page:1}},{index:1,skip:true,row:{}}],candidates:[{},{}]}],follows:[{edit:{action:'create',plan:'p',due:e.date,reason:'secret',link:'a@2'}},{edit:{plan:'p',action:'finish',link:'r:0@1'}}]}
test('inclusive scope, current valid results only and consent per note',()=>{
 const rows=facts(session,k=>k)
 assert.equal(rows.length,3)
 assert.equal(rows[0].value,'60.50')
 assert.equal(scope(rows,e.date,e.date,['weight','plans']).length,2)
 assert.equal(scope(rows,'2026-12-02','2026-12-31',['weight']).length,0)
 const selected=numbered(rows,new Set(['p']))
 assert.equal(selected[0].note,'')
 assert.equal(selected[2].note,'secret')
 assert.equal(selected[2].related,'#1 → #2')
 assert.equal(numbered([rows[2]],new Set())[0].related,'')
 assert(!JSON.stringify(selected).includes('file.csv'))
 assert(!JSON.stringify(selected).includes('secret.pdf'))
})
test('comparison requires distinct times, same unit and context',()=>{
 const [a]=facts(session,k=>k)
 const b={...a,time:'09:00'}
 assert.equal(comparisons([a,b]).length,1)
 for(const c of [a,{...b,unit:'lb'},{...b,context:'other'}])assert.equal(comparisons([a,c]).length,0)
})

const observation=(id,date,time,offset,value,zone='America/New_York')=>({...e,id,date,time,offset,values:[value],zone})
const view=(entries,reports=[])=>facts({entries,reports,changes:[],follows:[]},k=>k)
test('daily summary uses actual order across the DST fold, like the trend',()=>{
 const a=observation('first','2026-11-01','01:45',-240,'60'),b=observation('last','2026-11-01','01:15',-300,'61')
 const rows=view([a,b])
 assert.deepEqual(rows.map(r=>r.value),['61','60'])
 assert.deepEqual(comparisons(rows)[0].map(r=>r.value),['61','60'])
})
test('two 01:30 readings with distinct offsets compare; two clocks denoting one instant do not',()=>{
 const a=observation('first','2026-11-01','01:30',-240,'60'),b=observation('last','2026-11-01','01:30',-300,'61')
 assert.deepEqual(comparisons(view([a,b]))[0]?.map(r=>r.value),['61','60'])
 const c=observation('paris','2026-11-01','06:30',60,'61','Europe/Paris')
 assert.equal(comparisons(view([a,c])).length,0)
})
test('different travel dates remain on the recorded date; comparison endpoints follow real instants',()=>{
 const a=observation('tokyo','2026-12-15','00:30',540,'60','Asia/Tokyo'),b=observation('la','2026-12-14','20:00',-480,'61','America/Los_Angeles')
 const rows=view([a,b]);assert.deepEqual(rows.map(r=>r.date),['2026-12-15','2026-12-14'])
 assert.deepEqual(comparisons(rows)[0].map(r=>r.value),['61','60'])
})
test('date-only lab rows on the same day do not acquire a fictional order',()=>{
 const r=session.reports[0],d=r.decisions[0]
 const rows=view([],[{...r,candidates:[{},{}],decisions:[d,{...d,index:1,row:{...d.row,value:'2'}}]}])
 assert.equal(rows.length,2);assert.equal(comparisons(rows).length,0)
})
