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
Write-Output "D6 media and NSIS contract synthetic checks: $n/10"