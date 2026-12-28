const {test}=require('node:test')
const assert=require('node:assert/strict')
const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto')
const {spawnSync}=require('node:child_process')
const text=fs.readFileSync(path.join(__dirname,'../.github/workflows/main-regression.yml'),'utf8').replace(/\r\n/g,'\n')
const jobs=new Map()
const jobStart=[...text.matchAll(/^  ([a-z][a-z0-9-]*):\s*$/gm)].filter(m=>m.index>text.indexOf('\njobs:\n'))
for(let i=0;i<jobStart.length;i++)jobs.set(jobStart[i][1],text.slice(jobStart[i].index,jobStart[i+1]?.index??text.length))
const lanes=['web-contract','rust-default','candidate-isolated','candidate-p4','release-verify']
function block(job,name){
 const body=jobs.get(job);assert(body,job)
 const start=body.indexOf('      - name: '+name+'\n');assert(start>=0,name)
 const tail=body.slice(start)
 const limit=tail.indexOf('\n      - ',1)
 return limit<0?tail:tail.slice(0,limit)
}
function run(job,name){
 const lines=block(job,name).split('\n')
 const at=lines.indexOf('        run: |');assert(at>=0,name)
 const body=[]
 for(const line of lines.slice(at+1)){
  if(line.startsWith('          '))body.push(line.slice(10))
  else if(!line.trim())body.push('')
  else break
 }
 return body.join('\n').trim()
}
const sha=s=>crypto.createHash('sha256').update(s).digest('hex')
test('preserves all seven original GAP-01 regression script bodies, with independent lanes',()=>{
 const expected=[
  ['web-contract','Web, contracts, browser and isolation regression','bda12d9b300e89daac41fc6cd60af8efeaf955641a28ea58e5368a61cc5928d9'],
  ['candidate-isolated','Compile-isolated candidate check (GAP-02)','23e11ef02b5e9ebff9eefabf9fad0f8a65208224c33119b57d7839116fdf897a'],
  ['rust-default','Default native full regression and build including OCR','79a1bf37ebcd86f2f276b0fc7ad6cc90cd51f7b84628d0f1c09d208c033a7d67'],
  ['candidate-p4','Explicit combined P4 candidate and Release check','7daf9851f8c7dab8542a1c3bfca76cc0a25ab557227cb2bbf60a8313a21e7f71'],
  ['release-verify','Prepare Release frontend, pinned OCR and smoke dependency','d02c2afadbe585227323f9d361cc3d46e5bd0a2e2a52f5b663ecde483f10a59a'],
  ['release-verify','Zero-feature Release native tests, real link and exact OCR payload','21abc97ba174c5f5f0af1c441634861716a8ba0533d83161e09faf53ff15579e']
 ]
 for(const lane of ['rust-default','candidate-isolated','candidate-p4'])
  expected.push([lane,'Prepare pinned OCR models and MSVC','e387fb5eebd234c8f766a4b8cc003d7e63492aca8165cd3fd03d05aeaff943fd'])
 for(const [job,name,digest] of expected)assert.equal(sha(run(job,name)),digest,job+'/'+name)
})
test('all work lanes independently execute without optional, failure-masking or skip conditions',()=>{
 assert.deepEqual([...jobs.keys()].sort(),['verify',...lanes].sort())
 for(const lane of lanes){
  const body=jobs.get(lane)
  assert.match(body,/\n    runs-on: windows-2025\n/)
  assert.match(body,/\n    timeout-minutes: \d+\n/)
  assert(!/\n    needs:|\n\s+if:|continue-on-error:|strategy:/.test(body),lane)
  assert.match(body,/actions\/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1/)
  assert.match(body,/fetch-depth: 0/)
  assert.match(body,/persist-credentials: false/)
  assert.match(body,/actions\/setup-node@8fccf151e3ba8038c300f83b40c8fd1e94f9c5ce/)
  assert.match(body,/node-version: 24/)
 }
 assert.match(run('web-contract','CI topology and gate regression'),/node --test p1\/main-regression-split\.test\.cjs/)
 for(const lane of ['rust-default','candidate-isolated','candidate-p4']){
  const front=run(lane,'Prepare pinned native frontend')
  assert.match(front,/npm ci --no-audit --no-fund/)
  assert.match(front,/npm run build/)
 }
})
test('historical verify status is an always-run, strictly fail-closed aggregation',()=>{
 const body=jobs.get('verify')
 assert.match(body,/\n    if: \$\{\{ always\(\) \}\}\n/)
 assert.match(body,/\n    needs: \[web-contract, rust-default, candidate-isolated, candidate-p4, release-verify\]\n/)
 const names=['WEB_RESULT','DEFAULT_RESULT','ISOLATED_RESULT','P4_RESULT','RELEASE_RESULT']
 for(const [i,lane] of lanes.entries())assert(body.includes(names[i]+': ${{ needs.'+lane+'.result }}'),lane)
 const script=run('verify','Require every lane to succeed').match(/node <<'NODE'\n([\s\S]*?)\nNODE$/)?.[1]
 assert(script,'native Node aggregation body absent')
 assert.match(block('verify','Require every lane to succeed'),/if: \$\{\{ always\(\) \}\}/)
 assert.match(block('verify','Reject cancelled workflow'),/if: \$\{\{ cancelled\(\) \}\}/)
 assert.match(run('verify','Reject cancelled workflow'),/exit 1$/)
 const all=Object.fromEntries(names.map(n=>[n,'success']))
 const inherited=Object.fromEntries(Object.entries(process.env).filter(([n])=>!names.includes(n)))
 const execute=env=>spawnSync(process.execPath,['-e',script],{env:{...inherited,...env},encoding:'utf8'}).status
 assert.equal(execute(all),0)
 for(const n of names)for(const value of ['failure','cancelled','skipped','neutral','', 'SUCCESS'])
  assert.equal(execute({...all,[n]:value}),1,n+':'+value)
 for(const n of names){const env={...all};delete env[n];assert.equal(execute(env),1,n+':missing')}

})
test('only public dependency downloads are cached, with exact platform, lock and lane keys',()=>{
 for(const lane of lanes){
  const body=jobs.get(lane)
  assert.equal((body.match(/uses: actions\/cache@/g)||[]).length,lane==='web-contract'?1:2)
  assert.equal((body.match(/uses: actions\/cache@caa296126883cff596d87d8935842f9db880ef25/g)||[]).length,lane==='web-contract'?1:2)
  assert(!/restore-keys:|continue-on-error:|save-always:/.test(body),lane)
  assert.match(body,/enableCrossOsArchive: false/)
  assert.match(body,/hd-npm-v1-\$\{\{ runner.os \}\}-\$\{\{ runner.arch \}\}-node24-\$\{\{ hashFiles\('p1\/web\/package-lock.json'\) \}\}/)
  const npm=block(lane,'Cache npm integrity-checked downloads only')
  assert.equal(npm.match(/^          path: (.+)$/m)?.[1],'${{ runner.temp }}\\hd-npm-cache\\_cacache')
  assert.match(npm,/enableCrossOsArchive: false/)
  assert.match(body,/package-manager-cache: false/)
  if(lane==='web-contract')continue
  const cargo=block(lane,'Cache Cargo registry downloads and index only')
  const paths=cargo.match(/^          path: \|\n((?:            [^\n]+\n)+)/m)?.[1].trim().split('\n').map(x=>x.trim())
  assert.deepEqual(paths,['~/.cargo/registry/cache','~/.cargo/registry/index'])
  assert.match(cargo,/enableCrossOsArchive: false/)
  assert(body.includes('hd-cargo-v1-${{ runner.os }}-${{ runner.arch }}-x86_64-pc-windows-msvc-${{ steps.rust-identity.outputs.rust_key }}'))
  assert(body.includes("hashFiles('p1/core/Cargo.lock', 'services/weather-broker/Cargo.lock', 'p1/core/tests/**/Cargo.lock')"))
  assert(body.includes("hashFiles('.github/workflows/main-regression.yml')"))
  assert(body.includes('-'+lane+'-'))
  const allowed=run(lane,'Fingerprint Rust dependency cache')
  assert.match(allowed,/rustc -vV/)
  assert.match(allowed,/cargo -V/)
  assert.match(allowed,/SHA256/)
 }
})
test('Release target is bound only at runner step runtime, outside caches and before link',()=>{
 const body=jobs.get('release-verify')
 assert(!/\n    env:[\s\S]*?\n    steps:/.test(body))
 const setup=run('release-verify','Bind isolated Release target')
 assert.match(setup,/Join-Path \$env:RUNNER_TEMP 'hd-main-release-target'/)
 assert.match(setup,/CARGO_TARGET_DIR=\$targetDir/)
 assert.match(setup,/\$env:GITHUB_ENV/)
 assert(body.indexOf('Bind isolated Release target')<body.indexOf('Prepare Release frontend'))
 assert(body.indexOf('Bind isolated Release target')<body.indexOf('cargo build --locked --release'))
})
