import test from 'node:test'
import assert from 'node:assert/strict'
import {availableSettingsSections,visibleSettings,findSettings} from '../src/settings-registry.ts'
import {parseDevice,parseProfiles,defaultDraft,presets,deviceChange,profileReceipt} from '../src/p4-settings.ts'
const caps={signedIn:true,familyReady:false}
test('no host capability or no member = no extra sections, search hits or control',()=>{
 for(const c of [caps,{...caps,signedIn:false,p4SettingsCandidate:true},{...caps,p4SettingsCandidate:'true'}]){
  assert.equal(availableSettingsSections(c).length,10);assert.ok(!visibleSettings(c).some(x=>x.gate==='p4-config'))
 }
 const c={...caps,p4SettingsCandidate:true};assert.equal(availableSettingsSections(c).length,12);assert.deepEqual(findSettings('天气','zh',c).map(x=>x.id),['weather.preferences'])
})
const device={revision:0,weatherEnabled:false,autoLocate:false,notifyAlerts:false,networkPaused:false,city:null,favorites:[],refresh:'manual',weatherRuntimeAvailable:false,locationRuntimeAvailable:false,alertRuntimeAvailable:false}
test('strict device boundary and CAS payload do not promote runtime authority',()=>{
 assert.deepEqual(parseDevice(device),device);for(const bad of [{...device,locationRuntimeAvailable:true},{...device,refresh:'never'},{...device,city:'secret'},{...device,favorites:['beijing','beijing']},{}])assert.throws(()=>parseDevice(bad))
 const changed=deviceChange(device);assert.equal(changed.expectedRevision,0);assert.equal('locationRuntimeAvailable' in changed,false)
})
test('native model metadata projection rejects malformed responses and mixed revisions',async()=>{
 const {readFile}=await import('node:fs/promises');const contract=JSON.parse(await readFile(new URL('../../../docs/p4/p4-contract-v1.json',import.meta.url)));assert.deepEqual(presets.map(p=>p.id),contract.providers.map(x=>x.id))
 const base={id:'4b4dcba68c6344b48d7065a2001c806d',revision:1,endpointRevision:1,keyRevision:0,hasKey:false,cleanupPending:false,needsRevoke:false,origin:'https://api.openai.com',pathPrefix:'/v1',draft:{...defaultDraft('openai'),modelId:'synthetic'}}
 assert.equal(parseProfiles([base])[0].id,base.id);for(const d of [[{...base,apiKey:'not-allowed'}],[base,base],[{...base,origin:'secret'}],{}])assert.throws(()=>parseProfiles(d))
 assert.throws(()=>profileReceipt(base,base.id,1,base.draft))
})
test('key receipts reconcile cleanup and never accept a changed service target',async()=>{
 const {keyReceipt}=await import('../src/p4-settings.ts')
 const p={id:'a'.repeat(32),revision:3,endpointRevision:1,draft:{...defaultDraft('openai'),modelId:'synthetic'},origin:'https://api.openai.com',pathPrefix:'/v1',keyRevision:2,hasKey:true,cleanupPending:false,needsRevoke:false}
 const pending={...p,keyRevision:3,hasKey:false,cleanupPending:true}
 assert.ok(keyReceipt(pending,p,true).cleanupPending)
 assert.equal(keyReceipt({...pending,cleanupPending:false,needsRevoke:false},pending,false).keyRevision,3)
 assert.throws(()=>keyReceipt({...p,origin:'https://example.org',keyRevision:3},p,true))
 assert.throws(()=>keyReceipt({...p,revision:99,keyRevision:3},p,true))
})
