"""Actual M2 editor reflow on dedicated offline synthetic API36 AVDs.

The caller provisions a synthetic device PIN and an A-space draft with the exact
fixture value. Start in the editor, or on its lock screen after a posture change.
No app-internal authentication bypass, no test-only app content, no real devices.
"""
import argparse
import getpass
import re
import sys
import time

from verify_android_auth import current_focus, hierarchy, open_slot, opened_slot, wait_for
from verify_android_restart import adb, pkg, require, serial

VALUE = "75.1234"
DEVICES = {"book": ("emulator-5588", "HealthDesk_API36_Fold"),
           "flip": ("emulator-5590", "HealthDesk_API36_Flip"),
           "resize": ("emulator-5586", "HealthDesk_API36_16K_M1")}


def tree():
    return hierarchy(adb) if pkg + "/" in current_focus(adb) else None


def node(label, root):
    return next((n for n in root.iter("node") if n.get("package") == pkg
                 and n.get("text") == label and n.get("enabled") == "true"), None) if root is not None else None


def outcome():
    root = tree()
    if root is None:
        return None
    editing = any(n.get("package") == pkg and n.get("class") == "android.widget.EditText"
                  and n.get("text") == VALUE for n in root.iter("node"))
    locked = node("Unlock local space", root) is not None
    if locked:
        require(not any(VALUE in n.get("text", "") for n in root.iter("node")
                        if n.get("package") == pkg), "draft leaked on lock screen")
        return "locked"
    if editing:
        require(opened_slot(root, pkg, "A"), "wrong active space")
        return "active"
    return None


def scroll_editor(root, forward):
    # Only the actual application's largest scrollable region; never tap obscured content.
    regions = []
    for n in root.iter("node"):
        if n.get("package") == pkg and n.get("scrollable") == "true":
            bounds = tuple(map(int, re.findall(r"\d+", n.get("bounds", ""))))
            if len(bounds) == 4 and bounds[0] < bounds[2] and bounds[1] < bounds[3]:
                regions.append(bounds)
    if not regions:
        return False
    a,b,c,d = max(regions, key=lambda v: (v[2]-v[0])*(v[3]-v[1]))
    x = (a+c)//2
    lo, hi = b+(d-b)//5, b+(d-b)*4//5
    start, end = (hi,lo) if forward else (lo,hi)
    adb("shell", "input", "swipe", str(x), str(start), str(x), str(end), "300")
    return True


def seek_outcome():
    # A short landscape viewport can show the editor heading but legitimately clip the
    # field below the fold. Search by scrolling, not by treating clipping as data loss.
    for step in range(7):
        result = outcome()
        if result:
            return result
        root = tree()
        if root is not None and opened_slot(root, pkg, "A"):
            scroll_editor(root, step < 4)
        time.sleep(.35)
    return None


def tap_resume():
    # ElementTree leaf nodes are false in boolean context. Return a nonempty tuple.
    n = wait_for(lambda: (n,) if (n := node("Resume weight draft", tree())) is not None else None,
                 "resume draft")[0]
    a, b, c, d = map(int, re.findall(r"\d+", n.get("bounds")))
    require(a < c and b < d, "resume bounds")
    adb("shell", "input", "tap", str((a+c)//2), str((b+d)//2))


def run():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=DEVICES)
    parser.add_argument("--rounds", type=int, default=20)
    args = parser.parse_args()
    require(1 <= args.rounds <= 20, "round bounds")
    expected_serial, expected_name = DEVICES[args.mode]
    require(serial == expected_serial and adb("emu", "avd", "name").splitlines()[0].strip()
            == expected_name, "dedicated M2 AVD only")
    require(adb("shell", "getprop", "ro.build.version.sdk").strip() == "36", "API36")
    require(adb("shell", "settings", "get", "global", "airplane_mode_on").strip() == "1", "offline")
    if args.mode == "resize":
        require(adb("shell", "getconf", "PAGE_SIZE").strip() == "16384", "16KB")
    pin = getpass.getpass("Synthetic AVD PIN: ") if sys.stdin.isatty() else input()
    require(re.fullmatch(r"\d{6}", pin), "synthetic PIN only")
    locks = 0

    def observe():
        nonlocal locks
        result = wait_for(seek_outcome, "draft or privacy lock", 20)
        if result == "locked":
            locks += 1
            open_slot(adb, pkg, "A", pin)
            tap_resume()
            wait_for(lambda: seek_outcome() == "active", "same durable draft", 20)

    try:
        observe()
        for round_number in range(1, args.rounds + 1):
            if args.mode == "resize":
                for size in ("1198x1800", "1200x1800", "1678x2000", "1680x2000", "2000x920"):
                    adb("shell", "wm", "size", size)
                    wait_for(lambda: "Override size: " + size in adb("shell", "wm", "size"), "size reached", 10)
                    print("CHECK resize", round_number, size, flush=True)
                    observe()
            else:
                for state in (2, 3, 1):
                    adb("shell", "cmd", "device_state", "state", str(state))
                    wait_for(lambda: adb("shell", "cmd", "device_state", "print-state").strip() == str(state),
                             "posture reached", 10)
                    time.sleep(.8)
                    observe()
            print("PASS actual M2", args.mode, "round", round_number, "locks", locks, flush=True)
    finally:
        if args.mode == "resize":
            adb("shell", "wm", "size", "reset")
        else:
            adb("shell", "cmd", "device_state", "state", "reset")


if __name__ == "__main__":
    run()
