import test from 'node:test'
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { registerHooks } from 'node:module'
import { extract } from '../src/reports.ts'
import { ocrRows } from '../src/ocr.ts'

const cell=(text,x,y,w=40,h=14)=>({text,x,y,w,h})
const asOcr=cells=>cells.map(({text,x,y,w,h})=>({text,rect:[x,y,w,h],confidence:.99}))
const date=[cell('采样日期',60,35,90),cell('2026-12-01',170,35,90)]
const header=(y,current=550,previous=400)=>[
 cell('项目',60,y),cell('本次',current,y),cell('上次',previous,y),cell('单位',730,y),
]
const row=(metric,y,left,right)=>[
 cell(metric,60,y,80),cell(left,400,y),cell(right,550,y),cell('mmol/L',730,y,60),
]

test('OCR rejects a repeated table before it can suggest a previous value as current',()=>{
 const first=[...date,...header(100),...row('模拟甲',135,'4.91','5.24')]
 const second=[...header(230,400,550),...row('模拟乙',265,'3.22','6.33')]
 assert.equal(ocrRows(asOcr(first),1)[0]?.value,'5.24')
 assert.deepEqual(ocrRows(asOcr([...first,...second]),1),[])
})

const duplicateReferenceCells=[...date,...header(100),
  cell('参考区间',825,100,48),cell('参考范围',910,100,48),cell('提示',967,100,28),
  ...row('模拟甲',135,'4.91','5.24'),
  cell('3.9–5.8',825,135,45),cell('4.0–6.1',925,135,44),cell('↑',976,135,12),
 ]
for(const [parser,read] of [['text',extract],['OCR',(cells,page)=>ocrRows(asOcr(cells),page)]]){
 test(parser+' keeps ambiguous reference cells out of the flag lane',()=>{
  const rows=read(duplicateReferenceCells,1)
  assert.equal(rows.length,1)
  assert.equal(rows[0].range,'')
  assert.equal(rows[0].flag,'↑')
 })
}

// Stub only the Vite worker asset and PDF.js entry point; candidates() still runs the real page extraction and OCR routing.
const pdfAdapter=registerHooks({
 resolve(specifier,context,nextResolve){
  if(specifier==='pdfjs-dist/legacy/build/pdf.mjs')return nextResolve('data:text/javascript,'+encodeURIComponent(
   'export const GlobalWorkerOptions={}; export const getDocument=()=>{}; export const OPS={paintImageXObject:85,paintInlineImageXObject:86,paintInlineImageXObjectGroup:87,paintImageXObjectRepeat:88,paintImageMaskXObject:83,paintImageMaskXObjectGroup:84,paintImageMaskXObjectRepeat:89}'
  ),context)
  if(specifier==='pdfjs-dist/legacy/build/pdf.worker.min.mjs?url')return nextResolve('data:text/javascript,export default ""',context)
  if(context.parentURL?.endsWith('/src/pdf.ts')&&['./reports','./ocr'].includes(specifier))return nextResolve(specifier+'.ts',context)
  return nextResolve(specifier,context)
 },
})
const {candidates,pageImage}=await import('../src/pdf.ts')
pdfAdapter.deregister()
const pdfItem=({text,x,y,w,h})=>({str:text,transform:[1,0,0,1,x,y+Math.round(h*.88)],width:w,height:h})
const page=(cells,fnArray,rotate=0)=>({
 rotate,getTextContent:async()=>({items:cells.map(pdfItem)}),
 getViewport:()=>({width:1000,height:1000,convertToViewportPoint:(x,y)=>[x,y]}),
 getOperatorList:async()=>({fnArray}),cleanup:()=>{},
})
const title=[cell('模拟医院健康体检报告',60,20,120),...date,cell('第1页',50,900)]

test('PDF routes a mixed text-title and raster-table page to OCR but reports a text-only page as unrecognized',async()=>{
 const pages=[page(title,[85]),page(title,[])]
 assert.deepEqual(await candidates({numPages:2,getPage:async n=>pages[n-1]}),{rows:[],ocrPages:[1],unrecognizedPages:[2]})
})

test('text layers with unsupported tables are never silently skipped',async()=>{
 const cells=[cell('模拟医院检验报告',40,20,160),...date,cell('检查项目',40,120),cell('结果',300,120),cell('单位',600,120),cell('白细胞',40,170),cell('6.2',300,170),cell('10^9/L',600,170)]
 for(const rotate of [0,90]){
  const result=await candidates({numPages:1,getPage:async()=>page(cells,[],rotate)})
  assert.deepEqual(result,{rows:[],ocrPages:[],unrecognizedPages:[1]})
 }
})

test('all extracted rows are returned so the importer can refuse instead of silently truncating at 500',async()=>{
 const manyPage=(offset)=>{
  const cells=[cell('采样日期',0,10,60,6),cell('2026-12-01',120,10,70,6),cell('项目',0,30,30,6),cell('本次',100,30,30,6),cell('上次',160,30,30,6),cell('单位',220,30,30,6)]
  for(let i=0;i<130;i++){
   const y=200+i*6
   cells.push(cell('指标'+(offset+i),0,y,40,1),cell('72',100,y,20,1),cell('70',160,y,20,1),cell('bpm',220,y,30,1))
  }
  return page(cells,[])
 }
 const pages=[manyPage(0),manyPage(130),manyPage(260),manyPage(390)]
 const result=await candidates({numPages:4,getPage:async n=>pages[n-1]})
 assert.equal(result.rows.length,520)
 assert.equal(result.rows.at(-1)?.metric,'指标519')
 const source=readFileSync(new URL('../src/Reports.vue',import.meta.url),'utf8')
 assert.doesNotMatch(source,/slice\(0,\s*500\)/)
 assert.match(source,/baseRows\.length>MAX_CANDIDATES/)
 assert.match(source,/items\.length>MAX_CANDIDATES/)
})

test('pageImage always cleans up page resources when rendering rejects',async()=>{
 const previous=globalThis.document
 let cleaned=0
 globalThis.document={createElement:()=>({width:0,height:0})}
 try{
  const broken={
   getViewport:()=>({width:100,height:100}),
   render:()=>({promise:Promise.reject(new Error('render failed'))}),
   cleanup:()=>{cleaned++},
  }
  await assert.rejects(pageImage({getPage:async()=>broken},1),/render failed/)
  assert.equal(cleaned,1)
 }finally{
  if(previous===undefined)delete globalThis.document
  else globalThis.document=previous
 }
})

test('usable extracted rows skip the image scan, even on mixed pages',async()=>{
 const healthy=page([...date,...header(100),...row('模拟甲',135,'4.91','5.24')],[85])
 healthy.getOperatorList=async()=>{throw Error('must not inspect text-extracted pages')}
 const result=await candidates({numPages:1,getPage:async()=>healthy})
 assert.deepEqual(result.ocrPages,[])
 assert.equal(result.rows[0]?.value,'5.24')
})
