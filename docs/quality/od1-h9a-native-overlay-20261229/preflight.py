#!/usr/bin/env python3
"""Copy one reviewed test file to a new detached synthetic checkout only.
No Gradle, ADB, device, network, production modifications or writes to source snapshot.
"""
import argparse
import hashlib
from pathlib import Path
import re
import subprocess

HERE=Path(__file__).parent
BASE='f50aacf25121cc007ac95fa923b6a50aa2444809'
DEST=Path('mobile/android/app/src/androidTest/kotlin/org/healthdesk/preview/H9NativeReadProofTest.kt')
LOCK=HERE/'source-lock.tsv'
TEST=HERE/DEST.name
METHODS={
'fullSingleAddOriginalRowAndDistinctIdentity',
'localValidButOutsideCommonDomainNeverBecomesWitness',
'wrongMemberDelegateAndStaleLeaseNoWitness',
'minutePrecisionAndExplicitDstFoldRemainDistinct',
'unprovedZoneAndOverflowingUtcYearStayLocal',
'correctionAndPendingDraftNeverFlatten',
'cancelledLegacyRowIsNotNewSyncPermission',
'unknownAndPendingLegacyRowsRequireOriginalReview',
}

def blob(path):
    raw=path.read_bytes()
    return hashlib.sha1(b'blob '+str(len(raw)).encode()+b'\0'+raw).hexdigest()

def relative_plain(root, rel):
    """Reject symlink in every path component; lock files/overlay must be ordinary files."""
    p=root
    for component in Path(rel).parts:
        if component in ('..','.') or not component or component.startswith('/'):
            raise ValueError('invalid path')
        p=p/component
        if p.is_symlink(): raise ValueError('symlink rejected: '+str(rel))
    return p

def verify_sources(root):
    paths=[]
    for line in LOCK.read_text().splitlines():
        rel,expected=line.split('\t')
        if not re.fullmatch('[0-9a-f]{40}',expected) or not rel.startswith('mobile/android/'):
            raise ValueError('bad lock')
        p=relative_plain(root, rel)
        if not p.is_file() or blob(p)!=expected: raise ValueError('source mismatch: '+rel)
        paths.append(rel)
    if len(paths)!=25 or len(set(paths))!=25:
        raise ValueError('lock set drift')
    return len(paths)

def verify_test():
    src=TEST.read_text()
    actual=re.findall(r'@Test\s+fun\s+(\w+)\(',src)
    if len(actual)!=len(METHODS) or set(actual)!=METHODS:
        raise ValueError('test method inventory drift')
    if re.search(r'\b(Socket|URL|HttpURLConnection|HttpsURLConnection|URLConnection|BluetoothAdapter|Runtime\.getRuntime|ProcessBuilder)\b',src):
        raise ValueError('unexpected transport/device entry')
    # Assertions are review sentinels, not a security analyzer.
    for token in ('MemberStore.attach(', 'Room.databaseBuilder(', 'PreservingHelper(cfg, pass, false)',
                  'db.runInTransaction(Callable<Witness?>','dao.record(', 'dao.revision(', 'dao.operation(',
                  'dao.history(', 'db.outbox().blocked(', 'LeaseArbiter<Slot>', 'return if(scope.live())',
                  'PRAGMA cipher_version','WeightFields(', 'SELECT EXISTS(SELECT 1 FROM weight_outbox'):
        if token not in src: raise ValueError('planned test assertion changed: '+token)
    return len(actual)

def git(root,*args):
    return subprocess.check_output(['git','-C',str(root),*args],text=True).strip()

def stage(root):
    # Prove this is exactly the expected detached base, no modifications or
    # staged/untracked changes. Only its test path is written.
    if root.is_symlink() or Path(git(root,'rev-parse','--show-toplevel')).resolve()!=root.resolve():
        raise ValueError('root is not checkout')
    if git(root,'rev-parse','HEAD')!=BASE: raise ValueError('wrong checkout base')
    if git(root,'rev-parse','--abbrev-ref','HEAD')!='HEAD': raise ValueError('checkout not detached')
    if git(root,'status','--porcelain=v1','--untracked-files=all'):
        raise ValueError('checkout not clean')
    count=verify_sources(root)
    methods=verify_test()
    dest=relative_plain(root,DEST)
    if not dest.parent.is_dir() or dest.exists(): raise ValueError('test destination occupied/missing')
    with dest.open('xb') as output: output.write(TEST.read_bytes())
    return count,methods,blob(dest)

def main():
    parser=argparse.ArgumentParser()
    kind=parser.add_mutually_exclusive_group(required=True)
    kind.add_argument('--snapshot',type=Path,help='hash verification only; no writes')
    kind.add_argument('--stage',type=Path,help='verify exact detached Git checkout then add one test')
    args=parser.parse_args()
    if args.snapshot is not None:
        count=verify_sources(args.snapshot)
        methods=verify_test()
        print(f'Locked Git source blobs {count}; planned JUnit methods {methods}; native compiled/run: 0/0')
    else:
        count,methods,sha=stage(args.stage)
        print(f'Staged one untracked test, {count} source blobs; {methods} planned methods; test Git blob {sha}; native compiled/run: 0/0')
if __name__=='__main__':
    main()
