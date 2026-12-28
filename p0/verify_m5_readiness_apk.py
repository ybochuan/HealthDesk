"""Only inspect local isolated readiness APKs. No device, permissions or data access."""
import argparse
import hashlib
import re
import struct
import subprocess
import zipfile
from pathlib import Path

ROOT=Path(__file__).resolve().parents[1]/"mobile/android/app/build"
ID="org.healthdesk.preview.m5readiness"
ALLOWED_PERMISSION=ID+".DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION"


def dump(aapt,*args):
    return subprocess.check_output([aapt,"dump",*map(str,args)],text=True,encoding="utf-8")


def package(apk,aapt,expected):
    b=dump(aapt,"badging",apk)
    assert b.splitlines()[0].startswith("package: name='"+expected+"'"),b.splitlines()[0]
    assert "sdkVersion:'36'" in b and "targetSdkVersion:'36'" in b
    permissions=dump(aapt,"permissions",apk)
    requested=re.findall(r"uses-permission: name='([^']+)'",permissions)
    allowed={ALLOWED_PERMISSION,expected+".DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION"}
    # AndroidX test:core ActivityScenario contributes this normal, test-only
    # permission to launch/reorder its own test Activity; never allow it in the app.
    if expected==ID+".test": allowed.add("android.permission.REORDER_TASKS")
    assert set(requested)<=allowed,requested
    return b,dump(aapt,"xmltree",apk,"AndroidManifest.xml")


def verify(aapt,abi):
    build=ROOT/("m5Readiness-"+abi)
    apk=build/"outputs/apk/debug/app-debug.apk"
    test=build/"outputs/apk/androidTest/debug/app-debug-androidTest.apk"
    b,tree=package(apk,aapt,ID)
    assert "launchable-activity: name='org.healthdesk.preview.ReadinessActivity'" in b
    assert 'org.healthdesk.preview.ReadinessActivity' in tree
    assert 'org.healthdesk.preview.MainActivity' not in tree
    assert re.search(r"android:allowBackup[^\n]*0x0\s*$",tree,re.M)
    assert re.search(r"android:usesCleartextTraffic[^\n]*0x0\s*$",tree,re.M)
    assert "native-code: '"+abi+"'" in b
    with zipfile.ZipFile(apk) as z:
        native=[p for p in z.namelist() if p.startswith("lib/") and p.endswith(".so")]
        assert native and all(p.split("/")[1]==abi for p in native)
        assert {p.split("/")[-1] for p in native}>={"libsqlcipher.so","libsodium.so","libjnidispatch.so"}
        machine=183 if abi=="arm64-v8a" else 62
        for path in native:
            head=z.read(path)[:20]
            assert head[:6]==b"\x7fELF\x02\x01" and struct.unpack_from("<H",head,18)[0]==machine,path
        dex=b"".join(z.read(p) for p in z.namelist() if p.endswith(".dex"))
    assert b"Landroid/health/connect/HealthConnectManager;" in dex
    forbidden=(b"androidx/health/connect/client",b"android/health/connect/datatypes/",
               b"android/health/connect/ReadRecordsRequest",b"android/health/connect/AggregateRecordsRequest",
               b"android.permission.health.",b"LabChannel;")
    assert not any(v in dex for v in forbidden)
    for name in ("ReadinessActivity","HcAuthority","HcWeight","HcSleep","HcSteps","HcLedger"):
        assert ("Lorg/healthdesk/preview/"+name+";").encode() in dex
    tb,ttree=package(test,aapt,ID+".test")
    assert re.search(r'android:targetPackage[^\n]*="'+re.escape(ID)+r'"',ttree)
    assert "androidx.test.runner.AndroidJUnitRunner" in ttree
    with zipfile.ZipFile(test) as z:
        tdex=b"".join(z.read(p) for p in z.namelist() if p.endswith(".dex"))
        for name in ("ReadinessProbeTest","HcAuthorityTest","HcWeightTest","HcSleepTest","HcStepsTest"):
            assert ("Lorg/healthdesk/preview/"+name+";").encode() in tdex
    print("PASS",ID,abi,"isolated launcher, API36, no health/network/biometric permission, ELF64 ABI, focused test target")
    for path in (apk,test):
        print(path.name,hashlib.sha256(path.read_bytes()).hexdigest())


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--aapt",type=Path,required=True)
    p.add_argument("--abi",choices=("arm64-v8a","x86_64"),required=True)
    args=p.parse_args()
    verify(args.aapt,args.abi)
