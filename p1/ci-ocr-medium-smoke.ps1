# CI-only wrapper; this file never enters the app or release packages.
param([string]$ExpectedAppSha256)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
Set-Location -LiteralPath $PSScriptRoot
$ids = @((& whoami.exe /groups /fo csv /nh) | ForEach-Object { [regex]::Matches($_, 'S-1-16-\d+') | ForEach-Object Value } | Sort-Object -Unique)
$principal = [Security.Principal.WindowsPrincipal]::new([Security.Principal.WindowsIdentity]::GetCurrent())
$elevated = $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
Write-Output ("OCR smoke child integrity=" + ($ids -join ',') + "; elevated=" + $elevated + "; session=" + (Get-Process -Id $PID).SessionId)
if ($ids.Count -ne 1 -or $ids[0] -ne 'S-1-16-8192' -or $elevated) {
  throw 'Expected non-elevated Medium integrity; refusing to start the smoke.'
}
$exe = Join-Path $PSScriptRoot '../app/healthdesk.exe'
if (!$ExpectedAppSha256 -or (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash -ne $ExpectedAppSha256) {
  throw 'Staged executable differs from the unchanged CI build.'
}
$env:HD_PLAYWRIGHT = Join-Path $PSScriptRoot '../playwright-core'
$env:HEALTHDESK_SMOKE_MODE = 'b-line'
$env:HEALTHDESK_D4 = '1'
# A writable screenshot directory is required, but only in this synthetic staging root.
New-Item -ItemType Directory -Path (Join-Path $PSScriptRoot 'out') -Force | Out-Null
Write-Output 'OCR Medium integrity and unchanged executable hash verified.'
& node --require (Join-Path $PSScriptRoot 'ci-settings-launch-observer.cjs') (Join-Path $PSScriptRoot 'smoke.cjs') $exe
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
