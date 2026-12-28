// Real frozen meals.ts + lifestyle.ts, not a second algorithm implementation.
import fs from 'node:fs'
import assert from 'node:assert/strict'
import {pathToFileURL} from 'node:url'
const [src,dir,out]=process.argv.slice(2)
const M=await import(pathToFileURL(src+'/meals.ts')), L=await import(pathToFileURL(src+'/lifestyle.ts'))
const tbl=name=>fs.readFileSync(dir+'/'+name,'utf8').trimEnd().split('\n').slice(1).map(s=>s.split('\t'))
const ref=s=>/^\d+$/.test(s)?Number(s).toString(16).padStart(32,'0'):s
const text=s=>s==='-'?'':s==='@nbsp'?'\u00a0':s==='@nel'?'\u0085':s.startsWith('@emoji')?'😀'.repeat(Number(s.slice(6))):s
const opt=s=>s==='~'?null:text(s)
const food=s=>{const [name,drink,amount,unit]=s.split('|');return {name:text(name),drink:drink==='1',amount:opt(amount),unit:text(unit)}}
const row=c=>({kind:c[1],name:opt(c[2]),meal:c[3]==='~'?null:{start:c[3],end:opt(c[4]),day:c[5],origin:c[6]==='~'?null:{id:ref(c[6]),revision:Number(c[7])},links:c[8]==='-'?[]:c[8].startsWith('@links')?Array.from({length:Number(c[8].slice(6))},(_,i)=>'symptom:'+ref(String(i+1))):c[8].split(';').map(k=>k.split(':')[0]+':'+ref(k.split(':')[1]))},
 foods:c[9]==='-'?[]:c[9].startsWith('@repeat')?Array.from({length:Number(c[9].slice(7))},()=>food('Food|0|~|-')):c[9].split(';').map(food),
 tags:c[10]==='-'?[]:c[10].startsWith('@tags')?Array.from({length:Number(c[10].slice(5))},(_,i)=>'tag'+i):c[10].split(';').map(text),source:text(c[11]),note:text(c[12])})
const fields=new Map(tbl('fields.tsv').map(c=>[c[0],row(c)])),hist=[],trace=[]
const cutoff='2026-12-28T21:00',end='2026-12-28'
let t=0
for(const [step,id,action,expect,rowName,heads,sig] of tbl('timeline.tsv')){
 hist.push({food:{id:ref(id),operation:ref(String(100+Number(step))),action,expected:Number(expect),row:rowName==='-'?null:fields.get(rowName),reason:action==='create'?'':'fixture'},at:'2026-12-29T00:00:00Z'})
 const projected=M.project(hist),want=heads.split(';').map(s=>s.split(':'))
 assert.equal(projected.length,want.length,step)
 for(const [key,f,v,flag] of want){const h=projected.find(x=>x.id===ref(key));assert.ok(h,step);assert.deepEqual(h.row,fields.get(f),step);assert.equal(h.history.length,Number(v));assert.equal(h.voided,flag==='v')}
 const a=M.statistics(projected,end,3)
 const got=[a.count,a.drinks,a.logged].join(',')+'|'+a.days.map(d=>d.times.join(',')||'_').join('|')+'|'+[a.byKind.find(x=>x.kind==='drink').count,a.byKind.find(x=>x.kind==='dinner').count].join(',')
 assert.equal(got,sig,step);trace.push(step+':'+heads+':'+got);t++
}
let f=0
const fieldChecks=[
 ['mealBase',true],['unknownNoUnit',true],['unknownWithUnit',false],['knownMissingUnit',false],['zero',true],['trailingZeros',true],['amount-negative',false],['amount-scientific',false],['tooManyWhole',false],['tooManyFrac',false],['badEndOrder',false],['futureDay',false],['foods40',true],['foods41',false],
 // Actual UI helper accepts these raw inputs; native/full contract remains authoritative.
 ['duplicateTags',true],['badOriginId',true],['negativeYear',true],['invalidDate',true]
]
for(const [key,want] of fieldChecks){assert.equal(M.validRow(fields.get(key),cutoff),want,key);f++}
const recipe=structuredClone(fields.get('template1'))
const item=M.project([{food:{id:ref('1'),action:'create',row:recipe}}])[0]
const draft=M.useTemplate(item,'2026-12-28T12:30')
assert.deepEqual(draft,{...fields.get('template1'),name:null,meal:{start:'2026-12-28T12:30',end:null,day:'2026-12-28',origin:{id:ref('1'),revision:1},links:[]}})
recipe.foods[0].amount='777';recipe.tags.push('noise')
assert.equal(draft.foods[0].amount,'00125.125000');assert.deepEqual(draft.tags,['night','raw'])
assert.deepEqual(M.parseTags(' a, b，a,  '),['a','b'])
assert.equal(M.similar(M.project(hist.slice(0,11)),fields.get('directUnknown')),true)
assert.equal(M.statistics(M.project(hist.slice(0,12)),end,3).count,4)
assert.deepEqual(M.kinds,['breakfast','lunch','dinner','snack','drink','other'])
// Use actual C4 calendarRows/trend over separately supplied C4 snapshots. Not a writer.
assert.equal(L.units.water,'mL');assert.ok(L.presets.quantity.includes('water'))
const entries0=Object.fromEntries(tbl('water.tsv').map(c=>[ref(c[0])+'-0',{metric:ref(c[1]),batch:null,reading:{date:c[2],time:c[3],value:opt(c[4]),note:''},voided:false,revisions:[0]}]))
let w=0
for(const [stage,metric,enabled,voidOp,want] of tbl('water-states.tsv')){
 const entries=structuredClone(entries0);if(voidOp!=='-')entries[ref(voidOp)+'-0'].voided=true
 const templates={[ref('100')]:{name:'Renamed water',kind:'quantity',unit:'mL',enabled:enabled==='1'},[ref('101')]:{name:'Coffee',kind:'quantity',unit:'mL',enabled:true}}
 const book={entries,templates,events:[]}
 const rows=L.calendarRows(book).filter(x=>entries[x.id].metric===ref(metric))
 const got=L.trend(rows,'quantity',end,3).map(d=>(d.value??'_')+':'+d.unknown+':'+(d.values.join(',')||'_')).join('|')
 assert.equal(got,want,stage);trace.push(stage+':'+got);w++
}
// C3 meal drink count is 4 but C4 water values remain 0/unknown/125.125000 and coffee is not water.
assert.deepEqual(Object.values(entries0).map(e=>e.reading.value),['0.00',null,'125.125000','500'])
assert.equal(M.statistics(M.project(hist),end,3).drinks,4)
assert.equal(L.trend(Object.values(entries0).filter(x=>x.metric===ref('101')).map(e=>e.reading),'quantity',end,3).at(-1).value,'500')
fs.writeFileSync(out,trace.join('\n')+'\n')
console.log('Actual TS C3 timeline='+t+', field preflight='+f+', template/snapshot/duplicate/kinds=7, water preset=2, C4 view='+w+', water separation=3')
