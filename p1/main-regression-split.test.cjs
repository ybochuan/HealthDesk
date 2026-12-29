const {test}=require('node:test')
const assert=require('node:assert/strict')
const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto')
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
 for(const [job,name,digest] of expected){
  let script=run(job,name)
  // Only the weather-broker fixture scheduling flag is permitted in the previously frozen default script.
  if(job==='rust-default'&&name==='Default native full regression and build including OCR')
   script=script.replace('cargo test --locked --manifest-path services/weather-broker/Cargo.toml -- --test-threads=1','cargo test --locked --manifest-path services/weather-broker/Cargo.toml')
  if(job==='release-verify'&&name==='Prepare Release frontend, pinned OCR and smoke dependency')
   script=script.replace(' p1/materialize-release-companion.test.cjs','')
  if(job==='release-verify'&&name==='Zero-feature Release native tests, real link and exact OCR payload')
   script=script.replace('node p1/materialize-release-companion.cjs $exe $messages\n','')
  assert.equal(sha(script),digest,job+'/'+name)
 }
})
test('five native lanes depend only on impact, run in parallel for full, and cannot mask failures',()=>{
 assert.deepEqual([...jobs.keys()].sort(),['impact','verify',...lanes].sort())
 for(const lane of lanes){
  const body=jobs.get(lane)
  const cond="    if: ${{ needs.impact.outputs.tier == 'full'"+(lane==='web-contract'?" || needs.impact.outputs.tier == 'design'":"")+" }}"
  assert.deepEqual(body.split('\n').filter(l=>/^\s+(if:|needs:)/.test(l)),['    needs: impact',cond])
  assert.match(body,/\n    runs-on: windows-2025\n/);assert.match(body,/\n    timeout-minutes: \d+\n/)
  assert(!/continue-on-error:|strategy:/.test(body),lane)
  assert.match(body,/actions\/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1/)
  assert.match(body,/fetch-depth: 0/);assert.match(body,/persist-credentials: false/)
  assert.match(body,/actions\/setup-node@8fccf151e3ba8038c300f83b40c8fd1e94f9c5ce/)
  assert.match(body,/node-version: 24/)
 }
 assert.match(run('web-contract','CI topology and gate regression'),/node --test p1\/main-regression-split\.test\.cjs/)
 for(const lane of ['rust-default','candidate-isolated','candidate-p4']){
  const front=run(lane,'Prepare pinned native frontend');assert.match(front,/npm ci --no-audit --no-fund/);assert.match(front,/npm run build/)
 }
})
test('preview is not a required verify status; every real verify requires full five-lane success',()=>{
 const body=jobs.get('verify'), n=['WEB_RESULT','DEFAULT_RESULT','ISOLATED_RESULT','P4_RESULT','RELEASE_RESULT']
 assert.match(body,/\n    if: \$\{\{ always\(\) \}\}\n/)
 assert.match(body,/\n    needs: \[impact, web-contract, rust-default, candidate-isolated, candidate-p4, release-verify\]\n/)
 assert(body.includes("github.event_name == 'pull_request' && github.event.pull_request.draft == true && needs.impact.result == 'success' && (needs.impact.outputs.tier == 'docs' || needs.impact.outputs.tier == 'design') && 'draft-preview (not a merge gate)' || 'verify'"))
 for(const [i,id] of lanes.entries())assert(body.includes(n[i]+': ${{ needs.'+id+'.result }}'))
 assert.match(block('verify','Require precisely the planned lane results'),/if: \$\{\{ always\(\) \}\}/)
 assert.match(block('verify','Reject cancelled workflow'),/if: \$\{\{ cancelled\(\) \}\}/)
 assert.match(run('verify','Reject cancelled workflow'),/exit 1$/)
 const script=run('verify','Require precisely the planned lane results').match(/node <<'NODE'\n([\s\S]*?)\nNODE$/)?.[1]
 assert(script);const {runInNewContext}=require('node:vm')
 // Run the exact embedded Node payload, including real node:assert/strict.
 const ok=env=>{try{runInNewContext(script,{require,process:{env},console:{log(){}}});return true}catch{return false}}
 const all={PLAN_RESULT:'success',TIER:'full',EVENT:'push',...Object.fromEntries(n.map(k=>[k,'success']))}
 assert(ok(all))
 for(const k of ['PLAN_RESULT',...n])for(const s of [undefined,'','failure','cancelled','skipped','neutral','SUCCESS'])assert(!ok({...all,[k]:s}),k+':'+s)
 for(const s of [undefined,'','FULL','x'])assert(!ok({...all,TIER:s}))
 const preview={PLAN_RESULT:'success',TIER:'docs',EVENT:'pull_request',ACTION:'synchronize',DRAFT:'true',BASE_BRANCH:'main',...Object.fromEntries(n.map(k=>[k,'skipped']))}
 for(const tier of ['docs','design']){
  const v={...preview,TIER:tier,WEB_RESULT:tier==='design'?'success':'skipped'};assert(ok(v))
  for(const pair of [['DRAFT','false'],['BASE_BRANCH','release'],['ACTION','ready_for_review'],['EVENT','push'],['PLAN_RESULT','failure'],['RELEASE_RESULT','success'],['P4_RESULT','cancelled']]) assert(!ok({...v,[pair[0]]:pair[1]}))
  for(const k of n){assert(!ok({...v,[k]:undefined}));assert(!ok({...v,[k]:'failure'}))}
  assert(!ok({...v,WEB_RESULT:tier==='design'?'skipped':'success'}))
 }
})
test('always emits a branch check and selects from base before executing any PR test',()=>{
 const triggers=text.slice(0,text.indexOf('\njobs:\n'))
 assert(!/^\s+(?:paths(?:-ignore)?|pull_request_target):/m.test(triggers))
 for(const marker of ['branches: [main]',"tags: ['v*']",'ready_for_review','converted_to_draft','edited','merge_group:', 'checks_requested','workflow_dispatch:'])assert(triggers.includes(marker),marker)
 assert(!/^  schedule:/m.test(triggers),'rollout must not add an unattended nightly full workflow')
 assert(triggers.includes("cancel-in-progress: ${{ github.event_name == 'pull_request' }}"))
 const impact=jobs.get('impact')
 assert(impact.includes('fetch-depth: 0')&&impact.includes('persist-credentials: false'))
 assert(impact.indexOf('Select tier from trusted base')<impact.indexOf('Validate portable contracts'))
 const plan=run('impact','Select tier from trusted base policy and actual Git trees')
 for(const marker of ['tier=full','git show "$BASE:p1/ci-tier-policy.cjs"', 'proposed="$(node "$policy")"', 'case "$proposed" in docs|design|full)', 'git diff --check'])assert(plan.includes(marker),marker)
 assert(!/continue-on-error:|restore-keys:/.test(impact));assert.match(impact,/runs-on: ubuntu-24.04/)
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
test('only the flaky weather-broker fixture suite runs serially without skipping or retrying tests',()=>{
 const s=run('rust-default','Default native full regression and build including OCR')
 const command='cargo test --locked --manifest-path services/weather-broker/Cargo.toml -- --test-threads=1'
 assert.deepEqual(s.split('\n').filter(x=>x.includes('services/weather-broker/Cargo.toml')),[command])
 assert.equal(s.split('--test-threads=1').length,2)
 assert(!/RUST_TEST_THREADS|--skip|--ignored|--exclude|--no-fail-fast|retry|continue-on-error/i.test(s))
})
test('materializes the locked Release companion before unchanged OCR, provenance and smoke gates',()=>{
 const s=run('release-verify','Zero-feature Release native tests, real link and exact OCR payload')
 const cmds=['cargo build --locked --release --no-default-features','node p1/materialize-release-companion.cjs $exe $messages','node p1/check-ocr-release.cjs $exe','$before = node p1/release-provenance.cjs','node p1/smoke.cjs $exe','$after = node p1/release-provenance.cjs']
 let previous=-1
 for(const cmd of cmds){const at=s.indexOf(cmd);assert(at>previous,cmd);previous=at}
 assert.equal(s.match(/node p1\/materialize-release-companion\.cjs/g)?.length,1)
 for(const [job,name] of [['impact','Validate portable contracts and topology'],['release-verify','Prepare Release frontend, pinned OCR and smoke dependency']]){
  const preflight=run(job,name)
  assert(preflight.includes('p1/materialize-release-companion.test.cjs'),job)
 }
})
