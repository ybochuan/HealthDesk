import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
const source=readFileSync(new URL('../../core/src/main.rs',import.meta.url),'utf8')
const manifest=readFileSync(new URL('../../core/Cargo.toml',import.meta.url),'utf8')
const names=['p4_device_settings','p4_list_ai_profiles','p4_save_ai_profile','p4_delete_ai_profile','p4_save_ai_key','p4_revoke_ai_key']
test('P4 local configuration is opt-in and each command checks native window/build gate before vault',()=>{
 assert.match(manifest,/^p4-settings-candidate\s*=\s*\[\s*\]/m)
 assert.doesNotMatch(manifest,/^default\s*=.*p4-settings-candidate/m)
 assert.match(source,/fn p4_settings_available\([^)]*\)[^{]*\{\s*window\.label\(\)\s*==\s*MAIN_WINDOW\s*&&\s*cfg!\(feature\s*=\s*"p4-settings-candidate"\)/)
 assert.match(source,/fn p4_ai_key_available\([^)]*\)[^{]*\{\s*p4_settings_available\(window\)\s*&&\s*cfg!\(windows\)/)
 for(const name of names){
  const start=source.indexOf('fn '+name+'(')
  assert.ok(start>=0,'missing '+name)
  const block=source.slice(start,source.indexOf('\n#[tauri::command]',start))
  assert.match(block,new RegExp('guarded\\("'+name+'"'))
  assert.ok(block.indexOf('require_p4_settings(&window)?;')>=0)
  assert.ok(block.indexOf('require_p4_settings(&window)?;')<block.indexOf('vault(&state)?'))
  assert.doesNotMatch(block,/\.execute_service_probe|\.execute\(|probe_reachability|ForecastPlan|network_credential_for_probe/)
 }
})
test('P4 key submission zeroizes the received native input immediately and never logs it',()=>{
 const block=source.slice(source.indexOf('fn p4_save_ai_key('),source.indexOf('fn p4_revoke_ai_key('))
 assert.match(block,/let secret\s*=\s*zeroize::Zeroizing::new\(key\.into_bytes\(\)\)/)
 assert.match(block,/if !cfg!\(windows\)/)
 const revoke=source.slice(source.indexOf('fn p4_revoke_ai_key('),source.indexOf('// R3 candidate UI'))
 assert.match(revoke,/if !cfg!\(windows\)/)
 assert.doesNotMatch(block,/println!|eprintln!|debug!|trace!|format!/)
})
