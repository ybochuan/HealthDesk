"""Actual Compose 05a on the dedicated API36 AVD; never open Health Connect or real data."""
import argparse
from pathlib import Path
import verify_m4_foreground as ui
from verify_android_auth import wait_for

PKG="org.healthdesk.preview.m5"
ROOT=Path(__file__).resolve().parents[1]
PIN=ROOT.parent/"p5-m4"/".p0"/"m4-ui-pin"

def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--adb",required=True,type=Path)
    ap.add_argument("--serial",required=True)
    ap.add_argument("--zh-smoke", action="store_true")
    ap.add_argument("--sleep-only",action="store_true",help="Exercise the 05c entry on this disposable AVD")
    ap.add_argument("--steps-only",action="store_true",help="Exercise the 05d entry on this disposable AVD")
    a=ap.parse_args()
    if a.sleep_only and a.steps_only:ap.error("select one source")
    ui.PKG=PKG;ui.MAIN=PKG+"/org.healthdesk.preview.MainActivity"
    # Read only the existing disposable AVD credential, never any real login.
    v=ui.AVD(a.adb,a.serial,PIN.read_text().strip())

    def seek(text,click=False):
        # Fast flings can skip an entire action row at 520 dpi.
        moves = ([(920,1510)]*5+[(1510,920)]*16 if a.zh_smoke else
                 [(650,1850)]*3+[(1850,650)]*8)
        for y1,y2 in moves:
            n=v.find(text,click)
            if n is not None:
                if click:v.tap(n)
                return
            v.adb("shell","input","swipe","540",str(y1),"540",str(y2),"520" if a.zh_smoke else "250")
        wait_for(lambda:v.find(text,click) is not None,"M5 "+text,10)
        if click:v.tap(v.find(text,True))
    def enter(slot):
        v.lock();v.member(slot);v.me();seek("Open synthetic Health Connect",True)
    def state(kind,value):seek(kind+": "+value)
    def choose(text):seek(text,True)

    if a.steps_only:
        zh=a.zh_smoke
        v.lock();v.member("A")
        if zh: choose("我的")
        else: v.me()
        choose("打开 Health Connect 合成实验" if zh else "Open synthetic Health Connect")
        seek("步数：模拟读取权限待确认" if zh else "Steps: simulated read permission required")
        choose("核对模拟步数读取许可" if zh else "Review simulated Steps read")
        choose("模拟允许读取" if zh else "Simulate allow read")
        seek("体重：模拟读取权限待确认" if zh else "Weight: simulated read permission required")
        seek("睡眠：模拟读取权限待确认" if zh else "Sleep: simulated read permission required")
        choose("预览模拟步数45天窗口" if zh else "Preview synthetic Steps 45-day window")
        choose("读取合成整日步数" if zh else "Read synthetic daily steps")
        seek("合成整日步数 · 已读 3 页 · 存在历史缺口" if zh else "Synthetic daily steps · Pages read 3 · history gap")
        seek("模拟来源 · 当前 3 条 · 已删除 1 条" if zh else "Simulated sources · Current 3 · Deleted 1")
        seek("待核对 · 2" if zh else "Pending review · 2")
        seek("来源不完整或不可证 · 1" if zh else "Incomplete or unverified sources · 1")
        seek("已知零步天数 · 1" if zh else "Known zero days · 1")
        seek("明确缺测天数 · 1" if zh else "Explicit missing days · 1")
        seek("本次明确无记录观察 · 1" if zh else "No-record observations in this read · 1")
        seek("今日合成步数：237 · 临时量，未保存" if zh else "Today synthetic steps · 237 · Temporary, not stored")
        choose("检查合成增量" if zh else "Check synthetic changes")
        seek("合成整日步数 · 已读 1 页 · 存在历史缺口" if zh else "Synthetic daily steps · Pages read 1 · history gap")
        seek("本次无当前临时量。可重扫查看。" if zh else "No current temporary value in this read. Rescan to inspect.")
        choose("重扫合成整日步数" if zh else "Rescan synthetic daily steps")
        seek("已在可读范围内重建基线" if zh else "Baseline rebuilt within the readable window")
        seek("今日合成步数：237 · 临时量，未保存" if zh else "Today synthetic steps · 237 · Temporary, not stored")
        choose("模拟撤回步数" if zh else "Simulate revoke Steps")
        seek("步数：模拟权限已撤回" if zh else "Steps: simulated permission revoked")
        v.assert_absent("今日合成步数：237 · 临时量，未保存" if zh else "Today synthetic steps · 237 · Temporary, not stored")
        if not zh:
            enter("B");state("Steps","caregiver source forbidden")
            v.assert_absent("Read synthetic daily steps")
        v.adb("shell","am","force-stop",PKG)
        print("PASS 05d "+("ZH" if zh else "EN")+": distinct zero/missing/absence/provisional, read/delta/rescan/revoke",flush=True)
        return
    if a.sleep_only:
        zh=a.zh_smoke
        v.lock();v.member("A")
        if zh: choose("我的")
        else: v.me()
        choose("打开 Health Connect 合成实验" if zh else "Open synthetic Health Connect")
        choose("核对模拟睡眠读取许可" if zh else "Review simulated Sleep read")
        choose("模拟允许读取" if zh else "Simulate allow read")
        choose("预览模拟睡眠45天窗口" if zh else "Preview synthetic Sleep 45-day window")
        choose("读取合成睡眠" if zh else "Read synthetic sleep")
        seek("合成睡眠 · 已读 3 页 · 存在历史缺口" if zh else "Synthetic sleep · Pages read 3 · history gap")
        seek("模拟来源 · 当前 1 条 · 已删除 1 条" if zh else "Simulated sources · Current 1 · Deleted 1")
        seek("待核对 · 1" if zh else "Pending review · 1")
        choose("检查合成增量" if zh else "Check synthetic changes")
        seek("合成睡眠 · 已读 1 页 · 存在历史缺口" if zh else "Synthetic sleep · Pages read 1 · history gap")
        choose("重扫合成睡眠" if zh else "Rescan synthetic sleep")
        seek("已在可读范围内重建基线" if zh else "Baseline rebuilt within the readable window")
        choose("模拟撤回睡眠" if zh else "Simulate revoke Sleep")
        seek("睡眠：模拟权限已撤回" if zh else "Sleep: simulated permission revoked")
        v.assert_absent("待核对 · 1" if zh else "Pending review · 1")
        if not zh:
            enter("B");state("Sleep","caregiver source forbidden");v.assert_absent("Read synthetic sleep")
        v.adb("shell","am","force-stop",PKG)
        print("PASS 05c synthetic sleep: explicit permission, read, delta, rescan, revoke",flush=True)
        return
    if a.zh_smoke:
        v.lock()
        v.member("A")
        choose("我的")
        choose("打开 Health Connect 合成实验")
        choose("核对模拟体重读取许可")
        choose("模拟允许读取")
        choose("预览模拟体重45天窗口")
        choose("读取合成体重")
        seek("合成体重 · 已读 3 页 · 存在历史缺口")
        seek("待核对 · 1")
        choose("关闭 Health Connect 合成实验")
        v.adb("shell","am","force-stop",PKG)
        print("PASS Chinese Compose scan and close",flush=True)
        return

    enter("A")
    state("Weight","simulated read permission required")
    state("Sleep","simulated read permission required")
    state("Steps","simulated read permission required")
    choose("Review simulated Weight read")
    choose("Cancel simulated request")
    state("Weight","simulated read permission required")
    choose("Review simulated Sleep read")
    choose("Simulate deny")
    state("Sleep","simulated permission denied")
    choose("Review simulated Weight read")
    choose("Simulate allow read")
    state("Weight","simulated read allowed")
    state("Sleep","simulated permission denied")
    state("Steps","simulated read permission required")
    choose("Preview synthetic Weight 45-day window")
    seek("History gap: 30-day lookback only. No records read.")
    choose("Read synthetic weight")
    seek("Synthetic weight · Pages read 3 · history gap")
    seek("Simulated sources · Current 2 · Deleted 0")
    seek("Pending review · 1")
    choose("Check synthetic changes")
    seek("Synthetic weight · Pages read 1 · history gap")
    choose("Rescan synthetic weight")
    seek("Baseline rebuilt within the readable window")
    choose("Simulate revoke Weight")
    state("Weight","simulated permission revoked")
    v.assert_absent("Pending review · 1")
    print("PASS A explicit per-type cancel/deny/grant/history gap/revoke",flush=True)

    choose("Simulate provider unavailable")
    state("Weight","simulated provider unavailable")
    choose("Simulate provider update required")
    state("Sleep","simulated provider update required")
    choose("Simulate weight-only features")
    state("Steps","simulated feature unsupported")
    choose("Review simulated Weight read")
    choose("Simulate allow read")
    state("Weight","simulated read allowed")
    print("PASS explicit mock provider states and no inferred support",flush=True)

    # Real native member switch, not UI flag mutation; no old permission adopted.
    choose("Space A · Lock and switch")
    v.member("B");v.me();seek("Open synthetic Health Connect",True)
    state("Weight","caregiver source forbidden");state("Sleep","caregiver source forbidden");state("Steps","caregiver source forbidden")
    for name in ["Review simulated Weight read","Simulate provider unavailable"]:
        v.assert_absent(name)
    choose("Space B · Lock and switch")
    v.member("A");v.me();seek("Open synthetic Health Connect",True)
    state("Weight","simulated read permission required")
    state("Sleep","simulated read permission required")
    print("PASS actual A-B-A no synthetic grant reuse",flush=True)

    v.lock();v.member("A");v.me();seek("Open synthetic Health Connect",True)
    state("Weight","simulated read permission required")
    print("PASS process restart requires fresh explicit synthetic consent",flush=True)
    v.adb("shell","am","force-stop",PKG)

if __name__=="__main__":main()
