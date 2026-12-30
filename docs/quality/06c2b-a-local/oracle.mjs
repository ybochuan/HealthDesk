import {readFileSync} from 'node:fs'
import {project,stats,kinds,clinical,isCare,isSupply} from '../../../p1/web/src/oral.ts'
import assert from 'node:assert/strict'
const lines=name=>readFileSync(new URL(name,import.meta.url),'utf8').trimEnd().split('\n')
const rows=new Map(lines('../06c2-f1-local/fields.tsv').slice(1).map(line=>line.split('\t')).map(c=>[c[0],c]))
const field=s=>s==='-'?'':s
const hist=[]
console.log(kinds.map(k=>[k,isCare(k),isSupply(k),clinical.includes(k)].join(':')).join(';'))
for(const line of lines('trace.txt')){
 const [id,action,key]=line.split(' ')
 const c=rows.get(key)
 if(c)assert.deepEqual(c.slice(9,12),['~','~','~'])
 const row=c?{kind:c[1],date:c[2],time:c[3],teeth:c[4]==='-'?[]:c[4].split(',').map(Number),
   seconds:c[5]==='~'?null:Number(c[5]),product:field(c[6]),detail:field(c[7]),note:field(c[8]),lot:null,visit:null,plan:null}:null
 hist.push({change:{id,action,row,expected:hist.filter(x=>x.change.id===id).length,operation:String(hist.length+1),
   reason:action==='create'?'':'fixture'},at:'2026-12-29T00:00:00Z'})
 const items=project(hist)
 const heads=items.map(({id,row:r,voided,history})=>[id,r.kind,r.date,r.time,r.teeth.join(','),r.seconds??'_',r.product,
    r.detail,r.note,voided,history.map(({change:e})=>[e.operation,e.expected,e.action].join(':')).join(',')].join('|'))
 const s=stats(items,'2026-12-28',3)
 console.log(heads.join(';')+'#'+[s.brushes,s.floss,s.timed,s.seconds,...s.days.map(d=>d.count??'_')].join(','))
}
