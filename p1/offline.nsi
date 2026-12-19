Unicode true
RequestExecutionLevel user
Name "HealthDesk P1 (development)"
OutFile "out\HealthDesk-P1-offline-x64.exe"
InstallDir "$LOCALAPPDATA\Programs\HealthDesk-P1"
SetCompressor zlib
Page directory
Page instfiles
Section
  IfFileExists "$INSTDIR\*.*" 0 checkruntime
  SetErrorLevel 11
  Abort "Select an empty installation folder."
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
  SetOverwrite off
  File "out\DirectML.dll"
  File "out\crt\*.dll"
  File "out\HealthDesk-P1.exe"
  IfSilent done
  CreateShortcut "$SMPROGRAMS\HealthDesk P1.lnk" "$INSTDIR\HealthDesk-P1.exe"
done:
  SetErrorLevel 0
SectionEnd
