$ErrorActionPreference='Stop'
$setup=Join-Path $PSScriptRoot 'out\HealthDesk-P0-offline-x64.exe'
$runtime='{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}'
$present=Get-ItemPropertyValue -Path "HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\$runtime","HKCU:\SOFTWARE\Microsoft\EdgeUpdate\Clients\$runtime" -Name pv -ErrorAction SilentlyContinue
if(!$present){throw 'This smoke test expects WebView2. Run the clean-machine installation separately.'}
$dir=Join-Path (Split-Path $PSScriptRoot) ('.p0\install-'+[guid]::NewGuid().ToString('N'))
function Test-ProbeInstall([int]$Expected){
 $p=Start-Process -WindowStyle Hidden -PassThru -FilePath $setup -ArgumentList "/S /D=$dir"
 if(!$p.WaitForExit(90000) -or $p.ExitCode -ne $Expected){throw "Installer exit code $($p.ExitCode), expected $Expected"}
}
Test-ProbeInstall 0
$exe=Join-Path $dir 'HealthDesk-P0.exe'
if((Get-FileHash $exe).Hash -ne (Get-FileHash "$PSScriptRoot\out\HealthDesk-P0.exe").Hash){throw 'Executable mismatch'}
Test-ProbeInstall 11
$before=$env:HD_P0_RESULT
try{
 $env:HD_P0_RESULT=Join-Path $dir 'result.json'
 $p=Start-Process -WindowStyle Hidden -PassThru -FilePath $exe
 if(!$p.WaitForExit(60000) -or $p.ExitCode -ne 0){throw 'Installed probe failed'}
 $report=Get-Content $env:HD_P0_RESULT -Raw -Encoding UTF8 | ConvertFrom-Json
 if(!$report.webview.ok -or $report.webview.layouts.Count -ne 6 -or $report.webview.external -ne 0 -or !$report.webview.missingBP -or !$report.webview.zoom -or $report.engine.snapshot.obs.Count -ne 3){throw 'Probe incomplete'}
 $report | Add-Member -Name installer -MemberType NoteProperty -Value @{sha256=(Get-FileHash $setup).Hash;existingRuntime=$present;install=0;repeat=11;payloadMatches=$true}
 [IO.File]::WriteAllText("$PSScriptRoot\evidence\installed.json",($report|ConvertTo-Json -Depth 12))
 Write-Output 'PASS: fresh directory, duplicate blocked, payload hash, installed WebView2 and SQLCipher'
}finally{$env:HD_P0_RESULT=$before}
