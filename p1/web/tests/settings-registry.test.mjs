import test from 'node:test'
import assert from 'node:assert/strict'
import {settingsSections, visibleSettings, findSettings, canOpenExisting, normalizeSettingsQuery} from '../src/settings-registry.ts'

const none={signedIn:false,familyReady:false,privateEntry:false,r3Candidate:false,programUpdates:false,referenceConfigured:false}
const member={...none,signedIn:true}
const all={...member,familyReady:true,privateEntry:true,r3Candidate:true,programUpdates:true,referenceConfigured:true}
const ids=rows=>rows.map(row=>row.id)

test('settings sections retain the reviewed ten-section order',()=>{
 assert.deepEqual(settingsSections.map(s=>s.id),['general','appearance','family','privacy','notifications','data','devices','reference','update','about'])
 const rows=visibleSettings(all)
 assert.equal(new Set(ids(rows)).size,rows.length)
 assert.ok(rows.length>=50)
 for(const row of rows)assert.ok(settingsSections.some(s=>s.id===row.section))
})
test('search resolves Chinese and English synonyms without revealing disabled capabilities',()=>{
 assert.ok(ids(findSettings('主题','zh',member)).includes('appearance.theme'))
 assert.ok(ids(findSettings('  ＴＨＥＭＥ  ','en',member)).includes('appearance.theme'))
 assert.ok(ids(findSettings('密码','zh',member)).includes('family.password'))
 assert.ok(ids(findSettings('OCR','en',member)).includes('devices.ocrStatus'))
 assert.ok(ids(findSettings('更新','zh',member)).includes('update.version'))
 assert.ok(!ids(findSettings('更新','zh',member)).includes('update.install'))
 assert.ok(!ids(findSettings('私密','zh',member)).includes('privacy.privateCredentials'))
 assert.ok(!ids(findSettings('手机','zh',member)).includes('devices.bindings'))
})
test('scope and native capabilities are both necessary; account ready alone grants no member scope',()=>{
 assert.ok(visibleSettings(none).every(r=>r.scope==='local'))
 assert.ok(visibleSettings({...none,familyReady:true}).every(r=>r.scope!=='member'&&r.scope!=='private'))
 for(const r of ['privacy.privateCredentials','devices.bindings','update.install','reference.rollback']){
  assert.ok(ids(visibleSettings(all)).includes(r))
  assert.ok(!ids(visibleSettings(member)).includes(r))
 }
})
test('signed-out program flow and family-menu operations remain gated, including stale target ids',()=>{
 const open=visibleSettings(all)
 const item=id=>open.find(r=>r.id===id)
 assert.equal(canOpenExisting(item('family.password'),member),false)
 assert.equal(canOpenExisting(item('family.password'),all),true)
 assert.equal(canOpenExisting(item('update.check'),all),false)
 assert.equal(canOpenExisting(item('update.check'),{...none,programUpdates:true}),true)
 assert.equal(canOpenExisting(item('reference.rollback'),member),false)
 assert.equal(canOpenExisting(item('privacy.privateCredentials'),all),false)
 assert.equal(canOpenExisting(item('appearance.density'),all),false)
 assert.equal(canOpenExisting(undefined,all),false)
})
test('search returns no rows for empty whitespace and invalid queries; normalized tokens are AND matched',()=>{
 assert.deepEqual(findSettings('  \t\n ','zh',all),[])
 assert.deepEqual(findSettings('___missing___','zh',all),[])
 assert.ok(ids(findSettings('更新  程序','zh',all)).includes('update.version'))
 assert.equal(normalizeSettingsQuery('  ＯＣＲ　Self-Test  '),'ocr self-test')
})
test('search does not accept account/session context or mutate descriptor rows',()=>{
 const before=JSON.stringify(visibleSettings(all))
 findSettings('token memberId private health records','en',all)
 assert.equal(JSON.stringify(visibleSettings(all)),before)
 assert.equal(JSON.stringify(visibleSettings(all)).includes('sessionToken'),false)
})

