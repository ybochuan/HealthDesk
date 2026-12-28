"""Chinese, small-window night-mode smoke. Always put the exact synthetic AVD settings back."""
import argparse
import re
from pathlib import Path
from verify_m6_06e import PKG,PIN,ui

def main():
    ap=argparse.ArgumentParser()
    ap.add_argument("--adb",type=Path,required=True)
    ap.add_argument("--serial",required=True)
    ap.add_argument("--motion",action="store_true")
    args=ap.parse_args()
    ui.PKG=PKG
    ui.MAIN=PKG+"/org.healthdesk.preview.MainActivity"
    v=ui.AVD(args.adb,args.serial,PIN.read_text().strip())
    def shell(*a): return v.adb("shell",*a)
    loc=re.search(r"are \[([a-zA-Z0-9,\-]*)\]",shell("cmd","locale","get-app-locales",PKG,"--user","0"))
    night=re.fullmatch(r"Night mode: (yes|no|auto)",shell("cmd","uimode","night"))
    density=shell("wm","density")
    prior=re.search(r"Override density: (\d+)",density)
    assert loc and night and re.search(r"Physical density: \d+",density)
    try:
        shell("wm","density","520")
        shell("cmd","uimode","night","yes")
        shell("cmd","locale","set-app-locales",PKG,"--user","0","--locales","zh-CN")
        v.lock();v.member("A");v.click("记录")
        if args.motion:
            v.click("活动",True);v.click("新增运动",True)
            v.assert_visible("运动类型（必选）",True);v.assert_visible("开始日期（YYYY-MM-DD）",True)
            v.assert_visible("结束日期（YYYY-MM-DD）",True)
            v.assert_visible("运动步数（最多 8 位整数）",True);v.click("取消",True)
            v.click("身体尺寸",True);v.click("新增身体尺寸",True)
            v.assert_visible("显示模型",True);v.assert_visible("身高 (cm)",True)
            v.assert_visible("臀围 (cm)",True);v.click("取消",True)
            print("PASS Chinese dark narrow manual activity and dimensions entry and cancellation")
            return
        v.click("睡眠",True);v.click("添加睡眠时段",True)
        v.assert_visible("夜间睡眠",True);v.assert_visible("开始日期（YYYY-MM-DD）",True)
        v.assert_visible("醒来日期（YYYY-MM-DD）",True)
        v.assert_visible("净睡眠与分期未知，不补算缺失时间。",True);v.click("取消",True)
        print("PASS Chinese dark narrow manual sleep entry and cancellation")
    finally:
        shell("cmd","locale","set-app-locales",PKG,"--user","0",*(["--locales",loc.group(1)] if loc.group(1) else []))
        shell("cmd","uimode","night",night.group(1))
        shell("wm","density",prior.group(1) if prior else "reset")
        shell("am","force-stop",PKG)
        assert shell("wm","density")==density and shell("cmd","uimode","night")==night.group(0)
        assert ("["+loc.group(1)+"]") in shell("cmd","locale","get-app-locales",PKG,"--user","0")
if __name__=="__main__":main()
