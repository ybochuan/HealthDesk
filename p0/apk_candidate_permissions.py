"""Read manifest facts directly from the exact isolated APK being verified."""
import contextlib
import hashlib
import re
import subprocess
from pathlib import Path


def ordinary_permissions(package):
    return {"android.permission.USE_BIOMETRIC",
            package + ".DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION"}


def verify_permissions(aapt, apk, package, expected):
    # No pre-existing transcript: inspect the very file passed to the DEX guard.
    def dump(kind):
        return subprocess.check_output([str(aapt), "dump", kind, str(apk)],
                                       text=True, encoding="utf-8", errors="strict")
    permissions = dump("permissions").splitlines()
    if not permissions or permissions[0] != "package: " + package:
        raise ValueError("wrong package in APK permission report")
    found = set()
    for line in permissions[1:]:
        line = line.strip()
        if line.startswith("uses-permission"):
            item = re.fullmatch(r"uses-permission: name='([^']+)'(?:\s+.*)?", line)
            if not item:
                raise ValueError("unknown requested-permission format")
            found.add(item[1])
    if found != expected:
        raise ValueError("APK requested permissions do not match the exact variant allowlist")
    badging = dump("badging").splitlines()
    if (not badging or not re.match(r"^package: name='" + re.escape(package) + r"'(?:\s|$)", badging[0]) or
            [v for v in badging if v.startswith("sdkVersion:")] != ["sdkVersion:'36'"] or
            [v for v in badging if v.startswith("targetSdkVersion:")] != ["targetSdkVersion:'36'"]):
        raise ValueError("wrong package, minSdk or targetSdk in APK")
    return "\n".join(permissions)


@contextlib.contextmanager
def frozen_apk(apk):
    apk=Path(apk)
    if not apk.is_file() or apk.is_symlink():
        raise ValueError("regular APK required")
    def digest():
        return hashlib.sha256(apk.read_bytes()).hexdigest()
    before=digest()
    yield before
    if digest() != before:
        raise ValueError("APK bytes changed during verification")
