"""Read-only M5HC composed debug APK check; no device or permissions requested."""
import argparse
import sys
import zipfile
from pathlib import Path
from apk_candidate_permissions import frozen_apk, ordinary_permissions, verify_permissions


def verify(aapt, apk):
    if sys.flags.optimize:
        raise ValueError("APK assertion checks must not be disabled")
    package = "org.healthdesk.preview.m5hc"
    expected = ordinary_permissions(package) | {
        "android.permission.health.READ_WEIGHT", "android.permission.health.READ_SLEEP",
        "android.permission.health.READ_STEPS"}
    with frozen_apk(apk) as digest:
        verify_permissions(aapt, apk, package, expected)
        with zipfile.ZipFile(apk) as f:dex=b''.join(f.read(n) for n in f.namelist() if n.endswith('.dex'))
        for name in ('HcPlatform','HcAuthority','HcLedger','HcWeight','HcSleep','HcSteps'):
         assert ('Lorg/healthdesk/preview/'+name+';').encode() in dex,name
        assert b'androidx/health/connect/client' in dex
        for name in ('ReadinessActivity','ManualStore','CareController','FollowPanelState','M7NativeController','HcLabEntryKt'):
         assert ('Lorg/healthdesk/preview/'+name+';').encode() not in dex,name
        for forbidden in (b'LabChannel;',b'Lorg/healthdesk/care/CareJournal;',b'Lorg/healthdesk/ble/NativeFixtureSession;',b'Lorg/healthdesk/ble/DetachedM7GattCallback;',b'Lorg/healthdesk/ble/AttemptDriver;'):
         assert forbidden not in dex,forbidden
    print("PASS isolated .m5hc exact read-only permission and adapter boundary", digest)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--aapt", required=True, type=Path)
    parser.add_argument("--apk", required=True, type=Path)
    args = parser.parse_args()
    verify(args.aapt, args.apk)
