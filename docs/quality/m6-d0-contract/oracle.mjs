// The actual frozen reports.ts + labHeaders.ts, no PDF.js/media/OCR runtime.
import fs from 'node:fs'
import assert from 'node:assert/strict'
import {pathToFileURL} from 'node:url'
const [src,dir,out]=process.argv.slice(2)
const {currentResults,series,pending,labGroupKey,fieldState,NOT_PROVIDED,extract}=await import(pathToFileURL(src+'/reports.ts'))
const tbl=name=>fs.readFileSync(dir+'/'+name,'utf8').trimEnd().split('\n').slice(1).map(l=>l.split('\t'))
const text=s=>s==='-'?'':s==='@line'?'raw\nmark':s.startsWith('@emoji')?'😀'.repeat(Number(s.slice(6))):s
const row=c=>({page:Number(c[1]),rect:c[2].split(',').map(Number),metric:text(c[3]),date:text(c[4]),value:text(c[5]),unit:text(c[6]),context:text(c[7]),range:text(c[8]),flag:text(c[9]),...(c[10]==='~'?{}:{confidence:Number(c[10])})})
const fields=new Map(tbl('rows.tsv').map(c=>[c[0],row(c)]))
const sourceCandidates=['base','skipMissing','pendingDate','otherMetric'].map(k=>fields.get(k))
const id=n=>Number(n).toString(16).padStart(32,'0')
const stamp=n=>'2026-12-29T00:'+String(n).padStart(2,'0')+':00.000Z'
const r={id:id(77),name:'Synthetic metadata only.pdf',pages:3,candidates:sourceCandidates,ocr_issues:{3:'failed'},decisions:[],revisions:[],audit:[stamp(0)]}
const aliases=new Map([
 [JSON.stringify(['fixtureA','uX','fixture-context']),'X'],
 [JSON.stringify(['fixtureA','uY','fixture-context']),'Y'],
 [JSON.stringify(['fixtureB','uZ','other']),'Z']
])
const trace=[];let n=0
for(const [stage,action,index,expected,rkey,operation,heads,p,groups] of tbl('timeline.tsv')){
 if(action==='confirm'||action==='skip'){r.decisions.push({index:Number(index),row:fields.get(rkey),skip:action==='skip'});r.audit.push(stamp(r.decisions.length))}
 else if(action!=='init')r.revisions.push({at:stamp(30),change:{operation:id(operation),index:Number(index),expected:Number(expected),action,row:rkey==='-'?null:fields.get(rkey),reason:'fixture'}})
 const got=currentResults(r),want=heads==='-'?[]:heads.split(';').map(x=>x.split(':'))
 assert.equal(got.length,want.length,stage)
 for(const [key,field,version,flag] of want){
  const x=got.find(a=>a.index===Number(key));assert.ok(x,stage);assert.deepEqual(x.row,fields.get(field),stage);assert.equal(x.skip,flag==='s');assert.equal(x.voided,flag==='v')
  // TS creates UI version=1 for skipped decisions; native result returns none. Never promote the UI value to a confirmed fact.
  assert.equal(x.version,flag==='s'?1:Number(version))
 }
 assert.deepEqual(r.candidates,sourceCandidates);assert.deepEqual(r.ocr_issues,{3:'failed'})
 assert.equal(pending(r),Number(p),stage)
 const groupsGot=series([r])
 const signature=groupsGot.map(g=>{
  const k=aliases.get(labGroupKey(g[0]))??'UNEXPECTED'
  for(const point of g){const expect=want.find(x=>Number(x[0])===point.index);assert.ok(expect&&expect[3]==='a');assert.deepEqual(point,{...fields.get(expect[1]),id:r.id,index:point.index,name:r.name})}
  return k+':'+g.map(x=>x.index).join(',')
 }).sort().join(';')||'-'
 assert.equal(signature,groups,stage)
 trace.push(stage+':'+heads+':'+p+':'+signature);n++
}
assert.equal(fieldState(''),'notRecorded')
assert.equal(fieldState(undefined),'notRecorded')
assert.equal(NOT_PROVIDED,'原报告未提供')
assert.equal(fieldState(NOT_PROVIDED),'notProvided')
assert.equal(fieldState('source reference C'),'recorded')
assert.equal(fieldState('↑'),'recorded')
const skip=currentResults(r).find(x=>x.index===1)
assert.equal(skip.version,1);assert.ok(skip.skip&&series([r]).flat().every(p=>p.index!==1))
const cell=(text,x,y,w=60,h=10)=>({text,x,y,w,h})
const cells=[cell('采样日期',10,10,75),cell('2026/12/25',100,10,80),
 cell('项目',10,40),cell('本次结果',100,40,70),cell('单位',200,40,60),cell('参考区间',300,40,70),cell('原文标记',400,40,50),
 cell('fixtureA',10,60),cell('001.2300',100,60,70),cell('uX',200,60),cell('原报告未提供',300,60,70),cell('↑',400,60,50)]
const candidates=extract(cells,1)
assert.deepEqual(candidates,[{page:1,rect:[100,60,70,10],metric:'fixtureA',date:'2026-12-25',value:'001.2300',unit:'uX',context:'',range:'原报告未提供',flag:'↑'}])
assert.equal(extract(cells.filter(c=>c.text!=='采样日期'),1).length,0)
assert.equal(extract(cells.concat(cell('2026/12/26',185,10,80)),1).length,0)
assert.equal(extract(cells.map(c=>c.text==='本次结果'?{...c,text:'结果'}:c),1).length,0)
assert.equal(extract(cells.concat(cell('555',600,60)),1).length,0)
assert.equal(series([{...r,candidates,decisions:[],revisions:[],audit:[stamp(0)]}]).length,0)
fs.writeFileSync(out,trace.join('\n')+'\n')
console.log('Actual reports.ts timeline='+n+', field labels=6, skip UI observations=2, synthetic text cells=6')
