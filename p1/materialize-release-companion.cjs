// Materialize only the locked ort-sys Release companion, keeping provenance's regular-file gate.
const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto')
const assert=require('node:assert/strict')
const digest=b=>crypto.createHash('sha256').update(b).digest('hex')
const regular=p=>{const st=fs.lstatSync(p);return st.isFile()&&!st.isSymbolicLink()&&st.size>0}
const same=(a,b)=>path.relative(a,b)===''
function materialize({exe,messages}){
 assert(path.isAbsolute(exe)&&path.basename(exe)==='healthdesk.exe','expected absolute linked executable')
 const dll=path.join(path.dirname(exe),'DirectML.dll')
 const st=fs.lstatSync(dll)
 if(!st.isSymbolicLink()){assert(regular(dll),'DirectML companion must be a nonempty regular file');return false}
 const build=messages.filter(m=>m.reason==='build-script-executed'&&
  m.package_id==='registry+https://github.com/rust-lang/crates.io-index#ort-sys@2.0.0-rc.15')
 assert.equal(build.length,1,'locked ort-sys build-script evidence missing or ambiguous')
 assert(Array.isArray(build[0].linked_paths),'missing ort-sys link paths')
 const source=fs.realpathSync(dll)
 const matches=build[0].linked_paths.filter(s=>typeof s==='string'&&s.startsWith('native=')&&path.isAbsolute(s.slice(7)))
  .map(s=>path.join(s.slice(7),'DirectML.dll'))
  .filter(p=>fs.existsSync(p)&&regular(p)&&same(fs.realpathSync(p),source))
 assert.equal(matches.length,1,'DirectML target is not uniquely bound to locked ort-sys native link output')
 const bytes=fs.readFileSync(source), sha=digest(bytes)
 assert(bytes.length>0,'empty DirectML source')
 const dir=fs.mkdtempSync(path.join(path.dirname(dll),'.directml-'))
 try{
  const copy=path.join(dir,'DirectML.dll')
  fs.copyFileSync(source,copy,fs.constants.COPYFILE_EXCL)
  assert(regular(copy)&&digest(fs.readFileSync(copy))===sha,'DirectML materialization changed bytes')
  assert(fs.lstatSync(dll).isSymbolicLink()&&same(fs.realpathSync(dll),source),'DirectML link changed before materialization')
  fs.unlinkSync(dll)
  fs.renameSync(copy,dll)
  assert(regular(dll)&&digest(fs.readFileSync(dll))===sha,'DirectML regular file verification failed')
 }finally{fs.rmSync(dir,{recursive:true,force:true})}
 return true
}
module.exports={materialize}
if(require.main===module){
 try{
  const [exe,file,...rest]=process.argv.slice(2)
  assert(exe&&file&&!rest.length,'usage: materialize-release-companion.cjs exe cargo.jsonl')
  const messages=fs.readFileSync(file,'utf8').replace(/^\uFEFF/,'').split(/\r?\n/).filter(x=>x.trim()).map(x=>JSON.parse(x))
  console.log(materialize({exe,messages})?'DirectML companion materialized':'DirectML companion already regular')
 }catch(error){console.error('DirectML materialization rejected: '+error.message);process.exitCode=1}
}
