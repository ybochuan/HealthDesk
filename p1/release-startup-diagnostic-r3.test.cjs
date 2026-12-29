const {test}=require('node:test')
const assert=require('node:assert/strict')
const {createReleaseStderrClassifier,releaseFailureStage}=require('./smoke.cjs')
const known='HealthDesk isolated smoke mode: data root is isolated from the daily profile.'
test('stderr recognizes only entire static startup statement over arbitrary chunk boundaries',()=>{
 for(const newline of ['\n','\r\n']){
  const msg=Buffer.from(known+newline)
  for(let split=0;split<=msg.length;split++){
   const c=createReleaseStderrClassifier();c.push(msg.subarray(0,split));c.push(msg.subarray(split))
   assert.deepEqual(c.summary(),{bytes:msg.length,kind:'isolated-startup-notice'})
  }
 }
})
test('unknown, partial, suffix, prefix and large stderr never expose text',()=>{
 for(const msg of ['',known,known+'\nSENSITIVE_PATH', 'TOKEN='+known+'\n','x'.repeat(1024*1024)]){
  const c=createReleaseStderrClassifier();c.push(Buffer.from(msg))
  assert.deepEqual(c.summary(),{bytes:Buffer.byteLength(msg),kind:msg?'unknown':'none'})
  assert(!JSON.stringify(c.summary()).includes('SENSITIVE_PATH'))
 }
})
test('failure stage only assigns evidence categories without inferring root cause',()=>{
 const evidence={childExit:null,childSignal:null,token:'missing',accounts:'directory',profile:'directory',lastProbe:'transport-error'}
 assert.equal(releaseFailureStage(false,evidence),'readiness-transport-error')
 assert.equal(releaseFailureStage(true,evidence),'spawn-error')
 assert.equal(releaseFailureStage(false,{...evidence,childExit:1}),'child-exited')
 assert.equal(releaseFailureStage(false,{...evidence,childSignal:'SIGTERM'}),'child-exited')
 assert.equal(releaseFailureStage(false,{...evidence,token:'file'}),'isolation-token-not-consumed')
 assert.equal(releaseFailureStage(false,{...evidence,accounts:'missing'}),'isolation-accounts-not-directory')
 assert.equal(releaseFailureStage(false,{...evidence,profile:'link'}),'isolation-profile-not-directory')
 assert.equal(releaseFailureStage(false,{...evidence,lastProbe:'not-ok'}),'readiness-http-not-ok')
 assert.equal(releaseFailureStage(false,{...evidence,lastProbe:'not-run'}),'readiness-not-confirmed')
})
