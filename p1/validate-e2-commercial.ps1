# Windows E2 commercial-weather manual validation runner (PowerShell 7.5+).
# Plan is read-only and cross-platform. Build and Launch are separate, explicitly
# confirmed operations; a successful build or process spawn is NOT a provider pass.
# No credential, Host, arbitrary binary, URL, or health data parameter is supported.
# Do not use a real daily account/backup. Create synthetic HealthDesk account in the
# isolated UI; authorized project credentials, if testing is approved, enter via UI.
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$script:E2Baseline = '6d26ac795a9d12e6f7874c8358be57000a089196'
$script:E2Target = 'x86_64-pc-windows-msvc'
$script:E2Features = @('p4-weather-qweather-extended-candidate','p4-weatherapi-live-candidate')
$script:E2Checks = @(
    @{id='isolated-launch';instruction='Manually confirm this isolated debug window uses a newly created synthetic HealthDesk account; never restore or open a daily archive.'},
    @{id='candidate-capabilities';instruction='Check Settings and workbench expose only the five compiled commercial products and no official-warning/private/archive access.'},
    @{id='qweather-wincred';instruction='Only authorized project Host and Key entered directly in isolated Settings UI; verify local binding, no visible secret after save; not a link test.'},
    @{id='weatherapi-wincred';instruction='Only authorized project Key entered directly in isolated Settings UI; verify local binding, no visible secret after save; not a link test.'},
    @{id='quota-activation';instruction='Manually confirm installation-local first activation; read zero usage; no provider query.'},
    @{id='qweather-current';instruction='Only with explicit per-call fee/recipient approval, request current once; check typed result, source-valid time, attribution and exactly one local debit.'},
    @{id='qweather-hourly24';instruction='Only with explicit per-call approval, request hourly24 once; check actual partial coverage, timestamps, attribution and exactly one local debit.'},
    @{id='qweather-daily7';instruction='Only with explicit per-call approval, request daily7 once; check actual dates/coverage and no fabricated daily precipitation; exactly one local debit.'},
    @{id='qweather-airCurrent';instruction='Only with explicit per-call approval, request airCurrent once; check separate Chinese AQIs, undated source, null missing values; exactly one local debit.'},
    @{id='weatherapi-forecast3';instruction='Only with explicit per-call approval, request forecast3 once; check at most 3 actual dates, stale current hidden, attribution and exactly one local debit.'},
    @{id='cancel-and-replay';instruction='Cancel a locally prepared ticket before confirmation; verify no debit, no result or automatic retry. Never issue a separate network call just to test cancellation.'},
    @{id='source-pause-lock';instruction='Manually prepare, then switch source or pause/lock before confirming; verify old preview clears and no debit/network call; test OS lock and resume separately.'},
    @{id='credential-revoke';instruction='In isolated Settings explicitly revoke isolated credential bindings via UI; verify unavailable metadata and no queued request. Do not clean unrelated Windows Credential Manager entries.'},
    @{id='billing-reconciliation';instruction='User independently checks authorized supplier dashboards for actually incurred, approved test requests versus local debits. Record status only, never billing screenshots, account IDs or amounts.'}
)

function Deny-E2([string]$Code) { throw [InvalidOperationException]::new("HD-E2:$Code") }
function Test-Id([string]$Value) { return $Value -cmatch '^[0-9a-f]{32}$' }
function Test-Commit([string]$Value) { return $Value -cmatch '^[0-9a-f]{40}$' }
function Test-Hash([string]$Value) { return $Value -cmatch '^[0-9a-f]{64}$' }
function Format-Utc { return [DateTime]::UtcNow.ToString('yyyy-MM-ddTHH:mm:ss.fffZ',[Globalization.CultureInfo]::InvariantCulture) }
function New-Id { return [Guid]::NewGuid().ToString('N') }
function Has-ExactKeys($Object, [string[]]$Keys) {
    if ($Object -isnot [System.Collections.IDictionary] -or $Object.Count -ne $Keys.Count) { return $false }
    foreach ($k in $Keys) { if ($k -cnotin @($Object.Keys)) { return $false } }
    return $true
}
function Parse-E2Arguments([object[]]$Values) {
    $valueFlags = @('-Mode','-ExpectedCommit','-SourceRoot','-StageId','-RunId','-CheckId','-Outcome','-ErrorCode','-ExpectedReceiptHash')
    $switchFlags = @('-ConfirmBuild','-ConfirmInteractiveLaunch','-ConfirmManualObservation')
    $options = [Collections.Generic.Dictionary[string,string]]::new([StringComparer]::Ordinal)
    for ($i=0; $i -lt $Values.Length; $i++) {
        $flag = [string]$Values[$i]
        if (($flag -cnotin $valueFlags -and $flag -cnotin $switchFlags) -or $options.ContainsKey($flag)) { Deny-E2 'invalidArguments' }
        if ($flag -cin $switchFlags) { $options.Add($flag,'1'); continue }
        if (++$i -ge $Values.Length -or ([string]$Values[$i]).StartsWith('-')) { Deny-E2 'invalidArguments' }
        $value = [string]$Values[$i]
        if ($value.Length -eq 0 -or $value.Length -gt 1024) { Deny-E2 'invalidArguments' }
        $options.Add($flag,$value)
    }
    if (!$options.ContainsKey('-Mode') -or !$options.ContainsKey('-ExpectedCommit') -or !(Test-Commit $options['-ExpectedCommit'])) { Deny-E2 'invalidArguments' }
    $mode = $options['-Mode']
    $common = @('-Mode','-ExpectedCommit','-SourceRoot')
    $allowed = switch -CaseSensitive ($mode) {
        'Plan' { $common }
        'Build' { $common + '-ConfirmBuild' }
        'Launch' { $common + @('-StageId','-ExpectedReceiptHash','-ConfirmInteractiveLaunch') }
        'Record' { $common + @('-StageId','-RunId','-CheckId','-Outcome','-ErrorCode','-ExpectedReceiptHash','-ConfirmManualObservation') }
        default { Deny-E2 'invalidArguments' }
    }
    foreach ($k in $options.Keys) { if ($k -cnotin $allowed) { Deny-E2 'invalidArguments' } }
    foreach ($k in @('-StageId','-RunId')) { if ($options.ContainsKey($k) -and !(Test-Id $options[$k])) { Deny-E2 'invalidArguments' } }
    if ($mode -ceq 'Build' -and !$options.ContainsKey('-ConfirmBuild')) { Deny-E2 'missingConfirmation' }
    if ($mode -ceq 'Launch' -and !$options.ContainsKey('-ConfirmInteractiveLaunch')) { Deny-E2 'missingConfirmation' }
    if ($mode -ceq 'Record' -and !$options.ContainsKey('-ConfirmManualObservation')) { Deny-E2 'missingConfirmation' }
    if ($mode -cin @('Launch','Record') -and (!$options.ContainsKey('-StageId') -or !$options.ContainsKey('-ExpectedReceiptHash') -or !(Test-Hash $options['-ExpectedReceiptHash']))) { Deny-E2 'invalidArguments' }
    if ($mode -ceq 'Record') {
        foreach ($k in @('-RunId','-CheckId','-Outcome')) { if (!$options.ContainsKey($k)) { Deny-E2 'invalidArguments' } }
        if ($options['-CheckId'] -cnotin @($script:E2Checks.id) -or $options['-Outcome'] -cnotin @('pass','fail','blocked')) { Deny-E2 'invalidArguments' }
        if ($options.ContainsKey('-ErrorCode') -and ($options['-ErrorCode'] -cnotmatch '^[a-z][a-zA-Z]*\.[a-z][a-zA-Z]*$' -or $options['-Outcome'] -ceq 'pass')) { Deny-E2 'invalidArguments' }
    }
    return ,$options
}

