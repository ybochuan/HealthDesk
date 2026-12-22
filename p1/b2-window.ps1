# Only the debug process spawned by this same Node smoke runner.
param([int]$TargetPid,[ValidateSet('dpi','compact','lock','unlock','sleep','wake')]$Action)
$ErrorActionPreference='Stop'
$target=Get-Process -Id $TargetPid
$runner=(Get-Process -Id $PID).Parent
$expected=(Resolve-Path "$PSScriptRoot/../.p0/target/debug/healthdesk.exe").Path
if($runner.ProcessName -ne 'node' -or $target.Parent.Id -ne $runner.Id -or $target.Path -ne $expected){throw 'Not the isolated debug child'}
Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class TestWindow {
 [DllImport("user32.dll")] public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr mode);
 [StructLayout(LayoutKind.Sequential)] public struct Rect {public int L,T,R,B;}
 [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr h,out Rect r);
 [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h,out Rect r);
 [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h,IntPtr after,int x,int y,int w,int height,uint flags);
 public delegate bool EnumProc(IntPtr h, IntPtr data);
 [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc callback, IntPtr data);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern int GetWindowText(IntPtr h,System.Text.StringBuilder t,int n);
 public static IntPtr Find(uint pid){
  IntPtr result=IntPtr.Zero;
  EnumWindows((h,d)=>{
   uint owner; GetWindowThreadProcessId(h,out owner);
   if(owner!=pid)return true;
   var title=new System.Text.StringBuilder(256);
   GetWindowText(h,title,256);
   if(!title.ToString().StartsWith("HealthDesk"))return true;
   result=h;return false;
  },IntPtr.Zero);
  return result;
 }
 [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr h);
 [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h,out uint pid);
 [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr h,uint msg,IntPtr w,IntPtr l);
}
"@
$h=[TestWindow]::Find($TargetPid)
[uint32]$ownerId=0
[void][TestWindow]::GetWindowThreadProcessId($h,[ref]$ownerId)
if($h -eq 0 -or $ownerId -ne $TargetPid){throw 'Missing isolated window'}
if($Action -eq 'dpi'){[TestWindow]::GetDpiForWindow($h);return}
if($Action -eq 'compact'){
 if(![TestWindow]::SetThreadDpiAwarenessContext([IntPtr](-4))){throw 'DPI awareness unavailable'}
 $client=[TestWindow+Rect]::new()
 $outer=[TestWindow+Rect]::new()
 if(![TestWindow]::GetClientRect($h,[ref]$client) -or ![TestWindow]::GetWindowRect($h,[ref]$outer)){throw 'Cannot measure debug window'}
 $scale=[TestWindow]::GetDpiForWindow($h)/96
 $w=[int](853*$scale)+$outer.R-$outer.L-$client.R
 $height=[int](480*$scale)+$outer.B-$outer.T-$client.B
 if(![TestWindow]::SetWindowPos($h,[IntPtr]::Zero,0,0,$w,$height,0x16)){throw 'Resize failed'}
 return
}
$event=@{lock=@(0x02B1,7);unlock=@(0x02B1,8);sleep=@(0x0218,4);wake=@(0x0218,18)}[$Action]
if(![TestWindow]::PostMessageW($h,$event[0],$event[1],[IntPtr]::Zero)){throw 'Message failed'}
