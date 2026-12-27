# D6 only: verify and stage real official tools/media for isolated candidate packaging.
function Get-D6MediaRelativePath([string]$Url) {
    $pattern='^https://msedge\.sf\.dl\.delivery\.mp\.microsoft\.com/filestreamingservice/files/([0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})/MicrosoftEdgeWebView2RuntimeInstallerX64\.exe$'
    if($Url -cnotmatch $pattern){throw 'D6 requires the exact official immutable Windows x64 WebView2 URL.'}
    return "x64/$($Matches[1])/MicrosoftEdgeWebView2RuntimeInstallerX64.exe"
}
function Assert-D6NsiMediaReference([string]$NsiText,[string]$ExpectedPath,[string[]]$ActualMediaPaths) {
    $m=[regex]::Matches($NsiText,'(?m)^!define INSTALLWEBVIEW2MODE "([^"]+)"\r?$')
    $p=[regex]::Matches($NsiText,'(?m)^!define WEBVIEW2INSTALLERPATH "([^"]+)"\r?$')
    if($m.Count -ne 1 -or $m[0].Groups[1].Value -cne 'offlineInstaller' -or $p.Count -ne 1){
        throw 'D6 resulting NSIS template did not specify exactly one offline installer.'
    }
    $expected=[IO.Path]::GetFullPath($ExpectedPath)
    if([IO.Path]::GetFullPath($p[0].Groups[1].Value) -ne $expected -or $ActualMediaPaths.Count -ne 1 -or
        [IO.Path]::GetFullPath($ActualMediaPaths[0]) -ne $expected){
        throw 'D6 resulting NSIS media reference or cache contents drifted.'
    }
}
function Assert-D6MediaIdentity([string]$MediaPath,$Evidence) {
    $null=Get-D6MediaRelativePath $Evidence.downloadUrl
    if($Evidence.fwlink -cne 'https://go.microsoft.com/fwlink/?linkid=2124701' -or
       $Evidence.sha256 -cnotmatch '^[a-f0-9]{64}$' -or $Evidence.size -lt 100000000 -or $Evidence.size -gt 500000000 -or
       $Evidence.signatureStatus -cne 'Valid' -or $Evidence.signerThumbprint -cnotmatch '^[A-Fa-f0-9]{40}$' -or
       $Evidence.installPerformed -ne $false){throw 'D6 malformed or non-test media evidence.'}
    $f=Get-Item -LiteralPath $MediaPath -ErrorAction Stop
    $s=Get-AuthenticodeSignature -LiteralPath $f.FullName
    if($f -isnot [IO.FileInfo] -or $f.Length -ne $Evidence.size -or
        (Get-FileHash -Algorithm SHA256 -LiteralPath $f.FullName).Hash.ToLowerInvariant() -ne $Evidence.sha256 -or
        $s.Status -ne 'Valid' -or $s.SignerCertificate.Subject -notmatch 'Microsoft Corporation' -or
        $s.SignerCertificate.Thumbprint -ne $Evidence.signerThumbprint -or
        $f.VersionInfo.FileVersion -cne $Evidence.fileVersion){
        throw 'D6 Microsoft media identity, SHA256, or signature did not match.'
    }
}
function Assert-D6Fwlink($Evidence) {
    $h=Invoke-WebRequest -Method Head -Uri 'https://go.microsoft.com/fwlink/?linkid=2124701' -MaximumRedirection 4 -TimeoutSec 20
    if($h.StatusCode -ne 200 -or $h.BaseResponse.RequestMessage.RequestUri.AbsoluteUri -cne $Evidence.downloadUrl -or
        [int64]$h.Headers['Content-Length'][0] -ne $Evidence.size){throw 'D6 official Microsoft media changed; separate review required.'}
}
function Initialize-D6BundlerInputs([string]$InputDirectory,[string]$TargetDirectory) {
    $inputPath=(Resolve-Path -LiteralPath $InputDirectory).Path
    $mediaEvidence=Join-Path $inputPath 'webview2-reviewed-input/media-evidence.json'
    $e=Get-Content -Raw -LiteralPath $mediaEvidence|ConvertFrom-Json
    $sourceMedia=Join-Path $inputPath 'webview2-reviewed-input/MicrosoftEdgeWebView2RuntimeInstallerX64.exe'
    Assert-D6MediaIdentity $sourceMedia $e
    Assert-D6Fwlink $e
    $archive=Join-Path $inputPath 'bundler-archives/nsis-3.11.zip'
    $dll=Join-Path $inputPath 'bundler-archives/nsis_tauri_utils.dll'
    if((Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash.ToLowerInvariant() -ne 'c7d27f780ddb6cffb4730138cd1591e841f4b7edb155856901cdf5f214394fa1' -or
       (Get-FileHash -LiteralPath $dll -Algorithm SHA256).Hash.ToLowerInvariant() -ne '5ba143b5db4a87d32d6e7802e033330aae56cbceabe0d1e3ba41948385ad4709'){
        throw 'D6 official NSIS artifacts did not match the pinned hashes.'
    }
    $cache=Join-Path $TargetDirectory '.tauri'
    if(Test-Path -LiteralPath $cache){throw 'D6 requires an empty isolated bundler cache.'}
    New-Item -ItemType Directory -Path $cache | Out-Null
    Expand-Archive -LiteralPath $archive -DestinationPath $cache
    $nsis=Join-Path $cache 'NSIS'
    Rename-Item -LiteralPath (Join-Path $cache 'nsis-3.11') -NewName 'NSIS'
    $plugin=Join-Path $nsis 'Plugins/x86-unicode/additional'
    New-Item -ItemType Directory -Path $plugin -Force | Out-Null
    Copy-Item -LiteralPath $dll -Destination $plugin
    $media=Join-Path $cache (Get-D6MediaRelativePath $e.downloadUrl)
    New-Item -ItemType Directory -Path (Split-Path -Parent $media) | Out-Null
    Copy-Item -LiteralPath $sourceMedia -Destination $media
    Assert-D6MediaIdentity $media $e
    return @{ Cache=$cache; Media=$media; Evidence=$e }
}
function Assert-D6BundlerOutput($D6,[string]$ReleaseDirectory) {
    $nsi=Join-Path $ReleaseDirectory 'nsis/x64/installer.nsi'
    $actual=@(Get-ChildItem -LiteralPath (Join-Path $D6.Cache 'x64') -Recurse -File | ForEach-Object FullName)
    Assert-D6NsiMediaReference (Get-Content -Raw -LiteralPath $nsi) $D6.Media $actual
    Assert-D6MediaIdentity $D6.Media $D6.Evidence
    $D6.Evidence|Add-Member -NotePropertyName nsisScriptSha256 -NotePropertyValue ((Get-FileHash -LiteralPath $nsi -Algorithm SHA256).Hash.ToLowerInvariant()) -Force
}

# Keep vendored MSVC OpenSSL source/object names below traditional MAX_PATH.
function Get-D6ShortWorkPath([string]$Root,[string]$Leaf) {
    if($Root -cnotmatch '^[A-Z]:\\HD-D6-[0-9]{8}$' -or $Leaf -cnotmatch '^hd-upd-[0-9a-f]{12}$'){
        throw 'D6 requires a dedicated drive-root short build directory and a generated work leaf.'
    }
    $work=[IO.Path]::GetFullPath((Join-Path $Root $Leaf))
    if(!$work.StartsWith($Root+[IO.Path]::DirectorySeparatorChar,[StringComparison]::OrdinalIgnoreCase) -or $work.Length -gt 45){
        throw 'D6 short path escaped the explicitly designated staging directory.'
    }
    return $work
}

function Clear-D6OrtOverrides {
    foreach($n in 'ORT_LIB_PATH','ORT_LIB_LOCATION','ORT_SKIP_DOWNLOAD','ORT_OFFLINE','CARGO_NET_OFFLINE','ORT_PREFER_DYNAMIC_LINK'){
        Remove-Item -LiteralPath "Env:$n" -ErrorAction SilentlyContinue
    }
}
function Get-D6ResumeWorkPath([string]$Root,[string]$Resume) {
    $leaf=Split-Path -Leaf $Resume
    $expected=Get-D6ShortWorkPath $Root $leaf
    if($Resume -ne $expected){throw 'D6 resume must name the exact generated short work directory, not an alias or traversal.'}
    return $expected
}
function Get-D6FileMap([string]$Directory,[string[]]$Exclude=@()) {
    $items=@(Get-ChildItem -LiteralPath $Directory -Force | Where-Object Name -notin $Exclude)
    $map=@{}
    foreach($item in $items){
        if($item.Attributes -band [IO.FileAttributes]::ReparsePoint){throw 'D6 source tree contains a reparse point.'}
        $files=if($item.PSIsContainer){Get-ChildItem -LiteralPath $item.FullName -Recurse -File -Force}else{$item}
        foreach($f in $files){
            if($f.Attributes -band [IO.FileAttributes]::ReparsePoint){throw 'D6 source file is a reparse point.'}
            $rel=[IO.Path]::GetRelativePath($Directory,$f.FullName)
            $map[$rel]=(Get-FileHash -LiteralPath $f.FullName -Algorithm SHA256).Hash
        }
    }
    return ,$map
}
function Assert-D6SameTree([string]$Source,[string]$Staged,[string[]]$Exclude=@()) {
    $a=Get-D6FileMap $Source $Exclude; $b=Get-D6FileMap $Staged $Exclude
    if($a.Count -ne $b.Count){throw 'D6 staged source file count changed before resume.'}
    foreach($key in $a.Keys){if(!$b.ContainsKey($key) -or $a[$key] -ne $b[$key]){throw 'D6 staged source content changed before resume.'}}
}
function Assert-D6OrtCache([string]$InputDirectory,[string]$MediaLockFile) {
    $r=(Get-Content -LiteralPath $MediaLockFile -Raw|ConvertFrom-Json).ort.review
    $expected=Join-Path $InputDirectory 'ort-cache'
    if($env:ORT_CACHE_DIR -ne $expected){throw 'D6 verified ORT cache not selected.'}
    foreach($n in 'ORT_LIB_PATH','ORT_LIB_LOCATION','ORT_SKIP_DOWNLOAD','ORT_OFFLINE','CARGO_NET_OFFLINE','ORT_PREFER_DYNAMIC_LINK'){
        if(Test-Path -LiteralPath "Env:$n"){throw 'D6 unexpected ORT override before build.'}
    }
    $dir=Join-Path $expected ("dfbin/x86_64-pc-windows-msvc/"+$r.archive.sha256)
    foreach($f in @(@{name='onnxruntime.lib';review=$r.staticLibrary},@{name='DirectML.dll';review=$r.directML})){
        $p=Join-Path $dir $f.name
        if((Get-Item -LiteralPath $p).Length -ne $f.review.size -or (Get-FileHash -LiteralPath $p -Algorithm SHA256).Hash.ToLowerInvariant() -ne $f.review.sha256){throw 'D6 ORT verified cache mismatch.'}
    }
}
function Assert-D6ResumeState([string]$Work,[string]$SourceCore,[string]$SourceWeb,[string]$SourceLock,[string]$Version,[string]$Endpoint,[string]$PublicKey,[string]$Inputs,[string]$ExpectedNativeSha256='') {
    $core=Join-Path $Work 'core';$web=Join-Path $Work 'web';$target=Join-Path $Work 'target'
    foreach($d in $Work,$core,$web,$target){ $item=Get-Item -LiteralPath $d -ErrorAction Stop;if(!$item.PSIsContainer -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)){throw 'D6 retained build directory not ordinary.'}}
    foreach($dir in 'src','icons','medical-reference','capabilities','models'){ Assert-D6SameTree (Join-Path $SourceCore $dir) (Join-Path $core $dir) }
    foreach($f in 'build.rs','tauri.conf.json','tauri.updater-candidate.conf.json'){
        if((Get-FileHash -LiteralPath (Join-Path $SourceCore $f) -Algorithm SHA256).Hash -ne (Get-FileHash -LiteralPath (Join-Path $core $f) -Algorithm SHA256).Hash){throw 'D6 staged native configuration changed.'}
    }
    $overlay=Get-Content -LiteralPath (Join-Path $SourceCore 'updater-candidate-deps.toml')
    $line="[target.'cfg(windows)'.dependencies]"
    $expected=@(Get-Content -LiteralPath (Join-Path $SourceCore 'Cargo.toml')|ForEach-Object{$_;if($_ -ceq $line){$overlay}}) -join "`n"
    $actual=@(Get-Content -LiteralPath (Join-Path $core 'Cargo.toml')) -join "`n"
    Assert-D6ManifestSemantic $expected $actual
    if((Get-FileHash -LiteralPath $SourceLock -Algorithm SHA256).Hash -ne (Get-FileHash -LiteralPath (Join-Path $core 'Cargo.lock') -Algorithm SHA256).Hash){throw 'D6 candidate lock changed before resume.'}
    Assert-D6SameTree $SourceWeb $web @('dist','node_modules')
    if(!(Test-Path -LiteralPath (Join-Path $web 'dist/index.html') -PathType Leaf)){throw 'D6 retained frontend build unavailable.'}
    $cfg=Get-Content -LiteralPath (Join-Path $Work 'build.json') -Raw|ConvertFrom-Json
    if($cfg.version -cne $Version -or $cfg.plugins.updater.pubkey -cne $PublicKey -or @($cfg.plugins.updater.endpoints).Count -ne 1 -or $cfg.plugins.updater.endpoints[0] -cne $Endpoint -or $cfg.bundle.useLocalToolsDir -ne $true){throw 'D6 retained signed-channel configuration changed.'}
    $release=Join-Path $target 'x86_64-pc-windows-msvc/release'
    Assert-D6RetainedRelease $release $ExpectedNativeSha256
    $cache=Join-Path $target '.tauri'
    $e=Get-Content -Raw -LiteralPath (Join-Path $Inputs 'webview2-reviewed-input/media-evidence.json')|ConvertFrom-Json
    $media=Join-Path $cache (Get-D6MediaRelativePath $e.downloadUrl)
    $actual=@(Get-ChildItem -LiteralPath (Join-Path $cache 'x64') -Recurse -File|ForEach-Object FullName)
    if($actual.Count -ne 1 -or $actual[0] -ne $media){throw 'D6 retained Microsoft media cache changed.'}
    Assert-D6MediaIdentity $media $e
    Assert-D6Fwlink $e
    $plugin=Join-Path $cache 'NSIS/Plugins/x86-unicode/additional/nsis_tauri_utils.dll'
    $makensis=Join-Path $cache 'NSIS/makensis.exe'
    $approved=Join-Path $Inputs 'bundler-archives/expanded/nsis-3.11/makensis.exe'
    if((Get-FileHash -LiteralPath $plugin -Algorithm SHA256).Hash.ToLowerInvariant() -ne '5ba143b5db4a87d32d6e7802e033330aae56cbceabe0d1e3ba41948385ad4709' -or
       (Get-FileHash -LiteralPath $makensis -Algorithm SHA256).Hash -ne (Get-FileHash -LiteralPath $approved -Algorithm SHA256).Hash){throw 'D6 retained NSIS cache identity changed.'}
    return @{ Cache=$cache; Media=$media; Evidence=$e }
}