# Do not inherit weather/AI keys, signing variables, GIT_DIR, RUSTFLAGS, user
# overrides, smoke IDs, WebView debugging options, npm tokens or arbitrary env.
# Only development/OS prerequisites needed for the specified child process.
function New-SafeEnvironment([bool]$ForLaunch=$false) {
    $envMap = [Collections.Generic.Dictionary[string,string]]::new([StringComparer]::OrdinalIgnoreCase)
    $names = @('PATH','PATHEXT','SYSTEMROOT','WINDIR','COMSPEC','OS','ProgramFiles','ProgramFiles(x86)','ProgramW6432',
        'ProgramData','CommonProgramFiles','CommonProgramFiles(x86)','CommonProgramW6432','USERPROFILE','USERNAME','USERDOMAIN',
        'LOCALAPPDATA','APPDATA','HOMEDRIVE','HOMEPATH','HOME','TEMP','TMP','TMPDIR','LANG','LC_ALL',
        'NUMBER_OF_PROCESSORS','PROCESSOR_ARCHITECTURE','PROCESSOR_IDENTIFIER','PROCESSOR_LEVEL','PROCESSOR_REVISION',
        'VSINSTALLDIR','VCINSTALLDIR','VCToolsInstallDir','VCToolsVersion','VisualStudioVersion','VSCMD_VER','VSCMD_ARG_TGT_ARCH',
        'VSCMD_ARG_HOST_ARCH','WindowsSdkDir','WindowsSDKVersion','UniversalCRTSdkDir','UCRTVersion','INCLUDE','LIB','LIBPATH',
        'RUSTUP_HOME','RUSTUP_TOOLCHAIN')
    foreach ($n in $names) {
        # RUSTUP_TOOLCHAIN must not select an arbitrary toolchain/build. Cargo uses explicit +stable-msvc.
        if ($n -ceq 'RUSTUP_TOOLCHAIN') { continue }
        if ($ForLaunch -and ($n -cin @('VSINSTALLDIR','VCINSTALLDIR','VCToolsInstallDir','VCToolsVersion','VisualStudioVersion','VSCMD_VER','VSCMD_ARG_TGT_ARCH','VSCMD_ARG_HOST_ARCH','WindowsSdkDir','WindowsSDKVersion','UniversalCRTSdkDir','UCRTVersion','INCLUDE','LIB','LIBPATH','RUSTUP_HOME'))) { continue }
        $v = [Environment]::GetEnvironmentVariable($n)
        if ($null -ne $v -and $v.Length -gt 0) { $envMap[$n]=$v }
    }
    $envMap['GIT_NO_REPLACE_OBJECTS']='1'
    $envMap['GIT_OPTIONAL_LOCKS']='0'
    $envMap['GIT_TERMINAL_PROMPT']='0'
    $envMap['POWERSHELL_TELEMETRY_OPTOUT']='1'
    return ,$envMap
}
function Find-Tool([string]$Name) {
    $tool = Get-Command -Name $Name -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
    if (!$tool -or ![IO.Path]::IsPathFullyQualified($tool.Source)) { Deny-E2 'missingTool' }
    return $tool.Source
}
function New-ProcessInfo([string]$Executable,[string[]]$Argv,[string]$Working,[System.Collections.IDictionary]$Overrides,[bool]$ForLaunch=$false) {
    $pi=[Diagnostics.ProcessStartInfo]::new()
    $pi.FileName=$Executable; $pi.WorkingDirectory=$Working; $pi.UseShellExecute=$false; $pi.CreateNoWindow=$true
    $pi.RedirectStandardOutput=$true; $pi.RedirectStandardError=$true
    foreach ($a in $Argv) { $pi.ArgumentList.Add($a) }
    $pi.Environment.Clear()
    $clean=New-SafeEnvironment $ForLaunch
    foreach ($k in $clean.Keys) { $pi.Environment[$k]=$clean[$k] }
    foreach ($k in $Overrides.Keys) { $pi.Environment[$k]=[string]$Overrides[$k] }
    return $pi
}
function Invoke-Tool([string]$Executable,[string[]]$Argv,[string]$Working,[bool]$Capture=$false,[System.Collections.IDictionary]$Overrides=@{}) {
    $p=[Diagnostics.Process]::new(); $p.StartInfo=New-ProcessInfo $Executable $Argv $Working $Overrides
    # git emits -z paths as raw UTF-8. A legacy console code page must not
    # transform or alias a Chinese path before the exact tree checks.
    if ($Capture -and [IO.Path]::GetFileNameWithoutExtension($Executable) -ieq 'git') {
        $p.StartInfo.StandardOutputEncoding = [Text.UTF8Encoding]::new($false,$true)
    }
    try {
        if (!$p.Start()) { Deny-E2 'toolFailed' }
        if ($Capture) { $stdout=$p.StandardOutput.ReadToEndAsync() }
        else { $stdout=$p.StandardOutput.BaseStream.CopyToAsync([IO.Stream]::Null) }
        $stderr=$p.StandardError.BaseStream.CopyToAsync([IO.Stream]::Null)
        $p.WaitForExit(); $output=$stdout.GetAwaiter().GetResult(); $null=$stderr.GetAwaiter().GetResult()
        return @{Exit=$p.ExitCode;Text=if($Capture){[string]$output}else{''}}
    } finally { $p.Dispose() }
}
function Checked-Tool([string]$Phase,[string]$Executable,[string[]]$Argv,[string]$Working,[System.Collections.IDictionary]$Overrides=@{}) {
    $r=Invoke-Tool $Executable $Argv $Working $false $Overrides
    if ($r.Exit -ne 0) { Deny-E2 $Phase }
}
function Full-Path([string]$Value) { return [IO.Path]::GetFullPath($Value).TrimEnd([IO.Path]::DirectorySeparatorChar,[IO.Path]::AltDirectorySeparatorChar) }
function Assert-PathChain([string]$Value,[bool]$Directory) {
    $item=Get-Item -LiteralPath $Value -Force -ErrorAction Stop
    if ([bool]$item.PSIsContainer -ne $Directory) { Deny-E2 'unsafePath' }
    while ($null -ne $item) {
        if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) { Deny-E2 'unsafePath' }
        if ($item -is [IO.DirectoryInfo]) { $item=$item.Parent }
        elseif ($item -is [IO.FileInfo]) { $item=$item.Directory }
        else { Deny-E2 'unsafePath' }
    }
}
function Same-Path([string]$A,[string]$B) {
    $comparison=if($IsWindows){[StringComparison]::OrdinalIgnoreCase}else{[StringComparison]::Ordinal}
    return [string]::Equals((Full-Path $A),(Full-Path $B),$comparison)
}
function Check-Checkout([string]$Source,[string]$Expected) {
    $root=Full-Path $Source
    Assert-PathChain $root $true
    $git=Find-Tool 'git'
    $t=Invoke-Tool $git @('rev-parse','--show-toplevel') $root $true
    if ($t.Exit -ne 0 -or !(Same-Path $root $t.Text.Trim())) { Deny-E2 'invalidCheckout' }
    # A replacement ref can make an unchanged SHA and a clean checkout refer
    # to different source bytes. Disable replacements for every Git child and
    # reject local replace refs or legacy grafts outright.
    $replace=Invoke-Tool $git @('for-each-ref','--format=%(refname)','refs/replace/') $root $true
    if ($replace.Exit -ne 0 -or $replace.Text.Trim().Length -ne 0) { Deny-E2 'replacedGitHistory' }
    $graft=Invoke-Tool $git @('rev-parse','--git-path','info/grafts') $root $true
    if ($graft.Exit -ne 0) { Deny-E2 'invalidCheckout' }
    $graftPath=$graft.Text.Trim()
    if (![IO.Path]::IsPathFullyQualified($graftPath)) { $graftPath=Join-Path $root $graftPath }
    if (Test-Path -LiteralPath $graftPath) { Deny-E2 'replacedGitHistory' }
    $head=Invoke-Tool $git @('rev-parse','--verify','HEAD^{commit}') $root $true
    if ($head.Exit -ne 0 -or $head.Text.Trim() -cne $Expected) { Deny-E2 'commitMismatch' }
    if ($Expected -cne $script:E2Baseline) {
        $base=Invoke-Tool $git @('merge-base','--is-ancestor',$script:E2Baseline,$Expected) $root
        if ($base.Exit -ne 0) { Deny-E2 'unknownBaseline' }
    }
    $status=Invoke-Tool $git @('status','--porcelain=v1','--untracked-files=all','--ignore-submodules=none') $root $true
    if ($status.Exit -ne 0 -or $status.Text.Length -ne 0) { Deny-E2 'dirtyCheckout' }
    $tree=Invoke-Tool $git @('rev-parse','--verify',"${Expected}^{tree}") $root $true
    $treeId=$tree.Text.Trim()
    if ($tree.Exit -ne 0 -or !(Test-Commit $treeId)) { Deny-E2 'invalidCheckout' }
    return @{root=$root;commit=$Expected;tree=$treeId;git=$git}
}
function New-Plan($Repo) {
    return [ordered]@{schemaVersion=1;kind='planOnly';commit=$Repo.commit;tree=$Repo.tree;target=$script:E2Target;features=$script:E2Features;configuration='debug';
        buildState='notRun';launchState='notRun';providerRequests='notRun';installation='none';
        buildPhases=@('verify known clean Git checkout','archive tracked source into new local temp stage and verify every Git blob/path before build','npm ci (locked dependencies)','frontend build','pinned OCR dependency download/check','cargo debug locked Windows MSVC build','hash candidate-only config, executable and adjacent DLLs; output receipt SHA-256 separately');
        launchPhases=@('verify independently retained Build receipt SHA-256, candidate-only config, and artifact hashes','generate fresh test ID and independent WebView profile','explicit interactive isolated UI launch only; no automated request');
        prerequisites=@('Windows x64 PowerShell 7.5+, normal user Visual Studio x64 Developer Shell, Node 24, Rust stable MSVC, Perl, existing WebView2, network for public build dependencies');
        provenance='Receipt hash cross-check detects accidental source/artifact substitution, not privileged same-user tampering or cryptographic code signing. Keep the Build receipt SHA separately. Full Git history must include the required E2 baseline.';
        manualChecks=@($script:E2Checks | ForEach-Object { [ordered]@{id=$_.id;state='notRun';instruction=$_.instruction} })}
}
function Require-Windows {
    if (!$IsWindows -or [Environment]::OSVersion.Platform -ne [PlatformID]::Win32NT -or ![Environment]::Is64BitOperatingSystem -or ![Environment]::Is64BitProcess) { Deny-E2 'windowsOnly' }
    if ([Runtime.InteropServices.RuntimeInformation]::OSArchitecture -ne [Runtime.InteropServices.Architecture]::X64) { Deny-E2 'windowsX64Only' }
    $identity=[Security.Principal.WindowsIdentity]::GetCurrent()
    try {
        $principal=[Security.Principal.WindowsPrincipal]::new($identity)
        if ($principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator) -or $identity.IsSystem) { Deny-E2 'normalUserOnly' }
    } finally { $identity.Dispose() }
}
function Get-TempRoot {
    $temp=Full-Path ([IO.Path]::GetTempPath())
    if ([IO.Path]::GetPathRoot($temp) -cnotmatch '^[a-zA-Z]:\\$') { Deny-E2 'unsafePath' }
    Assert-PathChain $temp $true
    return $temp
}
function Paths-Overlap([string]$A,[string]$B) {
    $a=Full-Path $A; $b=Full-Path $B; $sep=[IO.Path]::DirectorySeparatorChar
    $comparison=[StringComparison]::OrdinalIgnoreCase
    return [string]::Equals($a,$b,$comparison) -or $a.StartsWith($b+$sep,$comparison) -or $b.StartsWith($a+$sep,$comparison)
}
function Assert-IsolatedChild([string]$Target,[string]$Temp,$Repo) {
    if (!(Same-Path ([IO.Path]::GetDirectoryName($Target)) $Temp)) { Deny-E2 'unsafePath' }
    $local=[Environment]::GetFolderPath('LocalApplicationData'); $roam=[Environment]::GetFolderPath('ApplicationData')
    if (!$local -or !$roam) { Deny-E2 'unsafePath' }
    foreach ($protected in @($Repo.root,(Join-Path $local 'dev.healthdesk.desktop'),(Join-Path $roam 'dev.healthdesk.desktop'),(Join-Path $local 'Programs\HealthDesk-P1'))) {
        if (Paths-Overlap $Target $protected) { Deny-E2 'unsafePath' }
    }
}
function New-FreshDirectory([string]$Path) {
    if (Test-Path -LiteralPath $Path) { Deny-E2 'occupiedRoot' }
    # No -Force; an existing item, including a raced reparse point, must fail.
    Assert-PathChain ([IO.Path]::GetDirectoryName($Path)) $true
    # New-Item accepts a literal new Path and errors if it already exists; it has
    # no -LiteralPath parameter. Never pass -Force or reuse a previous directory.
    $null=New-Item -Path $Path -ItemType Directory -ErrorAction Stop
    Assert-PathChain $Path $true
    if (@(Get-ChildItem -Force -LiteralPath $Path).Count -ne 0) { Deny-E2 'occupiedRoot' }
}
function Stage-Path([string]$Id,[string]$Temp,$Repo) {
    if (!(Test-Id $Id)) { Deny-E2 'invalidArguments' }
    $p=Join-Path $Temp ("healthdesk-e2-validation-$Id")
    Assert-IsolatedChild $p $Temp $Repo; return $p
}
function Write-NewJson([string]$Path,$Value) {
    Assert-PathChain ([IO.Path]::GetDirectoryName($Path)) $true
    $bytes=[Text.UTF8Encoding]::new($false).GetBytes(($Value | ConvertTo-Json -Depth 16 -Compress))
    $f=[IO.FileStream]::new($Path,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::None)
    try { $f.Write($bytes,0,$bytes.Length); $f.Flush($true) } finally { $f.Dispose() }
}
function Read-Json([string]$Path) {
    Assert-PathChain $Path $false
    if ((Get-Item -LiteralPath $Path).Length -gt 1048576) { Deny-E2 'invalidReceipt' }
    return [IO.File]::ReadAllText($Path,[Text.UTF8Encoding]::new($false,$true)) | ConvertFrom-Json -AsHashtable -Depth 20 -DateKind String
}
function Get-Artifacts([string]$Stage) {
    $dir=Join-Path $Stage ('target/'+$script:E2Target+'/debug')
    Assert-PathChain $dir $true
    $exe=Join-Path $dir 'healthdesk.exe'
    Assert-PathChain $exe $false
    # The runtime DLLs must come from this isolated Cargo output, not a daily program.
    Assert-PathChain (Join-Path $dir 'DirectML.dll') $false
    $files=@(Get-ChildItem -LiteralPath $dir -Force -File | Where-Object {$_.Name -ieq 'healthdesk.exe' -or $_.Extension -ieq '.dll'} | Sort-Object Name)
    if ($files.Count -lt 2 -or $files.Count -gt 64) { Deny-E2 'invalidArtifacts' }
    $rows=@(foreach($f in $files){
        if ($f.Name -cnotmatch '^[A-Za-z0-9_.-]+\.(?:exe|dll)$') { Deny-E2 'invalidArtifacts' }
        Assert-PathChain $f.FullName $false
        [ordered]@{name=$f.Name;sha256=(Get-FileHash -LiteralPath $f.FullName -Algorithm SHA256).Hash.ToLowerInvariant()}
    })
    return ,$rows
}
function Match-Features($Value) {
    return $Value -is [array] -and $Value.Length -eq $script:E2Features.Length -and ($Value -join ',') -ceq ($script:E2Features -join ',')
}
# Derive a unique staged app identifier as defence-in-depth before Tauri creates
# the configured WebView. Explicit per-run WEBVIEW2_USER_DATA_FOLDER below is a
# second independent fence. Never alter the checked-out/daily Tauri configuration.
function New-CandidateConfig($Repo,[string]$Id) {
    if (!(Test-Id $Id)) { Deny-E2 'invalidArguments' }
    $r=Invoke-Tool $Repo.git @('show',"$($Repo.commit):p1/core/tauri.conf.json") $Repo.root $true
    if ($r.Exit -ne 0) { Deny-E2 'invalidCheckout' }
    $c=$r.Text | ConvertFrom-Json -AsHashtable -Depth 100 -DateKind String
    if ($c.identifier -cne 'dev.healthdesk.desktop' -or $c.bundle.active -ne $false -or @($c.app.windows).Count -ne 1 -or $c.app.windows[0].label -cne 'main' -or $c.app.windows[0].visible -ne $false -or ($c.Contains('plugins') -and $c.plugins.Contains('updater'))) { Deny-E2 'unexpectedTauriConfig' }
    $identifier="dev.healthdesk.weatheracceptance.run$Id"
    $c.identifier=$identifier;$c.productName='HealthDesk E2 Validation';$c.app.windows[0].title='HealthDesk - E2 Validation'
    $bytes=[Text.UTF8Encoding]::new($false).GetBytes(($c | ConvertTo-Json -Depth 100 -Compress))
    $hash=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes)).ToLowerInvariant()
    return @{identifier=$identifier;sha256=$hash;bytes=$bytes}
}
function Match-Stage($Manifest,[string]$Id,$Repo,$Artifacts,$Config) {
    if (!(Has-ExactKeys $Manifest @('schemaVersion','kind','stageId','commit','tree','target','features','configuration','builtAtUtc','artifacts','candidateIdentifier','configSha256')) -or $Manifest.schemaVersion -ne 1 -or $Manifest.kind -cne 'builtCandidate' -or $Manifest.stageId -cne $Id -or $Manifest.commit -cne $Repo.commit -or $Manifest.tree -cne $Repo.tree -or $Manifest.target -cne $script:E2Target -or $Manifest.configuration -cne 'debug' -or $Manifest.candidateIdentifier -cne $Config.identifier -or $Manifest.configSha256 -cne $Config.sha256 -or !(Match-Features $Manifest.features) -or $Manifest.builtAtUtc -cnotmatch '^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d\.\d{3}Z$' -or $Manifest.artifacts -isnot [array] -or $Manifest.artifacts.Length -ne $Artifacts.Length) { Deny-E2 'invalidReceipt' }
    for($i=0;$i -lt $Artifacts.Length;$i++){
        $row=$Manifest.artifacts[$i]
        if (!(Has-ExactKeys $row @('name','sha256')) -or !(Test-Hash $row.sha256) -or $row.name -cne $Artifacts[$i].name -or $row.sha256 -cne $Artifacts[$i].sha256) { Deny-E2 'artifactMismatch' }
    }
}
function Check-Stage([string]$Id,[string]$Temp,$Repo,[string]$ExpectedReceiptHash) {
    $stage=Stage-Path $Id $Temp $Repo; Assert-PathChain $stage $true
    $receiptPath=Join-Path $stage 'built.json'; Assert-PathChain $receiptPath $false
    if (!(Test-Hash $ExpectedReceiptHash) -or (Get-FileHash -LiteralPath $receiptPath -Algorithm SHA256).Hash.ToLowerInvariant() -cne $ExpectedReceiptHash) { Deny-E2 'receiptHashMismatch' }
    $manifest=Read-Json $receiptPath
    $artifacts=Get-Artifacts $stage
    $config=New-CandidateConfig $Repo $Id
    $configPath=Join-Path $stage 'src/p1/core/tauri.conf.json';Assert-PathChain $configPath $false
    if ((Get-FileHash -LiteralPath $configPath -Algorithm SHA256).Hash.ToLowerInvariant() -cne $config.sha256) { Deny-E2 'artifactMismatch' }
    Match-Stage $manifest $Id $Repo $artifacts $config
    return @{path=$stage;manifest=$manifest}
}
function Check-ArchiveTree($Repo) {
    $r=Invoke-Tool $Repo.git @('ls-tree','-r','-l','-z','--full-tree',$Repo.commit) $Repo.root $true
    if ($r.Exit -ne 0) { Deny-E2 'invalidCheckout' }
    $files=[Collections.Generic.Dictionary[string,object]]::new([StringComparer]::Ordinal)
    $dirs=[Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    $windowsNames=[Collections.Generic.Dictionary[string,string]]::new([StringComparer]::OrdinalIgnoreCase)
    [long]$total=0
    foreach ($entry in $r.Text.Split([char]0,[StringSplitOptions]::RemoveEmptyEntries)) {
        if ($entry -cnotmatch '^(100(?:644|755)) blob ([0-9a-f]{40}) +([0-9]+)\t(.+)$') { Deny-E2 'unsafeArchiveTree' }
        $mode=$Matches[1];$oid=$Matches[2];$length=[long]$Matches[3];$relative=$Matches[4]
        $total+=$length
        # This project has a small tracked source tree. Refuse unexpectedly large
        # or sparse archives rather than silently skip validation.
        if ($length -gt 134217728 -or $total -gt 536870912 -or $files.Count -ge 20000) { Deny-E2 'archiveTooLarge' }
        $parts=$relative.Split('/');$prefix=''
        for($i=0;$i -lt $parts.Length;$i++){
            $part=$parts[$i]
            if (!$part -or $part -cin @('.','..') -or $part -match '[<>:"\\|?*\x00-\x1f]' -or $part.EndsWith('.') -or $part.EndsWith(' ') -or $part -imatch '^(?:con|prn|aux|nul|com[1-9]|lpt[1-9])(?:\.|$)') { Deny-E2 'unsafeArchiveTree' }
            $prefix=if($prefix){$prefix+'/'+$part}else{$part}
            if ($windowsNames.ContainsKey($prefix)) {
                if ($windowsNames[$prefix] -cne $prefix -or $i -eq $parts.Length-1 -or $files.ContainsKey($prefix)) { Deny-E2 'unsafeArchiveTree' }
            } else { $windowsNames.Add($prefix,$prefix) }
            if ($i -lt $parts.Length-1) { $null=$dirs.Add($prefix) }
        }
        $files.Add($relative,@{oid=$oid;length=$length;mode=$mode})
    }
    if ($files.Count -eq 0) { Deny-E2 'invalidCheckout' }
    return @{files=$files;dirs=$dirs}
}
function Confirm-GitBlob([IO.FileInfo]$File,$Expected) {
    if ($File.Length -ne $Expected.length -or ($File.Attributes -band [IO.FileAttributes]::ReparsePoint)) { Deny-E2 'archiveMismatch' }
    if (!$IsWindows) {
        $mode=[IO.File]::GetUnixFileMode($File.FullName)
        if ([bool]($mode -band [IO.UnixFileMode]::UserExecute) -ne ($Expected.mode -ceq '100755')) { Deny-E2 'archiveMismatch' }
    }
    # Git SHA-1 blob identity includes the exact byte length and NUL-terminated
    # header; verify actual extracted bytes, not a worktree/filter/export view.
    $hash=[Security.Cryptography.IncrementalHash]::CreateHash([Security.Cryptography.HashAlgorithmName]::SHA1)
    $stream=[IO.FileStream]::new($File.FullName,[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::Read)
    try {
        if ($stream.Length -ne $Expected.length) { Deny-E2 'archiveMismatch' }
        $header=[Text.Encoding]::ASCII.GetBytes(('blob '+$Expected.length.ToString([Globalization.CultureInfo]::InvariantCulture)+[char]0))
        $hash.AppendData($header)
        $buf=[byte[]]::new(65536);[long]$read=0
        while(($n=$stream.Read($buf,0,$buf.Length)) -gt 0){
            $read+=$n
            if ($read -gt $Expected.length) { Deny-E2 'archiveMismatch' }
            $hash.AppendData($buf,0,$n)
        }
        if ($read -ne $Expected.length -or [Convert]::ToHexString($hash.GetHashAndReset()).ToLowerInvariant() -cne $Expected.oid) { Deny-E2 'archiveMismatch' }
    } finally { $stream.Dispose();$hash.Dispose() }
}
function Confirm-StagedTree([string]$Source,$Expected) {
    Assert-PathChain $Source $true
    $stack=[Collections.Generic.Stack[IO.DirectoryInfo]]::new();$stack.Push((Get-Item -LiteralPath $Source))
    $seenFiles=[Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    $seenDirs=[Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    while ($stack.Count -gt 0) {
        $dir=$stack.Pop()
        if ($dir.Attributes -band [IO.FileAttributes]::ReparsePoint) { Deny-E2 'archiveMismatch' }
        foreach ($entry in Get-ChildItem -Force -LiteralPath $dir.FullName) {
            if ($entry.Attributes -band [IO.FileAttributes]::ReparsePoint) { Deny-E2 'archiveMismatch' }
            $relative=[IO.Path]::GetRelativePath($Source,$entry.FullName).Replace([IO.Path]::DirectorySeparatorChar,'/')
            if ($entry -is [IO.DirectoryInfo]) {
                if (!$Expected.dirs.Contains($relative) -or !$seenDirs.Add($relative)) { Deny-E2 'archiveMismatch' }
                $stack.Push($entry)
            } elseif ($entry -is [IO.FileInfo]) {
                if (!$Expected.files.ContainsKey($relative) -or !$seenFiles.Add($relative)) { Deny-E2 'archiveMismatch' }
                Confirm-GitBlob $entry $Expected.files[$relative]
            } else { Deny-E2 'archiveMismatch' }
        }
    }
    if ($seenFiles.Count -ne $Expected.files.Count -or $seenDirs.Count -ne $Expected.dirs.Count) { Deny-E2 'archiveMismatch' }
}
function Invoke-Build($Options,$Repo,[string]$Temp) {
    Require-Windows
    if (!$Options.ContainsKey('-ConfirmBuild')) { Deny-E2 'missingConfirmation' }
    if ($env:VSCMD_ARG_TGT_ARCH -ine 'x64' -or !$env:VSINSTALLDIR) { Deny-E2 'developerShellRequired' }
    $id=New-Id; $stage=Stage-Path $id $Temp $Repo; New-FreshDirectory $stage
    Write-NewJson (Join-Path $stage 'staging.json') ([ordered]@{schemaVersion=1;kind='constructionNotComplete';stageId=$id;commit=$Repo.commit;createdAtUtc=(Format-Utc)})
    [Console]::Error.WriteLine("HD-E2:stage $id")
    $src=Join-Path $stage 'src'; New-FreshDirectory $src
    $expectedTree=Check-ArchiveTree $Repo
    $archive=Join-Path $stage 'source.tar'
    Checked-Tool 'archiveFailed' $Repo.git @('archive','--format=tar',"--output=$archive",$Repo.commit) $Repo.root
    Assert-PathChain $archive $false
    $tar=Join-Path ([Environment]::GetFolderPath('System')) 'tar.exe'; Assert-PathChain $tar $false
    Checked-Tool 'archiveFailed' $tar @('-xf',$archive,'-C',$src) $stage
    # Git archive honors private/global export attributes. They may cause omitted or
    # substituted blobs even with a clean correct commit; reject any difference
    # BEFORE transforming candidate config or executing archived project code.
    Confirm-StagedTree $src $expectedTree
    $web=Join-Path $src 'p1/web'; Assert-PathChain $web $true
    $core=Join-Path $src 'p1/core'; Assert-PathChain $core $true
    $candidate=New-CandidateConfig $Repo $id
    $cfg=Join-Path $core 'tauri.conf.json';Assert-PathChain $cfg $false
    [IO.File]::WriteAllBytes($cfg,$candidate.bytes)
    if ((Get-FileHash -LiteralPath $cfg -Algorithm SHA256).Hash.ToLowerInvariant() -cne $candidate.sha256) { Deny-E2 'artifactMismatch' }
    $node=Find-Tool 'node.exe'; $npmCmd=Find-Tool 'npm.cmd'
    $npm=Join-Path ([IO.Path]::GetDirectoryName($npmCmd)) 'node_modules/npm/bin/npm-cli.js'; Assert-PathChain $npm $false
    $cargo=Find-Tool 'cargo.exe'; $rustup=Find-Tool 'rustup.exe'; $null=Find-Tool 'perl.exe'
    $rustupHome=if($env:RUSTUP_HOME){Full-Path $env:RUSTUP_HOME}else{Join-Path ([Environment]::GetFolderPath('UserProfile')) '.rustup'}
    Assert-PathChain $rustupHome $true
    $pwsh=Join-Path $PSHOME 'pwsh.exe'; Assert-PathChain $pwsh $false
    $buildTemp=Join-Path $stage 'build-temp'; New-FreshDirectory $buildTemp
    $cargoHome=Join-Path $stage 'cargo-home'; New-FreshDirectory $cargoHome
    $npmCache=Join-Path $stage 'npm-cache'; New-FreshDirectory $npmCache
    $emptyNpm=Join-Path $stage 'empty.npmrc'; $emptyGlobalNpm=Join-Path $stage 'empty-global.npmrc'
    [IO.File]::WriteAllText($emptyNpm,''); [IO.File]::WriteAllText($emptyGlobalNpm,'')
    $buildEnv=@{TEMP=$buildTemp;TMP=$buildTemp;RUSTUP_HOME=$rustupHome;CARGO_HOME=$cargoHome;CARGO_TARGET_DIR=(Join-Path $stage 'target');npm_config_cache=$npmCache;npm_config_userconfig=$emptyNpm;npm_config_globalconfig=$emptyGlobalNpm}
    $toolchains=Invoke-Tool $rustup @('toolchain','list') $src $true $buildEnv
    if ($toolchains.Exit -ne 0 -or $toolchains.Text -cnotmatch '(?m)^stable-x86_64-pc-windows-msvc(?:\s|$)') { Deny-E2 'stableMsvcRequired' }
    $nodeVersion=Invoke-Tool $node @('--version') $web $true $buildEnv
    if ($nodeVersion.Exit -ne 0 -or $nodeVersion.Text.Trim() -cnotmatch '^v24\.\d+\.\d+$') { Deny-E2 'node24Required' }
    Checked-Tool 'npmInstallFailed' $node @($npm,'ci','--no-audit','--no-fund') $web $buildEnv
    Checked-Tool 'frontendBuildFailed' $node @($npm,'run','build') $web $buildEnv
    Checked-Tool 'ocrDependencyFailed' $pwsh @('-NoLogo','-NoProfile','-NonInteractive','-File',(Join-Path $src 'p1/fetch-ocr-models.ps1')) $src $buildEnv
    Checked-Tool 'nativeBuildFailed' $cargo @('+stable-x86_64-pc-windows-msvc','build','--locked','--manifest-path','p1/core/Cargo.toml','--target',$script:E2Target,'--features',($script:E2Features -join ',')) $src $buildEnv
    $artifacts=Get-Artifacts $stage
    $receipt=[ordered]@{schemaVersion=1;kind='builtCandidate';stageId=$id;commit=$Repo.commit;tree=$Repo.tree;target=$script:E2Target;features=$script:E2Features;configuration='debug';builtAtUtc=(Format-Utc);artifacts=$artifacts;candidateIdentifier=$candidate.identifier;configSha256=$candidate.sha256}
    $receiptPath=Join-Path $stage 'built.json';Write-NewJson $receiptPath $receipt
    # Return the independently retainable digest; do not accept a manifest and
    # hashes supplied only by the same mutable staging directory at launch.
    $receipt['receiptSha256']=(Get-FileHash -LiteralPath $receiptPath -Algorithm SHA256).Hash.ToLowerInvariant()
    # Stage remains for manual review and launch; no installer, daily mutation or cleanup.
    return $receipt
}
function New-LaunchEnvironment([string]$Temp,[string]$Id,[string]$WebView) {
    if (!(Test-Id $Id)) { Deny-E2 'invalidArguments' }
    return @{TEMP=$Temp;TMP=$Temp;HEALTHDESK_TEST_ID=$Id;HEALTHDESK_COMMERCIAL_WEATHER_CANDIDATE='1';HEALTHDESK_COMMERCIAL_WEATHER_INTERACTIVE='1';WEBVIEW2_USER_DATA_FOLDER=$WebView;
        LOCALAPPDATA=[Environment]::GetFolderPath('LocalApplicationData');APPDATA=[Environment]::GetFolderPath('ApplicationData');SYSTEMROOT=[Environment]::GetFolderPath('Windows');WINDIR=[Environment]::GetFolderPath('Windows');PATH=([Environment]::GetFolderPath('System')+';'+[Environment]::GetFolderPath('Windows'))}
}
function Invoke-Launch($Options,$Repo,[string]$Temp) {
    Require-Windows
    if (!$Options.ContainsKey('-ConfirmInteractiveLaunch')) { Deny-E2 'missingConfirmation' }
    $id=$Options['-StageId']; $expectedReceiptHash=$Options['-ExpectedReceiptHash']; $s=Check-Stage $id $Temp $Repo $expectedReceiptHash
    $run=New-Id
    $data=Join-Path $Temp ("healthdesk-e2e-$run");$wv=Join-Path $Temp ("healthdesk-e2e-$run-wv")
    Assert-IsolatedChild $data $Temp $Repo; Assert-IsolatedChild $wv $Temp $Repo
    New-FreshDirectory $data; New-FreshDirectory $wv
    $bin=Join-Path $s.path ('target/'+$script:E2Target+'/debug/healthdesk.exe')
    $envMap=New-LaunchEnvironment $Temp $run $wv
    # No CLI arguments, config script, automation, CDP port or notification click.
    # Native gate independently verifies explicit TEST_ID + commercial flag and data-root isolation.
    $proc=[Diagnostics.Process]::new();$proc.StartInfo=New-ProcessInfo $bin @() ([IO.Path]::GetDirectoryName($bin)) $envMap $true
    try {
        if (!$proc.Start()) { Deny-E2 'launchFailed' }
        $stdout=$proc.StandardOutput.BaseStream.CopyToAsync([IO.Stream]::Null)
        $stderr=$proc.StandardError.BaseStream.CopyToAsync([IO.Stream]::Null)
        $launch=[ordered]@{schemaVersion=1;kind='spawnedNotVerified';stageId=$id;runId=$run;commit=$Repo.commit;tree=$Repo.tree;features=$script:E2Features;startedAtUtc=(Format-Utc);providerRequests='notRunByTool';receiptSha256=$expectedReceiptHash}
        Write-NewJson (Join-Path $s.path "launch-$run.json") $launch
        # Print only the opaque run ID and safe receipt. GUI is controlled manually.
        $launch | ConvertTo-Json -Depth 10 -Compress
        $proc.WaitForExit(); $null=$stdout.GetAwaiter().GetResult();$null=$stderr.GetAwaiter().GetResult()
        Write-NewJson (Join-Path $s.path "exit-$run.json") ([ordered]@{schemaVersion=1;kind='processExitNotVerification';stageId=$id;runId=$run;exitCode=$proc.ExitCode;atUtc=(Format-Utc)})
        if ($proc.ExitCode -ne 0) { Deny-E2 'candidateExitNonzero' }
    } finally { $proc.Dispose() }
}
function New-Evidence($Launch,[string]$CheckId,[string]$Outcome,[string]$ErrorCode,[string[]]$Codes) {
    if ($CheckId -cnotin @($script:E2Checks.id) -or $Outcome -cnotin @('pass','fail','blocked') -or ($ErrorCode -and ($Outcome -ceq 'pass' -or $ErrorCode -cnotin $Codes))) { Deny-E2 'invalidObservation' }
    return [ordered]@{schemaVersion=1;kind='selfReportedManualObservation';stageId=$Launch.stageId;runId=$Launch.runId;commit=$Launch.commit;checkId=$CheckId;outcome=$Outcome;errorCode=if($ErrorCode){$ErrorCode}else{$null};reportedAtUtc=(Format-Utc);verifiedByTool=$false}
}
function Invoke-Record($Options,$Repo,[string]$Temp) {
    Require-Windows
    if (!$Options.ContainsKey('-ConfirmManualObservation')) { Deny-E2 'missingConfirmation' }
    $id=$Options['-StageId'];$run=$Options['-RunId'];$expectedReceiptHash=$Options['-ExpectedReceiptHash'];$s=Check-Stage $id $Temp $Repo $expectedReceiptHash
    $l=Read-Json (Join-Path $s.path "launch-$run.json")
    if (!(Has-ExactKeys $l @('schemaVersion','kind','stageId','runId','commit','tree','features','startedAtUtc','providerRequests','receiptSha256')) -or $l.schemaVersion -ne 1 -or $l.kind -cne 'spawnedNotVerified' -or $l.stageId -cne $id -or $l.runId -cne $run -or $l.commit -cne $Repo.commit -or $l.tree -cne $Repo.tree -or !(Match-Features $l.features) -or $l.providerRequests -cne 'notRunByTool' -or $l.receiptSha256 -cne $expectedReceiptHash) { Deny-E2 'invalidReceipt' }
    # Error-code evidence is checked against the exact source commit, never a
    # mutable staged registry, arbitrary free text, or raw provider response.
    $registry=Invoke-Tool $Repo.git @('show',"$($Repo.commit):docs/error-codes.json") $Repo.root $true
    if ($registry.Exit -ne 0) { Deny-E2 'invalidCheckout' }
    $codes=$registry.Text | ConvertFrom-Json -AsHashtable -Depth 20 -DateKind String
    $known=@($codes.codes | ForEach-Object {$_.code})
    $errorCode=if($Options.ContainsKey('-ErrorCode')){$Options['-ErrorCode']}else{''}
    $e=New-Evidence $l $Options['-CheckId'] $Options['-Outcome'] $errorCode $known
    $e['receiptSha256']=$expectedReceiptHash
    # Append-only observations; no hidden overwrite, free text or provider traces.
    Write-NewJson (Join-Path $s.path ("evidence-$run-$(New-Id).json")) $e
    return $e
}
function Invoke-E2([object[]]$Values) {
    if ($PSVersionTable.PSVersion -lt [Version]'7.5') { Deny-E2 'powershell75Required' }
    $options=Parse-E2Arguments $Values
    $mode=$options['-Mode']
    if ($mode -cne 'Plan') { Require-Windows }
    $source=if($options.ContainsKey('-SourceRoot')){$options['-SourceRoot']}else{Join-Path $PSScriptRoot '..'}
    $repo=Check-Checkout $source $options['-ExpectedCommit']
    if ($mode -ceq 'Plan') { New-Plan $repo | ConvertTo-Json -Depth 16 -Compress; return }
    $temp=Get-TempRoot
    switch -CaseSensitive ($mode) {
        'Build' { Invoke-Build $options $repo $temp | ConvertTo-Json -Depth 16 -Compress }
        'Launch' { Invoke-Launch $options $repo $temp }
        'Record' { Invoke-Record $options $repo $temp | ConvertTo-Json -Depth 16 -Compress }
    }
}
# Dot-sourcing exposes only pure helpers for synthetic contract tests. Running this
# file always parses the closed CLI and applies Windows, checkout and stage gates.
if ($MyInvocation.InvocationName -cne '.') {
    try { Invoke-E2 $args; exit 0 }
    catch {
        # Never print raw exceptions, invocation text, arguments, paths, stdout/stderr or secrets.
        $message=$_.Exception.Message
        if ($message -cnotmatch '^HD-E2:[A-Za-z]+$') { $message='HD-E2:internalFailure' }
        [Console]::Error.WriteLine($message); exit 1
    }
}
