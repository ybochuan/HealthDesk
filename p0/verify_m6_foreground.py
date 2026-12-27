"""Launch the opt-in M6 instrumented Compose test on the named synthetic AVD only."""
from pathlib import Path
import argparse
import subprocess
from verify_m6_06e import PKG, PIN, ui
from verify_android_auth import wait_for, requesting_activity_ready

def main():
    ap=argparse.ArgumentParser()
    ap.add_argument("--adb",required=True,type=Path)
    ap.add_argument("--serial",required=True)
    ap.add_argument("--sleep",action="store_true",help="exercise the manual sleep entry points instead of 06e")
    ap.add_argument("--motion",action="store_true",help="exercise manual activity and dimensions")
    args=ap.parse_args()
    suite="M6"+("Motion" if args.motion else "Sleep" if args.sleep else "")+"Foreground"
    ui.PKG=PKG
    ui.MAIN=PKG+"/org.healthdesk.preview.MainActivity"
    v=ui.AVD(args.adb,args.serial,PIN.read_text().strip())
    v.adb("shell","am","force-stop",PKG)
    cmd=[args.adb,"-s",args.serial,"shell","am","instrument","-w","-e","m"+suite[1:],"yes",
         "-e","class","org.healthdesk.preview."+suite+"Test",PKG+".test/androidx.test.runner.AndroidJUnitRunner"]
    p=subprocess.Popen(cmd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,errors="replace")
    try:
        wait_for(lambda:requesting_activity_ready(v.adb,PKG),"foreground M6")
        v.member("A")
        v.adb("shell","run-as",PKG,"touch","cache/m6-confirmed-test")
        output=p.communicate(timeout=240)[0]
        print(output)
        assert p.returncode==0 and "OK (1 test)" in output
    except Exception:
        if p.poll() is not None and not p.stdout.closed:print(p.stdout.read())
        raise
    finally:
        v.adb("shell","am","force-stop",PKG)
        if p.poll() is None:p.terminate()

if __name__=="__main__":main()
