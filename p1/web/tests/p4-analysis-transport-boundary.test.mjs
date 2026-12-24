import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
const main=readFileSync(new URL('../../core/src/main.rs',import.meta.url),'utf8')
const reference=readFileSync(new URL('../../core/src/medical_reference_commands.rs',import.meta.url),'utf8')
const cargo=readFileSync(new URL('../../core/Cargo.toml',import.meta.url),'utf8')
const fn=(name)=>{
 const from=main.indexOf('fn '+name+'(')
 assert.ok(from>=0,'missing '+name)
 const end=main.indexOf('\n#[tauri::command]',from)
 return main.slice(from,end>=0?end:undefined)
}
test('actual health send explicitly separate candidate capability, native OS gate and no arbitrary renderer content',()=>{
 assert.match(cargo,/^p4-analysis-transport-candidate\s*=\s*\["p4-evidence-candidate","p4-runtime-candidate"\]/m)
 assert.doesNotMatch(cargo,/^default\s*=.*p4-analysis-transport-candidate/m)
 assert.match(fn('p4_analysis_send_available'),/window\.label\(\)\s*==\s*MAIN_WINDOW\s*&&\s*cfg!\(feature\s*=\s*"p4-analysis-transport-candidate"\)/)
 for(const n of ['prepare_p4_analysis_send','start_p4_analysis_send','cancel_p4_analysis_send']){
  const b=fn(n)
  assert.match(b,/require_p4_analysis_transport\(&window\)\?;/)
  assert.ok(b.indexOf('require_p4_analysis_transport(&window)?;')<b.indexOf('vault(&state)?'))
  assert.doesNotMatch(b,/url:String|origin:String|body:String|headers:|key:String|model_id:String|reference_version:u32|\.execute_service_analysis/)
 }
 assert.match(main,/p4_analysis_send_available,prepare_p4_analysis_send,start_p4_analysis_send,cancel_p4_analysis_send,/)
})
test('real dispatch has native blocking worker, fast live reference stamp and full post-await exact receipt gate',()=>{
 const b=fn('start_p4_analysis_send')
 assert.match(b,/tauri::async_runtime::spawn_blocking/)
 assert.match(b,/check_stamp\(stamp\)/)
 assert.match(b,/reference\.analysis_reference_stamp\(\)/)
 assert.match(b,/reference\.analysis_reference_live_stamp\(\)/)
 assert.match(b,/runtime\.validate_delivery\(/)
 assert.ok(b.indexOf('runtime.validate_delivery')>b.indexOf('}).await.map_err'))
 assert.match(reference,/fn analysis_reference_live_stamp/)
 const fast=reference.slice(reference.indexOf('fn analysis_reference_live_stamp'),reference.indexOf('    fn update<T>'))
 assert.match(fast,/try_lock\(\)/)
 assert.match(fast,/updater\.status\(\)/)
 assert.doesNotMatch(fast,/self\.read\(|Catalog::|active_path\(/)
 assert.match(main,/P4_ANALYSIS_RUNTIME\.prune_expired\(\)/)
 assert.match(main,/P4_ANALYSIS_RUNTIME\.invalidate\(\)/)
 const prep=fn('prepare_p4_analysis_send')
 assert.match(prep,/runtime\.validate_preview_delivery\(/)
})
