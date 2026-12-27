"""API36 isolated fold emulator. Start locked with the permissions section expanded in English."""
import os
import re
import subprocess
import time
from xml.etree import ElementTree as ET

serial = os.environ['ANDROID_SERIAL']
if not re.fullmatch('emulator-[0-9]+', serial):
    raise SystemExit('Emulator only')


def adb(*args):
    return subprocess.check_output(['adb', '-s', serial, *args], timeout=20).decode().strip()


def require(condition):
    if not condition:
        raise SystemExit('Unexpected device or state')


require(adb('emu', 'avd', 'name').splitlines()[0].strip() == 'HealthDesk_API36_Fold')
require(adb('shell', 'getprop', 'ro.build.version.sdk') == '36')
try:
    for cycle in range(20):
        for posture in (1, 2, 3):
            adb('shell', 'cmd', 'device_state', 'state', str(posture))
            time.sleep(1)
            require(adb('shell', 'cmd', 'device_state', 'print-state') == str(posture))
            adb('shell', 'uiautomator', 'dump', '/data/local/tmp/hd-fold.xml')
            tree = ET.fromstring(adb('shell', 'cat', '/data/local/tmp/hd-fold.xml'))
            labels = set()
            for node in tree.iter('node'):
                if node.get('package') != 'org.healthdesk.preview' or not node.get('text'):
                    continue
                labels.add(node.get('text'))
                left, top, right, bottom = map(int, re.findall(r'\d+', node.get('bounds')))
                require(right > left and bottom > top)
                if posture == 2:
                    require(right <= 852 or left >= 916)
            require({'Screen lock', 'Unlock local space', 'Permissions and connections'} <= labels)
            require('Lock and switch' not in ' '.join(labels))
            print(cycle + 1, posture, 'locked, expanded', flush=True)
finally:
    adb('shell', 'cmd', 'device_state', 'state', 'reset')
