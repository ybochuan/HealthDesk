'use strict'
const assert = require('node:assert/strict')
const { test } = require('node:test')
const fs = require('node:fs')
const path = require('node:path')
const os = require('node:os')
const { spawnSync, execFileSync } = require('node:child_process')
const ps = process.env.HD_E2_PWSH || 'pwsh'
const runner = path.join(__dirname, 'validate-e2-commercial.ps1')
const repo = path.resolve(__dirname, '..')
const commit = execFileSync('git', ['-C', repo, 'rev-parse', 'HEAD'], {encoding:'utf8'}).trim()
const marker = 'SyntheticNeverEcho123'
function fixture(fn) {
 const base = fs.mkdtempSync(path.join(os.tmpdir(), 'hd-e2-runner-test-'))
 try {
  const clean = path.join(base, 'repo')
  execFileSync('git', ['clone', '-q', '--shared', '--no-hardlinks', repo, clean], {stdio:'ignore'})
  const command = (...args) => spawnSync(ps, ['-NoLogo','-NoProfile','-NonInteractive','-File',runner,'-SourceRoot',clean,'-ExpectedCommit',commit,...args], {encoding:'utf8', maxBuffer:1024*1024, env:{...process.env,POWERSHELL_TELEMETRY_OPTOUT:'1',HEALTHDESK_TEST_ID:marker,WEATHERAPI_KEY:marker,HEALTHDESK_COMMERCIAL_WEATHER_CANDIDATE:marker}})
  return fn(clean, command, base)
 } finally { fs.rmSync(base,{recursive:true,force:true}) }
}
function denied(result, code) {
 assert.equal(result.status,1,`unexpected status ${result.status}: ${result.stderr}`)
 assert.match(result.stderr,new RegExp(`HD-E2:${code}`))
 assert.doesNotMatch(result.stdout+result.stderr,new RegExp(marker))
}
test('actual cross-platform Plan checks clean exact commit, lists closed manual checks, no stage or launch',()=>fixture((root,run,base)=>{
 const before = fs.readdirSync(base).sort()
 const result=run('-Mode','Plan')
 assert.equal(result.status,0,result.stderr)
 const p=JSON.parse(result.stdout)
 assert.equal(p.schemaVersion,1)
 assert.equal(p.commit,commit)
 assert.equal(p.kind,'planOnly')
 assert.equal(p.target,'x86_64-pc-windows-msvc')
 assert.deepEqual(p.features,['p4-weather-qweather-extended-candidate','p4-weatherapi-live-candidate'])
 assert.equal(p.launchState,'notRun')
 assert.equal(p.providerRequests,'notRun')
 assert.ok(p.manualChecks.length>=10)
 assert.ok(p.manualChecks.every(x=>x.state==='notRun'))
 assert.doesNotMatch(result.stdout+result.stderr,new RegExp(marker))
 assert.deepEqual(fs.readdirSync(base).sort(),before)
 assert.equal(execFileSync('git',['-C',root,'status','--porcelain','--untracked-files=all'],{encoding:'utf8'}),'')
}))
test('dirty and wrong commit fail closed without reporting paths, file names or supplied argument text',()=>fixture((root,run)=>{
 fs.writeFileSync(path.join(root,marker),'synthetic')
 denied(run('-Mode','Plan'),'dirtyCheckout')
 assert.doesNotMatch(run('-Mode','Plan').stderr,new RegExp(marker))
 fs.unlinkSync(path.join(root,marker))
 denied(run('-Mode','Plan','-ExpectedCommit','f'.repeat(40)),'invalidArguments')
 const mismatch=spawnSync(ps,['-NoLogo','-NoProfile','-NonInteractive','-File',runner,'-SourceRoot',root,'-Mode','Plan','-ExpectedCommit','f'.repeat(40)],{encoding:'utf8'})
 denied(mismatch,'commitMismatch')
}))
test('no Key, Host, dry-run bypass, arbitrary binary or injected parameters are accepted',()=>fixture((root,run)=>{
 for(const flag of ['-Key','-Host','-TestId','-Binary','-Endpoint','-Note']) denied(run('-Mode','Plan',flag,marker),'invalidArguments')
 denied(run('-Mode','Build'),'missingConfirmation')
 denied(run('-Mode','Launch','-StageId','f'.repeat(32)),'missingConfirmation')
 if(process.platform!=='win32'){
  denied(run('-Mode','Build','-ConfirmBuild'),'windowsOnly')
  denied(run('-Mode','Launch','-StageId','f'.repeat(32),'-ConfirmInteractiveLaunch'),'invalidArguments')
  denied(run('-Mode','Launch','-StageId','f'.repeat(32),'-ExpectedReceiptHash','a'.repeat(64),'-ConfirmInteractiveLaunch'),'windowsOnly')
  denied(run('-Mode','Record','-StageId','f'.repeat(32),'-RunId','e'.repeat(32),'-ExpectedReceiptHash','a'.repeat(64),'-CheckId','qweather-current','-Outcome','pass','-ConfirmManualObservation'),'windowsOnly')
 }
}))

