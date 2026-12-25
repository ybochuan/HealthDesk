// Source-contract tests for the real offline.nsi control flow. No Windows process,
// registry, or installer runs here: the detector and ExecWait results are synthetic.
const {readFileSync} = require('node:fs')
const {test} = require('node:test')
const assert = require('node:assert/strict')
const source = readFileSync(__dirname + '/offline.nsi', 'utf8')
const gate = source.split(/^checkruntime:\s*$/m)[1].split(/^ready:\s*$/m)[0]
const lines = gate.split(/\r?\n/).map(s => s.split(';')[0].trim()).filter(Boolean).concat('ready:')
const labels = new Map(lines.flatMap((s,i) => s.endsWith(':') ? [[s.slice(0,-1),i]] : []))

function run({initial=false, registeredAfter=Infinity, launchError=false, exit=0}={}) {
  let pc=0, launches=0, probes=0, sleeps=0, level, err=false
  const reg={}
  function jump(name) { if(name && name!=='0'){ assert.ok(labels.has(name), 'unknown label '+name);pc=labels.get(name) } }
  for(let steps=0;steps<128;steps++){
    const s=lines[pc++], [op,a,b,c,d]=s.split(/\s+/)
    if (s==='ready:' || op==='Abort') return {ready:s==='ready:',level,launches,probes,sleeps}
    if (s.endsWith(':') || op==='InitPluginsDir' || op==='SetCompress' || s.startsWith('File /oname=$PLUGINSDIR')) continue
    if (s==='Call DetectWebView2') { probes++;reg.$0=initial || (launches && probes-1>=registeredAfter)?1:0;reg.$1='';continue }
    if (op==='StrCmp') { jump(String(reg[a])===b?c:d);continue }
    if (op==='ClearErrors') { err=false;continue }
    if (op==='ExecWait') { launches++;err=launchError;reg.$1=launchError?'':exit;continue }
    if (op==='IfErrors') { jump(err?a:b);err=false;continue }
    if (op==='StrCpy' && a==='$9') { reg[a]=Number(b);continue }
    if (op==='IntOp' && a==='$9' && b==='$9' && c==='-') { reg[a]-=Number(d);continue }
    if (op==='Sleep') {sleeps+=Number(a);continue }
    if (op==='Goto') { jump(a);continue }
    if (op==='SetErrorLevel') {level=Number(a);continue }
    assert.fail('unmodelled instruction in prerequisite gate: '+s)
  }
  assert.fail('runtime check did not terminate')
}

test('an existing runtime skips the bootstrapper',()=>{
  assert.deepEqual(run({initial:true}),{ready:true,level:undefined,launches:0,probes:1,sleeps:0})
})
test('missing runtime needs a successful install AND positive re-detection',()=>{
  const r=run({registeredAfter:1})
  assert.equal(r.ready,true);assert.equal(r.launches,1);assert.equal(r.probes,2)
})
test('failed process launch is handled without trusting an undefined exit code',()=>{
  assert.match(gate,/ClearErrors\s+ExecWait[^\n]+\n\s*IfErrors\b/)
  const r=run({launchError:true,registeredAfter:1})
  assert.equal(r.ready,false);assert.equal(r.level,12);assert.equal(r.probes,1)
})
test('installer failure never reaches the app payload',()=>{
  const r=run({exit:1,registeredAfter:1});assert.equal(r.ready,false);assert.equal(r.level,12);assert.equal(r.probes,1)
})
test('zero exit and a still-absent runtime fail closed with bounded waiting',()=>{
  const r=run();assert.equal(r.ready,false);assert.equal(r.level,12);assert.equal(r.launches,1)
  assert.ok(r.probes>=2);assert.ok(r.sleeps<=5000)
})
test('late registration within the wait is accepted without a second install',()=>{
  const r=run({registeredAfter:3});assert.equal(r.ready,true);assert.equal(r.launches,1);assert.equal(r.probes,4);assert.ok(r.sleeps>0)
})
