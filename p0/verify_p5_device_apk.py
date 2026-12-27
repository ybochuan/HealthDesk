"""Offline static verification of the separately scoped ARM64 device candidate. Never accesses a device."""
import argparse
import hashlib
import re
import struct
import subprocess
import zipfile
from pathlib import Path

ROOT=Path(__file__).resolve().parents[1]/"mobile/android/app/build/p5Device"
ID="org.healthdesk.preview.p5device.m6"

def dump(aapt,*args):
    return subprocess.check_output([str(aapt),"dump",*map(str,args)],text=True,encoding="utf-8")

def identity(aapt,apk,expected):
    b=dump(aapt,"badging",apk)
    assert b.splitlines()[0].startswith("package: name='"+expected+"'"),b.splitlines()[0]
    assert "sdkVersion:'36'" in b and "targetSdkVersion:'36'" in b
    perms=set(re.findall(r"uses-permission: name='([^']+)'",dump(aapt,"permissions",apk)))
    allowed={ID+".DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION",expected+".DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION"}
    if expected==ID:
        allowed.add("android.permission.USE_BIOMETRIC")
        assert "android.permission.USE_BIOMETRIC" in perms
    else:
        allowed.add("android.permission.REORDER_TASKS")
    assert perms<=allowed,perms
    return b,dump(aapt,"xmltree",apk,"AndroidManifest.xml")

def dex(z):
    return b"".join(z.read(n) for n in z.namelist() if n.endswith(".dex"))

def cls(d,name):
    return ("Lorg/healthdesk/preview/"+name+";").encode() in d

def verify(aapt):
    apk=ROOT/"outputs/apk/debug/app-debug.apk"
    test=ROOT/"outputs/apk/androidTest/debug/app-debug-androidTest.apk"
    assert apk.is_file() and test.is_file(),"isolated p5Device artifacts do not exist"
    b,tree=identity(aapt,apk,ID)
    assert "launchable-activity: name='org.healthdesk.preview.MainActivity'" in b
    assert "native-code: 'arm64-v8a'" in b and "'x86_64'" not in b
    assert re.search(r"android:allowBackup[^\n]*0x0\s*$",tree,re.M)
    assert re.search(r"android:usesCleartextTraffic[^\n]*0x0\s*$",tree,re.M)
    with zipfile.ZipFile(apk) as z:
        so=[n for n in z.namelist() if n.startswith("lib/") and n.endswith(".so")]
        assert so and all(n.split("/")[1]=="arm64-v8a" for n in so)
        assert {n.split("/")[-1] for n in so}>={"libsqlcipher.so","libsodium.so","libjnidispatch.so"}
        for n in so:
            h=z.read(n)[:20]
            assert h[:6]==b"\x7fELF\x02\x01" and struct.unpack_from("<H",h,18)[0]==183,n
        d=dex(z)
        for n in ("MainActivity","ManualStore","ManualSleepStore","MemberStore","MemberGate"):
            assert cls(d,n),n
        for n in ("HcAuthority","HcLedger","HcWeight","SyntheticHcProvider","LabChannel","ReadinessActivity"):
            assert not cls(d,n),n
        assert b"androidx/health/connect/client" not in d
        assert b"android.permission.health." not in d
    _,tree=identity(aapt,test,ID+".test")
    assert re.search(r'android:targetPackage[^\n]*="'+re.escape(ID)+r'"',tree)
    assert "androidx.test.runner.AndroidJUnitRunner" in tree
    with zipfile.ZipFile(test) as z:
        d=dex(z)
        for n in ("StorageTest","HdmbTest","WeightTest","HomeLayoutTest","M1M2IntegrationTest","OutboxTest","M6MeasureTest","M6SleepTest","DesignTest","PhysicalDeviceTest","PhysicalOwnUiTest"):
            assert cls(d,n),n
        for n in ("TransferTest","WindowTest","DeliveryLabTest","EnrollmentTest"):
            assert not cls(d,n),n
    print("PASS P5 device lab: exact isolated target, ARM64 only, SDK36, credential only/no network or health permissions, no WindowTest/TransferTest classes")
    for path in (apk,test):
        print(path.name,hashlib.sha256(path.read_bytes()).hexdigest())

if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--aapt",type=Path,required=True)
    verify(p.parse_args().aapt)
