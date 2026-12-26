// Windows-only, single owner of build, provenance and candidate publication.
// No --exe, --receipt, --target-dir, --feature or post-hoc receipt acceptance.
'use strict'
const fs = require('node:fs')
const path = require('node:path')
const {spawnSync} = require('node:child_process')
const {randomBytes} = require('node:crypto')
const p = require('./stable-build-provenance.cjs')
const requireThat=(condition,message)=>{if(!condition)throw new Error(message)}
const INSTALLER='HealthDesk-default-feature-verification-candidate-x64.exe'
const LEGACY_INSTALLER='HealthDesk-P2-candidate-x64.exe'
// ort-sys 2.0.0-rc.15 lock's Windows CPU/DirectML archive. The locked vendor build
// script can fetch binaries despite cargo --offline. Require that exact offline cache first.
const ORT_VERSION='2.0.0-rc.15'
const ORT_DIST='f99aaef23f12986abb05924c944d8433521263ad756b462df762a5a982c98405'
const ENTRY_FILES=['p1/package-stable-candidate.ps1','p1/package-stable-candidate.cjs','p1/stable-build-provenance.cjs','p1/stable-offline-media-lock.json']
const sorted = xs => [...xs].sort((a,b)=>a.path<b.path?-1:a.path>b.path?1:0)
const fromRoot=(root,name)=>path.join(root,...name.split('/'))
const mkdir=file=>{p.absent(file);fs.mkdirSync(file)}
const lookup=(env,key)=>Object.entries(env).find(([name])=>name.toUpperCase()===key.toUpperCase())?.[1]
function setVar(env,key,value){
 for(const name of Object.keys(env))if(name.toUpperCase()===key.toUpperCase())delete env[name]
 if(value!==undefined)env[key]=value
}
function writeExclusive(file,bytes) {fs.writeFileSync(file,bytes,{flag:'wx'})}
const json=value=>JSON.stringify(value,null,2)+'\n'
function resolveTool(command,env){
 if(path.isAbsolute(command))return p.existingPath(command,'file')
 requireThat(/^[a-zA-Z0-9_.-]+\.exe$/i.test(command)||command==='npm.cmd','Unexpected build tool name.')
 for(const dir of (lookup(env,'PATH')||'').split(path.delimiter)){
  if(!dir||!path.isAbsolute(dir))continue
  const file=path.join(dir,command)
  if(fs.existsSync(file))return p.existingPath(file,'file')
 }
 throw new Error('Required tool not found on reviewed PATH: '+command)
}
function child(command,args,{cwd,env,stdoutLog,stderrLog,timeout=30*60*1000}={}){
 const executable=resolveTool(command,env)
 const result=spawnSync(executable,args,{cwd,env,windowsHide:true,encoding:'utf8',maxBuffer:128*1024*1024,timeout})
 if(stdoutLog)writeExclusive(stdoutLog,result.stdout||'')
 if(stderrLog)writeExclusive(stderrLog,result.stderr||'')
 if(result.error)throw new Error('Build tool could not complete: '+path.basename(command)+' ('+(result.error.code||'error')+').')
 return {status:result.status,stdout:result.stdout||'',stderr:result.stderr||''}
}
function checked(command,args,options,label){
 const r=child(command,args,options)
 requireThat(r.status===0,label+' failed (exit '+r.status+'). See private step logs.')
 return r.stdout
}
function ps(script,inputs,env,cwd){
 // No command strings constructed from caller input; parameters in child-only JSON,
 // fixed encoded PowerShell code and disabled profiles/interactivity.
 const code="$ErrorActionPreference='Stop'; $PSNativeCommandUseErrorActionPreference=$false; $d=$env:HD_Q8_INTERNAL_JSON | ConvertFrom-Json; "+script
 const encoded=Buffer.from(code,'utf16le').toString('base64')
 const childEnv={...env};setVar(childEnv,'HD_Q8_INTERNAL_JSON',JSON.stringify(inputs))
 return checked('pwsh.exe',['-NoProfile','-NonInteractive','-EncodedCommand',encoded],{env:childEnv,cwd},'Windows path/signature/toolchain check').trim()
}
function windowsPaths(values,env,cwd){
 for(const value of values)p.existingPath(value)
 ps(`
    foreach($item in $d.paths){
      $cur=[IO.Path]::GetFullPath($item)
      while($cur){
        $i=Get-Item -LiteralPath $cur -Force
        if(($i.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0){throw 'Reparse point is not allowed.'}
        $next=[IO.Path]::GetDirectoryName($cur)
        if($next -eq $cur){break}
        $cur=$next
      }
    }
  `,{paths:values},env,cwd)
}
function checkSignature(file,env,cwd){
 windowsPaths([file],env,cwd);p.requireWindowsPE(file)
 const result=JSON.parse(ps(`
   $s=Get-AuthenticodeSignature -LiteralPath $d.path
   if($s.Status -ne 'Valid' -or !$s.SignerCertificate -or
      $s.SignerCertificate.Subject -notmatch 'Microsoft Corporation' -or
      $s.SignerCertificate.GetNameInfo([Security.Cryptography.X509Certificates.X509NameType]::SimpleName,$false) -ne 'Microsoft Corporation'){
      throw 'Provide the valid Microsoft signed WebView2 standalone x64 runtime.'
   }
   $v=[Diagnostics.FileVersionInfo]::GetVersionInfo($d.path)
   [ordered]@{status=[string]$s.Status;subject=$s.SignerCertificate.Subject;thumbprint=$s.SignerCertificate.Thumbprint;fileVersion=$v.FileVersion;productVersion=$v.ProductVersion;productName=$v.ProductName} | ConvertTo-Json -Compress
 `,{path:file},env,cwd))
 requireThat(result.status==='Valid'&&typeof result.subject==='string'&&/Microsoft Corporation/.test(result.subject)&&/^[0-9A-Fa-f]{40,64}$/.test(result.thumbprint),'Invalid WebView2 signature receipt.')
 return result
}
function assertNoBuildConfig(dir,cargoHome){
 for(let current=dir;current;){
  for(const name of ['config','config.toml'])p.absent(path.join(current,'.cargo',name))
  const parent=path.dirname(current);if(parent===current)break;current=parent
 }
 for(const name of ['config','config.toml'])p.absent(path.join(cargoHome,name))
}
function toolchain(env,cwd,npm){
 const version=(file,args,label)=>checked(file,args,{env,cwd},label).trim()
 const toolInfo=JSON.parse(ps(`
   $result=[ordered]@{}
   foreach($name in 'cl.exe','link.exe','rc.exe'){
     $tool=(Get-Command $name -CommandType Application -ErrorAction Stop).Source
     $info=[Diagnostics.FileVersionInfo]::GetVersionInfo($tool)
     if(!$info.FileVersion){throw 'Missing native toolchain version.'}
     $result[$name]=[ordered]@{version=$info.FileVersion;path=$tool}
   }
   $result | ConvertTo-Json -Compress
 `,{},env,cwd))
 const nativePaths={cl:toolInfo['cl.exe'].path,link:toolInfo['link.exe'].path,rc:toolInfo['rc.exe'].path}
 const searchPaths=p.auditMsvcPaths({vs:lookup(env,'VSINSTALLDIR'),vc:lookup(env,'VCToolsInstallDir'),sdk:lookup(env,'WindowsSdkDir'),
  tools:nativePaths,include:lookup(env,'INCLUDE'),lib:lookup(env,'LIB'),libpath:lookup(env,'LIBPATH')})
 for(const [name,file] of Object.entries(nativePaths))requireThat(p.samePath(resolveTool(name+'.exe',env),file),'Native tool resolution differs from audited tool.')
 const toolFiles={node:process.execPath,git:resolveTool('git.exe',env),cargo:resolveTool('cargo.exe',env),rustc:resolveTool('rustc.exe',env),
  pwsh:resolveTool('pwsh.exe',env),nsis:resolveTool('makensis.exe',env),npm:npm.cli,...nativePaths}
 windowsPaths([...Object.values(toolFiles),...searchPaths],env,cwd)
 const toolDigests=Object.fromEntries(Object.entries(toolFiles).map(([name,file])=>[name,{pathSha256:p.sha(path.resolve(file).toLowerCase()),...p.digestFile(file)}]))
 const verify=()=>{
  for(const [name,file] of Object.entries(toolFiles))p.verifyFile(file,toolDigests[name])
  for(const [name,command] of Object.entries({git:'git.exe',cargo:'cargo.exe',rustc:'rustc.exe',pwsh:'pwsh.exe',nsis:'makensis.exe',cl:'cl.exe',link:'link.exe',rc:'rc.exe'}))
   requireThat(p.samePath(resolveTool(command,env),toolFiles[name]),'Build tool path changed.')
 }
 const report={
  node:version(process.execPath,['--version'],'Node version'),
  npm:npm('--version',{env,cwd}).trim(),
  git:version('git.exe',['--version'],'Git version'),
  cargo:version('cargo.exe',['--version'],'Cargo version'),
  rustc:version('rustc.exe',['-Vv'],'Rust version'),
  msvc:Object.fromEntries(Object.entries(toolInfo).map(([name,info])=>[name,info.version])),
  toolFiles:toolDigests,msvcSearchPathSha256:searchPaths.map(x=>p.sha(x.toLowerCase())),
  cwd:{npm:'source/p1/web',cargo:'source/p1/core',package:'source/p1',git:'input-checkout'},
  windowsSdk:lookup(env,'WindowsSDKVersion')?.replace(/[\\/]+$/,''),
  msvcTools:lookup(env,'VCToolsInstallDir')?path.basename(path.normalize(lookup(env,'VCToolsInstallDir')).replace(/[\\/]+$/,'')):null,
  nsis:version('makensis.exe',['/VERSION'],'NSIS version')
 }
 requireThat(/^v24\./.test(report.node)&&report.npm&&report.cargo&&report.rustc.includes('host: '+p.TARGET)&&
  report.windowsSdk&&report.msvcTools&&report.nsis,'Expected reviewed Node24/Rust Windows x64/MSVC SDK/NSIS tools.')
 verify();return {report,verify}
}
function runDefaultCandidate(args){
 requireThat(process.platform==='win32'&&process.arch==='x64','Windows x64 only: no default verification package is built on this host.')
 const invocation=p.parseInvocation(args)
 p.assertEnvironment(process.env)
 const baseEnv={...process.env}
 // Use the same Node binary for npm tooling and the historical OCR gate.
 setVar(baseEnv,'PATH',path.dirname(process.execPath)+path.delimiter+lookup(baseEnv,'PATH'))
 const repo=p.existingPath(invocation.repo,'dir'),output=p.assertAbsolute(invocation.output)
 requireThat(p.samePath(repo,path.resolve(__dirname,'..')),'Run the builder from its own HealthDesk checkout.')
 const outParent=p.existingPath(path.dirname(output),'dir')
 windowsPaths([repo,outParent],baseEnv,repo)
 const git=(argv,extra={})=>checked('git.exe',['--no-replace-objects','--no-optional-locks','-C',repo,...argv],{env:baseEnv,cwd:repo,...extra},'Git source verification')
 requireThat(p.samePath(git(['rev-parse','--show-toplevel']).trim(),repo),'Source is not the exact checkout root.')
 p.assertOrigin(git(['config','--local','--get','remote.origin.url']).trim())
 const commit=git(['rev-parse','--verify',invocation.commit+'^{commit}']).trim()
 requireThat(commit===invocation.commit,'Full commit does not resolve exactly.')
 const treeId=git(['rev-parse','--verify',commit+'^{tree}']).trim()
 requireThat(/^[0-9a-f]{40}$/.test(treeId),'Invalid Git tree identity.')
 const tree=p.parseTree(git(['ls-tree','-r','-z','--full-tree',commit]))
 // The implementation itself must be the selected committed source, not a locally
 // modified admission script asserting provenance for a different Git tree.
 for(const file of ENTRY_FILES){
  const entry=tree.find(x=>x.path===file);requireThat(entry,'Selected commit lacks provenance builder.')
  p.verifyEntryScript(repo,entry)
 }
 const reviewedMedia=p.requireReviewedMedia(JSON.parse(git(['show',commit+':p1/stable-offline-media-lock.json'])))
 const mediaEvidence=[...new Set([reviewedMedia.webView2.evidencePath,reviewedMedia.ort.evidencePath])]
 for(const file of mediaEvidence)requireThat(tree.some(x=>x.path===file),'Reviewed media evidence is not part of selected commit.')
 const run=p.createRun(repo,output)
 console.log('Private default build directory:',run.root)
 const logDir=path.join(run.root,'logs');mkdir(logDir)
 try{
  const tmp=path.join(run.root,'temp');mkdir(tmp)
  const env={...baseEnv}
  setVar(env,'TEMP',tmp);setVar(env,'TMP',tmp)
  setVar(env,'CARGO_TARGET_DIR',run.targetDir) // never ambient shared target
  const profile=lookup(env,'USERPROFILE'),localApp=lookup(env,'LOCALAPPDATA')
  const cache=p.existingPath(lookup(env,'CARGO_HOME')||path.join(profile,'.cargo'),'dir')
  const npmCache=p.existingPath(lookup(env,'NPM_CONFIG_CACHE')||path.join(localApp,'npm-cache'),'dir')
  const ortCache=p.existingPath(lookup(env,'ORT_CACHE_DIR')||path.join(localApp,'ort.pyke.io'),'dir')
  const vs=p.existingPath(lookup(env,'VSINSTALLDIR'),'dir')
  const ortBase=path.join(ortCache,'dfbin',p.TARGET,ORT_DIST)
  const ortLib=path.join(ortBase,'onnxruntime.lib'),ortDll=path.join(ortBase,'DirectML.dll')
  const models=path.join(repo,'p1','core','models'),webRuntime=path.join(repo,'.p0','webview.exe')
  windowsPaths([run.root,cache,npmCache,ortCache,ortLib,ortDll,vs,models,webRuntime,...p.MODEL_NAMES.map(name=>path.join(models,name))],env,repo)
  const ort={version:ORT_VERSION,distribution:ORT_DIST,staticLibrary:p.digestFile(ortLib),directML:p.digestFile(ortDll)}
  requireThat(ort.staticLibrary.size>0&&ort.directML.size>0,'Missing locked offline ONNX Runtime distribution.')
  p.requireX64PE(ortDll);p.verifyReviewedOrt(reviewedMedia.ort,ort.staticLibrary,ort.directML)
  ort.reviewedArchive=reviewedMedia.ort
  setVar(env,'CARGO_HOME',cache);setVar(env,'ORT_CACHE_DIR',ortCache);setVar(env,'NPM_CONFIG_CACHE',npmCache)
  const userNpm=path.join(run.root,'npm-user.conf'),globalNpm=path.join(run.root,'npm-global.conf')
  writeExclusive(userNpm,'');writeExclusive(globalNpm,'')
  setVar(env,'NPM_CONFIG_USERCONFIG',userNpm);setVar(env,'NPM_CONFIG_GLOBALCONFIG',globalNpm)
  setVar(env,'NPM_CONFIG_OFFLINE','true')
  const npm=(constantCommand,opts)=>{
   requireThat(['--version','ci --offline --ignore-scripts --no-audit --no-fund --include=dev','run build'].includes(constantCommand),'Unexpected npm command.')
   return checked(process.execPath,[npm.cli,...constantCommand.split(' ')],opts,'npm '+constantCommand)
  }
  // Use only the selected Node executable and a fixed adjacent npm CLI; no cwd or CMD batch resolution.
  npm.cli=p.existingPath(path.join(path.dirname(resolveTool('npm.cmd',env)),'node_modules','npm','bin','npm-cli.js'),'file')
  // Metadata resolves the full lock, not --no-deps; fresh target does not yet have a binary.
  p.absent(run.targetDir)
  const archive=path.join(run.root,'source.zip')
  git(['archive','--format=zip','--output',archive,commit])
  const archiveDigest=p.digestFile(archive);p.absent(run.source)
  ps(`
   Add-Type -AssemblyName System.IO.Compression.FileSystem
   [IO.Compression.ZipFile]::ExtractToDirectory($d.archive,$d.destination)
  `,{archive,destination:run.source},env,repo)
  p.verifyFile(archive,archiveDigest)
  const sourceRecords=p.verifyTree(run.source,tree,{exact:true})
  const sourceDigest=p.sha(JSON.stringify(sourceRecords))
  const core=fromRoot(run.source,'p1/core'),web=fromRoot(run.source,'p1/web'),p1=fromRoot(run.source,'p1')
  const lockPaths=['p1/core/Cargo.lock','p1/web/package-lock.json','p1/core/Cargo.toml','p1/web/package.json','p1/core/tauri.conf.json','p1/fetch-ocr-models.ps1','p1/package.ps1','p1/offline.nsi','p1/webview2-runtime.nsh','p1/webview2-runtime.test.nsi','p1/check-ocr-release.cjs','p1/stable-offline-media-lock.json',...mediaEvidence]
  const locked=lockPaths.map(name=>{
   requireThat(tree.some(x=>x.path===name),'Required source input is not tracked.')
   return {path:name,...p.digestFile(fromRoot(run.source,name))}
  })
  let sourceStage='archive'
  const checkTracked=()=>{
   p.verifyFile(archive,archiveDigest)
   requireThat(p.sha(JSON.stringify(p.verifySourceStage(run.source,tree,sourceStage)))===sourceDigest,'Tracked source changed during build.')
   assertNoBuildConfig(core,cache)
  }
  checkTracked()
  assertNoBuildConfig(core,cache)
  for(const name of ['.npmrc','p1/.npmrc','p1/web/.npmrc'])p.absent(fromRoot(run.source,name))
  const tools=toolchain(env,web,npm)
  const signed=checkSignature(webRuntime,env,repo)
  const webViewContainerMachine=p.requireWindowsPE(webRuntime)
  const runtimeDigest=p.digestFile(webRuntime)
  p.verifyReviewedWebView2(reviewedMedia.webView2,runtimeDigest,signed,signed)
  const assets=path.join(run.source,'.p0');mkdir(assets)
  const stagedRuntime=path.join(assets,'webview.exe')
  p.copyVerified(webRuntime,stagedRuntime,runtimeDigest)
  requireThat(JSON.stringify(checkSignature(stagedRuntime,env,repo))===JSON.stringify(signed),'Staged WebView2 signature differs.')
  const modelPins=p.parseModelPins(fs.readFileSync(path.join(p1,'fetch-ocr-models.ps1'),'utf8'))
  const stagedModels=path.join(core,'models')
  const modelRecords=p.stageModels(models,stagedModels,modelPins)
  sourceStage='assets';checkTracked()
  const realCrt=p.existingPath(JSON.parse(ps(`
    $crt=Get-ChildItem "$env:VSINSTALLDIR\\VC\\Redist\\MSVC\\*\\x64\\Microsoft.VC*.CRT" -Directory |
      Sort-Object FullName -Descending | Select-Object -First 1
    if(!$crt){throw 'Missing MSVC x64 redistributable.'}
    $crt.FullName | ConvertTo-Json -Compress
  `,{},env,repo)),'dir')
  windowsPaths([realCrt,...p.CRT_NAMES.map(name=>path.join(realCrt,name))],env,repo)
  const crtRecords=sorted(p.CRT_NAMES.map(name=>{
   const file=path.join(realCrt,name);p.requireX64PE(file)
   return {path:name,...p.digestFile(file)}
  }))
  // Freeze the selected real CRT into a private lookup layout for the untouched
  // legacy NSIS script, which only uses VSINSTALLDIR to choose that directory.
  const sealedVs=path.join(run.root,'sealed-vs')
  const sealedCrt=path.join(sealedVs,'VC','Redist','MSVC','1.0.0','x64','Microsoft.VC.CRT')
  fs.mkdirSync(sealedCrt,{recursive:true})
  for(const row of crtRecords)p.copyVerified(path.join(realCrt,row.path),path.join(sealedCrt,row.path),row)
  p.verifyInventory(sealedCrt,crtRecords)
  const option=(cwd,label,environment=env)=>({cwd,env:environment,stdoutLog:path.join(logDir,label+'.stdout'),stderrLog:path.join(logDir,label+'.stderr')})
  p.absent(path.join(web,'node_modules'));p.absent(path.join(web,'dist'))
  npm('ci --offline --ignore-scripts --no-audit --no-fund --include=dev',option(web,'npm-ci'))
  sourceStage='npm-ci';checkTracked()
  npm('run build',option(web,'web-build'))
  sourceStage='web-build';checkTracked()
  const distRoot=path.join(web,'dist'),dist=p.inventory(distRoot)
  requireThat(dist.some(x=>x.path==='index.html'&&x.size>0)&&dist.some(x=>/^assets\/.+\.js$/.test(x.path)&&x.size>0)&&
   dist.some(x=>x.path.startsWith('cmaps/')&&x.size>0)&&dist.some(x=>x.path.startsWith('standard_fonts/')&&x.size>0),'Incomplete frontend dist assets.')
  checkTracked()
  p.absent(run.targetDir);mkdir(run.targetDir)
  const metadataArgs=['metadata','--format-version','1','--locked','--offline','--no-default-features','--filter-platform',p.TARGET]
  const metadata=p.parseMetadata(checked('cargo.exe',metadataArgs,option(core,'cargo-metadata'),'Cargo metadata'),{core,targetDir:run.targetDir})
  requireThat(metadata.ortVersions.length===1&&metadata.ortVersions[0]===ORT_VERSION,'Locked ONNX version changed; review offline distribution before packaging.')
  p.absent(path.join(run.targetDir,p.TARGET));p.absent(path.join(run.targetDir,'debug'))
  const buildArgs=['build','--locked','--offline','--no-default-features','--target',p.TARGET,'--target-dir',run.targetDir,'--bin','healthdesk','--message-format=json-render-diagnostics']
  checkTracked();tools.verify()
  const built=child('cargo.exe',buildArgs,option(core,'cargo-build'))
  sourceStage='native-build';checkTracked()
  const artifact=p.parseArtifacts(built.stdout,built.status,metadata)
  p.assertWithin(run.targetDir,artifact.exe)
  const directML=path.join(path.dirname(artifact.exe),'DirectML.dll')
  windowsPaths([artifact.exe,directML],env,repo)
  p.requireX64PE(artifact.exe);p.requireX64PE(directML);p.verifyFile(directML,ort.directML)
  const exeDigest=p.digestFile(artifact.exe),dllDigest=p.digestFile(directML)
  // Actual built executable gate remains unchanged, and historical package.ps1
  // applies the same gate again to the sealed copies before NSIS.
  checked(process.execPath,[path.join(p1,'check-ocr-release.cjs'),artifact.exe],option(p1,'ocr-built'),'Actual executable OCR model gate')
  const sealedTarget=path.join(run.root,'sealed-target',p.TARGET)
  const sealedBin=path.join(sealedTarget,'debug')
  fs.mkdirSync(sealedBin,{recursive:true})
  const sealedExe=path.join(sealedBin,'healthdesk.exe'),sealedDll=path.join(sealedBin,'DirectML.dll')
  p.copyVerified(artifact.exe,sealedExe,exeDigest);p.copyVerified(directML,sealedDll,dllDigest)
  const recheck=()=>{
   checkTracked();tools.verify()
   for(const row of locked)p.verifyFile(fromRoot(run.source,row.path),row)
   p.verifyInventory(distRoot,dist);p.verifyInventory(stagedModels,modelRecords)
   p.verifyFile(stagedRuntime,runtimeDigest);p.verifyFile(webRuntime,runtimeDigest)
   p.verifyFile(artifact.exe,exeDigest);p.verifyFile(directML,dllDigest)
   p.verifyFile(sealedExe,exeDigest);p.verifyFile(sealedDll,dllDigest)
   p.verifyFile(ortLib,ort.staticLibrary);p.verifyFile(ortDll,ort.directML)
   p.verifyInventory(sealedCrt,crtRecords)
   for(const row of crtRecords)p.verifyFile(path.join(realCrt,row.path),row)
  }
  recheck();p.absent(run.packageOut)
  const packagingEnv={...env};setVar(packagingEnv,'CARGO_TARGET_DIR',sealedTarget)
  setVar(packagingEnv,'VSINSTALLDIR',sealedVs)
  const packaged=checked('pwsh.exe',['-NoProfile','-NonInteractive','-File',path.join(p1,'package.ps1'),'-OutputDirectory',run.packageOut],
   option(p1,'offline-package',packagingEnv),'Historical candidate NSIS/OCR/WebView2 gate')
  requireThat(packaged.includes('PASS: 13 WebView2 version cases'),'Missing actual WebView2 probe success.')
  recheck()
  requireThat(JSON.stringify(checkSignature(stagedRuntime,env,repo))===JSON.stringify(signed),'WebView2 signature changed during packaging.')
  // Historical candidate outputs must match the exact sealed inputs, not just
  // positive installer existence. Never launch the completed installer here.
  const expectedPayload=sorted([{path:'HealthDesk-P1.exe',...exeDigest},{path:'DirectML.dll',...dllDigest},...crtRecords.map(row=>({...row,path:'crt/'+row.path}))])
  const installer=path.join(run.packageOut,LEGACY_INSTALLER),probe=path.join(run.packageOut,'webview2-probe.exe')
  const installerContainerMachine=p.requireWindowsPE(installer)
  // NSIS's test probe can be built for x86; require an actual nonempty result,
  // do not pretend it proves a compiled default x64 app or a Windows install.
  const installerDigest=p.digestFile(installer),probeDigest=p.digestFile(probe)
  p.requireWindowsPE(probe)
  requireThat(probeDigest.size>0,'WebView2 test executable missing.')
  const packageRecords=sorted([...expectedPayload,{path:LEGACY_INSTALLER,...installerDigest},{path:'webview2-probe.exe',...probeDigest}])
  p.verifyInventory(run.packageOut,packageRecords)
  mkdir(run.publishDir);mkdir(path.join(run.publishDir,'crt'))
  for(const record of expectedPayload)p.copyVerified(fromRoot(run.packageOut,record.path),fromRoot(run.publishDir,record.path),record)
  p.copyVerified(installer,path.join(run.publishDir,INSTALLER),installerDigest)
  const outputs=sorted([...expectedPayload,{path:INSTALLER,...installerDigest}])
  p.verifyInventory(run.publishDir,outputs)
  const manifest={
   schemaVersion:1,classification:p.CLASSIFICATION,releaseReady:false,nativeDefaultClosure:'notRun',
   git:{repository:'ybochuan/HealthDesk',commit,tree:treeId,trackedFiles:sourceRecords.length,sourceInventorySha256:sourceDigest,archive:archiveDigest},
   sourceInputs:locked,toolchain:tools.report,build:{target:p.TARGET,profile:'dev',rootFeatures:[],rootPackageIdSha256:p.sha(metadata.id),
    rootPackage:'healthdesk',rootVersion:metadata.version,artifact:'target/'+p.TARGET+'/debug/healthdesk.exe',fresh:false,
    npmCiExit:0,webBuildExit:0,metadataExit:0,cargoBuildExit:0,ocrGateExit:0,packagingExit:0,webView2ProbeExit:0,
    commands:{metadata:metadataArgs,build:buildArgs.map(a=>a===run.targetDir?'[independent target]':a)}},
   frontend:dist,models:modelRecords,onnxRuntime:ort,runtime:{file:'webview.exe',...runtimeDigest,signature:signed,reviewedDistribution:reviewedMedia.webView2,containerMachine:webViewContainerMachine,payloadArchitecture:'reviewedDistributionIdentityNotProvedByPEStub'},
   appExecutable:exeDigest,directML:dllDigest,crt:crtRecords,probe:{...probeDigest,cases:13},
   publication:{id:randomBytes(16).toString('hex'),state:'awaiting-post-move-verification',requiredReceipt:'publication-verified.json'},
   outputs,privateBuildLogs:p.inventory(logDir),installerContainerMachine,signatureOfInstaller:'notAssessed',installation:'notRun',externalReleaseAuthorization:'notAssessed',
   scope:'Build provenance is not code signing, native capability acceptance, installed runtime verification, or distribution approval.'
  }
  const manifestPath=path.join(run.publishDir,'build-provenance.json')
  writeExclusive(manifestPath,json(manifest))
  const finalInventory=sorted([...outputs,{path:'build-provenance.json',...p.digestFile(manifestPath)}])
  recheck();p.verifyInventory(run.packageOut,packageRecords)
  windowsPaths([run.publishDir,path.dirname(run.output)],env,repo)
  // .NET Directory.Move performs same-volume directory publication and fails if
  // the target already exists; no overwriting rename, no recursive cleanup.
  const receipt=p.publishNewDirectory(run.publishDir,run.output,finalInventory,(from,to)=>ps(`
    if(Test-Path -LiteralPath $d.destination){throw 'Destination already exists.'}
    [IO.Directory]::Move($d.source,$d.destination)
  `,{source:from,destination:to},env,repo),{quarantineDir:path.join(run.root,'unusable-publication')})
  console.log('Published default-feature verification candidate (not signed or installed):',run.output)
  console.log('Provenance SHA256:',receipt.manifestSha256)
  console.log('Retained private build/log directory:',run.root)
 }catch(error){
  if(error.state==='uncertain-unusable')console.error('Publication state: uncertain-unusable. Do not install or distribute the output. Quarantined:',error.quarantined)
  console.error('Candidate not approved. Private build/log directory retained:',run.root)
  throw error
 }
}
if(require.main===module){
 try{runDefaultCandidate(process.argv.slice(2))}catch(error){console.error(error.message);process.exitCode=1}
}
