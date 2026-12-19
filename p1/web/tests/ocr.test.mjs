import test from 'node:test'
import assert from 'node:assert/strict'
import {OCR_LOW,lowConfidence,unitSuspect,ocrDate,ocrRows,textLayerUsable} from '../src/ocr.ts'

const line=(text,x,y,w=80,h=42,confidence=0.99)=>({text,confidence,rect:[x,y,w,h]})
// Header order mirrors a report where the previous column sits left of the current column.
const header=[line('检验项目',60,210,120),line('上次结果',470,211,110),line('本次结果',610,210,110),line('单位',770,209,70)]
const row=(name,value,unit,y=275,vConf=0.99,uConf=0.99,extra=[])=>[
 line(name,60,y,130),line('4.91',470,y,70),line(value,610,y,70,42,vConf),line(unit,770,y,80,42,uConf),...extra,
]
test('explicit headers map swapped columns and keep recognized values and units verbatim',()=>{
 const rows=ocrRows([line('模拟体检检验报告（非真实数据）',60,50,300),line('样本编号 HD001 体检项目结果对照',60,110,300),...header,...row('空腹血糖','5.24','mmol/L'),...row('丙氨酸氨基转移酶','<8','U/L',330),...row('白细胞计数','5.31','10^9/L',385,0.98,0.62)],1)
 assert.equal(rows.length,2)
 assert.deepEqual(rows[0],{page:1,rect:[610,275,70,42],metric:'空腹血糖',date:'',value:'5.24',unit:'mmol/L',context:'',range:'',flag:'',confidence:0.99})
 assert.equal(rows[1].metric,'白细胞计数')
 assert.equal(rows[1].unit,'10^9/L')
 assert.equal(rows[1].confidence,0.62)
 assert.equal(lowConfidence(rows[0]),false)
 assert.equal(lowConfidence(rows[1]),true)
 assert.equal(lowConfidence({}),false)
 assert.equal(OCR_LOW,0.9)
})
test('sampling date is read only when explicit and unambiguous',()=>{
 assert.equal(ocrDate([line('报告日期 2026-12-02',400,120,200)]),'')
 assert.equal(ocrDate([line('2026-12-02',400,120,200)]),'')
 assert.equal(ocrDate([line('采样日期 2026-12-01',60,120,200),...header]),'2026-12-01')
 assert.equal(ocrDate([line('采样日期',60,120,100),line('2026/12/01',180,120,120)]),'2026-12-01')
 assert.equal(ocrDate([line('采样日期 2026-12-01',60,120,200),line('报告日期 2026-12-02',400,120,200)]),'2026-12-01')
 assert.equal(ocrDate([line('报告日期 2026-12-02',400,120,200),line('打印日期 2026-12-03',60,120,200)]),'')
 assert.equal(ocrDate([line('采样日期 2026-02-30',60,120,200)]),'')
 assert.equal(ocrRows([line('采样日期 2026-12-01',60,120,200),...header,...row('血糖','5.2','mmol/L')],2)[0].date,'2026-12-01')
})
test('tilted headers within the text-height band still map the table',()=>{
 const tilted=[line('检验项目',64,227,118),line('本次结果',583,219,120),line('上次结果',763,221,120),line('单位',937,226,75)]
 const body=[line('低密度脂蛋白',60,300,160),line('3.05',610,300,70),line('mmol/L',935,300,90),line('2.72',765,300,70)]
 const rows=ocrRows([...tilted,...body],3)
 assert.equal(rows.length,1)
 assert.equal(rows[0].metric,'低密度脂蛋白')
 assert.equal(rows[0].unit,'mmol/L')
 assert.equal(rows[0].value,'3.05')
})
test('ambiguous rows and pages without a clear table are not guessed',()=>{
 assert.equal(ocrRows([...header,...row('血糖','5.24','mmol/L'),line('4.90',610,285,70)],1).length,0)
 assert.equal(ocrRows([...header.filter(h=>!h.text.includes('本次')),...row('血糖','5.24','mmol/L')],1).length,0)
 assert.equal(ocrRows([line('样本编号 HD001 体检项目结果对照',60,110,300)],1).length,0)
 const noUnit=ocrRows([...header,...row('血糖','5.24','')],1)
 assert.equal(noUnit.length,0)
})
test('only pages without a usable text layer are sent to OCR',()=>{
 assert.equal(textLayerUsable([{text:'�'.repeat(24)}]),false)
 assert.equal(textLayerUsable([{text:'模拟医院体检结果对照报告（内部资料）'}]),false)
 assert.equal(textLayerUsable([]),false)
 assert.equal(textLayerUsable([{text:'  '},{text:'1 / 3'}]),false)
 assert.equal(textLayerUsable([{text:'采样日期 2026-12-01 项目 本次 单位 血糖 5.2 mmol/L'}]),true)
})
test('unknown units are flagged without rewriting the recognized unit',()=>{
 for(const u of ['mmol/L','μmol/L','µmol/L','U/L','%','10^9/L','g/L'])assert.equal(unitSuspect(u),false,u)
 for(const u of ['1/n','1/6','7/6','umol/L','','mmol / L?'])assert.equal(unitSuspect(u),true,u)
 const rows=ocrRows([...header,...row('血红蛋白','131','1/6',275,0.98,0.92)],1)
 assert.equal(rows[0].unit,'1/6')
 assert.equal(lowConfidence(rows[0]),false)
 assert.equal(unitSuspect(rows[0].unit),true)
})
