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
