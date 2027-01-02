const test=require('node:test')
const assert=require('node:assert/strict')
const fs=require('node:fs'),path=require('node:path')
const root=path.join(__dirname,'..')
const {defaultCompileIsolatedCommands,isMissingCommand,resolveSmokeExecutable}=require('./smoke.cjs')

function registry(){
 const s=fs.readFileSync(path.join(root,'p1/core/src/main.rs'),'utf8')
 const block=s.match(/\.invoke_handler\(tauri::generate_handler!\[([\s\S]*?)\n\s*\]\)/)?.[1]
 assert(block,'handler list missing')
 let gate=false
 const all=[],gated=[]
 for(const line of block.split('\n')){
  const t=line.trim()
  if(t.startsWith('#[cfg(')){assert(!gate,'orphan cfg');gate=true;continue}
  for(const name of t.split(',').map(x=>x.trim()).filter(Boolean)){
   assert.match(name,/^[a-zA-Z_][a-zA-Z0-9_:]*$/)
   const id=name.split('::').at(-1);all.push(id)
   if(gate){gated.push(id);gate=false}
  }
 }
 assert(!gate);assert.equal(new Set(all).size,all.length)
 return {all,gated}
}
test('all compile-isolated commands tracked by default smoke, including new M3 receipt',()=>{
 const {all,gated}=registry()
 assert.equal(all.length,236)
 assert.equal(gated.length,64)
 assert.equal(all.length-gated.length,172)
 assert.deepEqual([...defaultCompileIsolatedCommands()].sort(),gated.sort())
 assert(gated.includes('r3_local_receipt'))
 assert(!gated.includes('device_candidate_enabled'))
})
test('absence is exact not-found, not business rejection or malformed invocation',()=>{
 assert.equal(isMissingCommand('r3_local_receipt','Command r3_local_receipt not found'),true)
 for(const error of ['Command device_registry not found','device.candidateDisabled',{},null,{code:'private.previewUnavailable'}])
  assert.equal(isMissingCommand('r3_local_receipt',error),false)
})
test('isolated Release mode refuses implicit or relative executable',()=>{
 const abs=path.resolve('explicit-release.exe')
 assert.equal(resolveSmokeExecutable('release-isolated',abs,'fallback.exe'),abs)
 assert.throws(()=>resolveSmokeExecutable('release-isolated',undefined,'fallback.exe'))
 assert.throws(()=>resolveSmokeExecutable('release-isolated','relative.exe','fallback.exe'))
 assert.equal(resolveSmokeExecutable('m3-default',undefined,abs),abs)
})
test('CI contains a separately bounded default Release link/OCR/isolated smoke lane',()=>{
 const s=fs.readFileSync(path.join(root,'.github/workflows/main-regression.yml'),'utf8')
 const lane=s.split(/^  release-verify:\s*$/m)[1]
 assert(lane,'release lane missing')
 assert.match(lane,/runs-on: windows-2025/)
 assert.match(lane,/Join-Path \$env:RUNNER_TEMP 'hd-main-release-target'/)
 assert.match(lane,/CARGO_TARGET_DIR=\$targetDir.*\$env:GITHUB_ENV/)
 assert(!/CARGO_TARGET_DIR:\s*\$\{\{\s*runner\.temp/.test(lane))
 assert.match(lane,/npm run build/)
 assert.match(lane,/cargo test --locked --release --no-default-features --manifest-path p1\/core\/Cargo.toml --lib/)
 assert.match(lane,/cargo test --locked --release --no-default-features --manifest-path p1\/core\/Cargo.toml --bins/)
 assert.match(lane,/cargo build --locked --release --no-default-features --manifest-path p1\/core\/Cargo.toml/)
 assert.match(lane,/release\/healthdesk\.exe/)
 assert.match(lane,/node p1\/check-ocr-release\.cjs \$exe/)
 assert.match(lane,/HEALTHDESK_SMOKE_MODE = 'release-isolated'/)
 assert.match(lane,/node p1\/smoke\.cjs \$exe/)
 assert(!/package\.ps1|install\.exe|debug\/healthdesk\.exe/.test(lane))
})

// The existing CI release-gate entrypoint also runs all startup-diagnostic regressions.
require('./release-startup-diagnostic.test.cjs')
require('./release-startup-diagnostic-r3.test.cjs')
require('./release-startup-diagnostic-r4.test.cjs')
require('./release-startup-diagnostic-r5.test.cjs')
require('./release-startup-diagnostic-entry.test.cjs')
