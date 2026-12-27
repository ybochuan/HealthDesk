"""Combined M1/M2 regression on the project's dedicated offline API36 AVDs only.

The matching signed instrumented APK must already be installed. PIN is entered
interactively or via a private synthetic stdin file, never a command argument.
The 16KB compatibility properties are set by the disposable emulator operator;
this harness only verifies them. No host, production data, or real device use.
"""
import argparse
import getpass
import re
import sys

from verify_android_auth import hierarchy, open_slot, wait_for
from verify_android_restart import adb, pkg, require, serial

DEVICES = {"4k": ("emulator-5584", "HealthDesk_API36_Pixel7", "4096"),
           "16k": ("emulator-5586", "HealthDesk_API36_16K_M1", "16384")}


def run():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("device", choices=DEVICES)
    args = parser.parse_args()
    expected_serial, avd, pages = DEVICES[args.device]
    require(serial == expected_serial and adb("emu", "avd", "name").splitlines()[0].strip() == avd,
            "dedicated AVD only")
    require(adb("shell", "getprop", "ro.build.version.sdk").strip() == "36", "API36")
    require(adb("shell", "getprop", "sys.boot_completed").strip() == "1", "boot complete")
    require(adb("shell", "settings", "get", "global", "airplane_mode_on").strip() == "1", "offline only")
    require(adb("shell", "getconf", "PAGE_SIZE").strip() == pages, "page size")
    if args.device == "16k":
        require(adb("shell", "getprop", "bionic.linker.16kb.app_compat.enabled").strip() == "false"
                and adb("shell", "getprop", "pm.16kb.app_compat.disabled").strip() == "true",
                "16KB compatibility disabled")
    pin = getpass.getpass("Synthetic AVD PIN: ") if sys.stdin.isatty() else input()
    require(re.fullmatch(r"\d{6}", pin), "synthetic PIN only")
    if "RUNNING_UNLOCKED" not in adb("shell", "dumpsys", "user"):
        adb("shell", "input", "keyevent", "82")
        def ready():
            root = hierarchy(adb)
            return root is not None and any(n.get("package") == "com.android.systemui"
                and n.get("resource-id") == "com.android.systemui:id/pinEntry"
                and n.get("class") == "android.widget.EditText"
                and n.get("focused") == n.get("enabled") == n.get("password") == "true"
                for n in root.iter("node"))
        wait_for(ready, "synthetic device keyguard field", 20)
        adb("shell", "input", "text", pin)
        adb("shell", "input", "keyevent", "ENTER")
        wait_for(lambda: "RUNNING_UNLOCKED" in adb("shell", "dumpsys", "user"), "device user unlocked", 20)
    adb("shell", "am", "force-stop", pkg)
    adb("shell", "am", "start", "-W", "-n", pkg + "/.MainActivity")
    open_slot(adb, pkg, "A", pin)
    print("PASS actual synthetic credential", flush=True)
    result = adb("shell", "am", "instrument", "-w", pkg + ".test/androidx.test.runner.AndroidJUnitRunner")
    print(result, flush=True)
    require("OK (21 tests)" in result and "FAILURES!!!" not in result, "combined suite result")
    require(adb("shell", "getconf", "PAGE_SIZE").strip() == pages, "page size after tests")
    if args.device == "16k":
        require(adb("shell", "getprop", "bionic.linker.16kb.app_compat.enabled").strip() == "false"
                and adb("shell", "getprop", "pm.16kb.app_compat.disabled").strip() == "true",
                "compatibility still disabled")


if __name__ == "__main__":
    run()