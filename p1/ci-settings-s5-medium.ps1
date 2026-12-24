# CI only: verified Medium integrity; isolated synthetic smoke processes.
param([string]$ExpectedAppSha256)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
Set-Location -LiteralPath $PSScriptRoot
$ids = @((& whoami.exe /groups /fo csv /nh) | ForEach-Object { [regex]::Matches($_, 'S-1-16-\d+') | ForEach-Object Value } | Sort-Object -Unique)
$principal = [Security.Principal.WindowsPrincipal]::new([Security.Principal.WindowsIdentity]::GetCurrent())
$elevated = $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
Write-Output ("S5 smoke integrity=" + ($ids -join ',') + "; elevated=" + $elevated + "; session=" + (Get-Process -Id $PID).SessionId)
if ($ids.Count -ne 1 -or $ids[0] -ne 'S-1-16-8192' -or $elevated) { throw 'Expected ordinary non-elevated Medium integrity' }
$exe = Join-Path $PSScriptRoot '../app/healthdesk.exe'
if (!$ExpectedAppSha256 -or (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash -ne $ExpectedAppSha256) { throw 'Staged executable differs from validated build' }
Write-Output "S5 executable SHA256=$ExpectedAppSha256"
$env:HD_PLAYWRIGHT = Join-Path $PSScriptRoot '../playwright-core'
New-Item -ItemType Directory -Path (Join-Path $PSScriptRoot 'out') -Force | Out-Null
$mode = Get-Content -LiteralPath (Join-Path $PSScriptRoot 'ci-s5-mode.txt') -Raw
if ($mode -cnotin @('default','candidate')) { throw 'Invalid or missing explicit S5 stage mode' }
Write-Output "S5 child stage mode=$mode SHA256=$ExpectedAppSha256"
$cases = if ($mode -ceq 'candidate') {
  @(@{name='authorized-b2';mode='b2';flags=@{}},@{name='authorized-safety';mode='safety-card';flags=@{}})
} else {
  @(
    @{name='settings';mode='settings-center';flags=@{}},
    @{name='D4';mode='b-line';flags=@{HEALTHDESK_D4='1'}},
    @{name='D2';mode='b-line';flags=@{HEALTHDESK_D2='1'}},
    @{name='C1';mode='b-line';flags=@{HEALTHDESK_C1='1'}},
    @{name='C2';mode='b-line';flags=@{HEALTHDESK_C2='1'}},
    @{name='C3';mode='b-line';flags=@{HEALTHDESK_C3='1'}},
    @{name='C4';mode='b-line';flags=@{HEALTHDESK_C4='1'}},
    @{name='P2-D5';mode='p2-week';flags=@{HEALTHDESK_D5='1'}},
    @{name='D5-family';mode='d5-week';flags=@{}},
    @{name='routine-alert';mode='routine-alert';flags=@{}},
    @{name='dose';mode='dose';flags=@{}},
    @{name='base-b-line';mode='b-line';flags=@{}},
    @{name='disabled-b2';mode='b2';flags=@{HEALTHDESK_B2_DEFAULT='1'}}
  )
}
$expectedCases = if ($mode -ceq 'candidate') { 2 } else { 13 }
if ($cases.Count -ne $expectedCases) { throw 'S5 stage case count mismatch' }
$failed=@()
foreach ($case in $cases) {
 $env:HEALTHDESK_SMOKE_MODE=$case.mode
 foreach ($key in $case.flags.Keys) { Set-Item "Env:$key" $case.flags[$key] }
 & node (Join-Path $PSScriptRoot 'smoke.cjs') $exe
 $code=$LASTEXITCODE
 foreach ($key in $case.flags.Keys) { Remove-Item "Env:$key" -ErrorAction SilentlyContinue }
 Write-Output "S5 native case=$($case.name) exit=$code"
 if ($code -ne 0) { $failed += $case.name }
}
if ($failed.Count) { throw ('Native smoke failures: '+($failed -join ', ')) }
Write-Output "PASS S5 native mode=$mode $($cases.Count) isolated smoke cases"
