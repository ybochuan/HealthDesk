$p0 = $PSScriptRoot
$tools = Join-Path (Split-Path -Parent $p0) '.p0'
$env:CARGO_HOME="$tools\cargo"
$env:Path="$tools\rust\bin;$tools\strawberry\perl\bin;$tools\condaperl\Library\bin;$tools\condaperl\Library\perl\bin;$tools\condaperl\perl\bin;$env:Path"
$env:PYTHONUTF8='1'
$env:CARGO_TARGET_DIR="$tools\target"
