#Requires -Version 7.2
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Commit,
    [Parameter(Mandatory)][string]$OutputDirectory
)
$ErrorActionPreference = 'Stop'
if (!$IsWindows -or [Runtime.InteropServices.RuntimeInformation]::OSArchitecture -ne 'X64') {
    throw 'Build the default-feature verification candidate on Windows x64.'
}
# Keep the path literal: the Node owner must reject relative, dot-dot and alias paths,
# before any filesystem side effects. There is deliberately no existing EXE/receipt input.
$node = (Get-Command node.exe -CommandType Application -ErrorAction Stop).Source
& $node (Join-Path $PSScriptRoot 'package-stable-candidate.cjs') (Split-Path $PSScriptRoot) $Commit $OutputDirectory
if ($LASTEXITCODE -ne 0) { throw 'Default verification candidate failed; no previous output may be overwritten.' }
