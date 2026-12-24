import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync,readdirSync} from 'node:fs'
const src=name=>readFileSync(new URL('../src/'+name,import.meta.url),'utf8')
test('one production settings surface preserves guarded real routes without a duplicate legacy dialog',()=>{
 const view=src('Desk.vue')
 assert.doesNotMatch(view,/sc-legacy|settingsCenterLegacy|panel\s*===\s*['"]settings['"]|open\(['"]settings['"]\)|reminderSettingsEntry/)
 assert.doesNotMatch(src('settings-center-messages.ts'),/settingsCenterLegacy/)
 for(const target of ["openSettings('notifications')","settingsCenter.value?.focusTitle()","openPrivateFromSettings('b2Candidate')","openPrivateFromSettings('safetyCandidate')","openPrivateFromSettings('privateSpace')","reference.browse","data.memberBackup","sc-update-family","saveSettingsDose","sc-back"]){
  assert(view.includes(target)||src('SettingsCenter.vue').includes(target)||src('SettingsNav.vue').includes(target),target)
 }
 assert(view.includes(':inert="settingsOpen"'))
})
test('desktop regression scripts no longer launch the retired settings modal',()=>{
 const dir=new URL('../../',import.meta.url)
 for(const name of readdirSync(dir).filter(name=>name.endsWith('.cjs'))){
  assert.doesNotMatch(readFileSync(new URL(name,dir),'utf8'),/sc-legacy/,name)
 }
})

import {createRequire} from 'node:module'
const desktopSettings=createRequire(import.meta.url)('../../settings-desktop.cjs')
async function checkShellOpen(helper,narrow){
 let ready=false,menu=false,opened=false,section=false
 const trace=[]
 const sel=id=>'[data-test="'+id+'"]'
 const p={locator(s){
  if(s==='[data-test="workspace-settings"]:visible,[data-test="chrome-more"]:visible')return {first(){return {async waitFor({state}){if(state!=='visible')throw Error('visibility required');trace.push('wait-shell');ready=true}}}}
  if(s===sel('workspace-settings'))return {async isVisible(){return ready&&(!narrow||menu)},async click(){if(!ready||(narrow&&!menu))throw Error('workspace-settings unavailable');trace.push('open-settings');opened=true}}
  if(s===sel('chrome-more'))return {async click(){if(!ready||!narrow)throw Error('chrome-more unavailable');trace.push('open-more');menu=true}}
  if(s===sel('settings-center'))return {async waitFor(){if(!opened)throw Error('center not opened')}}
  if(s===sel('sc-mobile-category'))return {async isVisible(){return narrow},async selectOption(id){if(id!=='privacy')throw Error('wrong category');section=true}}
  if(s===sel('sc-nav-privacy'))return {async click(){section=true}}
  if(s===sel('sc-section-privacy'))return {async waitFor(){if(!section)throw Error('privacy section not reached')}}
  throw Error('unexpected selector '+s)
 }}
 await helper.openSettings(p,'privacy')
 return trace
}
for(const narrow of [false,true])test('desktop settings waits for delayed native chrome '+(narrow?'narrow':'wide'),async()=>{
 assert.deepEqual(await checkShellOpen(desktopSettings,narrow),narrow?['wait-shell','open-more','open-settings']:['wait-shell','open-settings'])
})
