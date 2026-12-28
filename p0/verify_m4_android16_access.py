"""A16-G08 platform observation. Reboots ONLY the pre-existing dedicated M4 AVD.
Starts and restores from default compat state + non-granted Nearby permission.
No real network, device, health data, credential, project profiles, or bypass.
"""
import argparse
import re
import socket
import subprocess
import threading
import time
from pathlib import Path

PKG="org.healthdesk.preview.m4"
PERM="android.permission.NEARBY_WIFI_DEVICES"
CHANGE="RESTRICT_LOCAL_NETWORK"
RUNNER=PKG+".test/androidx.test.runner.AndroidJUnitRunner"

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--adb",required=True,type=Path)
    parser.add_argument("--serial",required=True)
    a=parser.parse_args()
    if not re.fullmatch(r"emulator-[0-9]{4,5}",a.serial):
        raise ValueError("physical device excluded")
    def adb(*args,timeout=45):
        p=subprocess.run([a.adb,"-s",a.serial,*args],capture_output=True,timeout=timeout,check=True)
        return p.stdout.decode(errors="replace").replace("\r","").strip()
    def identify():
        if not (adb("emu","avd","name").splitlines()[0]=="HealthDesk_API36_M4"
            and adb("shell","getprop","ro.kernel.qemu")=="1"
            and adb("shell","getprop","ro.build.version.sdk")=="36"):
            raise RuntimeError("not the dedicated API36 AVD")
    def reboot():
        identify()
        adb("reboot")
        adb("wait-for-device",timeout=100)
        until=time.monotonic()+100
        while time.monotonic()<until:
            if adb("shell","getprop","sys.boot_completed")=="1":
                identify(); return
            time.sleep(1)
        raise RuntimeError("AVD boot timeout")
    def bit():
        text=adb("shell","dumpsys","package",PKG)
        m=re.search(re.escape(PERM)+r": granted=(true|false)",text)
        if not m: raise RuntimeError("no installed M4 runtime permission")
        return m[1]=="true"
    def compat():
        text=adb("shell","dumpsys","platform_compat")
        return next((line for line in text.splitlines() if "name="+CHANGE in line),"")
    def set_permission(grant):
        adb("shell","pm","grant" if grant else "revoke","--user","0",PKG,PERM)
        for _ in range(30):
            if bit()==grant: break
            time.sleep(.1)
        if bit()!=grant: raise RuntimeError("permission change failed")
        time.sleep(2)
    def observe(grant):
        if bit()!=grant: raise RuntimeError("wrong system permission state")
        with socket.socket() as listener:
            listener.bind(("127.0.0.1",0));listener.listen(1);listener.settimeout(8)
            connected=[]
            def run():
                try: c,_=listener.accept()
                except TimeoutError: return
                with c:
                    c.settimeout(4)
                    connected.append(True)
                    if c.recv(1)==b"Q":
                        c.sendall(b"M")
                        # Keep the AVD NAT mapping until the application has read the byte.
                        c.recv(1)
            worker=threading.Thread(target=run);worker.start()
            try:
                log=adb("shell","am","instrument","-w","-e","class","org.healthdesk.preview.EnrollmentTest#localNetworkProbe",
                        "-e","probePort",str(listener.getsockname()[1]),RUNNER)
            finally: worker.join(9)
            hit=re.search(r"m4_probe=(true|false)\|(reached|io-denied)",log)
            if "OK (1 test)" not in log or not hit or hit[1]!=str(grant).lower():
                print("controlled probe instrumentation:",log[-1700:],flush=True)
                raise RuntimeError("instrumentation observation absent")
            print("permission="+hit[1]+" socket="+hit[2]+" hostAccepted="+str(bool(connected)),flush=True)
            return hit[2],bool(connected)
    identify()
    if bit() or not re.fullmatch(r"\s*ChangeId\(\d+; name=RESTRICT_LOCAL_NETWORK; disabled\)",compat()):
        raise RuntimeError("non-default permission/compat: refuse to change existing configuration")
    try:
        result=adb("shell","am","compat","enable",CHANGE,PKG)
        if "enabled" not in result.lower(): raise RuntimeError("could not opt in")
        reboot()
        denied=observe(False)
        set_permission(True)
        allowed=observe(True)
        set_permission(False)
        revoked=observe(False)
        if allowed!=("reached",True): raise RuntimeError("positive control did not reach host")
        if denied!=("io-denied",False) or revoked!=("io-denied",False):
            raise RuntimeError("permission changed but AVD alias did not demonstrate platform denial; do not mark G08 pass")
        print("PASS A16-G08 transport subgate: isolated host blocked/allowed/blocked",flush=True)
    finally:
        try:
            if bit(): set_permission(False)
        finally:
            adb("shell","am","compat","reset",CHANGE,PKG)
            reboot()
            if bit(): set_permission(False)
            if bit() or PKG in compat(): raise RuntimeError("AVD state needs restoration")
            print("Restored dedicated emulator default compat and permission OFF",flush=True)

if __name__=="__main__":
    main()
