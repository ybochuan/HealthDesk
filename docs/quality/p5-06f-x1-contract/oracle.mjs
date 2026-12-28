// Execute actual frozen desktop TS stats; no app, no real records.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import {stats,fields,metrics} from '../../../p1/web/src/b2.ts';
import messages from '../../../p1/web/src/b2-messages.ts';
const [input,output]=process.argv.slice(2);if(!input||!output)throw Error('explicit paths required');
const vectors=JSON.parse(fs.readFileSync(input,'utf8'));
assert.equal(vectors.fixture,'synthetic-b2-x1/1');
assert.equal(Object.keys(fields).length,29);assert.equal(metrics.length,29);
for(let i=1;i<=9;i++)assert.equal(messages['b2_tab'+i].length,2);
for(const [key,[,n]] of Object.entries(fields)){assert.equal(messages['b2_'+key].length,2);for(let i=1;i<=n;i++)assert.equal(messages['b2_'+key+i].length,2)}
for(let i=1;i<=29;i++)assert.equal(messages['b2_m'+i].length,2);
const report=vectors.stats.map(c=>{
 // Matches the desktop B2Candidate parse/blank conversion for null/absent duration, testedOn and medicationNote.
 const rows=c.rows.map(r=>({...r,durationMinutes:r.durationMinutes??'',testedOn:r.testedOn??'',medicationNote:r.medicationNote??''}));
 const result=stats(rows,c.from,c.to);
 assert.deepEqual(result.values,c.expected,c.id);
 const normalized={values:result.values,events:result.events,calendar:[...result.calendar]};
 return {id:c.id,...normalized};
});
fs.writeFileSync(output,JSON.stringify(report)+'\n');console.log('actual TS stats',report.length,'/'+report.length+' fixed values plus projection goldens');
