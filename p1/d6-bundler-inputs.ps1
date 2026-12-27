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
