// Use the actual unmodified frozen desktop oral.ts, not a copied reimplementation.
import fs from 'node:fs'
import assert from 'node:assert/strict'
import {pathToFileURL} from 'node:url'
const [actualTs,dir,output]=process.argv.slice(2)
const {project,stats,arches,care,supplies,clinical}=await import(pathToFileURL(actualTs))
function decode(s){
 if(s==='-')return '';if(s==='@nbsp')return '\u00a0';if(s==='@nel')return '\u0085';if(s==='@tab')return '\t';if(s==='@nul')return '\0'
 if(s==='@id')return '1'.repeat(32);if(s==='@upperid')return 'A'.repeat(32)
 if(s.startsWith('@emoji'))return '😀'.repeat(Number(s.slice(6)))
 return s
}
const table=p=>fs.readFileSync(p,'utf8').trimEnd().split('\n').slice(1).map(l=>l.split('\t'))
const f=table(dir+'/fields.tsv')
const rows=new Map(f.map(r=>[r[0],{kind:r[1],date:r[2],time:r[3],teeth:r[4]==='-'?[]:r[4].split(',').map(Number),
 seconds:r[5]==='~'?null:Number(r[5]),product:decode(r[6]),detail:decode(r[7]),note:decode(r[8]),lot:r[9]==='~'?null:decode(r[9]),visit:r[10]==='~'?null:decode(r[10]),plan:r[11]==='~'?null:decode(r[11])}]))
const hist=[],trace=[]
for(const [step,id,action,expected,rowName,heads,statSig] of table(dir+'/timeline.tsv')){
 const row=rowName==='-'?null:rows.get(rowName)
 hist.push({change:{id,operation:step,action,expected:Number(expected),row,reason:action==='create'?'':'fixture'},at:'2026-12-29T00:00:00Z'})
 const projected=project(hist)
 const want=heads.split(';').map(t=>t.split(':'))
 assert.equal(projected.length,want.length,step)
 for(const [key,field,revision,flag] of want){
  const head=projected.find(e=>e.id===key)
  assert.ok(head,step+':'+key)
  assert.deepEqual(head.row,rows.get(field),step+':'+key)
  assert.equal(head.history.length,Number(revision))
  assert.equal(head.voided,flag==='v')
 }
 const s=stats(projected,'2026-12-28',3)
 const sig=[s.brushes,s.floss,s.timed,s.seconds,...s.days.map(d=>d.count??'_')].join(',')
 assert.equal(sig,statSig,step)
 trace.push(step+':'+heads+':'+sig)
}
assert.deepEqual(arches(false).flat().sort((a,b)=>a-b),rows.get('allTeeth').teeth.slice(0,32))
assert.deepEqual(arches(true).flat().sort((a,b)=>a-b),rows.get('allTeeth').teeth.slice(32))
assert.deepEqual(care,['brush','floss','rinse','otherCare'])
assert.deepEqual(supplies,['open','replace'])
assert.deepEqual(clinical,['profile','symptom','cleaning','checkup','treatment','review'])
fs.writeFileSync(output,trace.join('\n')+'\n')
console.log('Actual TS projection/stat stage checks=15; FDI arch checks=2; kind group checks=3. Not native validation.')
