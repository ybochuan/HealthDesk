import {kinds,parseCsv,calendarRows,trend} from '../../../p1/web/src/lifestyle.ts'
const now='2024-03-01T01:00'
const op='00000000-0000-4000-8000-000000000002'
const line=v=>'2024-02-29,23:30,'+v+',合成'
for(const k of kinds){
 const parse=lines=>parseCsv(['date,time,value,note',...lines].join('\n'),k,now)
 const cases=[[],Array(500).fill(line('0')),Array(501).fill(line('0')),
  ['2023-02-29,23:30,0,合成'],['2024-02-29,24:00,0,合成'],['2024-02-29,23:30,0,'+'x'.repeat(501)],
  ['2024-03-01,01:01,?,合成'],...['',' ','1234567890123','0.0000001','1441','91','1440','0','0.00','?','A'].map(v=>[line(v)])]
 for(const [i,lines] of cases.entries()){
  let ok=true
  try{parse(lines)}catch(e){if(e.message!=='input.invalid')throw e;ok=false}
  console.log([k,i,ok].join('|'))
 }
 const values=k==='quantity'?['0.00','0.100000','0.200000','999999999999.999999','?']:k==='duration'?['90','0','?']:['A','B','?']
 const rows=parse(values.map(line))
 const template={kind:k,unit:k==='quantity'?'mg':'',enabled:true}
 for(const stage of ['import','undo','restore']){
  const entries=Object.fromEntries(rows.map((reading,i)=>[op+'-'+i,{reading,batch:op,metric:'x',voided:stage==='undo'||stage==='restore'&&i!==0}]))
  for(const r of calendarRows({entries,templates:{x:template}}))
   console.log([k,stage,r.id,r.date,r.time,r.value??'?',r.note,r.template.unit,r.source].join('|'))
  const active=Object.values(entries).filter(e=>!e.voided).reverse().map(e=>e.reading)
  for(const d of trend(active,k,'2024-03-01',2))
   console.log([k,stage,d.date,d.value??'?',d.unknown,d.values.join(',')].join('|'))
 }
}
