"""Synthetic API36 credential UI readiness, with no automatic credential retries."""
import re
import time
import xml.etree.ElementTree as ET


def slot_button(root, pkg, slot):
    for node in root.iter('node'):
        if (node.get('package') == pkg and node.get('clickable') == 'true' and
                node.get('enabled') == 'true' and any(
                    child.get('package') == pkg and child.get('text') in
                    ('Unlock space ' + slot, 'Create space ' + slot, '解锁空间 ' + slot) for child in node.iter('node'))):
            bounds = tuple(map(int, re.findall(r'\d+', node.get('bounds', ''))))
            if len(bounds) == 4 and bounds[0] < bounds[2] and bounds[1] < bounds[3]:
                return bounds
    return None


def credential_ready(root, focus):
    return 'BiometricPrompt}' in focus and any(
        n.get('package') == 'com.android.systemui' and
        n.get('resource-id') == 'com.android.systemui:id/lockPassword' and
        n.get('class') == 'android.widget.EditText' and
        n.get('focused') == n.get('enabled') == n.get('password') == 'true'
        for n in root.iter('node'))


def opened_slot(root, pkg, slot):
    return any(n.get('package') == pkg and n.get('text', '').startswith(('Space ' + slot + ' ·', '空间 ' + slot + ' ·'))
               for n in root.iter('node'))


def wait_for(test, stage, seconds=25):
    deadline = time.monotonic() + seconds
    while time.monotonic() < deadline:
        value = test()
        if value:
            return value
        time.sleep(.2)
    raise RuntimeError('credential regression: ' + stage + ' not observed')


def current_focus(adb):
    return next((line for line in adb('shell', 'dumpsys', 'window').splitlines()
                 if 'mCurrentFocus=' in line), '')


def requesting_activity_ready(adb, pkg):
    # Each split task may report its own resumed activity. Require the
    # actual focused app and window as well as this task's resumed activity;
    # the application itself requires the real OS top-resumed callback.
    windows = adb('shell', 'dumpsys', 'window').splitlines()
    if not all(any(field in line and (' ' + pkg + '/') in line for line in windows)
               for field in ('mCurrentFocus=', 'mFocusedApp=')):
        return False
    return any('topResumedActivity=' in line and (' ' + pkg + '/') in line
               for line in adb('shell', 'dumpsys', 'activity', 'activities').splitlines())


def hierarchy(adb):
    path = '/data/local/tmp/hd-auth-readiness.xml'
    if 'dumped to' not in adb('shell', 'uiautomator', 'dump', path):
        return None
    try:
        return ET.fromstring(adb('shell', 'cat', path))
    except ET.ParseError:
        return None


def open_slot(adb, pkg, slot, pin):
    def button():
        if not requesting_activity_ready(adb, pkg):
            return None
        root = hierarchy(adb)
        return slot_button(root, pkg, slot) if root is not None and requesting_activity_ready(adb, pkg) else None

    x, y, r, b = wait_for(button, 'enabled member button')
    adb('shell', 'input', 'tap', str((x+r)//2), str((y+b)//2))

    def input_ready():
        focus = current_focus(adb)
        if 'BiometricPrompt}' not in focus:
            return False
        root = hierarchy(adb)
        return root is not None and credential_ready(root, current_focus(adb))

    wait_for(input_ready, 'focused system credential field')
    # Exactly one submission; never send credentials if the system prompt is not ready.
    adb('shell', 'input', 'text', pin)
    adb('shell', 'input', 'keyevent', 'ENTER')
    started = time.monotonic()
    wait_for(lambda: requesting_activity_ready(adb, pkg), 'return to focused top-resumed requesting app')
    returned = time.monotonic() - started

    def visible():
        if pkg + '/' not in current_focus(adb):
            return False
        root = hierarchy(adb)
        return root is not None and opened_slot(root, pkg, slot)

    wait_for(visible, 'requested member visible')
    return returned, time.monotonic() - started


def run():
    import argparse
    import getpass
    import subprocess
    import sys
    from verify_android_restart import adb, pkg, require, serial

    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--rounds', type=int, default=10)
    parser.add_argument('--load-rounds', type=int, default=0,
                        help='last N rounds run one bounded guest CPU worker')
    args = parser.parse_args()
    require(1 <= args.rounds <= 20 and 0 <= args.load_rounds <= args.rounds, 'round bounds')
    require(re.fullmatch(r"emulator-\d+", serial) and
            adb('emu', 'avd', 'name').splitlines()[0].strip() in
            ('HealthDesk_API36_Pixel7', 'HealthDesk_API36_16K', 'HealthDesk_API36_16K_M1'), 'isolated AVD only')
    require(adb('shell', 'getprop', 'ro.build.version.sdk').strip() == '36' and
            adb('shell', 'getconf', 'PAGE_SIZE').strip() in ('4096', '16384'), 'API 36 only')
    pin = getpass.getpass('Synthetic AVD PIN: ') if sys.stdin.isatty() else input()
    require(re.fullmatch(r'\d{6}', pin), 'synthetic PIN only')
    failed = []
    for i in range(args.rounds):
        slot = 'AB'[i % 2]
        stressed = i >= args.rounds - args.load_rounds
        load = None
        try:
            adb('shell', 'am', 'force-stop', pkg)
            if stressed:
                load = subprocess.Popen(['adb', '-s', serial, 'shell', 'timeout', '20', 'sh', '-c',
                                         "'while :; do :; done'"], stdout=subprocess.DEVNULL,
                                        stderr=subprocess.DEVNULL)
                time.sleep(.3)
                if load.poll() is not None:
                    raise RuntimeError('bounded guest load did not start')
            adb('shell', 'am', 'start', '-W', '-n', pkg + '/.MainActivity')
            returned, visible = open_slot(adb, pkg, slot, pin)
            print(f'PASS {i+1} {slot} load={stressed} focus={returned:.2f}s visible={visible:.2f}s', flush=True)
        except (RuntimeError, subprocess.TimeoutExpired) as exc:
            failed.append(i+1)
            # Never log passwords, UI dumps, or subprocess arguments.
            stage = str(exc) if isinstance(exc, RuntimeError) else 'ADB timeout'
            print(f'FAIL {i+1}: {stage}', flush=True)
        finally:
            if load:
                try:
                    if load.wait(timeout=22) != 124 and i+1 not in failed:
                        failed.append(i+1)
                        print(f'FAIL {i+1}: guest load did not time out as expected', flush=True)
                except subprocess.TimeoutExpired:
                    load.terminate()
                    load.wait()
                    if i+1 not in failed:
                        failed.append(i+1)
                        print(f'FAIL {i+1}: guest load failed to terminate', flush=True)
            adb('shell', 'am', 'force-stop', pkg)
    print(f'{args.rounds-len(failed)}/{args.rounds}; failures={failed}', flush=True)
    raise SystemExit(bool(failed))


if __name__ == '__main__':
    run()
