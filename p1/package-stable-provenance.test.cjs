// Q8 P1–P5/P7 synthetic tests. No compiler, authentic signature, Windows installer, or health data is fabricated as release evidence.
const test = require('node:test')
const assert = require('node:assert/strict')
const fs = require('node:fs')
const path = require('node:path')
const os = require('node:os')
const crypto = require('node:crypto')
const load = () => require('./stable-build-provenance.cjs')
const target = 'x86_64-pc-windows-msvc'
const rootId = 'path+file:///fixture/core#healthdesk@0.1.0'
const sha = bytes => crypto.createHash('sha256').update(bytes).digest('hex')
const blob = bytes => crypto.createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex')
const fixture = t => {
 const root = fs.mkdtempSync(path.join(fs.realpathSync.native(os.tmpdir()),'hd-q8-fixture-'))
 t.after(()=>fs.rmSync(root,{recursive:true,force:true}))
 const core=path.join(root,'core'), targetDir=path.join(root,'fresh-target')
 fs.mkdirSync(core)
 const manifest=path.join(core,'Cargo.toml'), source=path.join(core,'src','main.rs')
 const exe=path.join(targetDir,target,'debug','healthdesk.exe')
 const bin={name:'healthdesk',kind:['bin'],crate_types:['bin'],src_path:source}
 const metadata={workspace_root:core,target_directory:targetDir,workspace_members:[rootId],
  packages:[{name:'healthdesk',id:rootId,version:'0.1.0',manifest_path:manifest,targets:[bin],features:{'safety-card-candidate':[]}}],
  resolve:{root:rootId,nodes:[{id:rootId,features:[]}]}}
 const artifact={reason:'compiler-artifact',package_id:rootId,manifest_path:manifest,target:bin,
  profile:{opt_level:'0',debuginfo:0,debug_assertions:true,overflow_checks:true,test:false},
  features:[],fresh:false,executable:exe,filenames:[exe,path.join(path.dirname(exe),'healthdesk.pdb')]}
 const finish={reason:'build-finished',success:true}
 const build=(...rows)=>rows.map(x=>JSON.stringify(x)).join('\r\n')+'\r\n'
 const expectation={core,targetDir}
 return {root,core,targetDir,manifest,source,exe,metadata,artifact,finish,build,expectation}
}
test('P1 CLI accepts only full commit/build coordinates, no executable, receipt, feature, or target overrides',()=>{
 const {parseInvocation}=load()
 const args=['/work/repo','a'.repeat(40),'/work/independent/new']
 assert.deepEqual(parseInvocation(args),{repo:args[0],commit:args[1],output:args[2]})
 for(const excess of ['--receipt','--exe','--features','--target-dir','--verify']) assert.throws(()=>parseInvocation([...args,excess]),/arguments/)
 assert.throws(()=>parseInvocation([args[0],'abc123',args[2]]),/full commit/)
})
test('P2 actual metadata has exactly current root id, manifest, target location and empty resolved features',t=>{
 const f=fixture(t),{parseMetadata}=load()
 const m=parseMetadata(JSON.stringify(f.metadata),f.expectation)
 assert.equal(m.id,rootId);assert.equal(m.exe,f.exe);assert.equal(m.version,'0.1.0')
})
test('P2 metadata without resolve/root/features, wrong package/manifest/target or duplicate root fails',t=>{
 const f=fixture(t),{parseMetadata}=load()
 for(const change of [
  m=>{delete m.resolve}, m=>{m.resolve.root=null}, m=>{m.resolve.nodes[0].features=['safety-card-candidate']},
  m=>{delete m.resolve.nodes[0].features}, m=>{m.resolve.nodes.push(m.resolve.nodes[0])},
  m=>{m.packages[0].name='unexpected'}, m=>{m.packages[0].manifest_path=path.join(f.root,'old','Cargo.toml')},
  m=>{m.target_directory=path.join(f.root,'old-target')}, m=>{m.workspace_root=f.root},
  m=>{m.packages.push(m.packages[0])}, m=>{m.packages[0].targets.push(m.packages[0].targets[0])}
 ]){
  const m=structuredClone(f.metadata);change(m)
  assert.throws(()=>parseMetadata(JSON.stringify(m),f.expectation),/metadata/)
 }
})
test('P1/P2 consumes actual root compiler-artifact and complete successful stream, allowing unrelated library/build messages',t=>{
 const f=fixture(t),{parseMetadata,parseArtifacts}=load(), m=parseMetadata(JSON.stringify(f.metadata),f.expectation)
 const a=parseArtifacts(f.build({reason:'compiler-message',message:{}},{reason:'compiler-artifact',package_id:'dependency',target:{kind:['lib']},executable:null,filenames:[path.join(f.targetDir,'dependency.rlib')]},f.artifact,f.finish),0,m)
 assert.equal(a.exe,f.exe);assert.deepEqual(a.features,[]);assert.equal(a.profile,'dev')
})
test('P1/P2 stale, candidate, wrong target/profile/id/exe/filenames, and nonzero build rejected',t=>{
 const f=fixture(t),{parseMetadata,parseArtifacts}=load(),m=parseMetadata(JSON.stringify(f.metadata),f.expectation)
 for(const change of [
  a=>{a.fresh=true},a=>{a.features=['app-updater']},a=>{a.package_id='unknown'},
  a=>{a.manifest_path=path.join(f.root,'old','Cargo.toml')},a=>{a.target.src_path=path.join(f.root,'old','main.rs')},
  a=>{a.executable=path.join(f.root,'shared','debug','healthdesk.exe')},
  a=>{a.executable=path.join(f.targetDir,'release','healthdesk.exe')},a=>{a.profile.debug_assertions=false},
  a=>{a.profile.opt_level='3'},a=>{a.profile.test=true},a=>{a.target.kind=['example']},
  a=>{a.filenames=[f.exe,path.join(f.root,'old','same.exe')]},a=>{a.executable=null}
 ]){
  const a=structuredClone(f.artifact);change(a)
  assert.throws(()=>parseArtifacts(f.build(a,f.finish),0,m),/artifact/)
 }
 assert.throws(()=>parseArtifacts(f.build(f.artifact,f.finish),17,m),/build exit/)
})
test('P2 duplicate artifact, malformed JSON, missing or failed/ambiguous build-finished rejected',t=>{
 const f=fixture(t),{parseMetadata,parseArtifacts}=load(),m=parseMetadata(JSON.stringify(f.metadata),f.expectation)
 for(const text of [f.build(f.artifact,f.artifact,f.finish), f.build(f.artifact), f.build(f.artifact,{...f.finish,success:false}), f.build(f.artifact,f.finish,f.finish), f.build(f.artifact,f.finish,{reason:'compiler-message'}), 'fake\n'+f.build(f.artifact,f.finish)]) assert.throws(()=>parseArtifacts(text,0,m),/artifact|build-finished|JSON/)
})
test('P3 Windows path boundaries: dotdot, device/ADS, UNC, other drive and same-prefix siblings reject',()=>{
 const {assertWithin,assertAbsolute}=load(),w=path.win32
 assert.equal(assertWithin('D:\\box','D:\\box\\one\\file',w),'one\\file')
 for(const p of ['D:\\box\\..\\outside','D:\\box2\\file','C:\\box\\file','D:\\box\\file:stream','D:\\box\\CON.txt','D:\\box\\suffix.','\\\\server\\share\\file']) assert.throws(()=>assertWithin('D:\\box',p,w),/path|boundary/)
 assert.throws(()=>assertAbsolute('relative/path',w),/path/)
})
test('P3 tree rejects symlink/submodule, duplicate/case collision, traversal, and Windows unsafe file component',()=>{
 const {parseTree}=load(),id='a'.repeat(40), row=(mode,type,p)=>mode+' '+type+' '+id+'\t'+p+'\0'
 const good=parseTree(row('100644','blob','p1/core/Cargo.lock')+row('100755','blob','p1/准备.cjs'))
 assert.deepEqual(good.map(x=>x.path),['p1/准备.cjs','p1/core/Cargo.lock'].sort())
 for(const value of [row('120000','blob','link'),row('160000','commit','submodule'),row('100644','blob','../escape'),row('100644','blob','C:/file'),row('100644','blob','p1/CON.txt'),row('100644','blob','a')+row('100644','blob','A'),row('100644','blob','A/x')+row('100644','blob','a/y'),row('100644','blob','a')+row('100644','blob','a/x'),row('100644','blob','a')+row('100644','blob','a')]) assert.throws(()=>parseTree(value),/tree|path|collision/)
})
test('P3 existing shared target or output cannot be admitted; private staging uses nonexisting real sibling paths',t=>{
 const f=fixture(t),{createRun}=load(),out=path.join(f.root,'published')
 const run=createRun(f.core,out)
 assert.equal(fs.existsSync(out),false);assert.equal(path.dirname(run.root),f.root)
 assert.equal(fs.existsSync(run.targetDir),false)
 fs.mkdirSync(out);assert.throws(()=>createRun(f.core,out),/exists/)
 assert.throws(()=>createRun(f.core,path.join(f.core,'already-in-source')),/source/)
 fs.symlinkSync(f.root,path.join(f.core,'symlink'),process.platform==='win32'?'junction':'dir')
 assert.throws(()=>createRun(f.core,path.join(f.core,'symlink','escape')),/symlink|path|source/)
})
test('P4 exact Git source blob tree and post-build hashes; missing, extra or changed tracked source rejects',t=>{
 const f=fixture(t),{parseTree,verifyTree}=load(),source=path.join(f.root,'source')
 fs.mkdirSync(source);const data=Buffer.from('original source')
 fs.writeFileSync(path.join(source,'Cargo.lock'),data)
 const tree=parseTree('100644 blob '+blob(data)+'\tCargo.lock\0')
 const original=verifyTree(source,tree,{exact:true})
 assert.equal(original[0].sha256,sha(data))
 fs.writeFileSync(path.join(source,'ignored'), 'unexpected')
 assert.throws(()=>verifyTree(source,tree,{exact:true}),/tree/)
 assert.deepEqual(verifyTree(source,tree,{exact:false}),original)
 fs.writeFileSync(path.join(source,'Cargo.lock'),'changed')
 assert.throws(()=>verifyTree(source,tree,{exact:false}),/tree|digest/)
 fs.unlinkSync(path.join(source,'Cargo.lock'))
 assert.throws(()=>verifyTree(source,tree,{exact:false}),/missing|path/)
})
test('P4 dist inventory exact relative paths and digests reject changed/additional/removed assets, links',t=>{
 const f=fixture(t),{inventory,verifyInventory}=load(),d=path.join(f.root,'dist')
 fs.mkdirSync(d);fs.mkdirSync(path.join(d,'assets'));fs.writeFileSync(path.join(d,'index.html'),'front');fs.writeFileSync(path.join(d,'assets','main.js'),'bundle')
 const before=inventory(d);assert.deepEqual(before.map(x=>x.path),['assets/main.js','index.html'])
 assert.equal(verifyInventory(d,before),true)
 const p=path.join(d,'assets','main.js');fs.writeFileSync(p,'different')
 assert.throws(()=>verifyInventory(d,before),/inventory/)
 fs.writeFileSync(p,'bundle');fs.writeFileSync(path.join(d,'extra'),'extra')
 assert.throws(()=>verifyInventory(d,before),/inventory/)
 fs.unlinkSync(path.join(d,'extra'));fs.unlinkSync(p);assert.throws(()=>verifyInventory(d,before),/inventory/)
 if(process.platform==='win32')fs.symlinkSync(d,p,'junction')
 else fs.symlinkSync(path.join(d,'index.html'),p)
 assert.throws(()=>inventory(d),/symlink|regular/)
})
test('P4 four pinned OCR assets only, strict expected set, no duplicate name/hash and preserved originals',t=>{
 const f=fixture(t),{parseModelPins,stageModels}=load(),m=path.join(f.root,'models'),dest=path.join(f.root,'staged-models')
 fs.mkdirSync(m)
 const names=['ch_PP-OCRv5_det_mobile.onnx','ch_PP-OCRv5_rec_mobile.onnx','ch_ppocr_mobile_v2.0_cls_mobile.onnx','ppocrv5_dict.txt']
 const decl=names.map((name,i)=>{const data='synthetic-'+i;fs.writeFileSync(path.join(m,name),data);return "@{ name = '"+name+"'; sha256 = '"+sha(data)+"'; url = 'unused' }"}).join('\n')
 const pins=parseModelPins(decl);assert.equal(pins.length,4)
 fs.writeFileSync(path.join(m,'untrusted-extra'),'extra')
 const sealed=stageModels(m,dest,pins);assert.equal(sealed.length,4);assert.equal(fs.existsSync(path.join(dest,'untrusted-extra')),false)
 assert.throws(()=>parseModelPins(decl+'\n'+decl.split('\n')[0]),/model/)
 assert.throws(()=>parseModelPins(decl.replace(names[0],'other.onnx')),/model/)
 fs.writeFileSync(path.join(m,names[0]),'changed')
 assert.throws(()=>stageModels(m,path.join(f.root,'negative'),pins),/digest/)
})
test('P4 sealed artifact verifies source and final destination; replaced bytes never get accepted',t=>{
 const f=fixture(t),{digestFile,copyVerified,verifyFile}=load(),old=path.join(f.root,'healthdesk.exe'),dest=path.join(f.root,'sealed.exe')
 fs.writeFileSync(old,'original');const record=digestFile(old)
 copyVerified(old,dest,record);assert.equal(verifyFile(dest,record),true)
 fs.writeFileSync(old,'replaced');assert.throws(()=>copyVerified(old,path.join(f.root,'other.exe'),record),/digest/)
 fs.writeFileSync(dest,'changed');assert.throws(()=>verifyFile(dest,record),/digest/)
 assert.throws(()=>copyVerified(dest,dest,record),/exists|digest/)
})
test('P4 actual PE header must be AMD64, malformed x86 fails (synthetic header only)',t=>{
 const f=fixture(t),{requireX64PE}=load(),p=path.join(f.root,'fixture.exe')
 const b=Buffer.alloc(128);b.write('MZ');b.writeUInt32LE(64,60);b.write('PE\0\0',64);b.writeUInt16LE(0x8664,68);fs.writeFileSync(p,b)
 assert.equal(requireX64PE(p),true);b.writeUInt16LE(0x14c,68);fs.writeFileSync(p,b);assert.throws(()=>requireX64PE(p),/PE/)
 fs.writeFileSync(p,'bad');assert.throws(()=>requireX64PE(p),/PE/)
})
test('P5 publishing verifies all bytes, rejects existing output and propagates publication failure without overwrite',t=>{
 const f=fixture(t),{inventory,publishNewDirectory}=load(),d=path.join(f.root,'stage'),out=path.join(f.root,'out');fs.mkdirSync(d)
 const p=path.join(d,'candidate.exe');fs.writeFileSync(p,'candidate');pendingPublication(d);const before=inventory(d)
 fs.mkdirSync(out);fs.writeFileSync(path.join(out,'old.exe'),'old')
 assert.throws(()=>publishNewDirectory(d,out,before,()=>assert.fail('must not move')),/exists/)
 assert.equal(fs.readFileSync(path.join(out,'old.exe'),'utf8'),'old')
 fs.writeFileSync(p,'tampered');assert.throws(()=>publishNewDirectory(d,path.join(f.root,'new'),before,()=>assert.fail('must not move')),/inventory/)
 fs.writeFileSync(p,'candidate');assert.throws(()=>publishNewDirectory(d,path.join(f.root,'new'),before,()=>{throw Error('simulated terminal failure')}),/terminal failure/)
 assert.equal(fs.existsSync(d),true);assert.equal(fs.existsSync(path.join(f.root,'new')),false)
 const fresh=path.join(f.root,'published');publishNewDirectory(d,fresh,before,fs.renameSync)
 assert.equal(fs.existsSync(d),false);assert.equal(fs.readFileSync(path.join(fresh,'candidate.exe'),'utf8'),'candidate')
})
test('P7 no ambient feature/compiler/candidate signing/runtime overrides are admitted',()=>{
 const {assertEnvironment}=load()
 assert.equal(assertEnvironment({PATH:'approved',CARGO_HOME:'cache',CARGO_TARGET_DIR:'old-shared-target',npm_config_cache:'cache',ORT_CACHE_DIR:'cache'}),true)
 for(const env of [{RUSTFLAGS:'--cfg=fake'},{CARGO_ENCODED_RUSTFLAGS:'x'},{RUSTC_WRAPPER:'other'},{CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER:'fake'},{NODE_OPTIONS:'--require other'},{NPM_CONFIG_OMIT:'dev'},{ORT_LIB_LOCATION:'fake'},{HEALTHDESK_APP_UPDATE_ENDPOINT:'https://fake.invalid'},{TAURI_SIGNING_PRIVATE_KEY:'fake'}]) assert.throws(()=>assertEnvironment(env),/override/)
})
test('P7 production entry has no external executable/manifest admission path and preserves legacy/updater contracts',()=>{
 const ps=fs.readFileSync(path.join(__dirname,'package-stable-candidate.ps1'),'utf8')
 const run=fs.readFileSync(path.join(__dirname,'package-stable-candidate.cjs'),'utf8')
 assert.match(ps,/\[string\]\$Commit/);assert.match(ps,/\[string\]\$OutputDirectory/)
 assert.doesNotMatch(ps,/\[switch\]\$Verify|\[string\]\$Executable|\[string\]\$Receipt/)
 assert.match(run,/--no-default-features/);assert.match(run,/--message-format=json-render-diagnostics/)
 assert.match(run,/check-ocr-release\.cjs/);assert.match(run,/package\.ps1/);assert.match(run,/PASS: 13 WebView2 version cases/)
 assert.match(run,/HealthDesk-default-feature-verification-candidate-x64\.exe/)
 assert.doesNotMatch(run,/\/VERIFYWEBVIEW2|\-Verify['"]|TAURI_SIGNING_PRIVATE_KEY_PASSWORD\s*=/)
 const old=fs.readFileSync(path.join(__dirname,'package.ps1'),'utf8'),upd=fs.readFileSync(path.join(__dirname,'package-updater-candidate.ps1'),'utf8')
 assert.match(old,/param\(\[switch\]\$Verify, \[string\]\$OutputDirectory\)/)
 assert.match(upd,/cargo tauri build --ci --target \$target --features app-updater/)
})
test('P3 ordinary Windows developer-directory trailing separator is normalized; raw traversal still fails',()=>{
 const {assertAbsolute}=load()
 assert.equal(assertAbsolute('D:\\Visual Studio\\Community\\',path.win32),'D:\\Visual Studio\\Community')
 assert.throws(()=>assertAbsolute('D:\\Visual Studio\\..\\Community\\',path.win32),/path/)
})
test('P4 running builder may differ from committed text only by normal Git Windows CRLF checkout',t=>{
 const f=fixture(t),{verifyEntryScript}=load(),src=path.join(f.root,'builder.ps1')
 const bytes=Buffer.from('approved\nscript\n'),entry={path:'builder.ps1',blob:blob(bytes)}
 fs.writeFileSync(src,'approved\r\nscript\r\n');assert.equal(verifyEntryScript(f.root,entry),true)
 fs.writeFileSync(src,'modified\r\nscript\r\n');assert.throws(()=>verifyEntryScript(f.root,entry),/builder|digest/)
})
test('P4 allow x86 NSIS/runtime-container stub without accepting x86 as actual x64 app or DLL',t=>{
 const f=fixture(t),{requireWindowsPE,requireX64PE}=load(),p=path.join(f.root,'container.exe')
 const b=Buffer.alloc(96);b.write('MZ');b.writeUInt32LE(64,60);b.write('PE\0\0',64);b.writeUInt16LE(0x14c,68);fs.writeFileSync(p,b)
 assert.equal(requireWindowsPE(p),'x86');assert.throws(()=>requireX64PE(p),/PE/)
 b.writeUInt16LE(0x8664,68);fs.writeFileSync(p,b);assert.equal(requireWindowsPE(p),'x64')
 b.writeUInt16LE(0xaa64,68);fs.writeFileSync(p,b);assert.throws(()=>requireWindowsPE(p),/PE/)
})
test('P7 Git source redirect, Cargo registry/paths and native compiler overrides fail rather than silently select another tree',()=>{
 const {assertEnvironment}=load()
 for(const env of [{GIT_DIR:'elsewhere'},{GIT_CONFIG_COUNT:'1'},{GIT_OBJECT_DIRECTORY:'alternate'},{GIT_WORK_TREE:'alternate'},{CARGO_SOURCE_CRATES_IO_REPLACE_WITH:'other'},{CARGO_REGISTRIES_CRATES_IO_INDEX:'other'},{CARGO_NET_OFFLINE:'true'},{CC_x86_64_pc_windows_msvc:'other'},{OPENSSL_STATIC:'0'}])assert.throws(()=>assertEnvironment(env),/override/)
})
test('P1 Git origin identifies HealthDesk only, never credentials, sibling repositories or arbitrary transports',()=>{
 const {assertOrigin}=load()
 for(const origin of ['https://github.com/ybochuan/HealthDesk.git','https://github.com/ybochuan/HealthDesk','git@github.com:ybochuan/HealthDesk.git'])assert.equal(assertOrigin(origin),true)
 for(const origin of ['https://secret@github.com/ybochuan/HealthDesk.git','https://github.com/ybochuan/HealthDesk-other.git','file:///user/data','https://github.com.evil.test/ybochuan/HealthDesk.git','https://github.com/ybochuan/HealthDesk.git?token=secret'])assert.throws(()=>assertOrigin(origin),/origin/)
})
test('P2 unexpected Cargo JSON event is not silently swallowed',t=>{
 const f=fixture(t),{parseMetadata,parseArtifacts}=load(),m=parseMetadata(JSON.stringify(f.metadata),f.expectation)
 assert.throws(()=>parseArtifacts(f.build({reason:'unknown'},f.artifact,f.finish),0,m),/artifact/)
})
test('P3 symlink/junction in the caller output ancestor is rejected despite a different lexical parent',t=>{
 const f=fixture(t),{createRun}=load(),link=path.join(f.root,'alias')
 fs.symlinkSync(f.core,link,process.platform==='win32'?'junction':'dir')
 assert.throws(()=>createRun(f.core,path.join(link,'new')),/symlink|path/)
 assert.equal(fs.existsSync(path.join(f.core,'new')),false)
})

test('review: known native compiler/linker and Cargo environment injection rejects case aliases',()=>{
 const {assertEnvironment}=load()
 for (const key of ['CL','cl','_CL_','_cl_','LINK','link','_LINK_','_link_','RUSTC_BOOTSTRAP','CARGO_INCREMENTAL','CARGO_UNSTABLE_BUILD_STD','CARGO_CFG_FEATURE']) assert.throws(()=>assertEnvironment({[key]:'present'}),/override/)
})
test('review: foreign artifact filenames cannot claim root even with null executable',t=>{
 const f=fixture(t),{parseMetadata,parseArtifacts}=load(),m=parseMetadata(JSON.stringify(f.metadata),f.expectation)
 const foreign={reason:'compiler-artifact',package_id:'dependency',target:{kind:['lib']},executable:null,filenames:[f.exe]}
 assert.throws(()=>parseArtifacts(f.build(foreign,f.artifact,f.finish),0,m),/artifact/)
})
test('review: Windows artifact path comparison rejects foreign alias even from another host',()=>{
 const {parseArtifacts}=load(),exe='D:\\target\\healthdesk.exe',manifest='D:\\core\\Cargo.toml',source='D:\\core\\src\\main.rs'
 const m={id:rootId,exe,source,manifest}
 const a={reason:'compiler-artifact',package_id:rootId,manifest_path:manifest,target:{name:'healthdesk',kind:['bin'],crate_types:['bin'],src_path:source},profile:{opt_level:'0',debuginfo:0,debug_assertions:true,overflow_checks:true,test:false},features:[],fresh:false,executable:exe,filenames:[exe]}
 const finish={reason:'build-finished',success:true},build=(...rows)=>rows.map(x=>JSON.stringify(x)).join('\n')
 assert.equal(parseArtifacts(build(a,finish),0,m,path.win32).exe,exe)
 for(const claim of ['d:/TARGET/HEALTHDESK.EXE','D:\\target\\..\\target\\healthdesk.exe','D:\\target\\healthdesk.exe:other']){
  const foreign={reason:'compiler-artifact',package_id:'dep',target:{kind:['lib']},executable:null,filenames:[claim]}
  assert.throws(()=>parseArtifacts(build(foreign,a,finish),0,m,path.win32),/artifact|path/i)
 }
})
function pendingPublication(dir) {
 fs.writeFileSync(path.join(dir,'build-provenance.json'),JSON.stringify({schemaVersion:1,classification:'default-feature verification candidate',releaseReady:false,publication:{id:'a'.repeat(32),state:'awaiting-post-move-verification',requiredReceipt:'publication-verified.json'}}))
}
test('review: successful publication requires a post-move verification receipt',t=>{
 const f=fixture(t),{inventory,publishNewDirectory}=load(),d=path.join(f.root,'stage'),out=path.join(f.root,'out')
 fs.mkdirSync(d);fs.writeFileSync(path.join(d,'candidate.exe'),'candidate');pendingPublication(d)
 const expected=inventory(d),receipt=publishNewDirectory(d,out,expected,fs.renameSync)
 assert.equal(receipt.state,'verified');assert.equal(receipt.manifestSha256,expected.find(e=>e.path==='build-provenance.json').sha256)
 assert.deepEqual(JSON.parse(fs.readFileSync(path.join(out,'publication-verified.json'),'utf8')),receipt)
})
test('review: changed bytes after own move quarantine only owned directory, no success receipt',t=>{
 const f=fixture(t),{inventory,publishNewDirectory}=load(),d=path.join(f.root,'stage'),out=path.join(f.root,'out'),q=path.join(f.root,'unusable')
 fs.mkdirSync(d);fs.writeFileSync(path.join(d,'candidate.exe'),'candidate');pendingPublication(d);const expected=inventory(d)
 assert.throws(()=>publishNewDirectory(d,out,expected,(from,to)=>{fs.renameSync(from,to);if(to===out)fs.writeFileSync(path.join(to,'candidate.exe'),'changed')},{quarantineDir:q}),e=>e.state==='uncertain-unusable'&&e.quarantined)
 assert.equal(fs.existsSync(out),false);assert.equal(fs.existsSync(q),true);assert.equal(fs.existsSync(path.join(q,'publication-verified.json')),false)
})
test('review: foreign target race is never removed or overwritten',t=>{
 const f=fixture(t),{inventory,publishNewDirectory}=load(),d=path.join(f.root,'stage'),out=path.join(f.root,'out'),q=path.join(f.root,'unusable')
 fs.mkdirSync(d);fs.writeFileSync(path.join(d,'candidate.exe'),'candidate');pendingPublication(d);const expected=inventory(d)
 assert.throws(()=>publishNewDirectory(d,out,expected,(from,to)=>{fs.mkdirSync(to);fs.writeFileSync(path.join(to,'unknown.txt'),'foreign');throw Error('raced')},{quarantineDir:q}),e=>e.state==='uncertain-unusable'&&!e.quarantined)
 assert.equal(fs.existsSync(d),true);assert.equal(fs.readFileSync(path.join(out,'unknown.txt'),'utf8'),'foreign');assert.equal(fs.existsSync(q),false)
})
test('review: uncertain success acknowledgment cannot promote an eagerly written manifest',t=>{
 const f=fixture(t),{inventory,publishNewDirectory}=load(),d=path.join(f.root,'stage'),out=path.join(f.root,'out'),q=path.join(f.root,'unusable')
 fs.mkdirSync(d);fs.writeFileSync(path.join(d,'candidate.exe'),'candidate');pendingPublication(d);const expected=inventory(d)
 assert.throws(()=>publishNewDirectory(d,out,expected,(from,to)=>{fs.renameSync(from,to);if(to===out)throw Error('terminal failed after move')},{quarantineDir:q}),e=>e.state==='uncertain-unusable'&&e.quarantined)
 assert.equal(fs.existsSync(out),false);assert.equal(fs.existsSync(path.join(q,'publication-verified.json')),false)
})
test('review: unknown Microsoft-signed media and ORT cache are explicitly not verified',()=>{
 const {requireReviewedMedia}=load()
 const lock={schemaVersion:1,webView2:{status:'not-verified',review:null},ort:{status:'not-verified',review:null}}
 assert.throws(()=>requireReviewedMedia(lock),/not-verified.*WebView2.*ORT/)
})
test('review: stage whitelist rejects new Cargo configuration and capability even when tracked hashes match',t=>{
 const f=fixture(t),{verifySourceStage}=load(),root=f.root
 const file=path.join(root,'core','Cargo.toml');fs.writeFileSync(file,'tracked');const tree=[{path:'core/Cargo.toml',blob:blob(Buffer.from('tracked'))}]
 assert.equal(verifySourceStage(root,tree,'archive').length,1)
 for(const name of ['.cargo/config.toml','.env','core/capabilities/hidden.json','p1/web/dist/not-yet.js']){
  const target=path.join(root,...name.split('/'));fs.mkdirSync(path.dirname(target),{recursive:true});fs.writeFileSync(target,'new')
  assert.throws(()=>verifySourceStage(root,tree,'archive'),/unexpected/i);fs.unlinkSync(target)
  for(let dir=path.dirname(target);dir!==root&&dir!==f.core;dir=path.dirname(dir)){if(fs.readdirSync(dir).length===0)fs.rmdirSync(dir);else break}
 }
})


test('review: native tool and search paths must remain in audited VS and SDK roots',()=>{
 const {auditMsvcPaths}=load(),w=path.win32
 const good={vs:'C:\\VS',vc:'C:\\VS\\VC\\Tools\\MSVC\\14',sdk:'C:\\SDK',tools:{cl:'C:\\VS\\VC\\Tools\\MSVC\\14\\bin\\cl.exe',link:'C:\\VS\\VC\\Tools\\MSVC\\14\\bin\\link.exe',rc:'C:\\SDK\\bin\\rc.exe'},include:'C:\\VS\\VC\\Tools\\MSVC\\14\\include;C:\\SDK\\Include',lib:'C:\\SDK\\Lib'}
 assert.equal(auditMsvcPaths(good,w).length,3)
 for(const modify of [g=>{g.tools.link='D:\\malicious\\link.exe'},g=>{g.lib='C:\\SDK-sibling\\Lib'},g=>{g.include='relative'},g=>{g.include+=';'},g=>{g.vc='C:\\VS2\\VC'},g=>{g.libpath='C:\\SDK\\..\\SDK\\lib'}]){const item=structuredClone(good);modify(item);assert.throws(()=>auditMsvcPaths(item,w),/path|root|tool/i)}
})
test('review: exact synthetic reviewed media identity passes, mismatched digest, architecture, publisher and extracted member fail',()=>{
 const {requireReviewedMedia,verifyReviewedWebView2,verifyReviewedOrt}=load()
 const lock=JSON.parse(fs.readFileSync(path.join(__dirname,'stable-offline-media-lock.json'),'utf8'))
 const actual=requireReviewedMedia(lock)
 assert.equal(actual.webView2.runtimeVersion,'159.0.4402.55')
 assert.equal(actual.ort.archive.sha256,lock.ort.knownSource.archiveSha256)
 for(const row of Object.values(actual))assert.ok(fs.statSync(path.join(__dirname,'..',row.evidencePath)).isFile())
 // Fixtures only: not actual Microsoft or ONNX binaries and never committed as reviewed media.
 const media={sha256:'1'.repeat(64),size:25},staticLibrary={sha256:'2'.repeat(64),size:50},directML={sha256:'3'.repeat(64),size:75}
 const web={channel:'evergreen',delivery:'standalone-offline',architecture:'x64',runtimeVersion:'1.2.3.4',sourcePage:'https://developer.microsoft.com/en-us/microsoft-edge/webview2/',sourceSelection:'Evergreen Standalone Installer x64',downloadUrl:'https://go.microsoft.com/fwlink/?LinkId=fixture',reviewedOn:'2026-12-26',evidencePath:'docs/quality/fixture.md',media,signerThumbprint:'F'.repeat(40),fileVersion:'fixture-file',productVersion:'fixture-product',productName:'fixture-name'}
 const k=lock.ort.knownSource,ort={crateVersion:k.crateVersion,crateSha256:k.crateSha256,distributionIndexSha256:k.distributionIndexSha256,archiveUrl:k.archiveUrl,archive:{sha256:k.archiveSha256,size:100},target:k.target,variant:k.variant,evidencePath:'docs/quality/fixture.md',reviewedOn:'2026-12-26',staticLibrary,directML}
 const reviewed={schemaVersion:1,webView2:{status:'reviewed',review:web},ort:{status:'reviewed',review:ort}}
 assert.deepEqual(requireReviewedMedia(reviewed),{webView2:web,ort})
 const signature={status:'Valid',subject:'CN=Microsoft Corporation',thumbprint:'F'.repeat(40)}
 assert.equal(verifyReviewedWebView2(web,media,signature,web),true)
 assert.equal(verifyReviewedOrt(ort,staticLibrary,directML),true)
 assert.throws(()=>verifyReviewedWebView2(web,{...media,sha256:'4'.repeat(64)},signature,web),/digest/)
 assert.throws(()=>verifyReviewedWebView2(web,media,{...signature,thumbprint:'A'.repeat(40)},web),/signature/)
 assert.throws(()=>verifyReviewedWebView2(web,media,signature,{...web,productVersion:'other'}),/version/)
 assert.throws(()=>verifyReviewedOrt(ort,staticLibrary,{...directML,size:76}),/digest/)
 for(const change of [r=>{r.webView2.review.architecture='x86'},r=>{r.webView2.review.delivery='bootstrapper'},r=>{r.webView2.review.downloadUrl='https://evil.test/webview.exe'},r=>{r.ort.review.archive.sha256='0'.repeat(64)},r=>{r.ort.review.staticLibrary=directML}]){
  const r=structuredClone(reviewed);change(r);assert.throws(()=>requireReviewedMedia(r),/reviewed/)
 }
})
test('review: strict stage permits only known OCR and generated namespaces at the correct stage',t=>{
 const f=fixture(t),{verifySourceStage,MODEL_NAMES}=load(),root=f.root
 const file=path.join(root,'core','Cargo.toml');fs.writeFileSync(file,'tracked');const tree=[{path:'core/Cargo.toml',blob:blob(Buffer.from('tracked'))}]
 const add=name=>{const destination=path.join(root,...name.split('/'));fs.mkdirSync(path.dirname(destination),{recursive:true});fs.writeFileSync(destination,'synthetic')}
 add('.p0/webview.exe');for(const name of MODEL_NAMES)add('p1/core/models/'+name)
 assert.equal(verifySourceStage(root,tree,'assets').length,1)
 add('p1/web/node_modules/package/index.js');assert.throws(()=>verifySourceStage(root,tree,'assets'),/Unexpected/);assert.equal(verifySourceStage(root,tree,'npm-ci').length,1)
 add('p1/web/dist/index.html');assert.throws(()=>verifySourceStage(root,tree,'npm-ci'),/Unexpected/);assert.equal(verifySourceStage(root,tree,'web-build').length,1)
 add('p1/core/gen/schemas/windows-schema.json');assert.equal(verifySourceStage(root,tree,'native-build').length,1)
 add('p1/core/gen/new.exe');assert.throws(()=>verifySourceStage(root,tree,'native-build'),/Unexpected/)
})
test('review: orchestrator applies committed media admission before createRun and freezes archive before extraction',()=>{
 const run=fs.readFileSync(path.join(__dirname,'package-stable-candidate.cjs'),'utf8')
 assert.ok(run.indexOf('p.requireReviewedMedia(')<run.indexOf('const run=p.createRun'))
 assert.ok(run.indexOf('const archiveDigest=p.digestFile(archive)')<run.indexOf('ExtractToDirectory'))
 assert.match(run,/p.verifyReviewedWebView2\(/);assert.match(run,/p.verifyReviewedOrt\(/);assert.match(run,/p.verifySourceStage\(/)
 assert.match(run,/requiredReceipt:'publication-verified.json'/);assert.match(run,/unusable-publication/)
})

test('real Git archive preserves tracked LF blobs with Windows autocrlf enabled',t=>{
 const f=fixture(t),{execFileSync}=require('node:child_process')
 const repo=path.join(f.root,'repo');fs.mkdirSync(repo)
 const git=args=>execFileSync('git',args,{cwd:repo,stdio:['ignore','pipe','pipe']})
 git(['init','-q']);git(['config','core.autocrlf','true'])
 fs.writeFileSync(path.join(repo,'sample.txt'),'line one\nline two\n')
 git(['-c','core.autocrlf=false','add','--','sample.txt'])
 git(['-c','user.name=Q8 Fixture','-c','user.email=q8@example.invalid','-c','commit.gpgsign=false','commit','-q','-m','synthetic'])
 const commit=git(['rev-parse','HEAD']).toString().trim(),expected=git(['cat-file','blob',commit+':sample.txt'])
 function content(zip){
  // This single-file fixture has an ordinary ZIP central directory.
  const central=zip.indexOf(Buffer.from([0x50,0x4b,0x01,0x02]));assert.ok(central>=0)
  const pos=zip.readUInt32LE(central+42),size=zip.readUInt32LE(central+20)
  const offset=pos+30+zip.readUInt16LE(pos+26)+zip.readUInt16LE(pos+28)
  const data=zip.subarray(offset,offset+size),method=zip.readUInt16LE(central+10)
  assert.ok([0,8].includes(method));return method===0?data:require('node:zlib').inflateRawSync(data)
 }
 const unpinned=content(git(['archive','--format=zip',commit]));assert.notDeepEqual(unpinned,expected)
 const out=path.join(f.root,'exact.zip');git(load().defaultArchiveArgs(commit,out))
 assert.deepEqual(content(fs.readFileSync(out)),expected)
})
