import fs from 'node:fs';import assert from 'node:assert/strict';import {pathToFileURL} from 'node:url';
const {medications,medLinks}=await import(pathToFileURL(process.argv[2]));
const nativeId=a=>a.charCodeAt(0).toString(16).padStart(32,'0');
const fallback=s=>s==='_'?'':s;
let count=0;
for(const line of fs.readFileSync(process.argv[3],'utf8').trimEnd().split('\n')) {
 const [name,encoded,expected]=line.split('\t');const events=[];const aliases=new Map();
 for(const [i,step] of encoded.split(';').entries()){
   const [action,alias,kind,dose,adherence,day,clock,offset,zone,utc,link]=step.split(',');
   if(action==='PLAN'||action==='ACK')continue; // independent desktop alerts store, never data event
   const id=nativeId(alias);aliases.set(id,alias);
   const row=action==='VOID'||action==='RESTORE'?null:{
     kind:kind.toLowerCase(),name:'synthetic',date:day,time:clock,zone:fallback(zone),offset:Number(offset),utc,
     dose:fallback(dose),frequency:'',start:'',end:'',adherence:fallback(adherence).toLowerCase(),stop:'',note:'',
     links:link==='_'?[]:['medication:'+nativeId(link)]
   };
   events.push({edit:{id,operation:(i+1).toString(16).padStart(32,'0'),expected:events.filter(e=>e.edit.id===id).length,action:{ADD:'create',EDIT:'correct',VOID:'voidResult',RESTORE:'reinstate'}[action],row,reason:action==='ADD'?'':'synthetic correction'},at:'2026-12-29T00:00:00Z'})
 }
 const records=medications(events);const links=medLinks([],[],records);
 const actual=records.sort((a,b)=>aliases.get(a.id).localeCompare(aliases.get(b.id))).map(r=>{
   const m=r.row;
   const link=m.links.length?aliases.get(m.links[0].split(':')[1])+':'+(links.get(m.links[0])?.active?'active':'voided'):'_';
   return [aliases.get(r.id),m.kind.toUpperCase(),r.history.length,r.voided?'voided':'active',m.dose||'_',m.adherence.toUpperCase()||'_',m.date,m.time,m.offset,m.zone||'_',m.utc,link].join('|')
 }).join(';')||'-';
 assert.equal(actual,expected,name);console.log(name+'\t'+actual);count++;
}
console.error('ACTUAL desktop medication.ts projections '+count+'/'+count);
