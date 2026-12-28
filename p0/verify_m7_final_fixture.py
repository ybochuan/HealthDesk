"""Final M7 native + foreground fixture verification; exactly two disposable API36 AVDs.
Requires preinstalled SHA-matched application and instrumentation APKs. No install,
credential provisioning, radio access, real phone or real data.
"""
import argparse
from dataclasses import dataclass
import getpass
import os
import re
import subprocess
import sys
import time
from pathlib import Path
from verify_android_auth import hierarchy, current_focus, requesting_activity_ready, open_slot, opened_slot, wait_for

TARGETS = {
    4096: ('emulator-5592', 'HDM7Final4KSynthetic'),
    16384: ('emulator-5590', 'HDM7Final16KSynthetic'),
}
ACTIVE_SERIAL = None
PKG = 'org.healthdesk.preview.m7native'
TEST_PKG = PKG + '.test'
RUNNER = TEST_PKG + '/androidx.test.runner.AndroidJUnitRunner'
TEST_CLASS = 'org.healthdesk.preview.ExperimentRevocationsTest'
EXPECTED_METHODS = frozenset({
    'legacyReplacementAndExplicitClearKeepExistingSemantics',
    'neitherLegacyNorAnotherClaimCanOvertakeTheExclusiveOwner',
    'concurrentClaimCannotStartWhileCallbackRunsOutsideSlotLock',
    'failingCleanupCannotPreventLockOrAllowAnotherOwner',
    'rejectedForegroundRegistrationClosesLocalControllerWithoutReplacingOwner',
    'failedCleanupPreventsUnregisteredForegroundWorkAndClosesRejectedController',
    'exceptionWhileDisposingNeverStartedControllerKeepsSlotClosed',
})

@dataclass(frozen=True)
class Target:
    serial: str
    avd: str
    page: int
    app_sha: str
    test_sha: str

def target_for(serial, avd, page, app_sha, test_sha):
    require(TARGETS.get(page) == (serial,avd), 'not an exact dedicated emulator pair')
    require(all(re.fullmatch(r'[0-9a-f]{64}', x) for x in (app_sha,test_sha))
            and app_sha != test_sha, 'distinct frozen app/test SHA256 required')
    return Target(serial,avd,page,app_sha,test_sha)
TITLE = 'M7 synthetic callback fixture'
START = 'Run one synthetic exercise'
REVIEWED = 'Synthetic callback accepted; no record created'
EXIT = 'Exit experiment'
LOCKED = 'Unlock local space'


def require(ok, message):
    if not ok:
        raise RuntimeError(message)


def adb(*args, timeout=55):
    binary = os.environ['M7_FIXTURE_ADB']
    require(ACTIVE_SERIAL in {x[0] for x in TARGETS.values()}, 'target not selected')
    require(Path(binary).name.lower() in ('adb', 'adb.exe'), 'ADB binary required')
    try:
        result = subprocess.run([binary, '-s', ACTIVE_SERIAL, *args], stdin=subprocess.DEVNULL,
                                stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=timeout)
    except subprocess.TimeoutExpired:
        # Don't reveal command arguments (the synthetic PIN is stdin-owned).
        raise RuntimeError('ADB command timed out') from None
    require(result.returncode == 0,'ADB command failed')
    return result.stdout.decode('utf-8', 'replace')


def installed_sha(call, package, expected):
    paths = call('shell','pm','path',package).strip().splitlines()
    require(len(paths) == 1, 'expected one frozen monolithic APK')
    match = re.fullmatch(r'package:(/data/app/[A-Za-z0-9_~+./=-]+/base\.apk)',paths[0])
    require(match is not None, 'unsafe or unexpected installed APK path')
    apk = match.group(1)
    require('..' not in apk.split('/'), 'unexpected APK path components')
    fields = call('shell','sha256sum',apk).split()
    require(fields == [expected,apk], 'installed frozen APK SHA256 mismatch')


