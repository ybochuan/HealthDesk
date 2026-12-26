// Contract tests and synthetic executable byte fixtures; no installer, DLL or OCR runtime is executed.
const assert = require('node:assert/strict')
const {test} = require('node:test')
const fs = require('node:fs')
const os = require('node:os')
const path = require('node:path')
const {createHash} = require('node:crypto')
const {spawnSync} = require('node:child_process')
const source = file => fs.readFileSync(path.join(__dirname, file), 'utf8').replace(/\r\n/g, '\n')
const checker = path.join(__dirname, 'check-ocr-release.cjs')
const digest = bytes => createHash('sha256').update(bytes).digest('hex')

function fixture(t) {
 const root = fs.mkdtempSync(path.join(os.tmpdir(), 'hd-ocr-gate-fixture-'))
 t.after(() => fs.rmSync(root, {recursive:true,force:true}))
 const models = path.join(root,'core','models')
 fs.mkdirSync(models,{recursive:true})
 const files = Array.from({length:4},(_,i)=>({name:'synthetic-model-'+i,bytes:Buffer.from('Unique model fixture '+i)}))
 for (const {name,bytes} of files) fs.writeFileSync(path.join(models,name),bytes)
 fs.writeFileSync(path.join(root,'fetch-ocr-models.ps1'),files.map(({name,bytes})=>"name = '"+name+"'; sha256 = '"+digest(bytes)+"'").join('\n'))
 fs.copyFileSync(checker,path.join(root,'check-ocr-release.cjs'))
 const exe = path.join(root,'healthdesk.exe'), dll=path.join(root,'DirectML.dll')
 const writeExe = (parts=files) => fs.writeFileSync(exe,Buffer.concat([Buffer.from('MZ'),...parts.map(v=>v.bytes)]))
 writeExe()
 fs.writeFileSync(dll,'Synthetic DirectML companion')
 return {exe,dll,models,files,writeExe,run:()=>spawnSync(process.execPath,[path.join(root,'check-ocr-release.cjs'),exe],{encoding:'utf8'})}
}
test('exact embedded model bytes and runtime companion are checked and their digests reported',t=>{
 const f=fixture(t),r=f.run()
 assert.equal(r.status,0,r.stderr)
 for (const file of f.files) assert.match(r.stdout,new RegExp(digest(file.bytes)))
 assert.match(r.stdout,new RegExp(digest(fs.readFileSync(f.dll))))
 assert.match(r.stdout,new RegExp(digest(fs.readFileSync(f.exe))))
})
test('a built exe missing one embedded model fails even when all input model files are valid',t=>{
 const f=fixture(t)
 f.writeExe(f.files.slice(0,-1))
 const r=f.run()
 assert.notEqual(r.status,0)
 assert.match(r.stderr,/absent from executable/)
})
test('a local cached model with wrong digest fails',t=>{
 const f=fixture(t)
 fs.writeFileSync(path.join(f.models,f.files[0].name),'Wrong bytes')
 const r=f.run()
 assert.notEqual(r.status,0)
 assert.match(r.stderr,/differs from pinned source/)
})
test('missing and empty runtime companions fail',t=>{
 const f=fixture(t)
 fs.writeFileSync(f.dll,'')
 assert.notEqual(f.run().status,0)
 fs.unlinkSync(f.dll)
 assert.notEqual(f.run().status,0)
})
test('Windows CI applies the byte gate to the exact debug executable after both real builds',()=>{
 const yml=source('../.github/workflows/main-regression.yml')
 const defaultStep=yml.split('name: Default native full regression and build including OCR')[1].split('name: Explicit combined P4')[0]
 const candidateStep=yml.split('name: Explicit combined P4')[1]
 for(const step of [defaultStep,candidateStep]){
  assert.match(step,/cargo build --locked[^\n]*\n\s*\$targetDir = \(cargo metadata --locked --no-deps[^\n]+\)\.target_directory\n\s*node p1\/check-ocr-release\.cjs \(Join-Path \$targetDir 'debug\/healthdesk\.exe'\)/)
 }
 assert.ok(candidateStep.indexOf('node p1/check-ocr-release.cjs')<candidateStep.indexOf('cargo check --locked --release'),'cargo check alone does not make a Release executable')
})
test('offline packaging rejects incomplete OCR payload before writing output or invoking NSIS',()=>{
 const script=source('package.ps1')
 assert.match(script,/\$bin=Join-Path \$env:CARGO_TARGET_DIR 'debug'\s*\n\s*node "\$PSScriptRoot\\check-ocr-release\.cjs" "\$bin\\healthdesk\.exe"\s*\n\s*if\(\$LASTEXITCODE\)/)
 assert.ok(script.indexOf('check-ocr-release.cjs')<script.indexOf('New-Item -ItemType Directory -Force'))
})
test('updater validates the staged models against actual candidate executable(s) before signing/bundling',()=>{
 const script=source('package-updater-candidate.ps1')
 assert.match(script,/Copy-Item -LiteralPath \(Join-Path \$PSScriptRoot 'check-ocr-release\.cjs'\) -Destination \$checkOcr/)
 const build=script.indexOf('cargo tauri build --ci')
 const check=script.indexOf('& node.exe $checkOcr $exe')
 const bundle=script.indexOf('cargo tauri bundle --ci')
 assert.ok(build>=0&&check>build&&bundle>check)
 assert.match(script,/if \(\$LASTEXITCODE -ne 0\) \{ throw 'Candidate OCR payload verification failed\.' \}/)
 assert.doesNotMatch(script,/Start-Process/)
})
