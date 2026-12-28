"""Real Android 16 split UI on the approved synthetic AVD; no bypass, network or health archive."""
from pathlib import Path
import argparse
from verify_m6_06e import PKG,PIN,ui
from verify_m6_split import M6Split,split
from verify_android_auth import wait_for

def main():
    ap=argparse.ArgumentParser()
    ap.add_argument("--adb",type=Path,required=True)
    ap.add_argument("--serial",required=True)
    ap.add_argument("--motion",action="store_true")
    args=ap.parse_args()
    title,add,last=("Activity","Add activity","End time (HH:MM)") if args.motion else ("Sleep","Add sleep period","Wake time (HH:MM)")
    ui.PKG=split.PKG=PKG
    ui.MAIN=PKG+"/org.healthdesk.preview.MainActivity"
    v=ui.AVD(args.adb,args.serial,PIN.read_text().strip())
    lab=M6Split(v)
    lab.shell("am","start","-W","-a","android.settings.DISPLAY_SETTINGS")
    try:
        v.lock();v.member("A");v.click("Records");v.click(title,True);v.click(add,True)
        v.assert_visible("Start date (YYYY-MM-DD)",True)
        tasks=lab.tasks()
        assert len(tasks)==1 and "mode=fullscreen" in next(iter(tasks.values()))
        lab.shell("dumpsys","activity","service","SystemUIService","WMShell","splitscreen",
                  "moveToSideStage",str(next(iter(tasks))),"0")
        wait_for(lab.split,"actual multi-window mode")
        wait_for(lambda:(b:=lab.frame()) and b[3]-b[1]<1600,"actual half-height bounds")
        lab.focus_app()
        if not lab.locked():lab.focus_neighbor();lab.focus_app()
        wait_for(lab.locked,"old lease closed")
        v.assert_absent("Start date (YYYY-MM-DD)")
        for slot in ("B","A"):
            lab.open(slot)
            lab.seek("Records",True)
            lab.seek(title,True,first=-1)
            lab.seek(add,True)
            lab.seek("Start date (YYYY-MM-DD)")
            lab.seek(last)
            if slot=="B":lab.lose_focus()
        assert lab.split()
        print("PASS actual split: A editor revoked; B and A individually reauthenticated into manual "+title+"; no old editor restored.")
    finally:
        lab.clean()

if __name__=="__main__":main()
