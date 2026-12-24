import test from 'node:test'
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
const main = readFileSync(new URL('../../core/src/main.rs', import.meta.url), 'utf8')
const manifest = readFileSync(new URL('../../core/Cargo.toml', import.meta.url), 'utf8')
const block = (name) => {
  const start = main.indexOf('fn '+name+'(')
  assert.ok(start >= 0, 'missing '+name)
  const end = main.indexOf('\n#[tauri::command]', start)
  return main.slice(start, end > start ? end : undefined)
}
test('P4 runtime requires its own opt-in, native main window and OS/account gate', () => {
  assert.match(manifest, /^p4-runtime-candidate\s*=\s*\[\s*"p4-settings-candidate"\s*\]/m)
  assert.doesNotMatch(manifest, /^default\s*=.*p4-runtime-candidate/m)
  assert.match(block('p4_probe_available'), /window\.label\(\)\s*==\s*MAIN_WINDOW\s*&&\s*cfg!\(feature\s*=\s*"p4-runtime-candidate"\)/)
  for (const name of ['p4_probe_prepare','p4_probe_status','p4_probe_cancel','p4_probe_start']) {
    const b=block(name)
    assert.match(b,/require_p4_runtime\(&window\)\?;/)
    assert.match(b,/drop\(vault\(&state\)\?\);/)
    assert.ok(b.indexOf('require_p4_runtime(&window)?;')<b.indexOf('drop(vault(&state)?);'))
    assert.doesNotMatch(b, /url:String|origin:String|body:String|headers:|modelId:String|key:String|\.execute_service_probe/)
  }
})
test('P4 actual stage runs on a blocking worker with fresh native barrier and no Accounts guard across I/O', () => {
  const b=block('p4_probe_start')
  assert.match(b,/let stamp=session_stamp\(\)\?;/)
  assert.match(b,/tauri::async_runtime::spawn_blocking/)
  assert.match(b,/check_stamp\(stamp\)/)
  assert.match(b,/runtime\.start\(accounts\.inner\(\),&(?:work_)?token,&(?:work_)?task_id,action,&\|\|check_stamp\(stamp\)\)/)
  assert.match(b,/runtime\.validate_delivery\(state\.inner\(\),&token,&task_id,&result\)\?;/)
  assert.ok(b.indexOf('validate_delivery')>b.indexOf('}).await.map_err'))
  assert.doesNotMatch(b,/let\s+mut\s+accounts\s*=\s*vault/)
  assert.match(main,/app\.manage\(healthdesk::P4ProbeRuntime::default\(\)\)/)
  assert.match(main,/p4_probe_available,p4_probe_prepare,p4_probe_start,p4_probe_cancel,p4_probe_status,/)
})
