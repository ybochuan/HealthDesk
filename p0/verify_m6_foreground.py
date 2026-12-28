"""Launch the opt-in M6 instrumented Compose test on the named synthetic AVD only."""
from pathlib import Path
import argparse
import subprocess
import secrets
from verify_m6_06e import PKG, PIN, ui
from verify_android_auth import wait_for, requesting_activity_ready

def main():
    ap=argparse.ArgumentParser()
    ap.add_argument("--adb",required=True,type=Path)
    ap.add_argument("--serial",required=True)
    ap.add_argument("--sleep",action="store_true",help="exercise the manual sleep entry points instead of 06e")
    ap.add_argument("--motion",action="store_true",help="exercise manual activity and dimensions")
    ap.add_argument("--follow",action="store_true",help="exercise the member-local follow-up plan and its revision history")
    args=ap.parse_args()
    if sum((args.sleep,args.motion,args.follow))>1: ap.error("select exactly one named flow")
    suite="M6"+("Follow" if args.follow else "Motion" if args.motion else "Sleep" if args.sleep else "")+"Foreground"
    ui.PKG=PKG
    ui.MAIN=PKG+"/org.healthdesk.preview.MainActivity"
    v=ui.AVD(args.adb,args.serial,PIN.read_text().strip())
    v.adb("shell","am","force-stop",PKG)
    proof=secrets.token_hex(16) if args.follow else None
    flags=["-e","m6FollowRun",proof] if proof else []
    cmd=[args.adb,"-s",args.serial,"shell","am","instrument","-w","-e","m"+suite[1:],"yes",
         *flags,"-e","class","org.healthdesk.preview."+suite+"Test",PKG+".test/androidx.test.runner.AndroidJUnitRunner"]
    p=subprocess.Popen(cmd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,errors="replace")
    try:
        wait_for(lambda:requesting_activity_ready(v.adb,PKG),"foreground M6")
        v.member("A")
        v.adb("shell","run-as",PKG,"touch","cache/m6-confirmed-test")
        output=p.communicate(timeout=240)[0]
        print(output)
        assert p.returncode==0 and "OK (1 test)" in output
        if proof is not None and v.adb("shell","run-as",PKG,"cat","cache/m6-follow-proof")!=proof:
            raise RuntimeError("M6 follow-up foreground assertions not proven for this run")
    except Exception:
        if p.poll() is not None and not p.stdout.closed:print(p.stdout.read())
        raise
    finally:
        try:
            if proof is not None and p.poll() is not None:
                from verify_m6_follow_diagnostics import report
                # Only fixed allowlisted stage/count rows for this exact synthetic run.
                # No diagnostic can make a failed instrumentation run pass.
                report(v,PKG,proof)
        finally:
            v.adb("shell","am","force-stop",PKG)
            if p.poll() is None:p.terminate()

if __name__=="__main__":main()
