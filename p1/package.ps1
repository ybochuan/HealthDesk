param([switch]$Verify, [string]$OutputDirectory)
$ErrorActionPreference='Stop'
$root=Split-Path $PSScriptRoot
$candidate=$PSBoundParameters.ContainsKey('OutputDirectory')
$out=Join-Path $PSScriptRoot 'out'
if($candidate){
 if([string]::IsNullOrWhiteSpace($OutputDirectory)){throw 'Provide an empty candidate output directory.'}
 $out=$ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputDirectory)
 if((Test-Path -LiteralPath $out) -and @(Get-ChildItem -LiteralPath $out -Force).Count){throw 'Candidate output directory must be empty.'}
}
$runtime=Join-Path $root '.p0\webview.exe'
$signature=Get-AuthenticodeSignature -LiteralPath $runtime
if($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notmatch 'Microsoft Corporation'){throw 'Provide the signed Microsoft WebView2 standalone x64 runtime.'}
$crt=Get-ChildItem "$env:VSINSTALLDIR\VC\Redist\MSVC\*\x64\Microsoft.VC*.CRT" -Directory | Sort-Object FullName -Descending | Select-Object -First 1
if(!$crt){throw 'Missing MSVC x64 redistributable'}
$bin=Join-Path $env:CARGO_TARGET_DIR 'debug'
node "$PSScriptRoot\check-ocr-release.cjs" "$bin\healthdesk.exe"
if($LASTEXITCODE){throw 'OCR payload verification failed.'}
New-Item -ItemType Directory -Force "$out\crt" | Out-Null
Copy-Item "$bin\healthdesk.exe" "$out\HealthDesk-P1.exe"
Copy-Item "$bin\DirectML.dll" $out
foreach($dll in 'msvcp140.dll','msvcp140_1.dll','vcruntime140.dll','vcruntime140_1.dll'){
 Copy-Item (Join-Path $crt.FullName $dll) "$out\crt"
}
$probe=Join-Path $out 'webview2-probe.exe'
& makensis.exe /V2 "/DHD_TEST_EXE=$probe" "$PSScriptRoot\webview2-runtime.test.nsi"
if($LASTEXITCODE){throw "NSIS detection test build failure $LASTEXITCODE"}
$process=Start-Process -WindowStyle Hidden -PassThru -Wait -FilePath $probe
if($process.ExitCode -ne 0){throw "WebView2 version test failure $($process.ExitCode)"}
Write-Output 'PASS: 13 WebView2 version cases'
$argsForNsis=@('/V2',"/DHD_OUT=$out")
$setup="$out\HealthDesk-P1-offline-x64.exe"
if($candidate){
 $argsForNsis+='/DHD_CANDIDATE'
 $setup="$out\HealthDesk-P2-candidate-x64.exe"
}
& makensis.exe @argsForNsis "$PSScriptRoot\offline.nsi"
if($LASTEXITCODE){throw "NSIS failure $LASTEXITCODE"}
Get-FileHash $setup | Format-List
if(!$Verify){return}
$process=Start-Process -WindowStyle Hidden -PassThru -Wait -FilePath $setup -ArgumentList '/S /VERIFYWEBVIEW2'
if($process.ExitCode -ne 0){throw 'This verification requires existing WebView2; use the clean offline checklist for missing-runtime acceptance.'}
$dest=Join-Path $root ('.p0\p1-install-'+[guid]::NewGuid().ToString('N'))
foreach($code in 0,11){
 $process=Start-Process -WindowStyle Hidden -PassThru -FilePath $setup -ArgumentList "/S /D=$dest"
 if(!$process.WaitForExit(120000) -or $process.ExitCode -ne $code){throw "Expected $code got $($process.ExitCode)"}
}
foreach($file in Get-Item "$out\HealthDesk-P1.exe","$out\DirectML.dll","$out\crt\*.dll"){
 if((Get-FileHash $file.FullName).Hash -ne (Get-FileHash (Join-Path $dest $file.Name)).Hash){throw 'Payload mismatch'}
}
Write-Output 'PASS: clean destination, duplicate blocked and matching installed binaries'
node "$PSScriptRoot\smoke.cjs" "$dest\HealthDesk-P1.exe"
if($LASTEXITCODE){throw 'Installed smoke failed'}
