$ErrorActionPreference='Stop'
$helper=Join-Path $PSScriptRoot 'd6-bundler-inputs.ps1'
if (!(Test-Path -LiteralPath $helper -PathType Leaf)){throw 'D6 media verification behavior is not implemented.'}
. $helper
$n=0
function Expect-Reject([scriptblock]$Action) { $rejected=$false;try { & $Action | Out-Null }catch{$rejected=$true};if(!$rejected){throw 'Expected rejection'};$script:n++ }
function Expect-True([bool]$Condition){if(!$Condition){throw 'Expected true'};$script:n++}
$guid='dce095bb-66f3-4fd6-b0f0-fe4592ee7bc4'
$url="https://msedge.sf.dl.delivery.mp.microsoft.com/filestreamingservice/files/$guid/MicrosoftEdgeWebView2RuntimeInstallerX64.exe"
Expect-True ((Get-D6MediaRelativePath $url) -eq "x64/$guid/MicrosoftEdgeWebView2RuntimeInstallerX64.exe")
Expect-Reject {Get-D6MediaRelativePath 'https://example.test/MicrosoftEdgeWebView2RuntimeInstallerX64.exe'}
Expect-Reject {Get-D6MediaRelativePath ($url+'?other=true')}
Expect-Reject {Get-D6MediaRelativePath ($url.Replace('X64.exe','X86.exe'))}
$p='D:\d6-fixture\.tauri\x64\'+$guid+'\MicrosoftEdgeWebView2RuntimeInstallerX64.exe'
$s=@"
!define INSTALLWEBVIEW2MODE "offlineInstaller"
!define WEBVIEW2INSTALLERPATH "$p"
"@
Assert-D6NsiMediaReference $s $p @($p);$n++
Expect-Reject {Assert-D6NsiMediaReference ($s.Replace('offlineInstaller','downloadBootstrapper')) $p @($p)}
Expect-Reject {Assert-D6NsiMediaReference ($s.Replace($guid,'different')) $p @($p)}
Expect-Reject {Assert-D6NsiMediaReference ($s+"`n"+$s) $p @($p)}
Expect-Reject {Assert-D6NsiMediaReference $s $p @($p,'D:\other.exe')}
Expect-Reject {Assert-D6NsiMediaReference $s $p @()}
Expect-True ((Get-D6ShortWorkPath 'D:\HD-D6-20261227' 'hd-upd-123456789abc') -eq 'D:\HD-D6-20261227\hd-upd-123456789abc')
Expect-Reject {Get-D6ShortWorkPath 'D:\HealthDesk' 'hd-upd-123456789abc'}
Expect-Reject {Get-D6ShortWorkPath 'D:\HD-D6-20261227\..\Other' 'hd-upd-123456789abc'}
Expect-Reject {Get-D6ShortWorkPath 'D:\HD-D6-20261227' '..\Other'}
# Empty inherited values are not the same as absent overrides to ort-sys.
$env:ORT_LIB_PATH=''
$env:ORT_LIB_LOCATION='synthetic'
$env:ORT_CACHE_DIR='synthetic-cache'
Clear-D6OrtOverrides
Expect-True (!(Test-Path Env:ORT_LIB_PATH))
Expect-True (!(Test-Path Env:ORT_LIB_LOCATION))
Expect-True ($env:ORT_CACHE_DIR -eq 'synthetic-cache')
Expect-True ((Get-D6ResumeWorkPath 'D:\HD-D6-20261227' 'D:\HD-D6-20261227\hd-upd-123456789abc') -eq 'D:\HD-D6-20261227\hd-upd-123456789abc')
Expect-Reject {Get-D6ResumeWorkPath 'D:\HD-D6-20261227' 'D:\Other\hd-upd-123456789abc'}
Expect-Reject {Get-D6ResumeWorkPath 'D:\HD-D6-20261227' 'D:\HD-D6-20261227\hd-upd-123456789abc\..\hd-upd-123456789abc'}
$original="[build-dependencies]`ntauri-build='2'"
$rewritten="[build-dependencies]`ntauri-build = {version='2', features=[]}"
Assert-D6ManifestSemantic $original $rewritten; $n++
Expect-Reject {Assert-D6ManifestSemantic $original ($rewritten.Replace("'2'","'3'"))}
Expect-Reject {Assert-D6ManifestSemantic $original ($rewritten.Replace('features=[]',"features=['test']"))}
$fixture=Join-Path ([IO.Path]::GetTempPath()) ('hd-d6-bundle-fixture-'+[guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $fixture|Out-Null
$fake=Join-Path $fixture 'HealthDesk-Updater-Candidate.exe'
$other=Join-Path $fixture 'healthdesk.exe'
try{
    Assert-D6RetainedRelease $fixture ''; $n++
    [IO.File]::WriteAllText($fake,'synthetic fixture not executable')
    $h=(Get-FileHash -LiteralPath $fake -Algorithm SHA256).Hash.ToLowerInvariant()
    Assert-D6RetainedRelease $fixture $h; $n++
    Expect-Reject {Assert-D6RetainedRelease $fixture ('0'*64)}
    Expect-Reject {Assert-D6RetainedRelease $fixture ''}
    [IO.File]::WriteAllText($other,'synthetic other file')
    Expect-Reject {Assert-D6RetainedRelease $fixture $h}
}finally{
    foreach($f in $fake,$other){ if(Test-Path -LiteralPath $f){Remove-Item -LiteralPath $f} }
    Remove-Item -LiteralPath $fixture
}
$tokens=$null;$errors=$null
$ast=[Management.Automation.Language.Parser]::ParseFile((Join-Path $PSScriptRoot 'package-updater-candidate.ps1'),[ref]$tokens,[ref]$errors)
$assignments=@($ast.FindAll({
    param($node)
    $node -is [Management.Automation.Language.AssignmentStatementAst] -and
        $node.Left.Extent.Text -ceq '$d6' -and
        $node.Right.Extent.Text.Trim() -ceq 'Initialize-D6BundlerInputs $D6VerifiedInputs $env:CARGO_TARGET_DIR'
},$true))
Expect-True ($assignments.Count -eq 1)
Write-Output "D6 media, path, ORT, manifest, exact recovery and fresh entry checks: $n/29"