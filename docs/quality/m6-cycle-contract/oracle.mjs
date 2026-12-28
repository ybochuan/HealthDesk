import assert from 'node:assert/strict';import fs from 'node:fs';import {pathToFileURL} from 'node:url';
const {duration,covers,cycleStats}=await import(pathToFileURL(process.argv[2]));
const text=fs.readFileSync(process.argv[3],'utf8').trimEnd();let n=0;
for(const line of text.split('\n')){
 const [id,day,today,encoded,expected]=line.split('\t');
 const rows=encoded.split(';').map(row=>{const [start,end,confirmed,gap,voided]=row.split(',');return {period:{start,end:end==='_'?null:end,confirmed:confirmed==='true',gap,notes:'',summary:''},voided:voided==='true'}});
 const first=rows[0].period, out=cycleStats(rows);
 const value=[duration(first,today),covers(first,day,today)?1:0,out.count,out.average??'_',out.intervals.map(i=>i.excluded||String(i.days)).join(',')].join('|');
 assert.equal(value,expected,id);console.log(id+'\t'+value);n++;
}
console.error('ACTUAL cycle.ts oracle '+n+'/'+n);
