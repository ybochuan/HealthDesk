// Validate Cargo's machine-readable artifact, not a directory name or a printed flag.
const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto')
const assert=require('node:assert/strict')
const same=(a,b)=>typeof a==='string' && typeof b==='string' && path.resolve(a)===path.resolve(b)
const digest=(file,relative)=>{
 const st=fs.lstatSync(file)
 assert(st.isFile()&&!st.isSymbolicLink()&&st.size>0,'missing or empty regular artifact: '+relative)
 const hash=crypto.createHash('sha256'), fd=fs.openSync(file,'r')
 try{const buf=Buffer.alloc(1024*1024);let n;while((n=fs.readSync(fd,buf,0,buf.length,null))>0)hash.update(buf.subarray(0,n))}
 finally{fs.closeSync(fd)}
 assert.equal(fs.statSync(file).size,st.size,'artifact size changed')
 return {path:relative,bytes:st.size,sha256:hash.digest('hex')}
}
function verifyRelease({metadata,messages,manifest,exe,sha,tree}){
 assert.match(sha,/^[a-f0-9]{40}$/);assert.match(tree,/^[a-f0-9]{40}$/)
 assert(path.isAbsolute(manifest)&&path.isAbsolute(exe),'absolute inputs required')
 assert(path.isAbsolute(metadata.target_directory),'absolute cargo target required')
 const expected=path.join(metadata.target_directory,'release','healthdesk.exe')
 assert(same(exe,expected),'unexpected executable path')
 const packages=metadata.packages.filter(p=>p.name==='healthdesk'&&same(p.manifest_path,manifest))
 assert.equal(packages.length,1,'exact healthdesk package missing or ambiguous')
 const id=packages[0].id
 assert(typeof id==='string'&&id.length>0,'invalid package identity')
 const artifacts=messages.filter(m=>m.reason==='compiler-artifact'&&m.package_id===id&&m.target?.name==='healthdesk'&&
  Array.isArray(m.target.kind)&&m.target.kind.length===1&&m.target.kind[0]==='bin')
 assert.equal(artifacts.length,1,'exactly one final executable artifact required')
 const a=artifacts[0]
 assert(same(a.manifest_path,manifest),'wrong manifest')
 assert(same(a.executable,exe)&&Array.isArray(a.filenames)&&a.filenames.some(f=>same(f,exe)),'wrong linked executable')
 assert.deepEqual(a.features,[],'non-default feature enabled')
 assert.equal(typeof a.fresh,'boolean','Cargo freshness indicator missing')
 assert(a.profile&&a.profile.opt_level==='3'&&a.profile.debug_assertions===false&&
  a.profile.test===false&&a.profile.overflow_checks===false,'not the expected optimized non-test Release profile')
 const finished=messages.filter(m=>m.reason==='build-finished')
 assert.equal(finished.length,1,'missing or multiple build completion records')
 assert(finished[0].success===true&&messages.at(-1)===finished[0],'Cargo build did not finish successfully')
 return {schema:1,sourceCommit:sha,sourceTree:tree,packageId:id,
  profile:{opt_level:a.profile.opt_level,debug_assertions:a.profile.debug_assertions,test:a.profile.test,
   overflow_checks:a.profile.overflow_checks},features:a.features,fresh:a.fresh,
  artifacts:[digest(exe,'release/healthdesk.exe'),digest(path.join(path.dirname(exe),'DirectML.dll'),'release/DirectML.dll')]}
}
module.exports={verifyRelease}
if(require.main===module){
 try{
  const [metadataPath,messagePath,manifest,exe,sha,tree,...rest]=process.argv.slice(2)
  assert(metadataPath&&messagePath&&manifest&&exe&&sha&&tree&&!rest.length,'usage: release-provenance.cjs metadata.json cargo.jsonl manifest exe commit tree')
  const read=p=>fs.readFileSync(p,'utf8').replace(/^\uFEFF/,'')
  const metadata=JSON.parse(read(metadataPath))
  const messages=read(messagePath).split(/\r?\n/).filter(x=>x.trim()).map(x=>JSON.parse(x))
  const result=verifyRelease({metadata,messages,manifest,exe,sha,tree})
  process.stdout.write(JSON.stringify(result)+'\n')
 }catch(error){console.error('Release provenance rejected: '+error.message);process.exitCode=1}
}
