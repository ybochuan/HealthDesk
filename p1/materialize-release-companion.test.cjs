const {test}=require('node:test')
const assert=require('node:assert/strict')
const fs=require('node:fs'),os=require('node:os'),path=require('node:path')
const {materialize}=require('./materialize-release-companion.cjs')
function fixture(t){
 const dir=fs.mkdtempSync(path.join(os.tmpdir(),'hd-dll-'))
 t.after(()=>fs.rmSync(dir,{recursive:true,force:true}))
 const release=path.join(dir,'release'), native=path.join(dir,'ort')
 fs.mkdirSync(release);fs.mkdirSync(native)
 const exe=path.join(release,'healthdesk.exe'),dll=path.join(release,'DirectML.dll'),source=path.join(native,'DirectML.dll')
 fs.writeFileSync(exe,'EXE');fs.writeFileSync(source,'synthetic DLL')
 const messages=[{reason:'build-script-executed',package_id:'registry+https://github.com/rust-lang/crates.io-index#ort-sys@2.0.0-rc.15',linked_paths:['native='+native]}]
 return {exe,dll,source,messages}
}
test('regular companion is unchanged',t=>{
 const f=fixture(t);fs.copyFileSync(f.source,f.dll)
 assert.equal(materialize(f),false);assert.equal(fs.readFileSync(f.dll,'utf8'),'synthetic DLL')
})
test('materializes only the actual ORT link target without altering source bytes',t=>{
 const f=fixture(t);fs.symlinkSync(f.source,f.dll,'file')
 assert.equal(materialize(f),true);assert.equal(fs.lstatSync(f.dll).isSymbolicLink(),false)
 assert.deepEqual(fs.readFileSync(f.dll),fs.readFileSync(f.source))
 fs.writeFileSync(f.source,'changed source');assert.equal(fs.readFileSync(f.dll,'utf8'),'synthetic DLL')
})
test('rejects a symlink without the exact locked ORT evidence and preserves it',t=>{
 const f=fixture(t);fs.symlinkSync(f.source,f.dll,'file')
 for(const messages of [[],[{...f.messages[0],package_id:'wrong'}],[{...f.messages[0],linked_paths:[]}], [...f.messages,...f.messages]]){
  assert.throws(()=>materialize({...f,messages}));assert(fs.lstatSync(f.dll).isSymbolicLink())
 }
})
test('rejects unrelated target, empty target and missing or empty companion',t=>{
 const f=fixture(t);assert.throws(()=>materialize(f))
 fs.writeFileSync(f.dll,'');assert.throws(()=>materialize(f));fs.unlinkSync(f.dll)
 fs.symlinkSync(f.exe,f.dll,'file');assert.throws(()=>materialize(f));fs.unlinkSync(f.dll)
 fs.writeFileSync(f.source,'');fs.symlinkSync(f.source,f.dll,'file');assert.throws(()=>materialize(f))
})
test('unchanged release provenance rejects the link, then CLI materializes same bytes and provenance accepts',t=>{
 const f=fixture(t),{verifyRelease}=require('./release-provenance.cjs'),{spawnSync}=require('node:child_process')
 const dir=path.dirname(path.dirname(f.exe)),manifest=path.join(dir,'Cargo.toml')
 fs.writeFileSync(manifest,'[package]')
 const id='path+file://'+dir+'#healthdesk@0.1.0',metadata={target_directory:dir,packages:[{name:'healthdesk',id,manifest_path:manifest}]}
 const artifact={reason:'compiler-artifact',package_id:id,manifest_path:manifest,target:{name:'healthdesk',kind:['bin']},
 profile:{opt_level:'3',debug_assertions:false,test:false,overflow_checks:false},features:[],filenames:[f.exe],executable:f.exe,fresh:false}
 const messages=[...f.messages,artifact,{reason:'build-finished',success:true}]
 const verify=()=>verifyRelease({metadata,messages,manifest,exe:f.exe,sha:'a'.repeat(40),tree:'b'.repeat(40)})
 fs.symlinkSync(f.source,f.dll,'file')
 assert.throws(verify,/missing or empty regular artifact: release\/DirectML.dll/)
 const messagesPath=path.join(dir,'cargo.jsonl')
 fs.writeFileSync(messagesPath,'\uFEFF'+messages.map(x=>JSON.stringify(x)).join('\r\n')+'\r\n')
 const r=spawnSync(process.execPath,[path.join(__dirname,'materialize-release-companion.cjs'),f.exe,messagesPath],{encoding:'utf8'})
 assert.equal(r.status,0,r.stderr)
 const evidence=verify();assert.equal(evidence.artifacts.length,2);assert.equal(evidence.artifacts[1].bytes,13)
 fs.appendFileSync(messagesPath,'invalid-json');assert.notEqual(spawnSync(process.execPath,[path.join(__dirname,'materialize-release-companion.cjs'),f.exe,messagesPath]).status,0)
 assert.equal(evidence.artifacts[1].sha256,require('node:crypto').createHash('sha256').update(fs.readFileSync(f.source)).digest('hex'))
})
