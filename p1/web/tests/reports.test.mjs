import test from 'node:test'
import assert from 'node:assert/strict'
import {extract,series,groupIndex} from '../src/reports.ts'
const cells=['采样日期','2026-12-01','项目','本次','上次','单位','血糖','5.20','4.9','mmol/L'].map((text,i)=>({text,x:[50,300,50,300,500,750,50,300,500,750][i],y:i<2?100:i<6?200:350,w:70,h:40}))
test('only use the current column with an explicit sampling date',()=>{
 const rows=extract(cells,2)
 assert.equal(rows.length,1)
 assert.deepEqual(rows[0],{page:2,rect:[300,350,70,40],metric:'血糖',value:'5.20',unit:'mmol/L',date:'2026-12-01',context:'',range:'',flag:''})
 for(const i of [0,1,3,7,9])assert.equal(extract(cells.filter((_,k)=>k!==i),1).length,0)
 assert.equal(extract([...cells,cells[3]],1).length,0)
 assert.equal(extract(cells.map((c,i)=>i===7?{...c,text:'<5.2'}:c),1).length,0)
})
test('isolate pending, skipped and incomparable readings, preserve same-day evidence',()=>{
 const [row]=extract(cells,1)
 const decision=(index,patch={},skip=false)=>({index,row:{...row,...patch},skip})
 const groups=series([{id:'a',candidates:[row],decisions:[]}])
 assert.equal(groups.length,0)
 const all=series([{id:'b',decisions:[decision(0),decision(1,{value:'5.1'}),decision(2,{},true),decision(3,{unit:'mg/dL'}),decision(4,{context:'fasting'})]}])
 assert.equal(all.length,3)
 assert.deepEqual(all[0].map(p=>p.index),[0,1])
})

test('edits regroup points without replacing original, void hides, restore uses latest revision',()=>{
 const [row]=extract(cells,1)
 const r={id:'a',name:'Test',decisions:[{index:0,row,skip:false},{index:1,row,skip:false}],revisions:[]}
 assert.equal(series([r])[0].length,2)
 const changed={...row,date:'2026-12-03',value:'91.00',unit:'mg/dL'}
 r.revisions.push({change:{index:1,action:'correct',row:changed}})
 assert.equal(series([r]).length,2)
 assert.equal(series([r])[1][0].value,'91.00')
 r.revisions.push({change:{index:1,action:'voidResult'}})
 assert.equal(series([r]).length,1)
 assert.equal(series([r])[0][0].index,0)
 r.revisions.push({change:{index:1,action:'reinstate'}})
 assert.equal(series([r])[1][0].date,'2026-12-03')
 assert.equal(series([r])[1][0].value,'91.00')
 assert.equal(r.decisions[1].row.value,'5.20')
})
test('voiding the selected lab group falls back to the first available group',()=>{
 const [row]=extract(cells,1)
 const report={id:'a',name:'Test',decisions:[{index:0,row,skip:false},{index:1,row:{...row,metric:'白细胞',unit:'10^9/L'},skip:false}],revisions:[]}
 const before=series([report])
 assert.equal(before.length,2)
 assert.equal(groupIndex(before.length,1),1)
 report.revisions.push({change:{index:1,action:'voidResult',row:null}})
 const after=series([report])
 assert.equal(after.length,1)
 assert.equal(groupIndex(after.length,1),0)
 assert.equal(after[groupIndex(after.length,1)][0].metric,'血糖')
 for(const [count,current] of [[0,0],[0,3],[2,-1],[2,1.5],[2,2]])assert.equal(groupIndex(count,current),0)
})
