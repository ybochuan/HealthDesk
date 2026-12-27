"""Synthetic M1 crash/restart. Only on the ephemeral HealthDesk API36 Pixel 7/16K AVD."""
import getpass
import os
import re
import subprocess
import sys
import uuid
from verify_android_auth import open_slot

pkg = "org.healthdesk.preview"
serial = os.environ["ANDROID_SERIAL"]


def adb(*args):
    return subprocess.run(["adb", "-s", serial, *args], stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                          stderr=subprocess.STDOUT, timeout=55).stdout.decode("utf8", "replace")


def require(ok, what):
    if not ok:
        raise SystemExit(what)


def authenticate(pin):
    adb("shell", "am", "force-stop", pkg)
    adb("shell", "am", "start", "-W", "-n", pkg + "/.MainActivity")
    open_slot(adb, pkg, 'A', pin)


def run():
    require(re.fullmatch(r"emulator-\d+", serial), "emulator only")
    require(adb("emu", "avd", "name").splitlines()[0].strip() in
            ("HealthDesk_API36_16K", "HealthDesk_API36_16K_M1", "HealthDesk_API36_Pixel7"), "wrong AVD")
    require(adb("shell", "getprop", "ro.build.version.sdk").strip() == "36", "SDK")
    pin = getpass.getpass("Synthetic AVD PIN: ") if sys.stdin.isatty() else input()
    require(re.fullmatch(r"\d{6}", pin), "synthetic PIN only")
    require(sys.argv[1:] in ([], ["--media"]), "expected optional --media on a disposable device")
    groups = [("space", ("INTENT", "KEY", "WRAPPED", "BEFORE_ROOM", "VERIFIED", "PUBLISHED")),
                             ("backup", ("INTENT", "WRITTEN", "VERIFIED", "PUBLISHED"))]
    if sys.argv[1:]:
        groups = [("media", ("INTENT", "INSERTED", "BOUND", "SYNCED", "VERIFIED", "VISIBLE", "RECEIPT"))]
    for category, phases in groups:
        for phase in phases:
            checkpoint = f"{category}-{phase}"
            case = str(uuid.uuid4())
            authenticate(pin)
            for verify in ("no", "yes"):
                result = adb("shell", "am", "instrument", "-w", "-e", "class", pkg + ".RecoveryTest#restart",
                             "-e", "caseId", case, "-e", "checkpoint", checkpoint, "-e", "verify", verify,
                             pkg + ".test/androidx.test.runner.AndroidJUnitRunner")
                if verify == "no":
                    require("Process crashed" in result or "Process died" in result, "expected death " + checkpoint)
                else:
                    require("OK (1 test)" in result, "failed reconciliation " + checkpoint)
            print("PASS", checkpoint, flush=True)


if __name__ == "__main__":
    run()
