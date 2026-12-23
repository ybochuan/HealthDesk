// Synthetic input only. No raw text or screenshot leaves this isolated test.
const assert=require('node:assert/strict')
const fs=require('node:fs'),path=require('node:path')
function sample(){
 const layer=(rotated)=>{
  const words=[['Collection date',40,75],['2026/2/8',250,75],['Test name',40,150],['Previous result',250,150],['Current result',480,150],['Units',700,150],['Flag',860,150],
   [rotated?'Synthetic B':'Synthetic A',40,245],['99.00',250,245],[rotated?'6.00':'5.20',480,245],['mg/L',700,245],['*',860,245]]
  const data=words.map(([text,x,y])=>'BT /F 18 Tf '+(rotated?'0 1 -1 0 '+y+' '+x:'1 0 0 1 '+x+' '+(1000-y))+' Tm ('+text+') Tj ET').join('\n')
  return '<< /Length '+data.length+' >>\nstream\n'+data+'\nendstream'
 }
 const page=(n,rotate)=>'<< /Type /Page /Parent 2 0 R /MediaBox [0 0 1000 1000] /Rotate '+rotate+' /Resources << /Font << /F 3 0 R >> >> /Contents '+n+' 0 R >>'
 let pdf='%PDF-1.4\n',xref='xref\n0 8\n0000000000 65535 f \n'
 const objects=['<< /Type /Catalog /Pages 2 0 R >>','<< /Type /Pages /Kids [4 0 R 6 0 R] /Count 2 >>','<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>',page(5,0),layer(false),page(7,90),layer(true)]
 objects.forEach((body,i)=>{xref+=String(pdf.length).padStart(10,'0')+' 00000 n \n';pdf+=(i+1)+' 0 obj\n'+body+'\nendobj\n'})
 return Buffer.from(pdf+xref+'trailer\n<< /Root 1 0 R /Size 8 >>\nstartxref\n'+pdf.length+'\n%%EOF')
}
async function textFlow(page){
 const by=k=>page.locator('[data-test="'+k+'"]')
 await by('reports').click()
 await page.locator('input[type=file]').setInputFiles({name:'D4-Text.pdf',mimeType:'application/pdf',buffer:sample()})
 await by('owner').click()
 await by('import').click()
 const rows=page.locator('.review-row')
 await page.waitForSelector('.pdf-title')
 assert.equal(await rows.count(),2)
 await rows.nth(1).click()
 await page.waitForSelector('.paper .anchor')
 assert.equal(await by('value-field').locator('input').inputValue(),'6.00')
 assert.match(await page.locator('.toolbar').innerText(),/2 \/ 2/)
 const xy=await page.locator('.paper .anchor').evaluate(e=>[parseFloat(e.style.left),parseFloat(e.style.top)])
 assert.equal(xy[0],48)
 const strip=by('source-strip').locator('canvas')
 await strip.waitFor()
 assert(await strip.evaluate(c=>{
  const data=c.getContext('2d').getImageData(0,0,c.width,c.height).data
  return c.width>1000&&c.height>20&&data.some((v,i)=>i%4===0&&v<70&&data[i+2]>170)
 }))
 assert(Math.abs(xy[1]-23)<.2)
 await by('review-scope').selectOption('page')
 assert.equal(await rows.count(),1)
 assert.equal(await rows.first().getAttribute('data-review-index'),'1')
 await by('value-field').locator('input').fill('6.000')
 await by('review-changes').waitFor()
 await by('review-scope').selectOption('all')
 await rows.first().click()
 await rows.nth(1).click()
 assert.equal(await by('value-field').locator('input').inputValue(),'6.000')
 await by('confirm').click()
 await page.waitForSelector('.review-row.done')
 assert.match(await by('review-adjusted').innerText(),/1/)
 await by('review-scope').selectOption('pending')
 assert.equal(await rows.count(),1)
 assert.equal(await rows.first().getAttribute('data-review-index'),'0')
 await page.locator('aside nav button:first-child').click()
 await page.waitForSelector('.lab-point')
 assert.equal(await page.locator('.lab-point').count(),1)
 console.log('PASS D4 text, 90 degree display anchor, draft, correction count and confirmed-only trends')
}
async function score(page,fixture,elapsed){
 const {rows,cases}=JSON.parse(fs.readFileSync(path.join(path.dirname(fixture),'matrix.json'),'utf8').replace(/^\uFEFF/,''))
 const norm=s=>s.normalize('NFKC').replace(/\s/g,'').replace(/µ/g,'μ')
 const list=page.locator('.review-row')
 const stats={eligible:0,found:await list.count(),metric:0,current:0,unit:0,date:0,exact:0,missed:0,wrongColumn:0,anchorErrors:0,attention:0,unflaggedMismatch:0,importMs:elapsed}
 const time=Date.now(),used=new Set()
 for(const c of cases)if(!c.missing)stats.eligible+=rows.filter(r=>!/[<>]/.test(r[1])).length
 for(let i=0;i<stats.found;i++){
  const item=list.nth(i)
  const p=Number((await item.locator('.review-test small').innerText()).match(/P(\d+)/)[1])
  const c=cases[p-1]
  assert(!c.missing)
  await item.click()
  await page.waitForSelector('.paper .anchor')
  const {x,y,metric,value,unit,date}=await page.evaluate(()=>{
   const box=document.querySelector('.paper .anchor')
   const field=k=>document.querySelector('[data-test='+k+'-field] input').value
   return {x:(parseFloat(box.style.left)+parseFloat(box.style.width)/2)*12.4,y:(parseFloat(box.style.top)+parseFloat(box.style.height)/2)*14,
    metric:field('metric'),value:field('value'),unit:field('unit'),date:document.querySelector('.review-row.chosen .review-test small').textContent.match(/\d{4}-\d{2}-\d{2}/)?.[0]??''}
  })
  const a=(c.tilt||0)*Math.PI/180
  const cx=(x-620)*Math.cos(a)+(y-700)*Math.sin(a)+620
  const cy=-(x-620)*Math.sin(a)+(y-700)*Math.cos(a)+700
  const index=Math.round((cy-322)/76),key=p+'-'+index
  const expected=rows[index]
  if(!expected||Math.abs(322+76*index-cy)>34||used.has(key)){stats.anchorErrors++;continue}
  used.add(key)
  const [name,reading,previous,u]=expected
  if(/[<>]/.test(reading)){stats.anchorErrors++;continue}
  const left=(c.swap?635:420)+(c.indent?48-index%3*12:0)
  if(cx<left-10||cx>left+145||value===previous)stats.wrongColumn++
  const ok=[norm(metric)===norm(name),value===reading,norm(unit)===norm(u),date===(c.ambiguous?'':c.date)]
  ;['metric','current','unit','date'].forEach((k,j)=>stats[k]+=Number(ok[j]))
  if(ok.every(Boolean))stats.exact++
  if(await item.locator('.ocr-tag.low').count())stats.attention++
  else if(!ok.every(Boolean)){
   stats.unflaggedMismatch++
   console.log('Synthetic mismatch without warning',p,index+1,ok.map((v,j)=>v?'':['metric','current','unit','date'][j]).filter(Boolean))
  }
 }
 stats.missed=stats.eligible-used.size
 stats.automatedReviewMs=Date.now()-time
 console.log('D4 synthetic matrix',JSON.stringify(stats))
 assert.equal(stats.anchorErrors+stats.wrongColumn,0)
 assert.equal(stats.unflaggedMismatch,0,'Every synthetic mismatch requires a review hint')
 assert.equal(stats.date,stats.found)
 assert.equal(stats.current,stats.found)
 assert.equal(await page.locator('.review-row.done').count(),0)
 const scope=page.locator('[data-test=review-scope]')
 await scope.selectOption('attention')
 assert.equal(await list.count(),stats.attention)
 await scope.selectOption('date')
 assert(await list.count()>0)
 assert(await list.evaluateAll(nodes=>nodes.every(n=>n.querySelector('.review-test small').innerText.includes('P10'))))
 await scope.selectOption('all')
}
module.exports={textFlow,score}
