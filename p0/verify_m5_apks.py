"""Verify local ordinary/M4/M5 synthetic/M6/M7 fixture debug artifacts only. No installs or access to member data."""
import argparse
import sys
import zipfile
from pathlib import Path
from apk_candidate_permissions import frozen_apk, ordinary_permissions, verify_permissions

root = Path(__file__).resolve().parents[1] / "mobile/android/app/build"


def verify(aapt, variant):
    path = root / variant / "outputs/apk/debug/app-debug.apk"
    if sys.flags.optimize:
        raise ValueError("APK assertion checks must not be disabled")
    package = "org.healthdesk.preview" + {"": "", "m4Lab": ".m4", "m5Lab": ".m5", "m6Lab": ".m6", "m7NativeLab": ".m7native"}[variant]
    expected = ordinary_permissions(package)
    if variant == "m4Lab":
        expected |= {"android.permission.INTERNET", "android.permission.ACCESS_NETWORK_STATE",
                     "android.permission.NEARBY_WIFI_DEVICES"}
    with frozen_apk(path) as digest:
        manifest = verify_permissions(aapt, path, package, expected)
        assert "android.permission.health" not in manifest
        if variant != "m4Lab":
            assert all(p not in manifest for p in ("INTERNET", "NETWORK_STATE", "NEARBY", "BLUETOOTH"))
        with zipfile.ZipFile(path) as apk:
            dex = b"".join(apk.read(n) for n in apk.namelist() if n.endswith(".dex"))
        assert dex and b"androidx/health/connect/client" not in dex
        assert b"Lorg/healthdesk/preview/ReadinessActivity;" not in dex and b"Landroid/health/connect/HealthConnectManager;" not in dex
        for name in ("HcAuthority", "HcLedger", "HcWeight", "WeightFeed", "HcSleep", "SleepFeed", "HcSteps", "StepsFeed", "PageFeed", "SyntheticHcProvider", "HcLabController"):
            assert (("Lorg/healthdesk/preview/" + name + ";").encode() in dex) == (variant == "m5Lab"), name
        for name in ("ManualStore", "ManualInput", "ManualVersion", "MeasurementUiKt", "ManualSleepStore", "SleepState", "SleepUiKt", "MotionStore", "Workout", "Dimensions", "CareStore", "CareController", "CareView", "FollowPanelState", "FollowPanelKt"):
            assert (("Lorg/healthdesk/preview/" + name + ";").encode() in dex) == (variant == "m6Lab"), name
        for name in ("CareJournal", "CareJournalCodec", "CareBook", "ReminderBook", "FollowWorkspace"):
            assert (("Lorg/healthdesk/care/" + name + ";").encode() in dex) == (variant == "m6Lab"), name
        if variant == "m6Lab":
            assert all(p not in manifest for p in ("POST_NOTIFICATIONS", "SCHEDULE_EXACT_ALARM", "USE_EXACT_ALARM", "RECEIVE_BOOT_COMPLETED"))
        for name in ("NativeFixtureSession", "ProcessBleOwner", "SyntheticBleAdapter", "SigDecoder"):
            assert (("Lorg/healthdesk/ble/" + name + ";").encode() in dex) == (variant == "m7NativeLab"), name
        assert (b"Lorg/healthdesk/preview/M7NativeController;" in dex) == (variant == "m7NativeLab")
        assert not any(p in manifest for p in ("BLUETOOTH", "ACCESS_FINE_LOCATION", "ACCESS_COARSE_LOCATION"))
        assert all(x not in dex for x in (b"Lorg/healthdesk/ble/DetachedM7GattCallback;", b"Lorg/healthdesk/ble/AttemptDriver;", b"Lorg/healthdesk/ble/SubscriptionLifecycle;"))
        assert (b"LabChannel;" in dex) == (variant == "m4Lab")
    print(package, digest, manifest.strip())


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--aapt", type=Path, required=True)
    parser.add_argument("--mode", choices=("ordinary", "m4Lab", "m5Lab", "m6Lab", "m7NativeLab"))
    args = parser.parse_args()
    for mode in ([args.mode] if args.mode else ["ordinary", "m4Lab", "m5Lab", "m6Lab", "m7NativeLab"]):
        verify(args.aapt, "" if mode == "ordinary" else mode)
