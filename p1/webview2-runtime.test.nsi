Unicode true
SilentInstall silent
RequestExecutionLevel user
!ifndef HD_TEST_EXE
  !define HD_TEST_EXE "webview2-probe.exe"
!endif
OutFile "${HD_TEST_EXE}"
!include "webview2-runtime.nsh"

!macro TestVersionPair MACHINE USER EXPECTED CODE
  StrCpy $0 "${MACHINE}"
  StrCpy $1 "${USER}"
  Call WebView2Present
  StrCmp $0 "${EXPECTED}" +3
  SetErrorLevel ${CODE}
  Quit
!macroend

Section
  !insertmacro TestVersionPair "" "" 0 21
  !insertmacro TestVersionPair "0.0.0.0" "" 0 22
  !insertmacro TestVersionPair "" "0.0.0.0" 0 23
  !insertmacro TestVersionPair "0.0.0.0" "0.0.0.0" 0 24
  !insertmacro TestVersionPair "159.0.4402.55" "" 1 25
  !insertmacro TestVersionPair "" "159.0.4402.55" 1 26
  !insertmacro TestVersionPair "0.0.0.0" "159.0.4402.55" 1 27
  !insertmacro TestVersionPair "159.0.4402.55" "0.0.0.0" 1 28
  !insertmacro TestVersionPair "invalid" "0.0.0.0" 0 29
  !insertmacro TestVersionPair "159.0.1" "0..0.1" 0 30
  !insertmacro TestVersionPair "0.00.0.0" "0.0.0.0.1" 0 31
  !insertmacro TestVersionPair "invalid" "0.0.0.1" 1 32
  !insertmacro TestVersionPair "0.0.0. " "0.0.0.-1" 0 33
  SetErrorLevel 0
SectionEnd
