"""Synthetic M7 candidate UI checks; dedicated 4KB API36 AVD only, no real Bluetooth/data.
The caller provides a disposable six-digit synthetic device PIN through stdin.
"""
import argparse
import getpass
import os
import re
import subprocess
import sys
import time
from pathlib import Path
from verify_android_auth import hierarchy, current_focus, requesting_activity_ready, open_slot, opened_slot, wait_for

SERIAL = 'emulator-5598'
AVD = 'HDM7NativeSynthetic'
PKG = 'org.healthdesk.preview.m7native'
TITLE = 'M7 synthetic callback fixture'
START = 'Run one synthetic exercise'
REVIEWED = 'Synthetic callback accepted; no record created'
EXIT = 'Exit experiment'
LOCKED = 'Unlock local space'


def require(ok, message):
    if not ok:
        raise RuntimeError(message)


def adb(*args):
    binary = os.environ['M7_FIXTURE_ADB']
    if Path(binary).name.lower() not in ('adb', 'adb.exe'):
        raise RuntimeError('ADB binary required')
    result = subprocess.run([binary, '-s', SERIAL, *args], stdin=subprocess.DEVNULL,
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=55)
    if result.returncode:
        raise RuntimeError('ADB command failed')
    return result.stdout.decode('utf-8', 'replace')


def identity():
    require(adb('emu','avd','name').splitlines()[0].strip() == AVD, 'wrong dedicated AVD')
    require(adb('shell','getprop','ro.build.version.sdk').strip() == '36', 'API36 only')
    require(adb('shell','getprop','ro.kernel.qemu').strip() == '1', 'emulator only')
    require(adb('shell','getconf','PAGE_SIZE').strip() == '4096', '4KB only')
    require(adb('shell','pm','path',PKG).startswith('package:'), 'M7 candidate missing')


def tree():
    return hierarchy(adb) if requesting_activity_ready(adb, PKG) else None


def texts(root):
    return {n.get('text', '') for n in root.iter('node') if n.get('package') == PKG} if root is not None else set()


def button(root, label):
    if root is None:
        return None
    for n in root.iter('node'):
        if n.get('package') != PKG or n.get('clickable') != 'true' or n.get('enabled') != 'true':
            continue
        if not any(x.get('package') == PKG and x.get('text') == label for x in n.iter('node')):
            continue
        v = tuple(map(int, re.findall(r'\d+', n.get('bounds',''))))
        if len(v) == 4 and v[0] < v[2] and v[1] < v[3]:
            return v
    return None


def scroll(root, forward):
    if root is None:
        return False
    regions=[]
    for n in root.iter('node'):
        if n.get('package') == PKG and n.get('scrollable') == 'true':
            v=tuple(map(int,re.findall(r'\d+',n.get('bounds',''))))
            if len(v)==4 and v[0]<v[2] and v[1]<v[3]:regions.append(v)
    if not regions:return False
    a,b,c,d=max(regions,key=lambda v:(v[2]-v[0])*(v[3]-v[1]));x=(a+c)//2
    lo,hi=b+(d-b)//5,b+(d-b)*4//5
    p,q=(hi,lo) if forward else (lo,hi)
    adb('shell','input','swipe',str(x),str(p),str(x),str(q),'300')
    return True


def tap(label, seek=False):
    for i in range(9 if seek else 1):
        root=tree();v=button(root,label)
        if v:
            x,y,a,b=v; adb('shell','input','tap',str((x+a)//2),str((y+b)//2));return
        if seek: scroll(root,i<5);time.sleep(.3)
    if not seek:
        v=wait_for(lambda:button(tree(),label),'button '+label)
        x,y,a,b=v;adb('shell','input','tap',str((x+a)//2),str((y+b)//2));return
    raise RuntimeError('button not observed: '+label)


def visible(label):
    return label in texts(tree())


def show_me():
    # The selected tab is intentionally not clickable after member reauthorization.
    # Use the page heading plus its independent member-state label, not the tab label alone.
    if not {'Me','Member database unlocked'} <= texts(tree()):
        tap('Me')
    wait_for(lambda:{'Me','Member database unlocked'} <= texts(tree()),'Me content')

def ready():
    root=tree()
    return button(root,START) is not None and REVIEWED not in texts(root) and EXIT not in texts(root)


def seek_ready():
    for i in range(9):
        if ready():return
        scroll(tree(),i<5);time.sleep(.3)
    require(ready(),'synthetic entry not ready')


def start_review():
    tap(START,True)
    wait_for(lambda:visible(REVIEWED),'synthetic status accepted')
    require(visible(EXIT),'exit not visible')


def open_member(slot,pin):
    open_slot(adb, PKG, slot, pin)
    require(opened_slot(tree(),PKG,slot),'wrong active member')


def lock(slot):
    tap('Space '+slot+' · Lock and switch')
    wait_for(lambda:visible(LOCKED),'locked UI')
    require(REVIEWED not in texts(tree()) and TITLE not in texts(tree()), 'fixture leaked to lock screen')


def run():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--provision',action='store_true',help='set a new synthetic PIN on the freshly created dedicated AVD')
    args=parser.parse_args();identity()
    pin=getpass.getpass('Disposable synthetic AVD PIN: ') if sys.stdin.isatty() else input()
    require(re.fullmatch(r'\d{6}',pin) is not None,'synthetic six-digit PIN only')
    if args.provision:
        result=adb('shell','locksettings','set-pin',pin)
        require('set' in result.lower() and 'failed' not in result.lower(),'synthetic PIN provisioning failed')
    adb('shell','am','force-stop',PKG);adb('shell','am','start','-W','-n',PKG+'/org.healthdesk.preview.MainActivity')
    open_member('A',pin);show_me();seek_ready();start_review();tap(EXIT,True);seek_ready()
    print('PASS A synthetic run and explicit exit resets status',flush=True)
    start_review();tap('Home');show_me();seek_ready();print('PASS navigation revokes prior synthetic status',flush=True)
    start_review();lock('A');open_member('A',pin);show_me();seek_ready();print('PASS lock and new A authorization do not restore old status',flush=True)
    lock('A');open_member('B',pin);show_me()
    for i in range(9):
        root=tree();require(root is not None and opened_slot(root,PKG,'B'),'B not open');
        require(not ({TITLE,START,REVIEWED,EXIT}&texts(root)),'M7 visible for B delegate')
        if not scroll(root,i<5):break
        time.sleep(.3)
    print('PASS B delegate has no M7 entry',flush=True)
    lock('B');open_member('A',pin);show_me();seek_ready();start_review()
    adb('shell','input','keyevent','KEYCODE_HOME');time.sleep(.6);adb('shell','am','start','-W','-n',PKG+'/org.healthdesk.preview.MainActivity')
    wait_for(lambda:visible(LOCKED),'lock after leaving app');require(REVIEWED not in texts(tree()),'old status after foreground loss')
    print('PASS leave app locks and suppresses status',flush=True)
    print('OK (5 UI scenarios)',flush=True)


if __name__=='__main__':run()
