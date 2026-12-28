const {test}=require('node:test')
const assert=require('node:assert/strict')
const fs=require('node:fs'), os=require('node:os'), path=require('node:path')
const {verifyRelease}=require('./release-provenance.cjs')

function fixture(t){
 const dir=fs.mkdtempSync(path.join(os.tmpdir(),'hd-release-'))
 t.after(()=>fs.rmSync(dir,{recursive:true,force:true}))
 const manifest=path.join(dir,'core','Cargo.toml')
 const target=path.join(dir,'target'),exe=path.join(target,'release','healthdesk.exe')
 fs.mkdirSync(path.dirname(manifest),{recursive:true});fs.writeFileSync(manifest,'[package]')
 fs.mkdirSync(path.dirname(exe),{recursive:true})
 fs.writeFileSync(exe,'synthetic release')
 fs.writeFileSync(path.join(path.dirname(exe),'DirectML.dll'),'synthetic dll')
 const id='path+file://'+path.dirname(manifest)+'#healthdesk@0.1.0'
 const metadata={target_directory:target,packages:[{name:'healthdesk',id,manifest_path:manifest}]}
 const artifact={reason:'compiler-artifact',package_id:id,manifest_path:manifest,
  target:{name:'healthdesk',kind:['bin']},
  profile:{opt_level:'3',debug_assertions:false,test:false,overflow_checks:false},
  features:[],filenames:[exe],executable:exe,fresh:false}
 const finished={reason:'build-finished',success:true}
 const verify=(messages=[artifact,finished])=>verifyRelease({metadata,messages,manifest,exe,sha:'a'.repeat(40),tree:'b'.repeat(40)})
 return {dir,metadata,manifest,exe,artifact,finished,verify}
}
test('binds actual final linked default Release artifact to source and two digests',t=>{
 const f=fixture(t),result=f.verify()
 assert.equal(result.profile.opt_level,'3')
 assert.deepEqual(result.features,[])
 assert.equal(result.sourceCommit,'a'.repeat(40))
 assert.equal(result.artifacts.length,2)
 assert.match(result.artifacts[0].sha256,/^[a-f0-9]{64}$/)
 assert.equal(result.artifacts[0].bytes,17)
 assert.equal(result.artifacts[1].path,'release/DirectML.dll')
})
test('rejects candidate feature, Debug, test executable and nonoptimized profile',t=>{
 const f=fixture(t)
 for(const patch of [{features:['app-updater']},{profile:{...f.artifact.profile,debug_assertions:true}},
  {profile:{...f.artifact.profile,test:true}},{profile:{...f.artifact.profile,opt_level:'0'}}]){
  assert.throws(()=>f.verify([{...f.artifact,...patch},f.finished]))
 }
})
test('rejects a different package, different target or missing final build success',t=>{
 const f=fixture(t)
 for(const patch of [{package_id:'dependency'},{manifest_path:path.join(f.dir,'wrong.toml')},
  {target:{name:'healthdesk',kind:['lib']}},{executable:path.join(f.dir,'wrong.exe')},{filenames:[]}]){
  assert.throws(()=>f.verify([{...f.artifact,...patch},f.finished]))
 }
 assert.throws(()=>f.verify([f.artifact]))
 assert.throws(()=>f.verify([f.artifact,{...f.finished,success:false}]))
 assert.throws(()=>f.verify([f.artifact,f.artifact,f.finished]))
})
test('rejects artifact absent or empty rather than accepting a release-shaped path',t=>{
 const f=fixture(t)
 fs.writeFileSync(f.exe,'')
 assert.throws(()=>f.verify())
})
test('evidence changes if executable content changes',t=>{
 const f=fixture(t),before=f.verify()
 fs.writeFileSync(f.exe,'other bytes')
 assert.notEqual(f.verify().artifacts[0].sha256,before.artifacts[0].sha256)
})
test('workflow collects actual cargo JSON and checks it before isolated startup',()=>{
 const s=fs.readFileSync(path.join(__dirname,'../.github/workflows/main-regression.yml'),'utf8').split(/^  release-verify:\s*$/m)[1]
 assert.match(s,/--message-format=json-render-diagnostics/)
 assert.match(s,/node p1\/release-provenance\.cjs/)
 assert(s.indexOf('node p1/release-provenance.cjs')<s.indexOf('node p1/smoke.cjs $exe'))
 assert.match(s,/Release artifact changed during smoke/)
})
test('requires a nonempty DirectML DLL and the exact target directory',t=>{
 const f=fixture(t)
 fs.unlinkSync(path.join(path.dirname(f.exe),'DirectML.dll'))
 assert.throws(()=>f.verify())
})
test('rejects missing freshness indicator in Cargo record',t=>{
 const f=fixture(t)
 const bad={...f.artifact};delete bad.fresh
 assert.throws(()=>f.verify([bad,f.finished]))
})
test('CLI rejects non-JSON messages and outputs one structured evidence line on success',t=>{
 const f=fixture(t),{spawnSync}=require('node:child_process')
 const metadata=path.join(f.dir,'metadata.json'), messages=path.join(f.dir,'cargo.jsonl')
 fs.writeFileSync(metadata,JSON.stringify(f.metadata))
 const args=[path.join(__dirname,'release-provenance.cjs'),metadata,messages,f.manifest,f.exe,'a'.repeat(40),'b'.repeat(40)]
 fs.writeFileSync(messages,'not cargo json')
 assert.notEqual(spawnSync(process.execPath,args).status,0)
 fs.writeFileSync(messages,[f.artifact,f.finished].map(x=>JSON.stringify(x)).join('\n'))
 const r=spawnSync(process.execPath,args,{encoding:'utf8'})
 assert.equal(r.status,0,r.stderr)
 assert.equal(JSON.parse(r.stdout).artifacts.length,2)
})
test('workflow captures source identity before link and checks tracked core before and after',()=>{
 const lane=fs.readFileSync(path.join(__dirname,'../.github/workflows/main-regression.yml'),'utf8').split(/^  release-verify:\s*$/m)[1]
 assert(lane.indexOf('$sha = (git rev-parse HEAD)')<lane.indexOf('cargo build --locked --release'))
 assert.equal((lane.match(/git diff --quiet HEAD -- p1\/core/g)||[]).length,2)
 assert.match(lane,/Release source changed during smoke/)
})
