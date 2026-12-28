// Standalone synthetic-only vectors. Actual desktop schema is the source of field membership.
import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
const root=new URL('../../../', import.meta.url);
const schema=JSON.parse(fs.readFileSync(new URL('p1/web/src/b2-schema.json',root),'utf8'));
const sections=[1,2,3,4,5,6,9];
const today='2024-03-01', version='b2-desktop-event-v15/1';
const valid=[];
const base=(section=1)=>({section,details:section===9?{profile:'1',anatomy:'1',metric:'1',reading:'12.300',source:'1'}:{},
 date:'2024-02-29',count:1,protection:'notRecorded',consent:'unknown',discomfort:'no',testState:'notTested'});
function add(id,expected,o,extras={}){
  const {mode='new',contract=version,rawOverride,project,...other}=extras;
  assert.ok(!valid.some(v=>v.id===id));
  valid.push({id,expected,mode,contract,raw:rawOverride??JSON.stringify(o),...(project?{project}:{}),...other});
}
const values={time:'09:05',activity:'1',ways:'1,2',barrier:'1',satisfaction:'1',comfort:'1',signs:'1,3',
 lasting:'Synthetic',desire:'Synthetic',erection:'Synthetic',morning:'Synthetic',ejaculation:'Synthetic',orgasm:'Synthetic',
 screening:'1',report:'Synthetic report text',method:'Synthetic',planning:'Synthetic',prevention:'1',dose:'Synthetic',
 profile:'1',anatomy:'1',metric:'1',custom:'Synthetic custom',unit:'2',reading:'12.300',source:'1',
 position:'Synthetic',technique:'Synthetic',links:'Synthetic same-test text'};