test('portable PowerShell parses runner and genuinely creates fresh literal roots, refuses reuse, and produces safe manual evidence',()=>fixture((root,run,base)=>{
 const cmd=String.raw`
 $ErrorActionPreference='Stop'; . $env:HD_E2_SCRIPT
 $e=$null;$tokens=$null;[Management.Automation.Language.Parser]::ParseFile($env:HD_E2_SCRIPT,[ref]$tokens,[ref]$e)>$null
 if($e.Count){throw 'parser failed'}
 $p=Join-Path $env:HD_E2_FIXTURE 'literal[test]';New-FreshDirectory $p
 if(!(Test-Path -LiteralPath $p -PathType Container)){throw 'literal directory absent'}
 $denied=$false;try{New-FreshDirectory $p}catch{$denied=$_.Exception.Message -ceq 'HD-E2:occupiedRoot'}
 if(!$denied){throw 'directory reused'}
 $clean=New-SafeEnvironment
 foreach($name in @('WEATHERAPI_KEY','HEALTHDESK_TEST_ID','HEALTHDESK_COMMERCIAL_WEATHER_CANDIDATE','WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS','TAURI_SIGNING_PRIVATE_KEY','RUSTFLAGS','GIT_DIR')){if($clean.ContainsKey($name)){throw 'unsafe inherited env'}}
 $repo=Check-Checkout $env:HD_E2_REPO $env:HD_E2_COMMIT
 $id='a'*32;$cfg=New-CandidateConfig $repo $id
 $data=[Text.UTF8Encoding]::new($false).GetString($cfg.bytes)|ConvertFrom-Json -AsHashtable
 if($data.identifier -cne ('dev.healthdesk.weatheracceptance.run'+$id) -or $data.bundle.active -ne $false -or $data.app.windows[0].visible -ne $false){throw 'candidate config isolation failed'}
 $l=@{stageId=$id;runId=('b'*32);commit=$repo.commit}
 $evidence=New-Evidence $l 'qweather-current' 'fail' 'ai.permissionDenied' @('ai.permissionDenied')
 if($evidence.verifiedByTool -ne $false -or $evidence.kind -cne 'selfReportedManualObservation'){throw 'fabricated acceptance'}
 $rejected=$false;try{New-Evidence $l 'qweather-current' 'pass' 'ai.permissionDenied' @('ai.permissionDenied')}catch{$rejected=$_.Exception.Message -ceq 'HD-E2:invalidObservation'}
 if(!$rejected){throw 'passing observation accepted error'}
 $evidence|ConvertTo-Json -Compress
 `
 const r=spawnSync(ps,['-NoLogo','-NoProfile','-NonInteractive','-Command',cmd],{encoding:'utf8',env:{...process.env,HD_E2_SCRIPT:runner,HD_E2_FIXTURE:base,HD_E2_REPO:root,HD_E2_COMMIT:commit,WEATHERAPI_KEY:marker,HEALTHDESK_TEST_ID:marker,HEALTHDESK_COMMERCIAL_WEATHER_CANDIDATE:marker,WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:marker,TAURI_SIGNING_PRIVATE_KEY:marker,RUSTFLAGS:marker,GIT_DIR:marker}})
 assert.equal(r.status,0,r.stderr)
 const e=JSON.parse(r.stdout)
 assert.deepEqual(Object.keys(e).sort(),['schemaVersion','kind','stageId','runId','commit','checkId','outcome','errorCode','reportedAtUtc','verifiedByTool'].sort())
 assert.equal(e.errorCode,'ai.permissionDenied')
 assert.equal(e.verifiedByTool,false)
 assert.doesNotMatch(r.stdout+r.stderr,new RegExp(marker))
}))


