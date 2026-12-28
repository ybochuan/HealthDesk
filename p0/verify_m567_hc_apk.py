"""Read-only M5HC app/test APK boundary, with exact class definitions (not just DEX strings)."""
import argparse
import re
import struct
import subprocess
import sys
import zipfile
from pathlib import Path
from apk_candidate_permissions import frozen_apk, ordinary_permissions, verify_permissions

PACKAGE = "org.healthdesk.preview.m5hc"
PREFIX = b"Lorg/healthdesk/preview/"
SHARED = ("HcPlatform", "HcKind", "HcOwner", "HcProjection", "HcLedger", "HcWeight", "HcSleep", "HcSteps")
FIXTURE = ("HcAuthority", "HcProvider", "HcPermissionState", "HcPermission", "HcSnapshot", "SyntheticHcProvider",
           "PageFeed", "WeightFeed", "SleepFeed", "StepsFeed", "HcFixturePagesKt", "HcFixtureWeightKt",
           "HcFixtureSleepKt", "HcFixtureStepsKt")
FIXTURE_UI = ("HcLabController", "HcLabEntryKt", "HcScenario")
LEGACY_FIXTURE_FACADES = ("HcPagesKt", "HcWeightKt", "HcSleepKt", "HcStepsKt")
OTHER_APP_FORBIDDEN = ("ReadinessActivity", "ManualStore", "CareController", "FollowPanelState", "M7NativeController")
TESTS = ("HcAuthorityTest", "HcWeightTest", "HcSleepTest", "HcStepsTest", "HcCurrentFactTest",
         "HcCurrentNativeLedgerTest", "HcFactFenceTest", "HcSdkColdFixtureGateTest", "HcEmulatorTest", "HcPlatformLedgerTest")
FACTORY_METHODS = (b"syntheticWeightFeed", b"syntheticSleepFeed", b"syntheticStepsFeed") # unique names only; collectSource is bound by exact file facades
OTHER_FORBIDDEN = (b"LabChannel;", b"Lorg/healthdesk/care/CareJournal;", b"Lorg/healthdesk/ble/NativeFixtureSession;",
                   b"Lorg/healthdesk/ble/DetachedM7GattCallback;", b"Lorg/healthdesk/ble/AttemptDriver;")


def descriptor(name):
    return PREFIX + name.encode("ascii") + b";"


def class_defs(dex):
    # D8 API36 currently emits standard 112-byte DEX 039 headers. Fail closed on
    # malformed or future container layouts. Only class_defs entries prove a definition.
    def u32(off):
        if off < 0 or off + 4 > len(dex):
            raise ValueError("DEX table out of bounds")
        return struct.unpack_from("<I", dex, off)[0]
    if (len(dex) < 112 or not re.fullmatch(rb"dex\n0[0-9]{2}\x00", dex[:8]) or
            u32(32) != len(dex) or u32(36) != 112 or u32(40) != 0x12345678):
        raise ValueError("malformed or unsupported DEX header")
    strings, so = u32(56), u32(60)
    types, to = u32(64), u32(68)
    classes, co = u32(96), u32(100)
    for count, offset, width in ((strings, so, 4), (types, to, 4), (classes, co, 32)):
        if count and (offset < 112 or offset % 4 or offset + count * width > len(dex)):
            raise ValueError("invalid DEX table range")
    result = set()
    for i in range(classes):
        type_idx = u32(co + i * 32)
        if type_idx >= types:
            raise ValueError("invalid DEX class type")
        string_idx = u32(to + type_idx * 4)
        if string_idx >= strings:
            raise ValueError("invalid DEX descriptor string")
        offset = u32(so + string_idx * 4)
        if offset < 112 or offset >= len(dex):
            raise ValueError("invalid DEX string offset")
        # Skip the length ULEB128 (at most five bytes), then read the MUTF-8 bytes.
        # Descriptors for the guarded HealthDesk classes are ASCII.
        for _ in range(5):
            if offset >= len(dex):
                raise ValueError("truncated DEX string length")
            b = dex[offset]; offset += 1
            if b < 128:
                break
        else:
            raise ValueError("invalid DEX string length")
        end = dex.find(b"\x00", offset)
        if end < 0:
            raise ValueError("unterminated DEX descriptor")
        name = dex[offset:end]
        if not name.startswith(b"L") or not name.endswith(b";") or name in result:
            raise ValueError("invalid or duplicate DEX class definition")
        result.add(name)
    return result


