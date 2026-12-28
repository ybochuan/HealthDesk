import fs from 'node:fs';import assert from 'node:assert/strict';import {pathToFileURL} from 'node:url';import path from 'node:path';
const root=process.argv[2],dir=process.argv[3];
const {medications}=await import(pathToFileURL(path.join(root,"p1/web/src/medication.ts")));
const {valid,split,trend}=await import(pathToFileURL(path.join(root,"p1/web/src/lifestyle.ts")));
const read=name=>fs.readFileSync(path.join(dir,name),"utf8").trimEnd().split('\n').map(row=>row.split('\t'));
let raw=0, wall=0;
for(const [id,date,time,z,offset,utc] of read('time.tsv')){
 const row={kind:'medication',name:'synthetic',date,time,zone:z==='_'?'':z,offset:Number(offset),utc,dose:'0003.00 unit',frequency:'',start:'',end:'',adherence:'unknown',stop:'',note:'',links:[]};
 const out=medications([{edit:{id:'a',operation:'b',expected:0,action:'create',row,reason:''},at:'2026-12-29T00:00:00Z'}]);
 assert.equal(out.length,1,id);assert.deepEqual(out[0].row,row,id);raw++;
}
for(const [id,kind,date,time,value,cutoff,_scope,expected] of read("wall.tsv")){
 const row={date,time,value:value==='_'?null:value,note:""};
 assert.equal(valid(row,kind,cutoff),expected==='1',id);wall++;
}
assert.deepEqual(split({date:'2026-12-31',time:'23:30',value:'90',note:''},'duration').map(({date,time,value})=>[date,time,value]),[['2026-12-31','23:30','30'],['2027-01-01','00:00','60']]);
let entries=['0.100000','0.200000',null].map(value=>({date:'2026-12-31',time:'12:00',value,note:''}));
const day=trend(entries,'quantity','2026-12-31',1)[0];
assert.equal(day.value,'0.3');assert.equal(day.unknown,1);
assert.equal(trend([{date:'2026-12-31',time:'12:00',value:null,note:''}],'quantity','2026-12-31',1)[0].value,null);
console.error('Actual TS medications raw projection '+raw+'/'+raw+' (NOT admission); lifestyle valid '+wall+'/'+wall+'; C4 split and decimal/missing projection 3/3');