test('replace refs cannot turn the approved commit into different archived source even when Git reports clean',()=>fixture((root,run)=>{
 const git=(...args)=>execFileSync('git',['-C',root,...args],{encoding:'utf8',stdio:['ignore','pipe','ignore']}).trim()
 fs.writeFileSync(path.join(root,'replacement.txt'),'synthetic replacement')
 git('add','replacement.txt')
 git('-c','user.name=Synthetic','-c','user.email=synthetic@example.invalid','commit','-qm','synthetic replacement')
 const foreign=git('rev-parse','HEAD')
 git('replace',commit,foreign)
 git('reset','--hard',commit)
 assert.equal(git('rev-parse','HEAD'),commit)
 assert.equal(git('status','--porcelain','--untracked-files=all'),'')
 denied(run('-Mode','Plan'),'replacedGitHistory')
}))

test('actual synthetic stage verification binds canonical config, executable/DLL hashes and separately retained receipt digest; links fail',()=>fixture((root,run,base)=>{
 const cmd=String.raw`
 $ErrorActionPreference='Stop'; . $env:HD_E2_SCRIPT
 $repo=Check-Checkout $env:HD_E2_REPO $env:HD_E2_COMMIT
 $null=Check-ArchiveTree $repo
 $id='c'*32;$temp=$env:HD_E2_FIXTURE;$stage=Stage-Path $id $temp $repo
 New-FreshDirectory $stage
 $core=Join-Path $stage 'src/p1/core';$null=New-Item -Path $core -ItemType Directory
 $cfg=New-CandidateConfig $repo $id
 [IO.File]::WriteAllBytes((Join-Path $core 'tauri.conf.json'),$cfg.bytes)
 $bin=Join-Path $stage ('target/'+$script:E2Target+'/debug');$null=New-Item -Path $bin -ItemType Directory
 # Not executable: synthetic bytes used only for hashes, never launched.
 [IO.File]::WriteAllText((Join-Path $bin 'healthdesk.exe'),'synthetic-exe')
 [IO.File]::WriteAllText((Join-Path $bin 'DirectML.dll'),'synthetic-dll')
 $artifacts=Get-Artifacts $stage
 $manifest=[ordered]@{schemaVersion=1;kind='builtCandidate';stageId=$id;commit=$repo.commit;tree=$repo.tree;target=$script:E2Target;features=$script:E2Features;configuration='debug';builtAtUtc=(Format-Utc);artifacts=$artifacts;candidateIdentifier=$cfg.identifier;configSha256=$cfg.sha256}
 $file=Join-Path $stage 'built.json';Write-NewJson $file $manifest
 $digest=(Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLowerInvariant()
 $ok=Check-Stage $id $temp $repo $digest
 if($ok.manifest.stageId -cne $id){throw 'stage not checked'}
 $duplicate=$false;try{Write-NewJson $file $manifest}catch{$duplicate=$true};if(!$duplicate){throw 'receipt overwritten'}
 [IO.File]::WriteAllText((Join-Path $bin 'DirectML.dll'),'changed-dll')
 $bad=$false;try{Check-Stage $id $temp $repo $digest}catch{$bad=$_.Exception.Message -ceq 'HD-E2:artifactMismatch'};if(!$bad){throw 'tampered DLL accepted'}
 [IO.File]::WriteAllText((Join-Path $bin 'DirectML.dll'),'synthetic-dll')
 # Coordinated manifest and binary changes cannot match independently retained Build receipt.
 [IO.File]::WriteAllText((Join-Path $bin 'healthdesk.exe'),'altered-exe')
 $manifest.artifacts=Get-Artifacts $stage
 [IO.File]::WriteAllText($file,($manifest|ConvertTo-Json -Depth 16 -Compress))
 $bad=$false;try{Check-Stage $id $temp $repo $digest}catch{$bad=$_.Exception.Message -ceq 'HD-E2:receiptHashMismatch'};if(!$bad){throw 'replacement receipt accepted'}
 $link=Join-Path $temp 'synthetic-link'
 if(!$IsWindows){$null=New-Item -Path $link -ItemType SymbolicLink -Target $stage;$bad=$false;try{Assert-PathChain $link $true}catch{$bad=$_.Exception.Message -ceq 'HD-E2:unsafePath'};if(!$bad){throw 'reparse alias accepted'}}
 'safe'
 `
 const r=spawnSync(ps,['-NoLogo','-NoProfile','-NonInteractive','-Command',cmd],{encoding:'utf8',env:{...process.env,HD_E2_SCRIPT:runner,HD_E2_FIXTURE:base,HD_E2_REPO:root,HD_E2_COMMIT:commit}})
 assert.equal(r.status,0,r.stderr)
 assert.equal(r.stdout.trim(),'safe')
}))


