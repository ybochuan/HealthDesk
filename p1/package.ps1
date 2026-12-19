param([switch]$Verify)
$ErrorActionPreference='Stop'
$root=Split-Path $PSScriptRoot
$out=Join-Path $PSScriptRoot 'out'
$runtime=Join-Path $root '.p0\webview.exe'
$signature=Get-AuthenticodeSignature -LiteralPath $runtime
if($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notmatch 'Microsoft Corporation'){throw 'Provide the signed Microsoft WebView2 standalone x64 runtime.'}
$crt=Get-ChildItem "$env:VSINSTALLDIR\VC\Redist\MSVC\*\x64\Microsoft.VC*.CRT" -Directory | Sort-Object FullName -Descending | Select-Object -First 1
if(!$crt){throw 'Missing MSVC x64 redistributable'}
$bin=Join-Path $env:CARGO_TARGET_DIR 'debug'
New-Item -ItemType Directory -Force "$out\crt" | Out-Null
Copy-Item "$bin\healthdesk.exe" "$out\HealthDesk-P1.exe"
Copy-Item "$bin\DirectML.dll" $out
foreach($dll in 'msvcp140.dll','msvcp140_1.dll','vcruntime140.dll','vcruntime140_1.dll'){
 Copy-Item (Join-Path $crt.FullName $dll) "$out\crt"
}
& makensis.exe /V2 "$PSScriptRoot\offline.nsi"
if($LASTEXITCODE){throw "NSIS failure $LASTEXITCODE"}
$setup="$out\HealthDesk-P1-offline-x64.exe"
Get-FileHash $setup | Format-List
if(!$Verify){return}
$guid='{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}'
if(!(Get-ItemPropertyValue -Path "HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\$guid","HKCU:\SOFTWARE\Microsoft\EdgeUpdate\Clients\$guid" -Name pv -ErrorAction SilentlyContinue)){throw 'Verification expects existing WebView2'}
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
