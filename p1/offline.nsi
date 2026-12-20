Unicode true
RequestExecutionLevel user
!include "FileFunc.nsh"
!include "webview2-runtime.nsh"
!ifndef HD_OUT
  !define HD_OUT "out"
!endif
!ifdef HD_CANDIDATE
  Name "HealthDesk P2 Candidate"
  OutFile "${HD_OUT}\HealthDesk-P2-candidate-x64.exe"
  InstallDir "$LOCALAPPDATA\Programs\HealthDesk-P2-Candidate"
!else
  Name "HealthDesk P1 (development)"
  OutFile "${HD_OUT}\HealthDesk-P1-offline-x64.exe"
  InstallDir "$LOCALAPPDATA\Programs\HealthDesk-P1"
!endif
Icon "core\icons\icon.ico"
SetCompressor zlib
Page directory
Page instfiles

Function DetectWebView2
  ; The documented HKLM EdgeUpdate key uses the 32-bit registry view.
  SetRegView 32
  ReadRegStr $0 HKLM "SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  ReadRegStr $1 HKCU "SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  Call WebView2Present
FunctionEnd

Function .onInit
  ${GetParameters} $0
  ClearErrors
  ${GetOptions} $0 "/VERIFYWEBVIEW2" $1
  IfErrors done
  Call DetectWebView2
  StrCmp $0 1 present
  SetErrorLevel 10
  Quit
present:
  SetErrorLevel 0
  Quit
done:
FunctionEnd

Section
  IfFileExists "$INSTDIR\*.*" 0 checkruntime
  SetErrorLevel 11
  Abort "Select an empty installation folder."
checkruntime:
  Call DetectWebView2
  StrCmp $0 1 ready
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
  File "${HD_OUT}\DirectML.dll"
  File "${HD_OUT}\crt\*.dll"
  File "${HD_OUT}\HealthDesk-P1.exe"
  IfSilent done
!ifdef HD_CANDIDATE
  CreateShortcut "$SMPROGRAMS\HealthDesk P2 Candidate.lnk" "$INSTDIR\HealthDesk-P1.exe"
!else
  CreateShortcut "$SMPROGRAMS\HealthDesk P1.lnk" "$INSTDIR\HealthDesk-P1.exe"
!endif
done:
  SetErrorLevel 0
SectionEnd
