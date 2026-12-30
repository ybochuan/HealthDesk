"""Local Git and source inspection only. Requires full frozen history."""
import re
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
A = 'mobile/android/'
BASE = '82bbc8e7229e8d1dbb9c54568364e2d34082f494'
TIP = '73ab12170a05726531eb3572b20aec8b077dde5b'
STAGES = dict(
    B1='ce9b52fbdf80c547c2b78d56418fa3ff3486e035',
    C1='e67782dec15fbee2b0a9a2593545c7a98a3e5440',
    C2a='4013510d5e5f945086f7665661f8bc5551af9a7f',
    C4='31d191ad25a73d9bce4638df7c85a211ecdeb365',
    C3a='83333d71a1826aa2aafb276633886b7d0fee51c0',
    D1a='08b6894e55a63d160da22242d891ed9b7ec8fd08',
    D0='ac6b944e65df830f19f5caae585762dec074983c',
    D1bA='063291c0cab88c4a3dd41f130a1e2e70e184389f',
    C2bA='ea72aa33c07a81dbc1c488b6919adacf7e743496',
    C4test=TIP)
PREFIX = 'org.healthdesk.preview.'
CORE = ['Medication','Cycle','Oral','Life','Meal','Episode','Report','Encounter']
SHARED = 'M6CareNativeTest#memberJournalReopenIsolationRollbackAndOriginalOperation'

def require(ok, reason):
    if not ok:
        raise SystemExit(reason)

def git(*args):
    return subprocess.check_output(['git', *args], cwd=ROOT).decode().splitlines()

def tree(ref, *paths):
    return {path: meta.split()[2] for line in git('ls-tree','-r',ref,'--',*paths)
            for meta,path in [line.split('\t',1)]}

def manifests():
    current = tree(TIP, A, 'docs/quality', 'p0')
    prev = BASE
    changes = ['stage\tfrom\tto\told_blob\tstage_blob\tfrozen_blob\tpath']
    for stage, end in STAGES.items():
        count = 1 if stage=='B1' else 2
        require(git('rev-parse',end+'~'+str(count))==[prev],stage+' ancestry')
        paths = git('diff','--raw','--no-abbrev','--no-renames',prev,end)
        android = 0
        for line in paths:
            meta,path = line.split('\t')
            _,_,old,new,status = meta.split()
            require(status in ('A','M') and path.startswith((A,'docs/quality/')),path)
            android += path.startswith(A)
            changes.append('\t'.join((stage,prev,end,old,new,current[path],path)))
        require((android==0)==(stage=='C4test'),stage+' scope')
        print(stage,len(paths),'paths,',android,'Android')
        prev=end
    pins=['blob\tpath']
    for path,sha in sorted(current.items()):
        if path.startswith((A+'app/src/m6',A+'app/src/noM6/',A+'m6CareLab/',A+'gradle/')) or (
                path.startswith(A) and path.endswith(('.gradle','.lockfile','.properties','gradlew','gradlew.bat',
                '/MemberGate.kt','/MemberStore.kt','/MemberDatabase.java','/Snapshot.kt','/LocalTransfer.kt',
                '/AndroidManifest.xml'))) or path in ('p0/verify_m6_foreground.py','p0/verify_m6_06e.py',
                'p0/verify_m4_foreground.py','p0/verify_m6_follow_diagnostics.py','p0/android_ci_gate.py'):
            pins.append(sha+'\t'+path)
    tests = ['group\tselector\tline\tblob\tpath']
    for path,sha in sorted(current.items()):
        if not path.startswith(A+'app/src/m6Test/') or not path.endswith('.kt'):
            continue
        src=(ROOT/path).read_text(encoding='utf8')
        name=Path(path).stem
        require('package '+PREFIX[:-1] in src and 'class '+name in src and '@Ignore' not in src,path)
        found=list(re.finditer(r'@Test\s+fun\s+(\w+)\(\)',src))
        require(found and len(found)==src.count('@Test'),path)
        for match in found:
            method=name+'#'+match[1]
            group='excluded'
            if name in ['M6'+k+'NativeTest' for k in CORE]:
                group='ordinary'
                require(all(x in src for x in ('MemberStore.attach','open(create=false)',
                    'session.locked','@After','System.loadLibrary("sqlcipher")')),path)
            elif method==SHARED:
                group='care'
            elif name=='M6FollowForegroundTest':
                group='opt-in'
            tests.append('\t'.join((group,PREFIX+method,str(src[:match.start()].count('\n')+1),sha,path)))
    for group,n in [('ordinary',9),('care',1),('opt-in',1),('excluded',19)]:
        require(sum(l.startswith(group+'\t') for l in tests)==n,group)
    return {'changes.tsv':changes,'pins.tsv':pins,'methods.tsv':tests}

def verify():
    scope=HERE.relative_to(ROOT).as_posix()+'/'
    for path in git('diff','--name-only',TIP)+git('ls-files','--others','--exclude-standard'):
        require(path.startswith(scope),'outside review: '+path)
    require(git('rev-parse',TIP+':mobile/android')==git('rev-parse',STAGES['C2bA']+':mobile/android'),
            'C4 test delta')
    gradle=(ROOT/A/'app/build.gradle').read_text()
    for s in ("gradleProperty('m6Lab').orNull == 'true'",'appExperiments > 1',"applicationIdSuffix = '.m6'",
              "sourceSets.androidTest.java.srcDir 'src/m6Test/kotlin'", "sourceSets.debug.java.srcDir 'src/m6Lab/kotlin'",
              "sourceSets.main.java.srcDir 'src/noM6/kotlin'", "debugImplementation project(':m6CareLab')",
              "testInstrumentationRunner 'androidx.test.runner.AndroidJUnitRunner'", "buildToolsVersion '36.0.0'"):
        require(s in gradle,s)
    for name, lines in manifests().items():
        data=('\n'.join(lines)+'\n').encode()
        if sys.argv[1:]==['--generate']:
            (HERE/name).write_bytes(data)
        require((HERE/name).read_bytes().replace(b'\r\n',b'\n')==data,name)
        print(name,len(lines)-1)
    print('Frozen Android tree',git('rev-parse',TIP+':mobile/android')[0])
    print('Source inventory only. No Gradle or instrumentation execution.')

if __name__=='__main__':
    verify()