test('git export-ignore from untracked info/attributes cannot silently remove archived source; exact extracted blobs and path set checked',()=>fixture((root,run,base)=>{
 if(process.platform==='win32')return // Windows Build still performs the same exact check; this fixture uses native tar on Linux.
 const cmd=String.raw`
 $ErrorActionPreference='Stop'; . $env:HD_E2_SCRIPT
 $repo=Check-Checkout $env:HD_E2_REPO $env:HD_E2_COMMIT;$expected=Check-ArchiveTree $repo
 $root=$env:HD_E2_FIXTURE;$tar=Find-Tool 'tar'
 $bad=Join-Path $root 'ignored';New-FreshDirectory $bad
 $attrs=Join-Path $repo.root '.git/info/attributes';[IO.File]::WriteAllText($attrs,'p1/core/tauri.conf.json export-ignore' + [Environment]::NewLine)
 $archive=Join-Path $root 'bad.tar';Checked-Tool 'archiveFailed' $repo.git @('archive','--format=tar',"--output=$archive",$repo.commit) $repo.root
 Checked-Tool 'archiveFailed' $tar @('-xf',$archive,'-C',$bad) $root
 if(Test-Path -LiteralPath (Join-Path $bad 'p1/core/tauri.conf.json')){throw 'exploit not reproduced'}
 $denied=$false;try{Confirm-StagedTree $bad $expected}catch{$denied=$_.Exception.Message -ceq 'HD-E2:archiveMismatch'};if(!$denied){throw 'omitted Git blob accepted'}
 [IO.File]::Delete($attrs)
 $good=Join-Path $root 'complete';New-FreshDirectory $good
 $archive=Join-Path $root 'good.tar';Checked-Tool 'archiveFailed' $repo.git @('archive','--format=tar',"--output=$archive",$repo.commit) $repo.root
 Checked-Tool 'archiveFailed' $tar @('-xf',$archive,'-C',$good) $root
 Confirm-StagedTree $good $expected
 $target=Join-Path $good 'p1/core/tauri.conf.json';$original=[IO.File]::ReadAllBytes($target)
 $original[0]=($original[0] -bxor 1);[IO.File]::WriteAllBytes($target,$original)
 $denied=$false;try{Confirm-StagedTree $good $expected}catch{$denied=$_.Exception.Message -ceq 'HD-E2:archiveMismatch'};if(!$denied){throw 'same-size corrupted Git blob accepted'}
 'safe'
 `
 const r=spawnSync(ps,['-NoLogo','-NoProfile','-NonInteractive','-Command',cmd],{encoding:'utf8',env:{...process.env,HD_E2_SCRIPT:runner,HD_E2_FIXTURE:base,HD_E2_REPO:root,HD_E2_COMMIT:commit}})
 assert.equal(r.status,0,r.stderr)
 assert.equal(r.stdout.trim(),'safe')
}))

test('Windows Git tree uses exact UTF-8 names irrespective of the console code page',{skip:process.platform!=='win32'},()=>{
 const probe=String.raw`
 [Console]::OutputEncoding=[Text.Encoding]::GetEncoding(936)
 . $env:HD_E2_SCRIPT
 $r=@{git=(Get-Command git.exe -CommandType Application | Select-Object -First 1).Source;root=$env:HD_E2_REPO;commit=$env:HD_E2_COMMIT}
 $t=Check-ArchiveTree $r
 $name=[Text.Encoding]::UTF8.GetString([Convert]::FromBase64String($env:HD_E2_PATH))
 if(!$t.files.ContainsKey($name)){throw 'UTF-8 path lost'}
 'exact'
 `
 const known=Buffer.from('docs/01-产品与交互设计.md','utf8').toString('base64')
 const r=spawnSync(ps,['-NoLogo','-NoProfile','-NonInteractive','-Command',probe],{encoding:'utf8',env:{...process.env,HD_E2_SCRIPT:runner,HD_E2_REPO:repo,HD_E2_COMMIT:commit,HD_E2_PATH:known}})
 assert.equal(r.status,0,r.stderr);assert.equal(r.stdout.trim(),'exact')
})
