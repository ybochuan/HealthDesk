import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {createHash} from 'node:crypto'
const pinned={SleepPage:'2099b0ed57bb667929b34c8095a192b1f2915cb2',MedicationPage:'8c9f38a3064783ac81016eff2e9825c670883b14',SleepImport:'10f4437662767258ef2012f005c6a5eafd4091f4',Desk:'1da6d270658b541ca146a17cfb342df329ff888c',App:'3d68b0a04e804f36ddd2d0b8f462a82f27f300cf'}
const sources={}
for(const [name,expected] of Object.entries(pinned)){
 const bytes=readFileSync(new URL('../src/'+name+'.vue',import.meta.url))
 const actual=createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex')
 assert.equal(actual,expected,'Source '+name+' differs from frozen f50aacf; re-audit instead of assuming these results')
 sources[name]=bytes.toString('utf8')
}
const extract=(s,start,end)=>{
 const a=s.indexOf(start),b=s.indexOf(end,a+start.length)
 assert.ok(a>=0&&b>a,'frozen source boundary missing')
 return s.slice(a,b).replace(/const moment=\(date:string,time:string,old\?:Moment\):Moment=>/,'const moment=(date,time,old)=>').replace('let row:Sleep|null=null','let row=null').replace('request:object','request').replace(/invoke<(SleepEvent|MedicationEvent)\[\]>/,'invoke')
}
const setup="const events=[{edit:{id:'r1',action:'create',expected:0}}],next=[...events,{edit:{id:'r1',operation:'op1',action:'voidResult',expected:1}}];let live=true,generation=0,release,invocations=[],published=[],closed=0;const props={token:'synthetic-token',date:'2026-12-29',events},mode={value:'voidResult'},editing={value:{id:'r1',history:[events[0]],row:{kind:'medication',links:[]}}},current=editing,draft={value:editing.value.row},form={value:{reason:'synthetic'}},reason={value:'synthetic'},busy={value:false},saving={value:false},saved={value:false},error={value:''},chosen={value:'r1'},archived={value:false},filter={value:'all'},uuid=()=> 'op1';const close=()=>closed++,clear=()=>{generation++;saving.value=false};const emit=(...args)=>published.push(args);const invoke=(cmd,args)=>{invocations.push({cmd,args});return new Promise(r=>release=r)};"

// Deliberately synthetic source-level probe. Never bypass a real modal or native session.
const paths=[['SleepPage','save()','async function save(){','</script>','live=false','save_sleep'],['MedicationPage','save()','async function save(){','</script>','live=false','save_medication'],['SleepImport',"change({action:'Import',choices:[]})",'async function change(','function confirm()','clear()','change_sleep_sources']]
for(const [name,call,start,end,detach,command] of paths){
 const body=extract(sources[name],start,end)
 const run=new Function('detached',setup+'\n'+body+'\n'+'return (async()=>{const pending='+call+';if(detached){'+detach+'};release(next);await pending;return {invocations,published,expected:next.length,busy:busy.value||saving.value}})()')
 for(const detached of [false,true]){
  const r=await run(detached)
  assert.equal(r.invocations.length,1);assert.equal(r.invocations[0].cmd,command);assert.equal(r.expected,2);assert.equal(r.busy,false)
  const updates=r.published.filter(x=>x[0]==='update')
  if(!detached){assert.equal(updates.length,1);assert.equal(updates[0][1].length,2)}
  // An observed absence is diagnostic, never a requirement to preserve the gap.
  console.log(JSON.stringify({name,detached,nativeReturned:2,parentUpdate:updates.length,cacheEvents:updates[0]?.[1]?.length??1}))
 }
}
console.log('Six bounded synthetic runs; real Vue/router/native/user reachability NOT VERIFIED')
