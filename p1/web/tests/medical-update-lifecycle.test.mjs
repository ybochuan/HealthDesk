import {readFileSync} from 'node:fs'
import assert from 'node:assert/strict'
import {test} from 'node:test'
import * as vue from 'vue'
import {compileScript,parse} from 'vue/compiler-sfc'
import ts from 'typescript'

const toCommonJs=source=>ts.transpileModule(source,{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022}}).outputText

const source=readFileSync(new URL('../src/MedicalReferenceUpdates.vue',import.meta.url),'utf8')
const {descriptor}=parse(source.replace('</script>','defineExpose({action,status,candidate,busy})\n</script>'))
const code=toCommonJs(compileScript(descriptor,{id:'update-lifecycle'}).content)
const updateCode=toCommonJs(readFileSync(new URL('../src/medical-reference-update.ts',import.meta.url),'utf8'))
const catalogSource=readFileSync(new URL('../src/MedicalReference.vue',import.meta.url),'utf8')
 .replace('defineExpose({focusSearch})','defineExpose({choose,detail,info,paused,catalogState})')
const catalogCode=toCommonJs(compileScript(parse(catalogSource).descriptor,{id:'catalog-lifecycle'}).content)
const flush=()=>new Promise(resolve=>setImmediate(resolve))
const renderer=vue.createRenderer({
 createComment:()=>({}), createText:()=>({}), createElement:()=>({}),
 insert(){},remove(){},parentNode(){},nextSibling(){},setText(){},setElementText(){},patchProp(){}
})

for(const withdraw of [false,true])test('reopen during install: '+(withdraw?'withdrawal while pending':'new active version'),async context=>{
 let native={configured:true,activeVersion:2,rollbackVersion:1,revoked:false}
 let finish
 let installCalls=0
 const invoke=async cmd=>{
  if(cmd==='medical_update_status')return {...native}
  if(cmd==='medical_reference_info')return {version:native.activeVersion}
  if(cmd==='medical_reference_search')return {items:[],total:0}
  if(cmd==='medical_reference_detail')return {id:'sample',nameEn:'v'+native.activeVersion}
  if(cmd==='medical_update_check')return {version:3,available:true,summaryZh:'测试',summaryEn:'Test'}
  if(cmd==='medical_update_install'){installCalls++;return new Promise((resolve,reject)=>{finish={resolve,reject}})}
  throw Error(cmd)
 }
 context.mock.timers.enable({apis:['setTimeout']})
 globalThis.document={activeElement:{isConnected:true}}
 context.after(()=>{delete globalThis.document})
 const update={exports:{}}
 const bundle={exports:{}},catalogBundle={exports:{}}
 const imports=name=>{
  if(name==='vue')return vue
  if(name==='vue-i18n')return {useI18n:()=>({t:x=>x,locale:vue.ref('en')})}
  if(name==='@tauri-apps/api/core')return {invoke}
  if(name==='./medical-reference-update')return update.exports
  if(name==='./medical-reference-copy')return {referenceMessages:{},extraCopy:{}}
  if(name==='./errors.ts')return {errorMessageKey:e=>typeof e==='object'&&e&&'code' in e?String(e.code):'app.unexpected'}
  if(name==='./reports.ts')return {NOT_PROVIDED:'原报告未提供'}
  if(name==='./MedicalReferenceUpdates.vue')return bundle.exports
  if(['lucide-vue-next','./medical-reference-view','./medical-compare'].includes(name))return {}
  throw Error(name)
 }
 new Function('module','exports','require',updateCode)(update,update.exports,imports)
 new Function('module','exports','require',code)(bundle,bundle.exports,imports)
 new Function('module','exports','require',catalogCode)(catalogBundle,catalogBundle.exports,imports)
 const mount=(entry)=>{const app=renderer.createApp({...entry.exports.default,render:()=>null}),api=app.mount({});return {app,api}}
 await update.exports.referenceUpdate.read()
 const first=mount(bundle)
 const event={currentTarget:{isConnected:true}}
 await flush()
 await first.api.action('check',event)
 assert.equal(first.api.candidate,3)
 const install=first.api.action('install',event)
 first.app.unmount()
 const reopened=mount(bundle),catalog=mount(catalogBundle)
 try{
  await flush()
  assert.equal(reopened.api.status.activeVersion,2)
  await catalog.api.choose('sample')
  assert.equal(catalog.api.detail.nameEn,'v2')
  assert.equal(reopened.api.busy,'install','a reopened view must know an install is running')
  await reopened.api.action('install',event)
  assert.equal(installCalls,1)
  if(withdraw){
   native={...native,revoked:true}
   context.mock.timers.tick(1000)
   await flush()
   assert.equal(reopened.api.status.revoked,true,'withdrawal must reach the reopened view before download ends')
   assert.equal(catalog.api.paused,true)
   assert.equal(catalog.api.detail,null)
   assert.equal(catalog.api.info,null)
   finish.reject(Error('network'))
  }else{
   native={...native,activeVersion:3,rollbackVersion:2}
   finish.resolve({...native})
  }
  await install
  assert.deepEqual({...reopened.api.status},native)
  assert.equal(reopened.api.busy,null)
  await flush()
  assert.equal(catalog.api.detail,null,'the old card must be cleared')
  if(!withdraw){
   assert.equal(catalog.api.info.version,3)
   await catalog.api.choose('sample')
   assert.equal(catalog.api.detail.nameEn,'v3')
  }
 }finally{
  finish.resolve({...native})
  await install
  reopened.app.unmount();catalog.app.unmount()
 }
})

test('catalog refresh removes stale offers; rollback is bound to the previewed versions',async()=>{
 let status={configured:false,activeVersion:2,rollbackVersion:1,revoked:false}
 let fail=false,calls=[]
 const bundle={exports:{}}
 const invoke=async(cmd,args)=>{
  calls.push([cmd,args])
  if(cmd==='medical_update_status'){if(fail)throw Error('unavailable');return {...status}}
  if(cmd==='medical_update_check')return {version:3,available:true,summaryZh:'合成',summaryEn:'Synthetic'}
  if(cmd==='medical_update_rollback'){status={...status,activeVersion:args.expectedVersion,rollbackVersion:null};return {...status}}
 }
 new Function('module','exports','require',updateCode)(bundle,bundle.exports,name=>{
  if(name==='vue')return vue
  if(name==='@tauri-apps/api/core')return {invoke}
  if(name==='./errors.ts')return {errorMessageKey:()=> 'errUpdate'}
  throw Error(name)
 })
 const u=bundle.exports.referenceUpdate
 await u.read();await u.run('check');assert.equal(calls.filter(([cmd])=>cmd==='medical_update_check').length,0)
 status.configured=true;await u.read();await u.run('check');assert.equal(u.candidate.value,3)
 status.activeVersion=4;status.rollbackVersion=2;await u.read();assert.equal(u.candidate.value,null)
 await u.run('rollback',{activeVersion:2,rollbackVersion:1});assert.equal(calls.filter(([cmd])=>cmd==='medical_update_rollback').length,0)
 await u.run('rollback',{activeVersion:4,rollbackVersion:2});assert.equal(u.status.value.activeVersion,2);assert.deepEqual(calls.find(([cmd])=>cmd==='medical_update_rollback')[1],{expectedVersion:2,expectedActiveVersion:4})
 await u.run('check');assert.equal(u.candidate.value,3)
 fail=true;await u.read();assert.equal(u.candidate.value,null);assert.equal(u.availability.value,'uncertain')
})
