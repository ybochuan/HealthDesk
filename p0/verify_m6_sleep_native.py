"""Non-foreground instrumentation on the named AVD, immediately after genuine system credential validation."""
import argparse
from pathlib import Path
import subprocess
import re
from verify_m6_06e import PKG,PIN,ui

def main():
    ap=argparse.ArgumentParser()
    ap.add_argument("--adb",type=Path,required=True)
    ap.add_argument("--serial",required=True)
    ap.add_argument("--grouped",action="store_true",help="re-authenticate before each Keystore group")
    args=ap.parse_args()
    ui.PKG=PKG
    ui.MAIN=PKG+"/org.healthdesk.preview.MainActivity"
    v=ui.AVD(args.adb,args.serial,PIN.read_text().strip())
    try:
        def names(group): return ",".join("org.healthdesk.preview."+n+"Test" for n in group)
        foreground=["M6Foreground","M6SleepForeground","M6MotionForeground"]
        protected=[["Recovery"],["Transaction","Transfer"]] if args.grouped else []
        groups=[("notClass",names(foreground+sum(protected,[])))]
        groups.extend(("class",names(group)) for group in protected)
        for mode,classes in groups:
            v.lock();v.member("A")
            r=subprocess.run([args.adb,"-s",args.serial,"shell","am","instrument","-w","-e",mode,classes,
                PKG+".test/androidx.test.runner.AndroidJUnitRunner"],capture_output=True,text=True,errors="replace",timeout=240)
            print(r.stdout,flush=True)
            if r.returncode or not re.search(r"OK \(\d+ tests?\)",r.stdout) or "FAILURES" in r.stdout:
                raise RuntimeError("Native instrumentation did not finish green")
    finally:
        v.adb("shell","am","force-stop",PKG)
if __name__=="__main__":main()
