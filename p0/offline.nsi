Unicode true
RequestExecutionLevel user
Name "HealthDesk P0 (synthetic)"
OutFile "out\HealthDesk-P0-offline-x64.exe"
InstallDir "$LOCALAPPDATA\HealthDesk-P0"
SetCompressor zlib
Page directory
Page instfiles
Section
  IfFileExists "$INSTDIR\HealthDesk-P0.exe" 0 checkruntime
  SetErrorLevel 11
  Abort "Choose an empty target for this probe."
checkruntime:
  ReadRegStr $0 HKLM "SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  StrCmp $0 "" 0 ready
  ReadRegStr $0 HKCU "SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  StrCmp $0 "" 0 ready
  InitPluginsDir
  SetCompress off
  File /oname=$PLUGINSDIR\WebView2.exe "..\.p0\webview.exe"
  SetCompress auto
  ExecWait '"$PLUGINSDIR\WebView2.exe" /silent /install' $1
  StrCmp $1 0 ready
  SetErrorLevel 12
  Abort "WebView2 installation failed."
ready:
  SetOutPath "$INSTDIR"
  File "out\HealthDesk-P0.exe"
  SetErrorLevel 0
SectionEnd