def dex_surface(apk):
    with zipfile.ZipFile(apk) as f:
        files = [n for n in f.namelist() if n.endswith(".dex")]
        if (not files or any(not re.fullmatch(r"classes(?:[2-9]|[1-9][0-9]+)?\.dex", n) for n in files)
                or len(f.namelist()) != len(set(f.namelist()))):
            raise ValueError("APK missing unique DEX entries")
        all_defs = set(); raw = []
        for name in files:
            d = f.read(name); definitions = class_defs(d)
            if all_defs & definitions:
                raise ValueError("class duplicated across DEX files")
            all_defs.update(definitions); raw.append(d)
    if not all_defs:
        raise ValueError("APK contains no DEX class definitions")
    return all_defs, b"".join(raw)


def no_reference(raw, name):
    # Reject concrete types and generated nested types, not generic fixture words
    # which can legitimately occur in shared historic source identities.
    root = PREFIX + name.encode("ascii")
    return root + b";" not in raw and root + b"$" not in raw


def verify_app_dex(apk):
    definitions, raw = dex_surface(apk)
    for name in SHARED:
        assert descriptor(name) in definitions, "missing actual HC app class: " + name
    assert b"androidx/health/connect/client" in raw
    for name in FIXTURE + FIXTURE_UI + LEGACY_FIXTURE_FACADES + OTHER_APP_FORBIDDEN:
        assert no_reference(raw, name), "fixture or other candidate class leaked into HC app: " + name
    for forbidden in FACTORY_METHODS + OTHER_FORBIDDEN:
        assert forbidden not in raw, forbidden


def verify_test_dex(apk):
    definitions, raw = dex_surface(apk)
    for name in FIXTURE + TESTS:
        assert descriptor(name) in definitions, "missing actual HC test class: " + name
    for name in FIXTURE_UI:
        assert no_reference(raw, name), "synthetic UI leaked into HC instrumentation: " + name
    for name in SHARED:
        assert descriptor(name) not in definitions, "shared app class incorrectly duplicated in HC test: " + name


def verify_test_permissions(aapt, apk):
    # Preserve the existing instrumentation allowlist; no health, BLE/network or
    # other permission may enter the test package. A receiver permission may be
    # emitted by AndroidX for either instrumented/target package.
    package = PACKAGE + ".test"
    allow = {"android.permission.REORDER_TASKS", package+".DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION",
             PACKAGE+".DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION"}
    lines = subprocess.check_output([str(aapt), "dump", "permissions", str(apk)],
                                    text=True, encoding="utf-8", errors="strict").splitlines()
    if not lines or lines[0] != "package: " + package:
        raise ValueError("wrong HC test APK package")
    found = set()
    for line in lines[1:]:
        line = line.strip()
        if line.startswith("uses-permission"):
            m = re.fullmatch(r"uses-permission: name='([^']+)'(?:\s+.*)?", line)
            if not m or m[1] in found or m[1] not in allow:
                raise ValueError("unexpected HC test APK requested permission")
            found.add(m[1])
    verify_permissions(aapt, apk, package, found)
    tree = subprocess.check_output([str(aapt), "dump", "xmltree", str(apk), "AndroidManifest.xml"],
                                   text=True, encoding="utf-8", errors="strict")
    if not re.search(r'android:targetPackage[^\n]*="' + re.escape(PACKAGE) + r'"', tree) or "androidx.test.runner.AndroidJUnitRunner" not in tree:
        raise ValueError("wrong HC instrumentation target or runner")


def verify(aapt, apk, test_apk):
    if sys.flags.optimize:
        raise ValueError("APK assertion checks must not be disabled")
    if Path(apk).resolve() == Path(test_apk).resolve():
        raise ValueError("HC app and instrumentation must be separate APK files")
    expected = ordinary_permissions(PACKAGE) | {
        "android.permission.health.READ_WEIGHT", "android.permission.health.READ_SLEEP", "android.permission.health.READ_STEPS"}
    with frozen_apk(apk) as app_digest, frozen_apk(test_apk) as test_digest:
        verify_permissions(aapt, apk, PACKAGE, expected)
        verify_app_dex(apk)
        verify_test_permissions(aapt, test_apk)
        verify_test_dex(test_apk)
    print("PASS isolated .m5hc app read-only permissions and actual test-only fixture definitions", app_digest, test_digest)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--aapt", required=True, type=Path)
    parser.add_argument("--apk", required=True, type=Path)
    parser.add_argument("--test-apk", required=True, type=Path)
    args = parser.parse_args()
    verify(args.aapt, args.apk, args.test_apk)
