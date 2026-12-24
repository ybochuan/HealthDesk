import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
const src=readFileSync(new URL('../../core/src/main.rs',import.meta.url),'utf8')
const ref=readFileSync(new URL('../../core/src/medical_reference_commands.rs',import.meta.url),'utf8')
const cargo=readFileSync(new URL('../../core/Cargo.toml',import.meta.url),'utf8')
function block(name){
 const start=src.indexOf('fn '+name+'(')
 assert.ok(start>=0,'missing '+name)
 const end=src.indexOf('\n#[tauri::command]',start)
 return src.slice(start,end===-1?undefined:end)
}
test('local AI evidence preview has an independent candidate capability and real native session gate',()=>{
 assert.match(cargo,/^p4-evidence-candidate\s*=\s*\[\s*"p4-settings-candidate"\s*\]/m)
 assert.doesNotMatch(cargo,/^default\s*=.*p4-evidence-candidate/m)
 assert.match(block('p4_analysis_available'),/window\.label\(\)\s*==\s*MAIN_WINDOW\s*&&\s*cfg!\(feature\s*=\s*"p4-evidence-candidate"\)/)
 for(const n of ['p4_analysis_prepare','p4_analysis_confirm','p4_analysis_cancel']){
  const b=block(n)
  assert.match(b,new RegExp('guarded\\("'+n+'"'))
  assert.ok(b.indexOf('require_p4_evidence(&window)?;')>=0)
  assert.ok(b.indexOf('require_p4_evidence(&window)?;')<b.indexOf('vault(&state)?'))
  assert.doesNotMatch(b,/url:String|origin:String|body:String|headers:|model_id:String|key:String|reference_version:u32|\.execute_service_probe|\.run\(/)
 }
 assert.match(src,/p4_analysis_available,p4_analysis_prepare,p4_analysis_confirm,p4_analysis_cancel,/)
 assert.doesNotMatch(src,/fn p4_analysis_start\(/)
})
test('reference version is obtained only from native validated offline catalog',()=>{
 assert.match(ref,/fn analysis_reference_stamp\(&self\) -> CmdResult<healthdesk::AnalysisReferenceStamp>/)
 for(const n of ['p4_analysis_prepare','p4_analysis_confirm']){
  const b=block(n)
  assert.match(b,/reference\.analysis_reference_stamp\(\)/)
  assert.doesNotMatch(b,/prepare\([^\n]*payload_json|confirm\([^\n]*payload_json/)
 }
})

test('reference update ABA and native session lifecycle invalidate local preview without exposing generation',()=>{
 assert.match(ref,/analysis_generation:\s*AtomicU64/)
 assert.match(ref,/updates\.try_lock\(\)/)
 assert.match(ref,/analysis_generation\.store\(before\+1,Ordering::SeqCst\)/)
 assert.match(ref,/analysis_generation\.store\(after,Ordering::SeqCst\)/)
 assert.match(src,/static P4_ANALYSIS_PREVIEWS:/)
 assert.match(src,/P4_ANALYSIS_PREVIEWS\.prune_expired\(\)/)
 assert.match(src,/fn cleanup_pending[^]*?accounts\.lock_current\(\);[^]*?P4_ANALYSIS_PREVIEWS\.invalidate\(\)/)
 assert.match(src,/fn invalidate_member_runtime[^]*?P4_ANALYSIS_PREVIEWS\.invalidate\(\)/)
})