# Tauri 2.12.0 may reformat Cargo.toml and turn tauri-build="2" into an equivalent
# inline table with explicitly empty features. Compare parsed TOML, not raw formatting.
function Assert-D6ManifestSemantic([string]$Expected,[string]$Actual,[switch]$PassThru) {
    $payload=@{expected=$Expected;actual=$Actual}|ConvertTo-Json -Compress
    $parser=@"
import sys,json,tomllib,hashlib
p=json.load(sys.stdin)
a,b=(tomllib.loads(p[k]) for k in ("expected","actual"))
for d in (a,b):
    deps=d.get("build-dependencies",{})
    if deps.get("tauri-build")=="2":
        deps["tauri-build"]={"version":"2","features":[]}
if a!=b:
    sys.exit(7)
print(hashlib.sha256(json.dumps(a,sort_keys=True,separators=(",",":"),ensure_ascii=True).encode()).hexdigest())
"@
    $h=$payload|& python.exe -c $parser
    if($LASTEXITCODE -ne 0 -or $h -cnotmatch '^[a-f0-9]{64}$'){throw 'D6 manifest semantic content changed after Tauri normalization.'}
    if($PassThru){return $h}
}

function Assert-D6RetainedRelease([string]$Release,[string]$ExpectedNativeSha256) {
    if(Test-Path -LiteralPath (Join-Path $Release 'bundle/nsis')){throw 'D6 resume refuses pre-existing installer output.'}
    $approved=Join-Path $Release 'HealthDesk-Updater-Candidate.exe'
    $alternate=Join-Path $Release 'healthdesk.exe'
    if($ExpectedNativeSha256){
        if($ExpectedNativeSha256 -cnotmatch '^[a-f0-9]{64}$' -or !(Test-Path -LiteralPath $approved -PathType Leaf) -or (Test-Path -LiteralPath $alternate) -or
            (Get-FileHash -LiteralPath $approved -Algorithm SHA256).Hash.ToLowerInvariant() -ne $ExpectedNativeSha256){
            throw 'D6 bundle-only recovery requires the one exact frozen native EXE.'
        }
    } elseif((Test-Path -LiteralPath $approved) -or (Test-Path -LiteralPath $alternate)){
        throw 'D6 native-stage resume only accepts failure before app executable creation.'
    }
}
