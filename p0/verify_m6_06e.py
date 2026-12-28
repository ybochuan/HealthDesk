"""M6-only synthetic Compose flow. Never contact HC or a desktop."""
import argparse
from pathlib import Path
import verify_m4_foreground as ui
from verify_android_auth import wait_for

PKG="org.healthdesk.preview.m6"
PIN=Path(__file__).resolve().parents[2]/"p5-m4"/".p0"/"m4-ui-pin"

def main():
    ap=argparse.ArgumentParser()
    ap.add_argument("--adb",required=True,type=Path)
    ap.add_argument("--serial",required=True)
    ap.add_argument("--zh-layout",action="store_true")
    args=ap.parse_args()
    ui.PKG=PKG
    ui.MAIN=PKG+"/org.healthdesk.preview.MainActivity"
    v=ui.AVD(args.adb,args.serial,PIN.read_text().strip())
    v.lock()
    v.member("A")
    if args.zh_layout:
        v.click("记录")
        v.click("脉搏",True)
        v.assert_visible("来源为 A 空间本人手录",True)
        v.assert_visible("修订历史",True)
        v.click("日历")
        v.assert_visible("修订历史",True)
        v.click("首页")
        v.click("快捷记录",True)
        v.click("血压",True)
        v.assert_visible("收缩压",True)
        v.assert_visible("舒张压",True)
        v.click("取消",True)
        v.adb("shell","am","force-stop",PKG)
        print("PASS Chinese records, calendar and quick entry")
        return
    v.click("Records")
    for name,first,second,scene,unit in [
        ("Blood pressure","119.0","78.00","Left arm","mmHg"),
        ("Pulse","71","","","bpm"),
        ("Blood glucose","5.20","","Fasting","mmol/L"),
        ("Temperature","36.50","","Ear","°C")]:
        v.click(name)
        v.click("Add reading")
        if scene:v.click(scene,True)
        v.field("Systolic" if second else "Original reading",first)
        if second:v.field("Diastolic",second)
        v.click("Save",True)
        expected=first+(" / "+second if second else "")+" "+unit
        v.assert_visible(expected,True)
        print("PASS",name,flush=True)
        v.click("Calendar")
        v.assert_visible(name)
        v.assert_visible(expected,True)
        v.click("Records")
    v.adb("shell","am","force-stop",PKG)

if __name__=="__main__":main()