test('descriptor aliases and scope cannot be modified through returned references',()=>{
 const row=visibleSettings(all)[0]
 assert.ok(Object.isFrozen(row))
 assert.ok(Object.isFrozen(row.aliases))
})
test('unknown and forged descriptors never enable an action',()=>{
 const real=visibleSettings(all).find(r=>r.id==='update.check')
 assert.equal(canOpenExisting({...real,id:'not.real'},all),false)
 assert.equal(canOpenExisting({...real,scope:'local',gate:'none'},all),false)
})

test('setting translations use a unique namespace and preserve safety card copy',async()=>{
 const {messages}=await import('../src/messages.ts')
 assert.equal(messages.zh.settingsCenterTitle,'设置中心')
 assert.equal(messages.en.settingsCenterTitle,'Settings')
 assert.equal(messages.zh.scTitle,'生活安全卡')
 assert.equal(messages.en.scTitle,'Personal safety card')
 for(const row of visibleSettings(all)){
  assert.ok(row.labelKey.startsWith('settingsCenterRow_'))
  assert.ok(messages.zh[row.labelKey]&&messages.en[row.labelKey])
 }
})

test('static projection stays aligned with the S0 design registry',async()=>{
 const {readFile}=await import('node:fs/promises')
 const design=JSON.parse(await readFile(new URL('../../../docs/settings-registry.json',import.meta.url),'utf8'))
 const project=row=>[row.id,row.section,row.scope,row.status,row.deliveryState,row.control,row.gate,row.aliases]
 assert.deepEqual(visibleSettings(all).map(project),design.items.map(project))
})

test('offline local rollback stays discoverable without configuring a network source',()=>{
 const local={...member,referenceRollbackAvailable:true}
 assert.ok(ids(visibleSettings(local)).includes('reference.rollback'))
 assert.ok(ids(findSettings('回滚','zh',local)).includes('reference.rollback'))
 assert.ok(!ids(visibleSettings(local)).includes('reference.check'))
 assert.ok(!ids(visibleSettings(local)).includes('reference.install'))
})
test('S4 registry records actual defaults, reset boundaries and all 66 delivery states',async()=>{
 const {readFile}=await import('node:fs/promises')
 const {deviceDefaults,workspaceDefaults}=await import('../src/device-preferences.ts')
 const d=JSON.parse(await readFile(new URL('../../../docs/settings-registry.json',import.meta.url),'utf8'))
 const by=id=>d.items.find(x=>x.id===id)
 assert.equal(d.items.length,66)
 assert.equal(by('general.startPage').defaultValue,deviceDefaults.startPage)
 assert.equal(by('general.restoreWindow').defaultValue,deviceDefaults.restoreWindow)
 assert.equal(by('general.restoreWindow').reset,'manual-only')
 assert.equal(by('appearance.memberView').defaultValue,workspaceDefaults.view)
 assert.deepEqual(by('appearance.memberCards').defaultValue,workspaceDefaults.cards)
 assert.ok(d.items.every(x=>['connected','policy','candidate','deferred','draft'].includes(x.deliveryState)))
 assert.deepEqual(d.items.filter(x=>x.deliveryState==='deferred').map(x=>x.id),['general.autoStart','data.clearCache','devices.ocrAccel'])
})

test('P4 candidate extension stays aligned with the design registry (GAP-16)',async()=>{
 const {readFile}=await import('node:fs/promises')
 const {availableSettingsSections}=await import('../src/settings-registry.ts')
 const design=JSON.parse(await readFile(new URL('../../../docs/settings-registry.json',import.meta.url),'utf8'))
 const ext=design.candidateExtensions.p4
 const project=row=>[row.id,row.section,row.scope,row.status,row.deliveryState,row.control,row.gate,row.aliases]
 const withP4={...all,p4SettingsCandidate:true}
 const extra=visibleSettings(withP4).filter(row=>!ids(visibleSettings(all)).includes(row.id))
 assert.deepEqual(extra.map(project),ext.items.map(project))
 assert.deepEqual(availableSettingsSections(withP4).filter(s=>ext.sections.some(x=>x.id===s.id)),ext.sections)
 assert.deepEqual(availableSettingsSections(all).filter(s=>ext.sections.some(x=>x.id===s.id)),[])
})