def identity(call,target):
    require(target_for(target.serial,target.avd,target.page,target.app_sha,target.test_sha) == target,
            'invalid target')
    name = call('emu','avd','name').splitlines()
    require(bool(name) and name[0].strip() == target.avd, 'wrong dedicated AVD')
    require(call('shell','getprop','ro.build.version.sdk').strip() == '36', 'API36 only')
    require(call('shell','getprop','ro.kernel.qemu').strip() == '1', 'emulator only')
    require(call('shell','getconf','PAGE_SIZE').strip() == str(target.page), 'wrong actual page size')
    installed_sha(call,PKG,target.app_sha)
    installed_sha(call,TEST_PKG,target.test_sha)
    expected = 'instrumentation:'+RUNNER+' (target='+PKG+')'
    require(call('shell','pm','list','instrumentation').splitlines().count(expected) == 1,
            'exact frozen runner missing')


def verify_native_result(output):
    fields={};started=set();passed=set()
    for line in output.splitlines():
        if line.startswith('INSTRUMENTATION_STATUS: '):
            info = line.removeprefix('INSTRUMENTATION_STATUS: ').partition('=')
            if info[1] and info[0] in ('class','test'):
                fields[info[0]]=info[2]
        elif line.startswith('INSTRUMENTATION_STATUS_CODE:'):
            code=line.removeprefix('INSTRUMENTATION_STATUS_CODE:').strip()
            method=fields.get('test')
            require(fields.get('class')==TEST_CLASS and method in EXPECTED_METHODS,
                    'unexpected instrumentation class or method')
            if code=='1':
                require(method not in started,'duplicate instrumentation start')
                started.add(method)
            elif code=='0':
                require(method in started and method not in passed,'invalid or duplicate completion')
                passed.add(method)
            else:
                raise RuntimeError('instrumentation failed, skipped or did not complete')
            fields={}
    require(started==passed==EXPECTED_METHODS,'not all seven exact tests completed')
    lines=[line.strip() for line in output.splitlines()]
    require(lines.count('OK (7 tests)')==1 and lines.count('INSTRUMENTATION_CODE: -1')==1
            and not any('FAILURES!!!' in line or line.startswith('INSTRUMENTATION_FAILED') for line in lines),
            'invalid instrumentation completion receipt')
    return len(passed)


def run_native(target):
    identity(adb,target)
    output=adb('shell','am','instrument','-w','-r','-e','class',TEST_CLASS,RUNNER,timeout=180)
    count=verify_native_result(output)
    identity(adb,target)
    print(f'PASS native revocation assertions {count}/7',flush=True)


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


def run_ui(target,pin):
    identity(adb,target)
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
    identity(adb,target)
    print('OK (5 UI scenarios)',flush=True)


def run():
    global ACTIVE_SERIAL
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--serial',required=True)
    parser.add_argument('--avd',required=True)
    parser.add_argument('--page-size',required=True,type=int,choices=(4096,16384))
    parser.add_argument('--app-sha256',required=True)
    parser.add_argument('--test-sha256',required=True)
    args=parser.parse_args()
    target=target_for(args.serial,args.avd,args.page_size,args.app_sha256,args.test_sha256)
    ACTIVE_SERIAL=target.serial
    identity(adb,target)
    pin=getpass.getpass('Disposable synthetic AVD PIN: ') if sys.stdin.isatty() else input()
    require(re.fullmatch(r'\d{6}',pin) is not None,'synthetic six-digit PIN only')
    print(f'Frozen M7 {target.avd} API36 page={target.page} app={target.app_sha} test={target.test_sha}',flush=True)
    run_native(target)
    run_ui(target,pin)


if __name__=='__main__':
    try: run()
    except (RuntimeError, EOFError, OSError):
        # Do not echo raw subprocess output, UI dumps, or credential arguments.
        print('FAIL synthetic M7 acceptance; see last completed stage',file=sys.stderr,flush=True)
        raise SystemExit(1) from None
