"""Verify local 05b/05c debug artifacts only. No installs or access to member data."""
import argparse
import hashlib
import subprocess
import zipfile
from pathlib import Path

root = Path(__file__).resolve().parents[1] / "mobile/android/app/build"


def verify(aapt, variant):
    path = root / variant / "outputs/apk/debug/app-debug.apk"
    manifest = subprocess.check_output([aapt, "dump", "permissions", path], text=True)
    package = "org.healthdesk.preview" + {"": "", "m4Lab": ".m4", "m5Lab": ".m5"}[variant]
    assert manifest.splitlines()[0] == "package: " + package, manifest
    assert "android.permission.health" not in manifest
    if variant != "m4Lab":
        assert all(p not in manifest for p in ("INTERNET", "NETWORK_STATE", "NEARBY", "BLUETOOTH"))
    with zipfile.ZipFile(path) as apk:
        dex = b"".join(apk.read(n) for n in apk.namelist() if n.endswith(".dex"))
    assert dex and b"androidx/health/connect/client" not in dex
    assert b"Lorg/healthdesk/preview/ReadinessActivity;" not in dex and b"Landroid/health/connect/HealthConnectManager;" not in dex
    for name in ("HcAuthority", "HcLedger", "HcWeight", "WeightFeed", "HcSleep", "SleepFeed", "HcSteps", "StepsFeed", "PageFeed", "SyntheticHcProvider", "HcLabController"):
        assert (("Lorg/healthdesk/preview/" + name + ";").encode() in dex) == (variant == "m5Lab"), name
    assert (b"LabChannel;" in dex) == (variant == "m4Lab")
    print(package, hashlib.sha256(path.read_bytes()).hexdigest(), manifest.strip())


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--aapt", type=Path, required=True)
    parser.add_argument("--mode", choices=("ordinary", "m4Lab", "m5Lab"))
    args = parser.parse_args()
    for mode in ([args.mode] if args.mode else ["ordinary", "m4Lab", "m5Lab"]):
        verify(args.aapt, "" if mode == "ordinary" else mode)
