"""Only the synthetic package created by TransferTest, between two ephemeral API36 AVDs."""
import argparse
import getpass
import hashlib
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import time
import uuid
from xml.etree import ElementTree

from verify_android_restart import authenticate, pkg, require, serial


def call(target, *args):
    return subprocess.check_output(["adb", "-s", target, *args], stdin=subprocess.DEVNULL,
                                   stderr=subprocess.DEVNULL, timeout=40).decode("utf8", "replace").strip()


def device(target, names, page):
    require(re.fullmatch(r"emulator-\d+", target), "emulator only")
    require(call(target, "emu", "avd", "name").splitlines()[0].strip() in names, "AVD")
    require(call(target, "shell", "getprop", "ro.build.version.sdk") == "36", "API")
    require(call(target, "shell", "getconf", "PAGE_SIZE") == str(page), "page size")


def installed_digest(target, package):
    paths = call(target, "shell", "pm", "path", package).splitlines()
    require(len(paths) == 1 and paths[0].startswith("package:/data/app/"), "expected one installed APK")
    with tempfile.TemporaryDirectory() as raw:
        apk = Path(raw) / "installed.apk"
        call(target, "pull", paths[0].removeprefix("package:"), str(apk))
        with apk.open("rb") as stream:
            return hashlib.file_digest(stream, "sha256").digest()


def reinstall(app, test, path, packet, wire):
    # Explicit opt-in for a disposable emulator that ran the synthetic export.
    for package, apk in ((pkg, app), (pkg + ".test", test)):
        with apk.open("rb") as stream:
            require(installed_digest(serial, package) == hashlib.file_digest(stream, "sha256").digest(),
                    "installed APK differs from the requested reinstall")
    for package in (pkg + ".test", pkg):
        require(call(serial, "uninstall", package) == "Success", "uninstall failed")
        installed = call(serial, "shell", "pm", "list", "packages", package).splitlines()
        require("package:" + package not in installed, "package still installed")
    call(serial, "pull", path, str(packet))
    require(packet.read_bytes() == wire, "shared export was modified or removed on uninstall")
    for apk in (app, test):
        require(call(serial, "install", str(apk)).splitlines()[-1:] == ["Success"], "reinstall failed")
    empty = call(serial, "shell", "run-as", pkg, "sh", "-c",
                 "'test ! -e no_backup/space-A.v2 && test ! -e no_backup/synthetic-transfer && echo empty'")
    require(empty == "empty", "old application data returned")
    print("PASS uninstalled and reinstalled both APKs; original shared ciphertext intact; fresh app data",
          flush=True)


def run():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--uninstall-reinstall", nargs=2, type=Path, metavar=("APP_APK", "TEST_APK"),
                      help="uninstall only the two synthetic packages on the disposable 16KB test AVD")
    mode.add_argument("--pause-source", action="store_true",
                      help="pause the disposable 4KB source AVD while authenticating and restoring")
    options = parser.parse_args()
    source = serial if options.uninstall_reinstall else os.environ["HD_SOURCE_AVD"]
    if not options.uninstall_reinstall:
        device(source, {"HealthDesk_API36_Pixel7"}, 4096)
        require(source != serial, "distinct AVDs")
    device(serial, {"HealthDesk_API36_16K", "HealthDesk_API36_16K_M1"}, 16384)
    if options.uninstall_reinstall:
        require(call(serial, "emu", "avd", "name").splitlines()[0].strip() == "HealthDesk_API36_16K_M1",
                "disposable M1 AVD required for uninstall")
    require(call(serial, "shell", "getprop", "pm.16kb.app_compat.disabled") == "true" and
            call(serial, "shell", "getprop", "bionic.linker.16kb.app_compat.enabled") == "false",
            "compatibility must be off")
    pin = getpass.getpass("Synthetic destination PIN: ") if sys.stdin.isatty() else input()
    require(re.fullmatch(r"\d{6}", pin), "synthetic PIN only")
    operation = uuid.UUID(call(source, "shell", "run-as", pkg, "cat", "no_backup/synthetic-transfer"))
    folder = "/sdcard/Download/HealthDesk"
    name = f"HealthDesk-{operation}.hdmb"
    path = folder + "/" + name
    call(serial, "shell", "mkdir", "-p", folder)
    with tempfile.TemporaryDirectory() as raw:
        packet = Path(raw) / name
        def fetch(target, file):
            require(int(call(target, "shell", "stat", "-c", "%s", path)) in range(99, 4097), "length")
            call(target, "pull", path, str(file))
            return file.read_bytes()
        wire = fetch(source, packet)
        require(wire[:4] == b"HDMB" and len(wire) <= 4096, "format")
        if options.uninstall_reinstall:
            reinstall(*options.uninstall_reinstall, path, packet, wire)
        else:
            if call(serial, "shell", f"if test -e {path}; then echo present; fi") != "present":
                call(serial, "push", str(packet), path)
            require(fetch(serial, Path(raw) / "readback") == wire, "cross-device ciphertext")
            print("PASS copied the exact ciphertext between isolated 4096 and 16384 AVDs", flush=True)
    if options.pause_source:
        require(call(source, "emu", "avd", "stop") == "OK", "pause source")
        try:
            restore(pin, name)
        finally:
            call(source, "emu", "avd", "start")
    else:
        restore(pin, name)


def restore(pin, name):
    authenticate(pin)
    instrument = subprocess.Popen(["adb", "-s", serial, "shell", "am", "instrument", "-w",
        "-e", "class", pkg + ".TransferTest#primaryVolumeRoundTrip", "-e", "transfer", "receive",
        pkg + ".test/androidx.test.runner.AndroidJUnitRunner"], stdin=subprocess.DEVNULL, stdout=subprocess.PIPE)
    selected = False
    for _ in range(6):
        time.sleep(1)
        if instrument.poll() is not None:
            break
        call(serial, "shell", "uiautomator", "dump", "/data/local/tmp/hd-transfer.xml")
        tree = ElementTree.fromstring(call(serial, "shell", "cat", "/data/local/tmp/hd-transfer.xml"))
        nodes = [n for n in tree.iter("node") if n.get("package") in
                 {"com.google.android.documentsui", "com.android.documentsui"} and n.get("text") == name]
        if len(nodes) == 1:
            x, y, right, bottom = map(int, re.findall(r"\d+", nodes[0].get("bounds")))
            call(serial, "shell", "input", "tap", str((x+right)//2), str((y+bottom)//2))
            selected = True
            break
    report = instrument.communicate(timeout=50)[0].decode("utf8", "replace")
    print(report)
    require(selected and "OK (1 test)" in report, "local picker or restoration failed")


if __name__ == "__main__":
    run()
