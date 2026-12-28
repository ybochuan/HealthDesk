"""API 36 synthetic Pixel 7. Checks real system split-screen visibility and loss of ownership."""
import getpass
import re
import sys
import time
from xml.etree import ElementTree
from verify_android_restart import adb, pkg, require, serial
from verify_android_auth import open_slot

settings = "com.android.settings"
shell = ("shell", "dumpsys", "activity", "service", "SystemUIService", "WMShell", "splitscreen")


def tasks():
    value = adb("shell", "dumpsys", "activity", "activities")
    return {name: (number, state) for number, name, state in re.findall(
        r"[*] Task\{[^\n]+?#(\d+) type=standard A=\d+:(org\.healthdesk\.preview|com\.android\.settings)[^\s]* (.+)", value)}


def both(focus):
    current = tasks()
    require(all("visible=true" in current[name][1] and "mode=multi-window" in current[name][1]
                for name in [pkg, settings]), "both tasks must be visible in multi-window mode")
    require(any("mCurrentFocus=" in line and focus + "/" in line
                for line in adb("shell", "dumpsys", "window").splitlines()), "wrong focus, expected " + focus)


def nodes():
    both(pkg)
    adb("shell", "uiautomator", "dump", "/data/local/tmp/hd-split.xml")
    xml = ElementTree.fromstring(adb("shell", "cat", "/data/local/tmp/hd-split.xml"))
    return {n.get("text"): n.get("bounds") for n in xml.iter("node") if n.get("package") == pkg}


def locked():
    screen = nodes()
    require("Unlock local space" in screen and not any(" · Lock and switch" in t for t in screen), "not locked")
    return screen


def tap(x, y):
    adb("shell", "input", "tap", str(x), str(y))
    time.sleep(.8)


def run():
    require(re.fullmatch("emulator-[0-9]+", serial) and
            adb("emu", "avd", "name").splitlines()[0].strip() == "HealthDesk_API36_Pixel7", "isolated AVD only")
    require(adb("shell", "getprop", "ro.build.version.sdk").strip() == "36" and
            "1080x2400" in adb("shell", "wm", "size"), "API 36 Pixel 7 only")
    pin = getpass.getpass("Synthetic PIN: ") if sys.stdin.isatty() else input()
    require(re.fullmatch(r"\d{6}", pin), "synthetic PIN only")
    adb("shell", "am", "start", "-W", "-f", "0x14008000", "-a", "android.settings.SETTINGS")
    adb("shell", "am", "start", "-W", "-n", pkg + "/.MainActivity")
    initial = tasks()
    try:
        adb(*shell, "moveToSideStage", initial[settings][0], "1")
        time.sleep(1)
        adb("shell", "input", "swipe", "625", "1980", "625", "1760", "250")
        time.sleep(1)
        both(settings)
        tap(85, 175)
        for slot in "ABA":
            locked()
            open_slot(adb, pkg, slot, pin)
            require("Space " + slot + " · Lock and switch" in nodes(), "authentication")
            adb("shell", "input", "swipe", "625", "1980", "625", "1760", "250")
            time.sleep(1)
            both(settings)
            tap(85, 175)
            locked()
            print("PASS", slot, "simultaneously visible, settings focused, locked on return", flush=True)
    finally:
        adb(*shell, "exitSplitScreen", initial[pkg][0])


if __name__ == "__main__":
    run()
