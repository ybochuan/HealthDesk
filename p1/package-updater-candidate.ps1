#Requires -Version 7.2
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Version,
    [Parameter(Mandatory)][string]$OutputDirectory,
    [string]$CandidateLock,
    [string]$D6VerifiedInputs,
    [string]$D6BuildRoot,
    [string]$D6ResumeWork,
    [string]$D6BundleOnlySha256
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
if (!$IsWindows -or [Runtime.InteropServices.RuntimeInformation]::OSArchitecture -ne 'X64') {
    throw 'Build the updater candidate on Windows x64.'
}
if ($Version -cnotmatch '^(0|[1-9][0-9]{0,4})\.(0|[1-9][0-9]{0,4})\.(0|[1-9][0-9]{0,4})\z' -or
    ($Version.Split('.') | Where-Object { [int]$_ -gt 65535 })) {
    throw 'Provide a three-part numeric version (each field 0 through 65535).'
}

$endpoint = $env:HEALTHDESK_APP_UPDATE_ENDPOINT
$uri = $null
if ($endpoint -cnotmatch '^https://[a-zA-Z0-9.-]+(:[0-9]{1,5})?(/[a-zA-Z0-9._~-]+)+\z' -or
    ![Uri]::TryCreate($endpoint, [UriKind]::Absolute, [ref]$uri) -or
    $uri.HostNameType -ne [UriHostNameType]::Dns -or $uri.IsLoopback -or
    $endpoint -match '(^|/)\.\.?(/|$)') {
    throw 'Set HEALTHDESK_APP_UPDATE_ENDPOINT to the fixed staging HTTPS manifest URL (DNS host, no credentials, query, substitutions, or fragment).'
}
$publicKey = ([string]$env:HEALTHDESK_APP_UPDATE_PUBLIC_KEY).Trim()
try {
    if ($publicKey -cnotmatch '^[A-Za-z0-9+/]+={0,2}\z') { throw 'invalid key text' }
    $null = [Convert]::FromBase64String($publicKey)
} catch {
    throw 'Set HEALTHDESK_APP_UPDATE_PUBLIC_KEY to the contents of the staging Tauri .pub file, not its path.'
}
$privateKey = $env:TAURI_SIGNING_PRIVATE_KEY
$privatePassword = $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD
if ([string]::IsNullOrWhiteSpace($privateKey)) {
    throw 'Provide the separate staging signer through TAURI_SIGNING_PRIVATE_KEY.'
}

$keyFile = Get-Item -LiteralPath $privateKey -ErrorAction SilentlyContinue
$signingInput = if ($keyFile -is [IO.FileInfo]) { $keyFile.FullName } else { $privateKey }

$output = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputDirectory)
if (Test-Path -LiteralPath $output) { throw 'Use a new, nonexistent output directory.' }
if (!$env:VSINSTALLDIR) { throw 'Start from a Visual Studio x64 Developer PowerShell.' }
$crt = Get-ChildItem -Path (Join-Path $env:VSINSTALLDIR 'VC/Redist/MSVC/*/x64/Microsoft.VC*.CRT') -Directory |
    Sort-Object -Property @{Expression = { [version]$_.Parent.Parent.Name }} -Descending |
    Select-Object -First 1
if (!$crt) { throw 'The MSVC x64 redistributable was not found.' }
$crtFiles = 'msvcp140.dll', 'msvcp140_1.dll', 'vcruntime140.dll', 'vcruntime140_1.dll'
foreach ($dll in $crtFiles) {
    if (!(Test-Path -LiteralPath (Join-Path $crt.FullName $dll) -PathType Leaf)) { throw "Missing MSVC x64 $dll." }
}

function Write-Config($value, $path) {
    $value | ConvertTo-Json -Depth 12 | Set-Content -LiteralPath $path -Encoding utf8NoBOM
}

