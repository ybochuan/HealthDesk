"""Control two installed test APKs on the fresh HD05eSynthetic AVD, never a phone."""
import argparse
import subprocess
import time

APP = "org.healthdesk.preview.m5hc"
WRITER = "org.healthdesk.synthetic.hc05e"
ADB = ["adb", "-s", "emulator-5584"]


def adb(*args):
    return subprocess.check_output(ADB + list(args), timeout=45, text=True).strip()


def shell(*args):
    return adb("shell", *args)


def ensure_lab():
    if (adb("emu", "avd", "name").splitlines()[0] != "HD05eSynthetic"
            or shell("getprop", "ro.boot.qemu.avd_name") != "HD05eSynthetic"
            or shell("getprop", "ro.build.version.sdk") != "36"
            or shell("getprop", "ro.product.cpu.abi") != "x86_64"):
        raise RuntimeError("Wrong synthetic AVD")
    for package in (APP, APP + ".test", WRITER):
        if not shell("pm", "path", package).startswith("package:"):
            raise RuntimeError("Missing synthetic APK")


def permission(operation, package, kind):
    ensure_lab()
    action = "WRITE_" if package == WRITER else "READ_"
    shell("pm", operation, package, "android.permission.health." + action + kind)


def seed(phase):
    ensure_lab()
    output = shell("am", "instrument", "-w", "-e", "mode", phase, WRITER + "/.Seed")
    if "fixture=" + phase + "-ok" not in output or "INSTRUMENTATION_CODE: -1" not in output:
        raise RuntimeError(output)


def test(mode):
    ensure_lab()
    phases = {"fresh": ["initial"], "all": ["initial", "delta"], "seeded": ["delta"]}.get(mode, [])
    for phase in phases:
        for state in ("ready", "done"):
            shell("run-as", APP, "rm", "-f", f"cache/hc05e-{phase}-{state}")
    cmd = ADB + ["shell", "am", "instrument", "-w", "-e", "class",
                 "org.healthdesk.preview.HcEmulatorTest", "-e", "synthetic05e", mode,
                 APP + ".test/androidx.test.runner.AndroidJUnitRunner"]
    with subprocess.Popen(cmd, stdout=subprocess.PIPE, text=True) as proc:
        try:
            for phase in phases:
                end = time.monotonic() + 120
                while proc.poll() is None and time.monotonic() < end:
                    if f"hc05e-{phase}-ready" in shell("run-as", APP, "ls", "cache").splitlines():
                        seed(phase)
                        shell("run-as", APP, "touch", f"cache/hc05e-{phase}-done")
                        break
                    time.sleep(.5)
            output, _ = proc.communicate(timeout=100)
        finally:
            if proc.poll() is None:
                proc.kill()
    print(mode, output, flush=True)
    if proc.returncode or "OK (1 test)" not in output:
        raise RuntimeError(mode)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("mode", choices=("fresh", "all", "seeded", "denied", "revoked"))
    args = parser.parse_args()
    ensure_lab()
    if args.mode in ("fresh", "all", "denied"):
        for kind in ("WEIGHT", "SLEEP", "STEPS"):
            permission("revoke", APP, kind)
        test("denied")
    if args.mode in ("fresh", "all", "seeded"):
        for kind in ("WEIGHT", "SLEEP", "STEPS"):
            permission("grant", WRITER, kind)
            permission("grant", APP, kind)
        test(args.mode)
    if args.mode not in ("fresh", "denied"):
        permission("revoke", APP, "WEIGHT")
        test("revoked")
