import test from 'node:test'
import assert from 'node:assert/strict'
import {extract,series} from '../src/reports.ts'
import {ocrRows} from '../src/ocr.ts'
import {inScope,changedFields,correctedCount} from '../src/reportReview.ts'
const cell=(text,x,y)=>({text,x,y,w:82,h:16})
const table=(head,body)=>[cell('Collection date',40,30),cell('2026/2/8',200,30),...head.map((s,i)=>cell(s,40+i*160,90)),...body.map((s,i)=>cell(s,40+i*160,140))]
const lines=cells=>cells.map(({text,x,y,w,h})=>({text,rect:[x,y,w,h],confidence:.98}))
const cells=table(['Test name','Previous result','Current result','Units','Flag','Reference range'],['Synthetic A','99','5.20','mg/L','*','3–6'])
test('D4 text and scan paths agree on current value, sampling date, exact box, range and flag',()=>{
 const expected={metric:'Synthetic A',date:'2026-02-08',value:'5.20',unit:'mg/L',flag:'*',range:'3–6',rect:[360,140,82,16],page:3,context:''}
 assert.deepEqual(extract(cells,3),[expected])
 assert.deepEqual(ocrRows(lines(cells),3),[{...expected,confidence:.98}])
})
test('D4 supports explicit current-only tables and rejects unlabelled history and detached comparison signs',()=>{
 const rows=table(['检验项目','本次结果','计量单位'],['合成乙','4.000','μg/L'])
 assert.equal(extract(rows,2)[0].value,'4.000')
 assert.deepEqual(extract([...rows,cell('9.9',540,140)],2),[])
 assert.deepEqual(extract([...rows,cell('采样日期',40,60)],2),[])
 assert.deepEqual(extract([...rows,cell('结果',530,90)],2),[])
 const split=[...cells,{...cell('<',335,140),w:10}]
 assert.deepEqual(extract(split,1),[])
 assert.deepEqual(ocrRows(lines(split),1),[])
})
test('D4 review scope keeps source indices, counts a corrected decision once and excludes pending and skipped rows',()=>{
 const [row]=extract(cells,3)
 const a={index:8,state:'labPending',row:{...row,confidence:.65,date:''}}
 assert(inScope(a,'attention',1))
 assert(inScope(a,'date',1))
 assert(!inScope(a,'page',1))
 assert(!inScope({...a,state:'labDone'},'attention',3))
 const edited={...row,value:'5.21',unit:'g/L'}
 assert.deepEqual(changedFields(row,edited),['value','unit'])
 const report={id:'test',candidates:[row,row,row],decisions:[{index:0,row:edited,skip:false},{index:1,row,skip:true}]}
 assert.equal(correctedCount(report),1)
 assert.equal(series([report]).flat().length,1)
 assert.equal(row.value,'5.20')
})

test('D4 OCR current-only tables reject an unlabelled numeric history column',()=>{
 const rows=table(['Test name','Current result','Units'],['Synthetic B','4.000','mg/L'])
 assert.equal(ocrRows(lines(rows),2)[0].value,'4.000')
 assert.deepEqual(ocrRows(lines([...rows,cell('9.9',540,140)]),2),[])
})