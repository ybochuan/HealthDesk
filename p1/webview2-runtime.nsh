; Check EdgeUpdate pv using only local strings. A positive dotted version has
; four numeric parts and at least one nonzero digit.
; Input: $0 machine pv, $1 user pv. Output: $0 (1 present, 0 absent).
Function WebView2Present
  Call WebView2PositiveVersion
  StrCmp $0 1 done
  StrCpy $0 $1
  Call WebView2PositiveVersion
done:
FunctionEnd

; Input/output $0; preserves $1, uses $2..$8 as scratch registers.
Function WebView2PositiveVersion
  StrCpy $2 0 ; position
  StrCpy $3 0 ; dots
  StrCpy $4 0 ; digits in current part
  StrCpy $5 0 ; seen a nonzero digit
next:
  StrCpy $6 $0 1 $2
  StrCmp $6 "" end
  StrCmp $6 "." dot
  StrCpy $7 0
digit:
  StrCpy $8 "0123456789" 1 $7
  StrCmp $8 "" invalid
  StrCmp $6 $8 matched
  IntOp $7 $7 + 1
  Goto digit
matched:
  IntOp $4 $4 + 1
  StrCmp $6 "0" advance
  StrCpy $5 1
  Goto advance
dot:
  StrCmp $4 0 invalid
  IntOp $3 $3 + 1
  StrCpy $4 0
advance:
  IntOp $2 $2 + 1
  Goto next
end:
  StrCmp $4 0 invalid
  StrCmp $3 3 0 invalid
  StrCpy $0 $5
  Return
invalid:
  StrCpy $0 0
FunctionEnd
