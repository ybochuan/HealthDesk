# Run in a fresh PowerShell 7 STA process with the x64 WebView2 .NET SDK directory.
param([Parameter(Mandatory)][string]$Sdk)
$ErrorActionPreference="Stop"
if ([Threading.Thread]::CurrentThread.ApartmentState -ne 'STA') {throw "Requires STA"}
Add-Type -AssemblyName System.Windows.Forms
$Sdk=(Resolve-Path -LiteralPath $Sdk).Path
$folder=(Resolve-Path "$PSScriptRoot/../../../.p0/hk2").Path
$userData=Join-Path (Split-Path $folder) ("hk2-profile-"+[guid]::NewGuid())
Add-Type -Path "$Sdk/Microsoft.Web.WebView2.Core.dll"
Add-Type -Path "$Sdk/Microsoft.Web.WebView2.WinForms.dll"
Add-Type -ReferencedAssemblies System.Windows.Forms,System.Windows.Forms.Primitives,System.ComponentModel.Primitives -TypeDefinition @"
public sealed class HkFixtureForm : System.Windows.Forms.Form {
  protected override bool ShowWithoutActivation { get { return true; } }
}
"@
$form=New-Object HkFixtureForm
$form.ShowInTaskbar=$false
$form.Opacity=0
$form.AutoScaleMode='None'
$view=New-Object Microsoft.Web.WebView2.WinForms.WebView2
$view.Dock='None'
$form.Controls.Add($view)
function Wait-HkTask($task){
  $watch=[Diagnostics.Stopwatch]::StartNew()
  while(!$task.IsCompleted){
    [Windows.Forms.Application]::DoEvents()
    Start-Sleep -Milliseconds 10
    if($watch.Elapsed.TotalSeconds -gt 30){throw "WebView2 timeout"}
  }
  $task.GetAwaiter().GetResult()
}
function Test-HkScript([string]$script){
  $result=Wait-HkTask ($view.CoreWebView2.ExecuteScriptAsync($script))
  if($result -ne "true"){throw "WebView2 assertion failed: $script"}
}
$oldPath=$env:Path
try{
  $env:Path="$Sdk/runtimes/win-x64/native;$oldPath"
  $form.Show()
  $options=[Microsoft.Web.WebView2.Core.CoreWebView2EnvironmentOptions]::new("--disable-background-networking",$null,$null,$false,$null)
  $environment=Wait-HkTask ([Microsoft.Web.WebView2.Core.CoreWebView2Environment]::CreateAsync($null,$userData,$options))
  $null=Wait-HkTask ($view.EnsureCoreWebView2Async($environment))
  $core=$view.CoreWebView2
  $core.Settings.IsGeneralAutofillEnabled=$false
  $core.Settings.IsPasswordAutosaveEnabled=$false
  $core.add_NavigationCompleted({param($sender,$evt) $script:navigation=$evt})
  foreach($size in @(@(1920,1080,1),@(1440,900,1),@(1280,720,1),@(853,480,1),@(1280,720,2))){
    $view.Size=New-Object Drawing.Size($size[0],$size[1])
    $script:navigation=$null
    $core.Navigate(([Uri](Join-Path $folder "index.html")).AbsoluteUri)
    $timer=[Diagnostics.Stopwatch]::StartNew()
    while(!$script:navigation){
      [Windows.Forms.Application]::DoEvents()
      Start-Sleep -Milliseconds 10
      if($timer.Elapsed.TotalSeconds -gt 20){throw "Navigation timeout"}
    }
    if(!$script:navigation.IsSuccess){throw "Navigation failed"}
    $view.ZoomFactor=$size[2]
    Test-HkScript "document.querySelectorAll('[data-domain]').length===8"
    Test-HkScript "document.querySelector('[data-domain=metrics]').click(), true"
    Test-HkScript "document.querySelectorAll('[data-id]').length===33"
    Test-HkScript "window.dispatchEvent(new Event('hk-fail-next'))"
    Test-HkScript "document.querySelector('[data-id=bp]').click(), true"
    Test-HkScript "document.querySelector('[role=alert]')!==null && !document.querySelector('article')"
    Test-HkScript "document.querySelector('[role=alert] button').click(),true"
    Test-HkScript "document.activeElement.dataset.id==='bp'"
    Test-HkScript "document.querySelector('[data-id=bp]').click(),true"
    Test-HkScript "document.querySelector('article').textContent.includes('mmHg')"
    Test-HkScript "document.querySelector('[data-theme]').click(),document.querySelector('[data-language]').click(),true"
    Test-HkScript "document.querySelector('.dark[lang=en]')!==null"
    Test-HkScript "document.querySelector('details summary').click(),true"
    Test-HkScript "document.querySelector('details').open"
    Test-HkScript "[document.documentElement,...document.querySelectorAll('main,header,article')].every(e=>e.scrollWidth<=e.clientWidth+1)"
    Test-HkScript "window.dispatchEvent(new Event('hk-reset'))"
    Test-HkScript "document.querySelector('article')===null && document.querySelector('input').value===''"
    Test-HkScript "document.querySelector('[data-domain=sexual]').click(),true"
    Test-HkScript "document.querySelector('[data-id=demo-privacy]').click(),true"
    Test-HkScript "document.querySelector('article')!==null"
    Test-HkScript "window.dispatchEvent(new Event('pagehide'))"
    Test-HkScript "document.querySelector('article')===null && !localStorage.length && !sessionStorage.length"
    Test-HkScript "(()=>{let q=document.querySelector('input');q.value='xueya';q.dispatchEvent(new Event('input'));return true})()"
    Test-HkScript "document.querySelector('[data-id=bp]').click(),true"
    Test-HkScript "document.querySelector('article')!==null"
    Test-HkScript "window.dispatchEvent(new Event('hk-withdraw'))"
    Test-HkScript "document.querySelector('[role=alert]')!==null && !document.querySelector('article,input,[data-id]')"
    $viewport=Wait-HkTask ($core.ExecuteScriptAsync("[innerWidth,innerHeight,devicePixelRatio]"))
    $actual=ConvertFrom-Json $viewport
    if($view.ZoomFactor -ne $size[2] -or $view.Width -ne $size[0] -or $view.Height -ne $size[1] -or
       [Math]::Abs($actual[0]*$actual[2]-$view.Width) -gt 2 -or [Math]::Abs($actual[1]*$actual[2]-$view.Height) -gt 2){
      throw "Unexpected viewport $viewport for $size"
    }
    Write-Output "WebView2 $($environment.BrowserVersionString) host=$($view.Width)x$($view.Height) zoom=$($view.ZoomFactor) CSS/DPR=$viewport PASS"
  }
}finally{
  $view.Dispose()
  $form.Dispose()
  $env:Path=$oldPath
}
