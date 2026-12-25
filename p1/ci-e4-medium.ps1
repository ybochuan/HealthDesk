# CI only: verified Medium integrity; isolated synthetic smoke processes.
param([string]$ExpectedAppSha256)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
Set-Location -LiteralPath $PSScriptRoot
$ids = @((& whoami.exe /groups /fo csv /nh) | ForEach-Object { [regex]::Matches($_, 'S-1-16-\d+') | ForEach-Object Value } | Sort-Object -Unique)
$principal = [Security.Principal.WindowsPrincipal]::new([Security.Principal.WindowsIdentity]::GetCurrent())
$elevated = $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
Write-Output ("E4 smoke integrity=" + ($ids -join ',') + "; elevated=" + $elevated + "; session=" + (Get-Process -Id $PID).SessionId)
if ($ids.Count -ne 1 -or $ids[0] -ne 'S-1-16-8192' -or $elevated) { throw 'Expected ordinary non-elevated Medium integrity' }
$exe = Join-Path $PSScriptRoot '../app/healthdesk.exe'
if (!$ExpectedAppSha256 -or (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash -ne $ExpectedAppSha256) { throw 'Staged executable differs from validated build' }
Write-Output "E4 executable SHA256=$ExpectedAppSha256"
$env:HD_PLAYWRIGHT = Join-Path $PSScriptRoot '../playwright-core'
New-Item -ItemType Directory -Path (Join-Path $PSScriptRoot 'out') -Force | Out-Null
# E4 hosted smoke only. Explicit mode/flow matches; no supplier calls, installation or physical OS claims.
$cases = @(
    @{name='I01-settings';mode='settings-center';flow='settingsCenterNativeFlow';flags=@{}},
    @{name='I01-default-P4';mode='p4-settings-default';flow='p4SettingsNativeFlow';flags=@{}},
    @{name='I02-P2-D5';mode='p2-week';flow='weekFlow';flags=@{HEALTHDESK_D5='1'}},
    @{name='I02-D5-family';mode='d5-week';flow='d5WeekFlow';flags=@{}},
    @{name='I03-D4';mode='b-line';flow='bLineFlow';flags=@{HEALTHDESK_D4='1'}},
    @{name='I04-family-backup';mode='family-backup';flow='familyBackupFlow';flags=@{}},
    @{name='I04-reference';mode='reference-display';flow='referenceDisplayFlow';flags=@{}},
    @{name='I04-reminder';mode='reminder';flow='reminderFlow';flags=@{}}
)
if ($cases.Count -ne 8) { throw 'E4 case count mismatch' }
$failed=@()
foreach ($case in $cases) {
 $env:HEALTHDESK_SMOKE_MODE=$case.mode
 foreach ($key in $case.flags.Keys) { Set-Item "Env:$key" $case.flags[$key] }
 $output = @(& node (Join-Path $PSScriptRoot 'smoke.cjs') $exe 2>&1)
 $code=$LASTEXITCODE
 $output | ForEach-Object { Write-Output $_ }
 $markers = @($output | ForEach-Object { $_.ToString() } | Where-Object { $_ -cmatch '^HD_SMOKE_PASS ' })
 $matched = $false
 if ($markers.Count -eq 1) {
   try {
     $mark = $markers[0].Substring('HD_SMOKE_PASS '.Length) | ConvertFrom-Json -ErrorAction Stop
     $matched = $mark.mode -ceq $case.mode -and $mark.flow -ceq $case.flow
   } catch { $matched = $false }
 }
 foreach ($key in $case.flags.Keys) { Remove-Item "Env:$key" -ErrorAction SilentlyContinue }
 Write-Output "E4 native case=$($case.name) exit=$code"
 if ($code -ne 0 -or !$matched) { $failed += $case.name }
}
if ($failed.Count) { throw ('Native smoke failures: '+($failed -join ', ')) }
Write-Output "PASS E4 hosted Medium-integrity $($cases.Count) isolated smoke cases"
