import fs from 'node:fs';
const cases=[];
const base={section:1,details:{},date:'2024-02-29',count:1,protection:'notRecorded',consent:'unknown',discomfort:'no',testState:'notTested'};
const raw=JSON.stringify(base);
const add=(id,expected,o,opts={})=>cases.push({id,expected,mode:'new',contract:'b2-desktop-event-v15/1',raw:typeof o==='string'?o:JSON.stringify(o),...opts});
const detail=(s)=>raw.replace('"details":{}','"details":'+s);
add('repeat-detail-valid-last',false,detail('{"time":"01:00","time":"02:00"}'),{rustProject:{time:'02:00'}});
add('repeat-detail-invalid-first-valid-last',false,detail('{"time":"24:00","time":"01:00"}'),{rustProject:{time:'01:00'}});
add('repeat-detail-valid-first-invalid-last',false,detail('{"time":"01:00","time":"24:00"}'));
add('repeat-detail-wrong-type-first',false,detail('{"time":1,"time":"01:00"}'));
add('repeat-detail-enum-last-wins',false,detail('{"ways":"1,1","ways":"2"}'),{rustProject:{ways:'2'}});
add('duplicate-known-top-count',false,raw.replace('"count":1','"count":1,"count":2'));
add('duplicate-details-top',false,raw.replace('"details":{}','"details":{},"details":{}'));
// Actual Rust rejects the signed integer spelling -0; new candidate must too.
add('duration-negative-zero',false,raw.replace('"count":1','"count":1,"durationMinutes":-0'));
add('duration-positive-zero',true,{...base,durationMinutes:0},{project:{durationMinutes:0}});
add('minus-zero-text-preserved',true,{...base,summary:'-0'},{project:{summary:'-0'}});
add('duration-exponent-zero',false,raw.replace('"count":1','"count":1,"durationMinutes":0e0'));
add('duration-float-zero',false,raw.replace('"count":1','"count":1,"durationMinutes":0.0'));
add('count-exponent',false,raw.replace('"count":1','"count":1e0'));
add('count-u16-max',true,{...base,count:65535},{project:{count:65535}});
add('count-after-u16-max',false,{...base,count:65536});
add('duration-u32-max',true,{...base,durationMinutes:4294967295},{project:{durationMinutes:4294967295}});
add('duration-after-u32-max',false,{...base,durationMinutes:4294967296});
for(const [k,s,expected] of [
 ['nel','\u0085',false],['nbsp','\u00a0',false],['emspace','\u2003',false],['ideographic-space','\u3000',false],
 ['zwsp','\u200b',true],['bom-as-content','\ufeff',true],['mongolian-vowel-separator','\u180e',true],
 ['noncharacter','\uffff',true],['surrogate-pair','🙂',true],['nul','\u0000',false]
]){
  add('unicode-'+k,expected,{...base,summary:s},expected?{project:{summary:s}}:{});
}
add('unpaired-escaped-surrogate',false,raw.replace('"count":1','"count":1,"summary":"\\ud800"'));
add('utf8-bom-envelope',false,'\ufeff'+raw);
const badUtf8Parts=raw.replace('"count":1','"count":1,"summary":"XY"').split('XY');
add('utf8-invalid-bytes',false,base,{rawHex:Buffer.concat([Buffer.from(badUtf8Parts[0]),Buffer.from([0xc0,0xaf]),Buffer.from(badUtf8Parts[1])]).toString('hex')});
add('utf16le-envelope',false,base,{rawHex:Buffer.concat([Buffer.from([0xff,0xfe]),Buffer.from(raw,'utf16le')]).toString('hex')});
for(const [i,t,expected] of [[0,' 9:00',false],[1,'09: 5',false],[2,'9:005',false],[3,'09:5 ',false],[4,'9:05 ',false],[5,'09:00',true],[6,'00:00',true],[7,'23:59',true],[8,'24:00',false],[9,'09:00\n',false]]) {
  add('time-edge-'+i,expected,{...base,details:{time:t}},expected?{project:{time:t}}:{});
}
for(const [i,d,expected] of [[0,'0001-01-01',true],[1,'0000-01-01',false],[2,'+2024-02-29',false],[3,'2024-2-29',false],[4,'2024-02-29 ',false],[5,'2024-02-29',true]]) {
  add('date-edge-'+i,expected,{...base,date:d},expected?{project:{date:d}}:{});
}
add('follow-up-max-four-digit-year',true,{...base,followUp:'9999-12-31'},{project:{followUp:'9999-12-31'}});
add('not-tested-explicit-null',true,{...base,testedOn:null},{project:{testedOn:null}});
const reproductive={...base,section:9,details:{profile:'1',anatomy:'1',metric:'1',reading:'12.300',source:'1'}};
for(const [i,x,expected] of [[0,'0',true],[1,'000',true],[2,'.0',false],[3,'0.',false],[4,'+0',false],[5,'０',false],[6,'0'.repeat(24),true],[7,'0'.repeat(25),false]]) {
  add('metric-reading-edge-'+i,expected,{...reproductive,details:{...reproductive.details,reading:x}},expected?{project:{reading:x}}:{});
}
add('nonmeasure-profile-residual-source',true,{...base,section:9,details:{profile:'2',anatomy:'1',source:'1'}},{project:{profile:'2',source:'1'}});
add('nonmeasure-profile-reject-metric',false,{...base,section:9,details:{profile:'2',metric:'1'}});
add('unknown-enum-case',false,{...base,testState:'Pending'});
add('unknown-enum-space',false,{...base,protection:'unknown '});
const bare={...base};delete bare.section;
add('new-section-missing-legacy-default',false,bare,{rustProject:{section:1}});
add('legacy-fixture-section-missing',true,bare,{mode:'legacy-fixture-read',project:{section:1}});
add('explicit-null-section',false,{...base,section:null});
add('strict-unknown-version-wrapper',false,base,{contract:'unknown/99'});
fs.writeFileSync(process.argv[2],JSON.stringify({fixture:'synthetic-b2-x1-edge/1',today:'2024-03-01',validation:cases})+'\n');
console.log('edge cases',cases.length);
