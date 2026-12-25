import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {parseLocationPreview,parseLocationProposal} from '../src/p4-location-proposal.ts'
import {parseDevice,readDeviceView} from '../src/p4-settings.ts'
const revision=9,ticket='4'.repeat(32)
test('location receipt is exact, revision-bound and contains no coordinate or device metadata',()=>{
 assert.deepEqual(parseLocationPreview({ticket,revision},revision),{ticket,revision})
 for(const p of [{ticket:'0'.repeat(32),revision},{ticket,revision:8},{ticket,revision,latitude:22.2},{ticket,revision,status:'proposed'}])assert.throws(()=>parseLocationPreview(p,revision))
 assert.deepEqual(parseLocationProposal({status:'proposed',city:'beijing',revision},revision),{status:'proposed',city:'beijing',revision})
 for(const status of ['permissionDenied','unavailable','unsupportedVicinity','timeout']){
  assert.deepEqual(parseLocationProposal({status,city:null,revision},revision),{status,city:null,revision})
  assert.throws(()=>parseLocationProposal({status,city:'beijing',revision},revision))
 }
 for(const p of [{status:'proposed',city:null,revision},{status:'proposed',city:'other',revision},{status:'proposed',city:'beijing',revision:8},{status:'unknown',city:null,revision},{status:'proposed',city:'beijing',revision,latitude:39.91}])assert.throws(()=>parseLocationProposal(p,revision))
})
const d={revision,city:'shenzhen',favorites:[],refresh:'manual',weatherEnabled:true,autoLocate:true,networkPaused:false,notifyAlerts:false,weatherRuntimeAvailable:false,locationRuntimeAvailable:false,alertRuntimeAvailable:false}
test('location runtime requires the existing native marker and strict independent availability',async()=>{
 assert.deepEqual(await readDeviceView(d,()=>assert.fail(),()=>assert.fail(),()=>assert.fail()),d)
 const l={...d,locationRuntimeAvailable:true}
 assert.throws(()=>parseDevice(l))
 for(const x of ['true',false,null])await assert.rejects(readDeviceView(l,()=>assert.fail(),()=>assert.fail(),async()=>x))
 assert.deepEqual(await readDeviceView(l,()=>assert.fail(),()=>assert.fail(),async()=>true),l)
})

test('weather debug candidate requires both applicable native opt-ins and pins browser profile before Tauri startup',()=>{
 const source=readFileSync(new URL('../../core/src/main.rs',import.meta.url),'utf8').split('fn main() {')[1]
 const builder=source.indexOf('tauri::Builder::default()')
 assert(builder>0)
 for(const marker of ['session_runtime::commercial_candidate_gate','session_runtime::location_candidate_gate','session_runtime::weather_candidate_paths','session_runtime::RootLease::acquire(&paths.root)','std::env::set_var("WEBVIEW2_USER_DATA_FOLDER"','windows[0].create=false','windows[0].visible=false']){
  assert(source.indexOf(marker)>=0&&source.indexOf(marker)<builder,'candidate startup gate before builder: '+marker)
 }
 assert(source.includes('.data_directory(candidate_paths.profile.clone()).build()'))
})
