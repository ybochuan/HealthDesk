"""Verify the built HK3 debug artifact without installing it or contacting a device."""
import hashlib
import os
from pathlib import Path
import subprocess
import zipfile

ROOT = Path(__file__).resolve().parent
APK = ROOT / "build/outputs/apk/debug/HealthDeskHK3-debug.apk"
AAPT = Path(os.environ["ANDROID_HOME"]) / "build-tools/36.0.0" / ("aapt.exe" if os.name == "nt" else "aapt")


def require(ok, check):
    if not ok:
        raise ValueError(check)


def dump(kind):
    return subprocess.check_output([AAPT, "dump", kind, APK]).decode("utf8")


if __name__ == "__main__":
    expected = {
        "assets/synthetic.sqlite": "ae60a7555d7d57d6356e34487d8c289d655f9021dd839369e72c9bff9b25711a",
        "assets/engineering.sqlite": "c4496e67c2348126ccda8020243a6a1cdbdb0ebc67b051b8f29a89d5d81de901",
    }
    with zipfile.ZipFile(APK) as apk:
        names = apk.namelist()
        require(len(names) == len(set(names)), "duplicate entries")
        require(not any(n.startswith("lib/") for n in names), "native library")
        require({n for n in names if n.startswith("assets/")} == set(expected), "asset set")
        for name, digest in expected.items():
            require(hashlib.sha256(apk.read(name)).hexdigest() == digest, "HK1 bytes")
    permission = "org.healthdesk.hk3.DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION"
    require(set(dump("permissions").splitlines()) == {
        "package: org.healthdesk.hk3", "permission: " + permission, "uses-permission: name='" + permission + "'"
    }, "permission set")
    manifest = dump("badging")
    for item in ("sdkVersion:'36'", "targetSdkVersion:'36'", "application-debuggable",
                 "launchable-activity: name='org.healthdesk.hk3.ReaderActivity'"):
        require(item in manifest, "debug package")
    print("Verified HK3 debug APK", hashlib.sha256(APK.read_bytes()).hexdigest())