assert.deepEqual(Object.keys(values).sort(),Object.keys(schema.fields).sort());
function fieldRow(section,key,value){
  const o=base(section);
  if(section===9&&(key==='custom'||key==='unit')){
    o.details={profile:'1',anatomy:'3',reading:'12.300',source:'1',custom:'Synthetic custom',unit:'2'};
  }
  o.details[key]=value;return o;
}
for(const [field,[membership,n]] of Object.entries(schema.fields)){
  for(const section of sections){
    const row=fieldRow(section,field,values[field]);
    add('gate-'+field+'-s'+section,membership.includes(String(section)),row,{category:'field-gate',field,section});
  }
  const section=Number(membership[0]);
  if(n>0){
    add('enum-invalid-'+field,false,fieldRow(section,field,'0'),{category:'value'});
    add('enum-duplicate-'+field,false,fieldRow(section,field,'1,1'),{category:'value'});
    if(n>=2&&field!=='profile'&&field!=='anatomy'){
      add('enum-many-'+field,field==='ways'||field==='signs',fieldRow(section,field,'1,2'),{category:'value'});
    }
  }else{
    add('text-empty-'+field,false,fieldRow(section,field,' '),{category:'value'});
    add('text-nul-'+field,false,fieldRow(section,field,'synthetic\0'),{category:'value'});
    add('text-too-long-'+field,false,fieldRow(section,field,'x'.repeat(field==='links'?3001:1001)),{category:'value'});
  }
}
for(const [index,[group,unit]] of schema.metrics.entries()){
 const id=String(index+1);
 const row=base(9);row.details={profile:'1',anatomy:String(group),metric:id,reading:'12.300',source:unit==='mL'?'3':'1'};
 add('metric-'+id,true,row,{category:'metric',project:{reading:'12.300',metric:id,unit}});
 add('metric-wrong-group-'+id,false,{...row,details:{...row.details,anatomy:group===1?'2':'1'}},{category:'metric'});
 if(unit==='mL') add('metric-volume-source-'+id,false,{...row,details:{...row.details,source:'1'}},{category:'metric'});
}
for(const x of ['1','2','3','4']){
 add('custom-unit-'+x,true,fieldRow(9,'unit',x),{category:'metric'});
}
for(const x of ['2','3','4','5']) {
 const o=base(9);o.details={profile:x};add('profile-nonreading-'+x,true,o,{category:'metric'});
 add('profile-nonreading-with-value-'+x,false,{...o,details:{...o.details,reading:'0'}},{category:'metric'});
}
for(const x of ['1e5','-1','1.','+2','.1','1.2.3','１','0'.repeat(25)]) add('decimal-invalid-'+x,false,fieldRow(9,'reading',x),{category:'value'});
add('decimal-explicit-zero',true,fieldRow(9,'reading','0'),{category:'value',project:{reading:'0'}});
add('decimal-trailing-zeros',true,fieldRow(9,'reading','00012.300'),{category:'value',project:{reading:'00012.300'}});
for(const s of [0,7,8,10,256,-1]) add('invalid-section-'+s,false,base(s),{category:'shape'});
const legacy=base();delete legacy.section;
add('legacy-missing-section-read',true,legacy,{mode:'legacy-fixture-read',category:'version',project:{section:1}});
add('missing-section-new-write',false,legacy,{category:'version'});
add('unknown-version',false,base(),{contract:'b2-future/2',category:'version'});
add('invalid-mode',false,base(),{mode:'auto-migrate',category:'version'});
for(const a of ['yes','no','unknown','notRecorded']){
 for(const key of ['protection','consent','discomfort']) add(key+'-'+a,true,{...base(),[key]:a},{category:'state',project:{[key]:a}});
}
for(const state of ['notTested','pending','unknown','negative','positive','inconclusive']){
 add('test-state-'+state,true,{...base(4),testState:state},{category:'state',project:{testState:state}});
}
add('test-explicit-during-pending',true,{...base(4),testState:'pending',testedOn:'2024-03-01',followUp:'2024-04-01',durationMinutes:0},{category:'state',project:{testedOn:'2024-03-01',followUp:'2024-04-01',durationMinutes:0}});
add('test-not-tested-date',false,{...base(),testedOn:'2024-02-29'},{category:'date'});
add('test-date-before-event',false,{...base(),testState:'pending',testedOn:'2024-02-28'},{category:'date'});
add('test-date-tomorrow',false,{...base(),testState:'pending',testedOn:'2024-03-02'},{category:'date'});
add('follow-up-before-event',false,{...base(),followUp:'2024-02-28'},{category:'date'});
for(const date of ['2023-02-29','2024-2-29','0000-01-01','2024-03-02','2024-02-30','2024-02-29T00:00Z','２０２４-02-29','2024-02-29 ']) add('bad-date-'+date,false,{...base(),date},{category:'date'});
add('as-of-inclusive',true,{...base(),date:today},{category:'date',project:{date:today}});
add('date-leap-valid',true,base(),{category:'date',project:{date:'2024-02-29'}});
for(const time of ['24:00','23:60','9:00','09:00:00']) add('bad-time-'+time,false,fieldRow(1,'time',time),{category:'date'});
add('time-midnight',true,fieldRow(1,'time','00:00'),{category:'date',project:{time:'00:00'}});
for(const count of [0,65536,-1,1.5,'1',null]) add('count-invalid-'+String(count),false,{...base(),count},{category:'shape'});
add('count-upper',true,{...base(),count:65535},{category:'shape',project:{count:65535}});
add('duration-null',true,{...base(),durationMinutes:null},{category:'state',project:{durationMinutes:null}});
add('duration-missing',true,base(),{category:'state',project:{durationMinutes:null}});
add('duration-zero',true,{...base(),durationMinutes:0},{category:'state',project:{durationMinutes:0}});
add('duration-upper',true,{...base(),durationMinutes:4294967295},{category:'state',project:{durationMinutes:4294967295}});
for(const n of [-1,4294967296,0.5,'0']) add('duration-invalid-'+String(n),false,{...base(),durationMinutes:n},{category:'shape'});
for(const key of ['date','count','protection','consent','discomfort','testState']){
 const o=base();delete o[key];add('required-'+key,false,o,{category:'shape'});
}
add('unknown-top-identity',false,{...base(),memberId:'Synthetic'},{category:'shape'});
add('unknown-details-key',false,{...base(),details:{other:'Synthetic'}},{category:'shape'});
add('nonobject-details',false,{...base(),details:null},{category:'shape'});
add('nontext-details',false,{...base(),details:{time:1}},{category:'shape'});
const baseRaw=JSON.stringify(base());
add('duplicate-top-key-strict',false,null,{category:'strict-new',rawOverride:baseRaw.replace('"count":1','"count":1,"count":1')});
add('duplicate-details-key-strict',false,null,{category:'strict-new',rawOverride:baseRaw.replace('"details":{}','"details":{"time":"01:00","time":"01:00"}')});
add('trailing-json-strict',false,null,{category:'strict-new',rawOverride:baseRaw+'{}'});
add('json-float-wrong-integer',false,null,{category:'strict-new',rawOverride:baseRaw.replace('"count":1','"count":1.0')});
add('non-b2-boolean',false,{...base(),consent:true},{category:'shape'});
add('unknown-test-state',false,{...base(),testState:'unapproved'},{category:'shape'});
for(const [key,n] of [['category',64],['anonymousTag',48],['symptoms',500],['medicationNote',500],['summary',1000]]){
 add('unicode-boundary-'+key,true,{...base(),[key]:'🙂'.repeat(n)},{category:'unicode'});
 add('unicode-over-'+key,false,{...base(),[key]:'🙂'.repeat(n+1)},{category:'unicode'});
 add('nul-'+key,false,{...base(),[key]:'synthetic\0'},{category:'unicode'});
}
add('links-exact-limit',true,fieldRow(1,'links','x'.repeat(3000)),{category:'unicode'});
add('payload-exact-16KiB',true,null,{category:'strict-new',rawOverride:baseRaw.padEnd(16384,' ')});
add('payload-over-16KiB',false,null,{category:'strict-new',rawOverride:baseRaw.padEnd(16385,' ')});
add('unpaired-surrogate',false,null,{category:'strict-new',rawOverride:baseRaw.replace('"count":1','"count":1,"summary":"\\ud800"')});
add('optional-original-text',true,{...base(),summary:'  Synthetic\ntext  '},{category:'unicode',project:{summary:'  Synthetic\ntext  '}});
const row=(s=1,over={})=>({...base(s),...over});
const stats=[
 {id:'zero-vs-missing',from:'2024-02-29',to:'2024-02-29',rows:[
   row(1,{count:2,durationMinutes:0,protection:'yes',discomfort:'yes'}),
   row(1,{count:1,durationMinutes:null,protection:'unknown'}),
   row(2,{details:{signs:'1'}}),row(4,{testState:'pending'}),row(6,{medicationNote:'Synthetic'}),row(9)],
  expected:{count:3,total:0,mean:'0.0',protected:2,unprotected:0,coverage:'100.0%',discomfort:3}},
 {id:'empty-range-detection-date',from:'2024-03-01',to:'2024-03-01',rows:[row(4,{testState:'negative',testedOn:'2024-03-01'})],
  expected:{count:0,total:'—',mean:'—',protected:0,unprotected:0,coverage:'—',discomfort:0}},
 {id:'multi-day-known-only',from:'2024-02-28',to:'2024-03-01',rows:[
   row(1,{date:'2024-02-28',count:3,durationMinutes:2,protection:'yes'}),
   row(1,{date:'2024-03-01',count:2,durationMinutes:3,protection:'no'}),
   row(1,{date:'2024-03-01',count:1,protection:'notRecorded'}),
   row(2,{date:'2024-02-28',discomfort:'yes',details:{signs:'1',comfort:'3'}})],
  expected:{count:6,total:5,mean:'1.0',protected:3,unprotected:2,coverage:'60.0%',discomfort:1}},
 {id:'only-denied-protection',from:'2024-02-29',to:'2024-02-29',rows:[
  row(1,{count:5,protection:'no',durationMinutes:0}),row(1,{count:3,protection:'unknown'})],
  expected:{count:8,total:0,mean:'0.0',protected:0,unprotected:5,coverage:'0.0%',discomfort:0}},
 {id:'equal-day-stable-events',from:'2024-02-29',to:'2024-02-29',rows:[
  row(6,{}),row(4,{testState:'notTested'}),row(4,{testState:'positive'}),row(6,{medicationNote:'Synthetic2'})],
  expected:{count:0,total:'—',mean:'—',protected:0,unprotected:0,coverage:'—',discomfort:0}},
 {id:'round-like-js',from:'2024-02-29',to:'2024-02-29',rows:[row(1,{count:20,durationMinutes:23,protection:'unknown'})],
  expected:{count:20,total:23,mean:'1.1',protected:0,unprotected:0,coverage:'—',discomfort:0}},
 {id:'large-exact-minutes',from:'2024-02-29',to:'2024-02-29',rows:[row(1,{count:1,durationMinutes:4294967295,protection:'yes'}),row(1,{count:1,durationMinutes:4294967295,protection:'no'})],
  expected:{count:2,total:8589934590,mean:'4294967295.0',protected:1,unprotected:1,coverage:'50.0%',discomfort:0}}
];
const generated={fixture:'synthetic-b2-x1/1',today,version,validation:valid,stats};
const output=process.argv[2];if(!output)throw Error('explicit output required');
fs.writeFileSync(output,JSON.stringify(generated)+'\n');
console.log('fixture',valid.length,'validation cases',stats.length,'stats cases');
