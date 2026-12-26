// Verify the exact pinned bytes in a built Windows executable without running the application.
const fs=require('node:fs')
const path=require('node:path')
const assert=require('node:assert/strict')
const {createHash}=require('node:crypto')
const sha=b=>createHash('sha256').update(b).digest('hex')
const exe=process.argv[2]
assert(exe,'Specify the built healthdesk.exe')
const binary=fs.readFileSync(exe)
assert.equal(binary.readUInt16LE(),0x5a4d,'Expected a Windows executable')
const manifest=fs.readFileSync(path.join(__dirname,'fetch-ocr-models.ps1'),'utf8')
const pinned=[...manifest.matchAll(/name\s*=\s*'([^']+)'\s*;\s*sha256\s*=\s*'([a-f0-9]{64})'/g)]
assert.equal(new Set(pinned.map(m=>m[1])).size,4)
for(const [,file,digest] of pinned){
 assert.equal(file,path.basename(file))
 const bytes=fs.readFileSync(path.join(__dirname,'core','models',file))
 assert.equal(sha(bytes),digest,file+' differs from pinned source')
 assert(binary.includes(bytes),file+' absent from executable')
 console.log('Embedded',file,bytes.length,'SHA256',digest)
}
const directML=fs.readFileSync(path.join(path.dirname(exe),'DirectML.dll'))
assert(directML.length>0,'Missing DirectML.dll')
console.log('Runtime companion DirectML.dll',directML.length,'SHA256',sha(directML))
console.log('PASS OCR embedded model set and runtime companion, executable SHA256',sha(binary))
