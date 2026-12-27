"""Post-build guard for the isolated M1 Android preview (SDK build tools required)."""
import hashlib
import os
from pathlib import Path
import subprocess
import xml.etree.ElementTree as ET
from zipfile import ZipFile

ANDROID = Path(__file__).resolve().parents[1] / "mobile/android"
APP = ANDROID / "app"
APK = APP / "build/outputs/apk/debug/app-debug.apk"
TOOLS = Path(os.environ["ANDROID_HOME"]) / "build-tools/36.0.0"
AAPT = TOOLS / ("aapt.exe" if os.name == "nt" else "aapt")
JAVA = Path(os.environ["JAVA_HOME"]) / "bin" / ("java.exe" if os.name == "nt" else "java")


def check(condition, field):
    if not condition:
        raise SystemExit("FAIL: " + field)


def report(*args):
    return subprocess.check_output([AAPT, "dump", *args, APK]).decode("utf-8", "replace")


def verify():
    subprocess.run([JAVA, "-jar", TOOLS / "lib/apksigner.jar", "verify", APK], check=True)
    with ZipFile(APK) as archive:
        check(archive.testzip() is None, "APK CRC")
        check(not any(name.endswith(("golden.json", "scenarios.json", ".keystore"))
                      for name in archive.namelist()), "fixture or keystore")
    package = "org.healthdesk.preview"
    info = report("badging")
    check("package: name='" + package + "'" in info, "preview id")
    check("sdkVersion:'36'" in info and "targetSdkVersion:'36'" in info
          and "application-debuggable" in info, "API 36 only debug build")
    allowed = (package + ".DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION", "android.permission.USE_BIOMETRIC")
    for line in report("permissions").splitlines():
        if line.startswith("uses-permission"):
            check(any("name='" + name + "'" in line for name in allowed), "unexpected permission")
    res = APP / "src/main/res"
    for locale in ("values", "values-zh"):
        names = [n.attrib["name"] for n in ET.parse(res / locale / "strings.xml").getroot()]
        check(len(set(names)) == len(names), "duplicate string")
        if locale == "values":
            english = set(names)
        else:
            check(set(names) == english, "translation parity")
    print("PASS: signed offline preview", APK.stat().st_size, hashlib.sha256(APK.read_bytes()).hexdigest())


if __name__ == "__main__":
    verify()