$sourceCore = Join-Path $PSScriptRoot 'core'
$sourceWeb = Join-Path $PSScriptRoot 'web'
$sourceLock = Join-Path $sourceCore 'Cargo.lock'
if ($PSBoundParameters.ContainsKey('CandidateLock')) {
    $sourceLock = (Get-Item -LiteralPath $CandidateLock).FullName
}
$target = 'x86_64-pc-windows-msvc'
$previousTarget = $env:CARGO_TARGET_DIR
$previousPublicKey = $env:HEALTHDESK_APP_UPDATE_PUBLIC_KEY
# Stage a separate project and target tree; the daily manifest, lock and outputs stay untouched.
$leaf = 'hd-upd-' + [guid]::NewGuid().ToString('N').Substring(0, 12)
if ($PSBoundParameters.ContainsKey('D6BuildRoot') -or $PSBoundParameters.ContainsKey('D6VerifiedInputs') -or $PSBoundParameters.ContainsKey('D6ResumeWork') -or $PSBoundParameters.ContainsKey('D6BundleOnlySha256')) {
    if (!$D6BuildRoot -or !$D6VerifiedInputs) { throw 'D6 short root and verified inputs must be specified together.' }
    if (!$PSBoundParameters.ContainsKey('CandidateLock')) { throw 'D6 requires the explicitly frozen candidate lock.' }
    $d6LockSha256 = (Get-FileHash -LiteralPath $sourceLock -Algorithm SHA256).Hash
    if ($D6BundleOnlySha256 -and !$D6ResumeWork) { throw 'D6 bundle-only requires an exact retained short work.' }
    . (Join-Path $PSScriptRoot 'd6-bundler-inputs.ps1')
    $work = Get-D6ShortWorkPath $D6BuildRoot $leaf
    $rootItem = Get-Item -LiteralPath $D6BuildRoot -ErrorAction Stop
    if (!$rootItem.PSIsContainer -or ($rootItem.Attributes -band [IO.FileAttributes]::ReparsePoint) -or
        $rootItem.FullName -ne $D6BuildRoot -or
        (Get-Content -LiteralPath (Join-Path $D6BuildRoot 'D6-staging.marker') -Raw).Trim() -cne 'HealthDesk D6 isolated packaging'){
        throw 'D6 short root not an explicitly prepared ordinary staging directory.'
    }
    if ($D6ResumeWork) {
        $work = Get-D6ResumeWorkPath $D6BuildRoot $D6ResumeWork
    } elseif (Test-Path -LiteralPath $work) { throw 'D6 work path unexpectedly exists.' }
} else {
    $work = [IO.Path]::GetFullPath((Join-Path $sourceCore ('target/' + $leaf)))
}
if ($output -eq $work -or $output.StartsWith($work + [IO.Path]::DirectorySeparatorChar, [StringComparison]::OrdinalIgnoreCase)) {
    throw 'Choose an output directory outside the temporary build tree.'
}
$core = Join-Path $work 'core'
$web = Join-Path $work 'web'
$flavor = Join-Path $core 'tauri.updater-candidate.conf.json'
if (!$D6ResumeWork) { New-Item -ItemType Directory -Path $core, $web | Out-Null }
$built = $false
try {
    $env:CARGO_TARGET_DIR = Join-Path $work 'target'
    $env:HEALTHDESK_APP_UPDATE_PUBLIC_KEY = $publicKey
    # Do not pass signing credentials to the frontend build or Cargo build scripts.
    $env:TAURI_SIGNING_PRIVATE_KEY = $null
    $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = $null
    $d6 = $null
    if ($PSBoundParameters.ContainsKey('D6VerifiedInputs')) {
        if ($D6ResumeWork) {
            $d6 = Assert-D6ResumeState $work $sourceCore $sourceWeb $sourceLock $Version $endpoint $publicKey $D6VerifiedInputs $D6BundleOnlySha256
        } else { $d6 = Initialize-D6BundlerInputs $D6VerifiedInputs $env:CARGO_TARGET_DIR }
    }

    $tauriVersion = & cargo tauri --version
    if ($LASTEXITCODE -ne 0 -or $tauriVersion -ne 'tauri-cli 2.12.0') {
        throw 'Install the pinned Tauri CLI: cargo install tauri-cli --version 2.12.0 --locked.'
    }

    $buildConfig = Join-Path $work 'build.json'
    $cargoLock = Join-Path $core 'Cargo.lock'
    $checkOcr = Join-Path $work 'check-ocr-release.cjs'
    if (!$D6ResumeWork) {
    $buildConfig = Join-Path $work 'build.json'
    $cfg = @{
        version = $Version
        plugins = @{ updater = @{ endpoints = @($endpoint); pubkey = $publicKey } }
    }
    if ($d6) { $cfg.bundle = @{ useLocalToolsDir = $true } }
    Write-Config $cfg $buildConfig

    foreach ($item in 'src', 'icons', 'medical-reference', 'capabilities', 'Cargo.toml', 'build.rs',
            'tauri.conf.json', 'tauri.updater-candidate.conf.json') {
        Copy-Item -LiteralPath (Join-Path $sourceCore $item) -Destination $core -Recurse
    }
    if (Test-Path -LiteralPath (Join-Path $sourceCore 'models') -PathType Container) {
        Copy-Item -LiteralPath (Join-Path $sourceCore 'models') -Destination $core -Recurse
    }
    Get-ChildItem -LiteralPath $sourceWeb -Force |
        Where-Object { $_.Name -notin 'dist', 'node_modules' } |
        Copy-Item -Destination $web -Recurse

    $cargoManifest = Join-Path $core 'Cargo.toml'
    $cargoLock = Join-Path $core 'Cargo.lock'
    Copy-Item -LiteralPath $sourceLock -Destination $cargoLock
    $windowsDeps = "[target.'cfg(windows)'.dependencies]"
    $manifest = Get-Content -LiteralPath $cargoManifest
    if (@($manifest -ceq $windowsDeps).Count -ne 1) { throw 'Expected one Windows dependency table in Cargo.toml.' }
    $overlay = Get-Content -LiteralPath (Join-Path $sourceCore 'updater-candidate-deps.toml')
    $manifest | ForEach-Object {
        $_
        if ($_ -ceq $windowsDeps) { $overlay }
    } | Set-Content -LiteralPath $cargoManifest -Encoding utf8NoBOM

    $fetchModels = Join-Path $work 'fetch-ocr-models.ps1'
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'fetch-ocr-models.ps1') -Destination $fetchModels
    & $fetchModels
    $checkOcr = Join-Path $work 'check-ocr-release.cjs'
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'check-ocr-release.cjs') -Destination $checkOcr
    Push-Location $web
    try {
        & npm.cmd ci --ignore-scripts --no-audit --no-fund
        if ($LASTEXITCODE -ne 0) { throw 'Frontend npm ci failed.' }
        & npm.cmd run build
        if ($LASTEXITCODE -ne 0) { throw 'Frontend build failed.' }
    } finally {
        Pop-Location
    }

    }

    Push-Location $core
    try {
        $metadataArgs = @('metadata', '--format-version', '1', '--filter-platform', $target, '--features', 'app-updater')
        if ($PSBoundParameters.ContainsKey('CandidateLock')) { $metadataArgs += '--locked' }
        & cargo @metadataArgs | Out-Null
        if ($LASTEXITCODE -ne 0) { throw 'Candidate dependency resolution failed.' }

        if (!$D6BundleOnlySha256) {
            & cargo tauri build --ci --target $target --features app-updater --config $flavor --config $buildConfig --no-bundle -- --locked
            if ($LASTEXITCODE -ne 0) { throw 'Candidate native build failed.' }
        } else {
            Write-Host 'D6 bundle-only resume: exact original frozen native EXE; no rebuild.'
        }

        $release = Join-Path $env:CARGO_TARGET_DIR "$target/release"
        $directML = Join-Path $release 'DirectML.dll'
        if (!(Test-Path -LiteralPath $directML -PathType Leaf)) { throw 'The candidate release build did not supply DirectML.dll.' }
        # The Tauri CLI may leave the Cargo name or the configured bundle name.
        # This target is fresh; validate every eligible executable before bundling.
        $executables = @(@('HealthDesk-Updater-Candidate.exe', 'healthdesk.exe') |
            ForEach-Object { Join-Path $release $_ } | Where-Object { Test-Path -LiteralPath $_ -PathType Leaf })
        if (!$executables.Count) { throw 'The candidate release build did not supply its executable.' }
        foreach ($exe in $executables) {
            & node.exe $checkOcr $exe
            if ($LASTEXITCODE -ne 0) { throw 'Candidate OCR payload verification failed.' }
        }
        # Tauri bundles from the candidate core directory. Stage resources there:
        # its resource iterator must not interpret a drive-qualified DLL path.
        $runtimeDir = Join-Path $core 'bundle-runtime'
        if ($D6BundleOnlySha256) {
            $expectedFiles=@('DirectML.dll')+$crtFiles
            $actualFiles=@(Get-ChildItem -LiteralPath $runtimeDir -Force)
            if($actualFiles.Count -ne $expectedFiles.Count -or @($actualFiles|Where-Object {$_.PSIsContainer -or $_.Name -notin $expectedFiles}).Count){throw 'D6 retained runtime resource set changed.'}
            foreach($dll in $expectedFiles){
                $original=if($dll -eq 'DirectML.dll'){$directML}else{Join-Path $crt.FullName $dll}
                if((Get-FileHash -LiteralPath $original -Algorithm SHA256).Hash -ne (Get-FileHash -LiteralPath (Join-Path $runtimeDir $dll) -Algorithm SHA256).Hash){throw 'D6 retained runtime resource changed.'}
            }
        } else {
            New-Item -ItemType Directory -Path $runtimeDir | Out-Null
            Copy-Item -LiteralPath $directML -Destination $runtimeDir
            foreach ($dll in $crtFiles) {
                Copy-Item -LiteralPath (Join-Path $crt.FullName $dll) -Destination $runtimeDir
            }
        }
        $resources = @{}
        foreach ($dll in (@('DirectML.dll') + $crtFiles)) {
            $resources["bundle-runtime/$dll"] = $dll
        }
        $bundleConfig = Join-Path $work 'bundle.json'
        if ($D6BundleOnlySha256) {
            $existing=(Get-Content -LiteralPath $bundleConfig -Raw|ConvertFrom-Json -AsHashtable)
            if($existing.Count -ne 1 -or $existing.bundle.Count -ne 1 -or $existing.bundle.resources.Count -ne $resources.Count){throw 'D6 retained bundle configuration changed.'}
            foreach($key in $resources.Keys){if($existing.bundle.resources[$key] -cne $resources[$key]){throw 'D6 retained bundle resource mapping changed.'}}
        } else {
            Write-Config @{ bundle = @{ resources = $resources } } $bundleConfig
        }

        if ($d6) { Assert-D6Fwlink $d6.Evidence }
        $env:TAURI_SIGNING_PRIVATE_KEY = $signingInput
        $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = $privatePassword
        $wrongKey = $false
        & cargo tauri bundle --ci --target $target --features app-updater --config $flavor --config $buildConfig --config $bundleConfig -v 2>&1 |
            ForEach-Object {
                # Tauri CLI 2.12.0 emits this warning but still exits 0 on a key-ID mismatch.
                if ("$_" -match 'does not match the public key') { $wrongKey = $true }
                Write-Host "$_"
            }
        if ($LASTEXITCODE -ne 0 -or $wrongKey) { throw 'Candidate bundling or updater signing failed.' }
        if ($d6) { Assert-D6BundlerOutput $d6 $release }
    } finally {
        Pop-Location
    }

    $nsis = Join-Path $release 'bundle/nsis'
    $installers = @(Get-ChildItem -LiteralPath $nsis -Filter '*-setup.exe' -File)
    if ($installers.Count -ne 1 -or $installers[0].Length -le 0 -or $installers[0].Length -gt 512MB -or $installers[0].Name -cnotlike "*_${Version}_x64-setup.exe") {
        throw 'Expected exactly one nonempty candidate NSIS installer at most 512 MiB with the requested x64 version.'
    }
    $installer = $installers[0]
    $signature = Get-Item -LiteralPath ($installer.FullName + '.sig')
    $signatureText = (Get-Content -LiteralPath $signature.FullName -Raw).Trim()
    if (!$signatureText) { throw 'Missing updater signature.' }
    $installerUrl = [Uri]::new($uri, [Uri]::EscapeDataString($installer.Name)).AbsoluteUri
    $latest = @{
        version = $Version
        notes = 'Windows updater candidate only'
        platforms = @{ 'windows-x86_64' = @{ url = $installerUrl; signature = $signatureText } }
    }

    # The explicit D6 lock must remain byte-identical through packaging.
    if ($d6) {
        if ((Get-FileHash -LiteralPath $sourceLock -Algorithm SHA256).Hash -ne $d6LockSha256 -or
            (Get-FileHash -LiteralPath $cargoLock -Algorithm SHA256).Hash -ne $d6LockSha256) {
            throw 'D6 candidate lock changed before publication.'
        }
    }
    New-Item -ItemType Directory -Path $output | Out-Null
    Copy-Item -LiteralPath $installer.FullName, $signature.FullName -Destination $output
    $publishedLock = Join-Path $output 'Cargo.updater-candidate.lock'
    Copy-Item -LiteralPath $cargoLock -Destination $publishedLock
    $latestPath = Join-Path $output 'latest.json'
    Write-Config $latest $latestPath
    if ($d6) { Write-Config $d6.Evidence (Join-Path $output 'D6-media-evidence.json') }
    Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $output $installer.Name), (Join-Path $output $signature.Name), $latestPath, $publishedLock
    $built = $true
} finally {
    $env:CARGO_TARGET_DIR = $previousTarget
    $env:HEALTHDESK_APP_UPDATE_PUBLIC_KEY = $previousPublicKey
    $env:TAURI_SIGNING_PRIVATE_KEY = $privateKey
    $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = $privatePassword
    if ($built) { Remove-Item -LiteralPath $work -Recurse -Force }
    else { Write-Warning "Candidate work directory retained for diagnostics: $work" }
}
