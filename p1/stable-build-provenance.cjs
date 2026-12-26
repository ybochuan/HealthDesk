// Pure/local validation helpers for the single-process default verification candidate builder.
// These helpers do not grant a packaging capability or accept externally supplied receipts.
'use strict'
const fs = require('node:fs')
const path = require('node:path')
const {createHash} = require('node:crypto')
const TARGET = 'x86_64-pc-windows-msvc'
const CLASSIFICATION = 'default-feature verification candidate'
const MODEL_NAMES = [
 'ch_PP-OCRv5_det_mobile.onnx','ch_PP-OCRv5_rec_mobile.onnx',
 'ch_ppocr_mobile_v2.0_cls_mobile.onnx','ppocrv5_dict.txt'
]
const CRT_NAMES = ['msvcp140.dll','msvcp140_1.dll','vcruntime140.dll','vcruntime140_1.dll']
const fail = message => { throw new Error(message) }
const requireThat = (condition,message) => { if(!condition) fail(message) }
const only = (xs,expected) => Array.isArray(xs) && xs.length === 1 && xs[0] === expected
const sha = bytes => createHash('sha256').update(bytes).digest('hex')
const ordered = (a,b) => a < b ? -1 : a > b ? 1 : 0

function parseInvocation(args) {
 requireThat(args.length===3 && args.every(x=>typeof x==='string'&&x.length>0), 'Expected exactly three arguments: repository, full commit, new output directory.')
 requireThat(/^[0-9a-f]{40}$/.test(args[1]),'Require a full commit SHA (lowercase, not branch/tag).')
 return {repo:args[0],commit:args[1],output:args[2]}
}
// Windows-safe component whitelist; also prevents alternate data streams, NT device names,
// case-insensitive aliasing, archive traversal, and extracting control characters.
function assertOrigin(origin) {
 requireThat(typeof origin==='string'&&/^(?:https:\/\/github\.com\/ybochuan\/HealthDesk(?:\.git)?|git@github\.com:ybochuan\/HealthDesk\.git)$/i.test(origin),'Unrecognized HealthDesk Git origin.')
 return true
}
function safePart(part) {
 requireThat(typeof part==='string'&&part.length>0&&part!=='.'&&part!=='..'&&
  !/[<>:"|?*\\/\x00-\x1f\x7f]/.test(part)&&!/[. ]$/.test(part)&&
  !/^(?:con|prn|aux|nul|com[1-9¹²³]|lpt[1-9¹²³])(?:\.|$)/i.test(part),'Unsafe path component.')
}
function safeRelative(name) {
 requireThat(typeof name==='string'&&name.length>0&&!name.startsWith('/'),'Unsafe relative path.')
 const segments=name.split('/')
 segments.forEach(safePart)
 requireThat(!segments.some(x=>x.toLowerCase()==='.git'),'Unsafe Git metadata path.')
 return segments
}
function assertAbsolute(file,p=path) {
 requireThat(typeof file==='string'&&file.length>0&&p.isAbsolute(file),'Expected absolute path.')
 const root=p.parse(file).root
 if(p===path.win32) requireThat(/^[A-Za-z]:[\\/]$/.test(root),'Only local drive paths are allowed.')
 const tail=file.slice(root.length).replace(p===path.win32?/[\\/]$/:/\/$/,'')
 if(tail) tail.split(p===path.win32?/[\\/]/:/\//).forEach(safePart)
 return p.resolve(file)
}
function samePath(a,b,p=path) {
 if(typeof a!=='string'||typeof b!=='string') return false
 try {const left=assertAbsolute(a,p),right=assertAbsolute(b,p);return p===path.win32?left.toLowerCase()===right.toLowerCase():left===right}catch{return false}
}
function assertWithin(root,file,p=path) {
 const base=assertAbsolute(root,p),candidate=assertAbsolute(file,p)
 const relative=p.relative(base,candidate)
 requireThat(relative && relative!=='..'&&!relative.startsWith('..'+p.sep)&&!p.isAbsolute(relative),'Path escapes independent boundary.')
 return relative
}
function within(root,file,p=path) {
 try {assertWithin(root,file,p);return true}catch{return false}
}
function lstatOrNull(file) {
 try{return fs.lstatSync(file)}catch(e){if(e.code==='ENOENT')return null;throw e}
}
function existingPath(file,kind) {
 const absolute=assertAbsolute(file),root=path.parse(absolute).root
 let current=root
 for(const segment of path.relative(root,absolute).split(path.sep).filter(Boolean)){
  current=path.join(current,segment)
  const st=lstatOrNull(current)
  requireThat(st,'Missing required path.')
  requireThat(!st.isSymbolicLink(),'Refusing symlink/junction path.')
 }
 const st=fs.lstatSync(absolute)
 if(kind==='file')requireThat(st.isFile(),'Expected regular file path.')
 if(kind==='dir')requireThat(st.isDirectory(),'Expected directory path.')
 requireThat(samePath(absolute,fs.realpathSync.native(absolute)),'Path aliases/reparse are not allowed.')
 return absolute
}
function absent(file) {requireThat(!lstatOrNull(file),'Output/target already exists.')}
function createRun(repo,output) {
 const source=existingPath(repo,'dir'),out=assertAbsolute(output)
 // A private fresh run lives beside the new output, not inside the user's live repository.
 requireThat(!samePath(source,out)&&!within(source,out),'Output must be outside the source checkout.')
 if(process.platform==='win32') requireThat(path.parse(source).root.toLowerCase()===path.parse(out).root.toLowerCase(),'Output drive differs from source drive.')
 const parent=existingPath(path.dirname(out),'dir')
 absent(out)
 const root=fs.mkdtempSync(path.join(parent,'.healthdesk-default-'))
 existingPath(root,'dir')
 const result={root,source:path.join(root,'source'),targetDir:path.join(root,'target'),packageOut:path.join(root,'package-out'),publishDir:path.join(root,'publish'),output:out}
 for(const name of ['source','targetDir','packageOut','publishDir'])absent(result[name])
 return result
}
function parseTree(raw) {
 requireThat(typeof raw==='string'&&raw.endsWith('\0'),'Malformed Git tree list.')
 const records=raw.slice(0,-1).split('\0')
 const files=[],aliases=new Map()
 requireThat(records.length>0,'Git tree is empty.')
 for(const record of records){
  const m=/^(100644|100755) blob ([0-9a-f]{40})\t(.+)$/u.exec(record)
  requireThat(m,'Unsupported or malformed Git tree entry (no links/submodules).')
  const components=safeRelative(m[3])
  for(let n=1;n<=components.length;n++){
   const spelling=components.slice(0,n).join('/'),key=spelling.toLowerCase(),isFile=n===components.length
   const known=aliases.get(key)
   requireThat(!known||(!known.isFile&&!isFile&&known.spelling===spelling),'Git tree case/path collision.')
   if(!known) aliases.set(key,{spelling,isFile})
  }
  files.push({path:m[3],blob:m[2],mode:m[1]})
 }
 return files.sort((a,b)=>ordered(a.path,b.path))
}
function readDigests(file,withBlob=false) {
 const absolute=existingPath(file,'file')
 const fd=fs.openSync(absolute,fs.constants.O_RDONLY)
 try {
  const first=fs.fstatSync(fd)
  requireThat(first.isFile(),'Expected regular file.')
  const digest=createHash('sha256'),git=withBlob?createHash('sha1'):null
  git?.update('blob '+first.size+'\0')
  const chunk=Buffer.alloc(1024*1024)
  let size=0,n
  while((n=fs.readSync(fd,chunk,0,chunk.length,null))>0){
   const data=chunk.subarray(0,n)
   digest.update(data);git?.update(data);size+=n
  }
  const last=fs.fstatSync(fd),atPath=fs.lstatSync(absolute)
  requireThat(last.size===size&&first.size===size&&last.mtimeMs===first.mtimeMs&&
   atPath.isFile()&&!atPath.isSymbolicLink()&&atPath.size===size&&atPath.mtimeMs===last.mtimeMs&&atPath.ino===last.ino&&atPath.dev===last.dev,'File digest changed during read.')
  const out={size,sha256:digest.digest('hex')}
  if(git)out.gitBlob=git.digest('hex')
  return out
 }finally{fs.closeSync(fd)}
}
function digestFile(file) {return readDigests(file)}
function verifyFile(file,expected) {
 const got=digestFile(file)
 requireThat(expected&&got.size===expected.size&&got.sha256===expected.sha256,'File digest differs from sealed input.')
 return true
}
function copyVerified(source,destination,expected=digestFile(source)) {
 const src=existingPath(source,'file'),dst=assertAbsolute(destination)
 existingPath(path.dirname(dst),'dir');absent(dst)
 verifyFile(src,expected)
 fs.copyFileSync(src,dst,fs.constants.COPYFILE_EXCL)
 verifyFile(dst,expected);verifyFile(src,expected)
 return expected
}
function inventory(root) {
 const base=existingPath(root,'dir'),files=[],aliases=new Set()
 function walk(dir,segments){
  for(const name of fs.readdirSync(dir)){
   safePart(name)
   const many=[...segments,name],rel=many.join('/')
   safeRelative(rel)
   const lower=rel.toLowerCase()
   requireThat(!aliases.has(lower),'File inventory path collision.')
   aliases.add(lower)
   const file=path.join(dir,name),st=fs.lstatSync(file)
   assertWithin(base,file)
   requireThat(!st.isSymbolicLink(),'Refusing symlink/junction inventory entry.')
   if(st.isDirectory()){existingPath(file,'dir');walk(file,many)}
   else {requireThat(st.isFile(),'Inventory contains a non-regular file.');files.push({path:rel,...digestFile(file)})}
  }
 }
 walk(base,[])
 return files.sort((a,b)=>ordered(a.path,b.path))
}
function verifyInventory(root,expected) {
 requireThat(JSON.stringify(inventory(root))===JSON.stringify(expected),'File inventory differs from sealed input.')
 return true
}
function verifyTree(root,tree,{exact=false}={}) {
 const base=existingPath(root,'dir')
 if(exact){
  const names=inventory(base).map(e=>e.path)
  requireThat(JSON.stringify(names)===JSON.stringify(tree.map(e=>e.path)),'Archive tree differs from Git tree.')
 }
 return tree.map(item=>{
  const file=path.join(base,...safeRelative(item.path))
  assertWithin(base,file)
  const got=readDigests(file,true)
  requireThat(got.gitBlob===item.blob,'Git tree blob digest differs from committed source.')
  return {path:item.path,blob:item.blob,sha256:got.sha256,size:got.size}
 })
}
// Windows Git may check out the exact committed text scripts with CRLF.
// Allow only that line-ending transformation, not Git clean filters or edited text.
function verifyEntryScript(root,item) {
 const base=existingPath(root,'dir'),file=path.join(base,...safeRelative(item.path))
 assertWithin(base,file)
 const bytes=fs.readFileSync(existingPath(file,'file'))
 const digest=b=>createHash('sha1').update('blob '+b.length+'\0').update(b).digest('hex')
 if(digest(bytes)===item.blob)return true
 const text=bytes.toString('utf8')
 const normalized=Buffer.from(text.replace(/\r\n/g,'\n'))
 requireThat(Buffer.from(text).equals(bytes)&&!text.includes('\0')&&digest(normalized)===item.blob,'Running provenance builder digest differs from selected commit.')
 return true
}
function expectObject(json,label) {
 let value
 try{value=JSON.parse(json)}catch{fail('Invalid '+label+' JSON.')}
 requireThat(value&&typeof value==='object'&&!Array.isArray(value),'Invalid '+label+' object.')
 return value
}
function parseMetadata(json,{core,targetDir}) {
 const m=expectObject(json,'metadata')
 const rootId=m.resolve?.root
 requireThat(typeof rootId==='string'&&rootId.length>0&&Array.isArray(m.packages)&&Array.isArray(m.resolve?.nodes)&&
  only(m.workspace_members,rootId)&&samePath(m.workspace_root,core)&&samePath(m.target_directory,targetDir),'Invalid metadata root/workspace/target.')
 const roots=m.packages.filter(x=>x?.id===rootId),nodes=m.resolve.nodes.filter(x=>x?.id===rootId)
 requireThat(roots.length===1&&nodes.length===1&&Array.isArray(nodes[0].features)&&nodes[0].features.length===0,'Invalid metadata root feature set.')
 const pkg=roots[0],manifest=path.join(core,'Cargo.toml'),source=path.join(core,'src','main.rs')
 requireThat(pkg.name==='healthdesk'&&typeof pkg.version==='string'&&pkg.version&&samePath(pkg.manifest_path,manifest)&&Array.isArray(pkg.targets),'Invalid metadata package manifest.')
 const bins=pkg.targets.filter(x=>Array.isArray(x?.kind)&&x.kind.includes('bin'))
 requireThat(bins.length===1&&bins[0].name==='healthdesk'&&only(bins[0].kind,'bin')&&only(bins[0].crate_types,'bin')&&samePath(bins[0].src_path,source),'Invalid metadata bin target.')
 const ort=m.packages.filter(x=>x?.name==='ort-sys')
 // The orchestrator also requires the reviewed actually resolved locked ORT version.
 return {id:rootId,version:pkg.version,manifest,source,exe:path.join(targetDir,TARGET,'debug','healthdesk.exe'),ortVersions:ort.map(x=>x.version)}
}
function parseArtifacts(jsonLines,exitCode,root,flavor=path) {
 requireThat(exitCode===0,'Native build exit was nonzero.')
 let winner,finished=false
 for(const line of jsonLines.split(/\r?\n/).filter(x=>x.length)){
  const msg=expectObject(line,'Cargo artifact')
  requireThat(!finished,'Unexpected artifact after build-finished.')
  if(msg.reason==='build-finished'){
   requireThat(msg.success===true,'Unsuccessful build-finished.')
   finished=true;continue
  }
  requireThat(['compiler-artifact','compiler-message','build-script-executed'].includes(msg.reason),'Unexpected Cargo artifact event.')
  if(msg.reason!=='compiler-artifact') continue
  requireThat(Array.isArray(msg.filenames)&&msg.filenames.length>0&&msg.filenames.every(x=>typeof x==='string')&&(msg.executable===null||typeof msg.executable==='string'),'Invalid compiler artifact paths.')
  for (const file of [...msg.filenames,...(msg.executable===null?[]:[msg.executable])]) assertAbsolute(file,flavor)
  const isRoot=msg.package_id===root.id
  const bin=Array.isArray(msg.target?.kind)&&msg.target.kind.includes('bin')
  // An unexpected package/target may not point at the sole approved output.
  if(!isRoot||!bin){
   requireThat(![msg.executable,...msg.filenames].some(file=>samePath(file,root.exe,flavor)),'Unexpected compiler artifact owns candidate executable.')
   continue
  }
  requireThat(!winner&&msg.target?.name==='healthdesk'&&only(msg.target.kind,'bin')&&only(msg.target.crate_types,'bin')&&
   samePath(msg.target.src_path,root.source,flavor)&&samePath(msg.manifest_path,root.manifest,flavor)&&samePath(msg.executable,root.exe,flavor)&&
   Array.isArray(msg.filenames)&&msg.filenames.filter(p=>typeof p==='string'&&p.toLowerCase().endsWith('.exe')).length===1&&
   msg.filenames.filter(p=>samePath(p,root.exe,flavor)).length===1&&
   Array.isArray(msg.features)&&msg.features.length===0&&msg.fresh===false&&msg.profile?.opt_level==='0'&&
   [0,null,'none'].includes(msg.profile?.debuginfo)&&msg.profile.debug_assertions===true&&msg.profile.overflow_checks===true&&msg.profile.test===false,
   'Unexpected, stale, ambiguous or candidate compiler artifact.')
  winner={exe:root.exe,features:[],profile:'dev'}
 }
 requireThat(finished&&winner,'Expected exactly one current executable artifact and successful build-finished.')
 return winner
}
function parseModelPins(ps) {
 const pins=[...ps.matchAll(/name\s*=\s*'([^']+)'\s*;\s*sha256\s*=\s*'([a-f0-9]{64})'/g)].map(m=>({path:m[1],sha256:m[2]})).sort((a,b)=>ordered(a.path,b.path))
 requireThat(pins.length===4&&new Set(pins.map(x=>x.sha256)).size===4&&
  JSON.stringify(pins.map(x=>x.path))===JSON.stringify([...MODEL_NAMES].sort()),'Unexpected pinned OCR model set.')
 return pins
}
function stageModels(source,dest,pins) {
 existingPath(source,'dir');existingPath(path.dirname(dest),'dir');absent(dest)
 const records=pins.map(p=>{
  safePart(p.path)
  const rec=digestFile(path.join(source,p.path))
  requireThat(rec.size>0&&rec.sha256===p.sha256,'OCR model digest does not match pinned source.')
  return {path:p.path,...rec}
 })
 fs.mkdirSync(dest)
 for(const rec of records)copyVerified(path.join(source,rec.path),path.join(dest,rec.path),rec)
 verifyInventory(dest,records);return records
}
function requireWindowsPE(file) {
 const fd=fs.openSync(existingPath(file,'file'),'r')
 try {
  const header=Buffer.alloc(64)
  requireThat(fs.readSync(fd,header,0,64,0)===64&&header.readUInt16LE(0)===0x5a4d,'Expected Windows PE header.')
  const offset=header.readUInt32LE(60),bytes=Buffer.alloc(6)
  requireThat(offset>=64&&offset<=fs.fstatSync(fd).size-6&&fs.readSync(fd,bytes,0,6,offset)===6&&bytes.readUInt32LE(0)===0x4550,'Invalid Windows PE header.')
  const machine=bytes.readUInt16LE(4)
  requireThat(machine===0x8664||machine===0x14c,'Unsupported Windows PE machine.')
  return machine===0x8664?'x64':'x86'
 }finally{fs.closeSync(fd)}
}
function requireX64PE(file) {
 requireThat(requireWindowsPE(file)==='x64','Expected actual Windows x64 PE app or DLL.')
 return true
}

function publishNewDirectory(staged,output,expected,move,{quarantineDir}={}) {
 const dir=existingPath(staged,'dir'),out=assertAbsolute(output)
 existingPath(path.dirname(out),'dir');absent(out)
 requireThat(typeof move==='function'&&!within(dir,out)&&!samePath(dir,out),'Malformed publication path.')
 if(process.platform==='win32')requireThat(path.parse(dir).root.toLowerCase()===path.parse(out).root.toLowerCase(),'Publication crosses volume boundary.')
 verifyInventory(dir,expected)
 const manifestName='build-provenance.json',receiptName='publication-verified.json'
 const manifestPath=path.join(dir,manifestName),manifestRecord=expected.find(e=>e.path===manifestName)
 requireThat(manifestRecord&&!expected.some(e=>e.path===receiptName),'Missing pending publication manifest.')
 const manifest=expectObject(fs.readFileSync(manifestPath,'utf8'),'pending publication')
 requireThat(manifest.classification===CLASSIFICATION&&manifest.releaseReady===false&&
  /^[a-f0-9]{32}$/.test(manifest.publication?.id)&&manifest.publication.state==='awaiting-post-move-verification'&&
  manifest.publication.requiredReceipt===receiptName,'Invalid pending publication manifest.')
 const before=fs.lstatSync(dir,{bigint:true})
 requireThat(before.ino!==0n,'Cannot prove publication directory identity.')
 const owns=target=>{
  try{
   existingPath(target,'dir')
   const current=fs.lstatSync(target,{bigint:true})
   return current.dev===before.dev&&current.ino===before.ino&&verifyFile(path.join(target,manifestName),manifestRecord)
  }catch{return false}
 }
 if(quarantineDir){
  quarantineDir=assertAbsolute(quarantineDir)
  requireThat(within(path.dirname(dir),quarantineDir)&&!samePath(quarantineDir,dir)&&!within(dir,quarantineDir)&&!samePath(quarantineDir,out),'Invalid quarantine path.')
  absent(quarantineDir)
 }
 absent(out)
 try{
  move(dir,out)
  requireThat(owns(out)&&!lstatOrNull(dir),'Publication did not move its own staging directory.')
  verifyInventory(out,expected)
  const receipt={schemaVersion:1,state:'verified',publicationId:manifest.publication.id,
   manifestSha256:manifestRecord.sha256,inventorySha256:sha(JSON.stringify(expected))}
  // The manifest is pending forever. The separate receipt is written last,
  // exclusively, after verification. A nonzero command exit is never success.
  const fd=fs.openSync(path.join(out,receiptName),'wx')
  try{fs.writeFileSync(fd,JSON.stringify(receipt,null,2)+'\n');fs.fsyncSync(fd)}finally{fs.closeSync(fd)}
  return receipt
 }catch(cause){
  let quarantined=false
  if(quarantineDir&&owns(out)&&!lstatOrNull(quarantineDir)){
   try{move(out,quarantineDir);quarantined=owns(quarantineDir)&&!lstatOrNull(out)}catch{/* unverified output must not be used */}
  }
  const error=new Error('Publication uncertain-unusable: '+cause.message+(quarantined?' (isolated own directory)':' (not approved; inspect manually).'),{cause})
  error.state='uncertain-unusable';error.quarantined=quarantined
  throw error
 }
}
function assertEnvironment(env) {
 for(const [name,value] of Object.entries(env)){
  if(!value)continue
  const key=name.toUpperCase()
  const blocked = /^(?:CL|_CL_|LINK|_LINK_|RUSTC_BOOTSTRAP|CARGO_INCREMENTAL|RUSTFLAGS|RUSTDOCFLAGS|CARGO_ENCODED_RUSTFLAGS|RUSTC|RUSTC_WRAPPER|RUSTC_WORKSPACE_WRAPPER|RUSTUP_TOOLCHAIN|CARGO_NET_OFFLINE|NODE_OPTIONS|NODE_PATH|CC|CXX|AR|CFLAGS|CXXFLAGS|LDFLAGS|OPENSSL_DIR|OPENSSL_LIB_DIR|OPENSSL_INCLUDE_DIR|OPENSSL_NO_VENDOR)$/.test(key)||
   (key.startsWith('CARGO_TARGET_')&&key!=='CARGO_TARGET_DIR')||
   (key.startsWith('CARGO_BUILD_')&&key!=='CARGO_BUILD_JOBS')||
   key.startsWith('CARGO_UNSTABLE_')||key.startsWith('CARGO_CFG_')||key.startsWith('CARGO_PROFILE_')||key.startsWith('CARGO_ALIAS_')||
   key.startsWith('CARGO_SOURCE_')||key.startsWith('CARGO_REGISTRIES_')||
   /^(?:GIT_DIR|GIT_WORK_TREE|GIT_COMMON_DIR|GIT_INDEX_FILE|GIT_CONFIG(?:_.*)?|GIT_OBJECT_DIRECTORY|GIT_ALTERNATE_OBJECT_DIRECTORIES|GIT_REPLACE_REF_BASE|GIT_NAMESPACE)$/.test(key)||
   /^(?:CC|CXX|AR|CFLAGS|CXXFLAGS|LDFLAGS)(?:_.+)$/.test(key)||key.startsWith('OPENSSL_')||
   (key.startsWith('NPM_CONFIG_')&&key!=='NPM_CONFIG_CACHE')||
   (key.startsWith('ORT_')&&key!=='ORT_CACHE_DIR')||
   key.startsWith('HEALTHDESK_APP_UPDATE_')||key.startsWith('TAURI_SIGNING_')||key==='TAURI_CONFIG'
  requireThat(!blocked,'Unsafe ambient build override: '+name)
 }
 return true
}

const ORT_CRATE_SHA='8d22b0417f1838db5a3ac0b3f98dfe39f6fb73624aa0a27c6bbb5040b9c7db2b'
const ORT_INDEX_SHA='c97e3c8c098d9c704eb7e98bc568254bedd487fad9a61a7acb088d63e5de9675'
const ORT_ARCHIVE_SHA='f99aaef23f12986abb05924c944d8433521263ad756b462df762a5a982c98405'
const ORT_ARCHIVE_URL='https://cdn.pyke.io/0/pyke:ort-rs/ms@1.31.0/x86_64-pc-windows-msvc+directml.tar.lzma2'
const WEB_SOURCE='https://developer.microsoft.com/en-us/microsoft-edge/webview2/'
const isDigest=x=>x&&/^[a-f0-9]{64}$/.test(x.sha256)&&Number.isSafeInteger(x.size)&&x.size>0
const evidence=x=>typeof x==='string'&&/^docs\/quality\/[a-zA-Z0-9-]+\.md$/.test(x)
function requireReviewedMedia(lock){
 requireThat(lock?.schemaVersion===1,'Invalid offline media lock schema.')
 const missing=[]
 if(lock.webView2?.status!=='reviewed')missing.push('WebView2')
 if(lock.ort?.status!=='reviewed')missing.push('ORT')
 requireThat(missing.length===0,'Offline media not-verified: '+missing.join(', ')+'. Reviewed distribution evidence required before build.')
 const webView2=lock.webView2.review,ort=lock.ort.review
 let url
 try{url=new URL(webView2?.downloadUrl)}catch{}
 requireThat(webView2&&webView2.channel==='evergreen'&&webView2.delivery==='standalone-offline'&&webView2.architecture==='x64'&&
 webView2.sourcePage===WEB_SOURCE&&webView2.sourceSelection==='Evergreen Standalone Installer x64'&&
 /^\d+\.\d+\.\d+\.\d+$/.test(webView2.runtimeVersion)&&url?.protocol==='https:'&&!url.username&&!url.password&&
 ['go.microsoft.com','msedge.sf.dl.delivery.mp.microsoft.com','msedge.api.cdp.microsoft.com','download.microsoft.com'].includes(url.hostname)&&
 /^\d{4}-\d{2}-\d{2}$/.test(webView2.reviewedOn)&&evidence(webView2.evidencePath)&&isDigest(webView2.media)&&
 /^[0-9a-fA-F]{40,64}$/.test(webView2.signerThumbprint)&&
 [webView2.fileVersion,webView2.productVersion,webView2.productName].every(x=>typeof x==='string'&&x.length>0),
 'Invalid reviewed WebView2 exact standalone x64 identity.')
 requireThat(ort&&ort.crateVersion==='2.0.0-rc.15'&&ort.crateSha256===ORT_CRATE_SHA&&ort.distributionIndexSha256===ORT_INDEX_SHA&&
 ort.archiveUrl===ORT_ARCHIVE_URL&&isDigest(ort.archive)&&ort.archive.sha256===ORT_ARCHIVE_SHA&&
 ort.target===TARGET&&ort.variant==='directml'&&evidence(ort.evidencePath)&&/^\d{4}-\d{2}-\d{2}$/.test(ort.reviewedOn)&&
 isDigest(ort.staticLibrary)&&isDigest(ort.directML)&&ort.staticLibrary.sha256!==ort.directML.sha256,'Invalid reviewed ORT archive and member identity.')
 return {webView2,ort}
}
function verifyReviewedWebView2(review,actual,signature,metadata){
 requireThat(isDigest(actual)&&actual.sha256===review.media.sha256&&actual.size===review.media.size&&
 signature?.status==='Valid'&&/Microsoft Corporation/.test(signature.subject)&&signature.thumbprint?.toUpperCase()===review.signerThumbprint.toUpperCase()&&
 metadata?.fileVersion===review.fileVersion&&metadata.productVersion===review.productVersion&&metadata.productName===review.productName,
 'WebView2 media digest, signature or version differs from reviewed exact offline x64 installer.')
 return true
}
function verifyReviewedOrt(review,lib,dll){
 for(const [expected,actual] of [[review.staticLibrary,lib],[review.directML,dll]])
  requireThat(isDigest(actual)&&actual.sha256===expected.sha256&&actual.size===expected.size,'ORT cache member digest differs from reviewed archive extraction.')
 return true
}
function verifySourceStage(root,tree,stage){
 const stages=['archive','assets','npm-ci','web-build','native-build']
 const level=stages.indexOf(stage);requireThat(level>=0,'Unknown source stage.')
 const files=new Set(tree.map(x=>x.path)),generated=new Set(),opaque=new Set()
 if(level>=1){generated.add('.p0/webview.exe');for(const name of MODEL_NAMES)generated.add('p1/core/models/'+name)}
 if(level>=2)opaque.add('p1/web/node_modules')
 if(level>=3)opaque.add('p1/web/dist')
 if(level>=4)for(const name of ['acl-manifests.json','capabilities.json','desktop-schema.json','windows-schema.json'])generated.add('p1/core/gen/schemas/'+name)
 const directories=new Set()
 for(const item of [...files,...generated,...opaque]){
  const parts=item.split('/');for(let i=1;i<parts.length;i++)directories.add(parts.slice(0,i).join('/'))
 }
 const walk=(dir,prefix='')=>{
  for(const name of fs.readdirSync(dir)){
   const rel=prefix?prefix+'/'+name:name;safeRelative(rel)
   const file=path.join(dir,name),st=fs.lstatSync(file)
   requireThat(!st.isSymbolicLink(),'Unexpected source link: '+rel)
   if(st.isDirectory()){
    if(opaque.has(rel)){existingPath(file,'dir');continue}
    requireThat(directories.has(rel),'Unexpected source directory: '+rel)
    walk(file,rel)
   }else requireThat(st.isFile()&&(files.has(rel)||generated.has(rel)),'Unexpected source file: '+rel)
  }
 }
 const base=existingPath(root,'dir');walk(base)
 return verifyTree(base,tree,{exact:false})
}

function auditMsvcPaths(info,flavor=path){
 const root=value=>assertAbsolute(value,flavor)
 const contains=(base,file)=>samePath(base,file,flavor)||within(base,file,flavor)
 const vs=root(info.vs),vc=root(info.vc),sdk=root(info.sdk)
 requireThat(within(vs,vc,flavor),'MSVC tools root outside selected Visual Studio.')
 for(const [name,base] of [['cl',vc],['link',vc],['rc',sdk]])
  requireThat(info.tools?.[name]&&within(base,root(info.tools[name]),flavor),'Compiler tool path outside selected toolchain: '+name)
 const paths=[]
 for(const key of ['include','lib','libpath']){
  if(key==='libpath'&&!info[key])continue
  requireThat(typeof info[key]==='string'&&info[key].length>0,'Missing MSVC search path: '+key)
  for(const raw of info[key].split(flavor.delimiter)){
   requireThat(raw.length>0,'Empty MSVC search path component.')
   const full=root(raw)
   requireThat([vs,vc,sdk].some(base=>contains(base,full)),'MSVC search path outside reviewed tool roots: '+key)
   paths.push(full)
  }
 }
 return paths
}
// Windows Git installations commonly default to autocrlf=true. Pin only this
// archive invocation; every extracted byte must still match the committed blob.
function defaultArchiveArgs(commit,archive) {
 return ['-c','core.autocrlf=false','-c','core.eol=lf','archive','--format=zip','--output',archive,commit]
}
module.exports={defaultArchiveArgs,auditMsvcPaths,requireReviewedMedia,verifyReviewedWebView2,verifyReviewedOrt,verifySourceStage,TARGET,CLASSIFICATION,MODEL_NAMES,CRT_NAMES,sha,parseInvocation,assertOrigin,assertAbsolute,assertWithin,samePath,within,existingPath,absent,createRun,parseTree,digestFile,verifyFile,copyVerified,inventory,verifyInventory,verifyTree,verifyEntryScript,parseMetadata,parseArtifacts,parseModelPins,stageModels,requireWindowsPE,requireX64PE,publishNewDirectory,assertEnvironment}
