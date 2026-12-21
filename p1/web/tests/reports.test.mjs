import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {extract,series,groupIndex,labGroupKey,fieldState,NOT_PROVIDED} from '../src/reports.ts'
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
 const selected=labGroupKey(before[1][0])
 assert.equal(groupIndex(before,selected),1)
 report.revisions.push({change:{index:1,action:'voidResult',row:null}})
 const after=series([report])
 assert.equal(after.length,1)
 assert.equal(groupIndex(after,selected),0)
 assert.equal(after[groupIndex(after,selected)][0].metric,'血糖')
 assert.equal(groupIndex([],selected),0)
})

test('preserves selected lab group after date filtering',()=>{
 const [row]=extract(cells,1)
 const decisions=['A','B','C','D'].map((metric,index)=>({index,row:{...row,metric,date:metric==='A'?'2026-12-19':'2026-12-18'},skip:false}))
 const after=series([{id:'a',name:'Synthetic',decisions}]).map(g=>g.filter(p=>p.date<='2026-12-18')).filter(g=>g.length)
 const key=JSON.stringify(['C',row.unit,row.context])
 assert.equal(after[groupIndex(after,key)]?.[0]?.metric,'C')
})

test('reference text is literal, and only an explicit manual phrase means not provided',()=>{
 assert.equal(fieldState(''),'notRecorded')
 assert.equal(fieldState('   '),'notRecorded')
 assert.equal(fieldState(undefined),'notRecorded')
 assert.equal(fieldState('3.9–6.1'),'recorded')
 assert.equal(fieldState('<5.2'),'recorded')
 assert.equal(fieldState('↑'),'recorded')
 assert.equal(fieldState(NOT_PROVIDED),'notProvided')
 assert.equal(fieldState(' 原报告未提供 '),'notProvided')
 assert.equal(NOT_PROVIDED,'原报告未提供')
})

test('review list and lab trend detail expose range, source flag and original report',()=>{
 const reports=readFileSync(new URL('../src/Reports.vue',import.meta.url),'utf8')
 const trends=readFileSync(new URL('../src/LabTrends.vue',import.meta.url),'utf8')
 assert.match(reports,/data-test="review-range"[\s\S]*fieldText\(r\.row\.range\)/)
 assert.match(reports,/data-test="review-flag"[\s\S]*fieldText\(r\.row\.flag\)/)
 assert.match(reports,/class="review-report">\{\{t\('labViewReport'\)\}\}/)
 assert.match(trends,/data-test="lab-detail"[\s\S]*data-test="lab-range"[\s\S]*data-test="lab-flag"[\s\S]*data-test="lab-report-link"/)
 assert.match(trends,/@keydown\.left\.prevent="step\(-1\)"/)
 assert.match(trends,/@keydown\.enter\.prevent="openPoint\(\)"/)
 assert.match(trends,/:data-lab-id="p\.id" :data-lab-index="p\.index"/)
})

const labHeader=(rangeHeader='参考区间',flagHeader='原文标记',date='2026-12-01')=>[
 {text:'采样日期',x:50,y:100,w:70,h:40},{text:date,x:300,y:100,w:70,h:40},
 {text:'项目',x:50,y:200,w:70,h:40},{text:'上次',x:300,y:200,w:100,h:40},
 {text:'本次',x:470,y:200,w:100,h:40},{text:'单位',x:630,y:200,w:70,h:40},
 ...(rangeHeader?[{text:rangeHeader,x:740,y:200,w:90,h:40}]:[]),
 ...(flagHeader?[{text:flagHeader,x:870,y:200,w:90,h:40}]:[]),
]
const labRow=(name,value,range,flag,y=350,prev='4.91',unit='mmol/L')=>[
 {text:name,x:50,y,w:80,h:40},{text:prev,x:300,y,w:70,h:40},{text:value,x:470,y,w:70,h:40},
 {text:unit,x:630,y,w:70,h:40},{text:range,x:740,y,w:70,h:40},{text:flag,x:870,y,w:40,h:40},
]
test('本次／上次并列：只认本次读数，参考区间与原文标记各归本行本列',()=>{
 const rows=extract([...labHeader(),...labRow('血糖','5.24','3.9–6.1','↑'),...labRow('总胆固醇','4.10','0–5.2','',410)],4)
 assert.equal(rows.length,2)
 assert.equal(rows[0].value,'5.24')
 assert.equal(rows[0].range,'3.9–6.1')
 assert.equal(rows[0].flag,'↑')
 assert.equal(rows[1].range,'0–5.2')
 assert.equal(rows[1].flag,'')
})
test('不同医院同一指标区间不同：每条读数各随自己的原报告区间进入趋势，不铺统一正常带',()=>{
 const first=extract([...labHeader('参考范围','提示','2026-11-01'),...labRow('血糖','5.24','4.4–6.1','↑')],1)[0]
 const second=extract([...labHeader('参考区间','原文标记','2026-12-01'),...labRow('血糖','5.24','3.9–6.1','↑')],2)[0]
 assert.equal(first.range,'4.4–6.1');assert.equal(second.range,'3.9–6.1')
 const group=series([{id:'a',name:'甲医院',decisions:[{index:0,row:first,skip:false}],revisions:[]},{id:'b',name:'乙医院',decisions:[{index:0,row:second,skip:false}],revisions:[]}])[0]
 assert.deepEqual(group.map(p=>p.range),['4.4–6.1','3.9–6.1'])
 assert.deepEqual(group.map(p=>p.value),['5.24','5.24'])
})
test('reference columns are optional and only explicit, unambiguous headers attach; missing stays empty',()=>{
  const without=extract([...labHeader('', ''),...labRow('血糖','5.24','3.9–6.1','↑')],1)
  assert.equal(without.length,1);assert.equal(without[0].range,'');assert.equal(without[0].flag,'');assert.equal(without[0].unit,'mmol/L')
  const dup=[...labHeader(),...labHeader().filter(c=>c.text==='参考区间'),...labRow('血糖','5.24','3.9–6.1','↑')]
  const rows=extract(dup,1)
  assert.equal(rows.length,1);assert.equal(rows[0].range,'');assert.equal(rows[0].flag,'↑');assert.equal(rows[0].unit,'mmol/L')
})
test('keeps Chinese-only units in text-layer rows, including mixed-unit pages',()=>{
 const rows=extract([...labHeader(),
  ...labRow('心率','72','60–100','',350,'70','次/分'),
  ...labRow('呼吸频率','18','12–20','',410,'16','次/分'),
  ...labRow('血糖','5.24','3.9–6.1','↑',470,'5.0','mmol/L'),
 ],4)
 assert.deepEqual(rows.map(r=>[r.metric,r.unit]),[['心率','次/分'],['呼吸频率','次/分'],['血糖','mmol/L']])
 assert.equal(extract([...labHeader(),...labRow('血氧','98','95–100','',350,'97','%')],1)[0]?.unit,'%')
})
