#!/usr/bin/env python3
"""Source freeze and isolated test-only staging; never builds, runs Core or contacts a device."""
import argparse
import hashlib
from pathlib import Path
import re
import subprocess

HERE=Path(__file__).parent
BASE='f50aacf25121cc007ac95fa923b6a50aa2444809'
DEST=Path('p1/core/src/r3_delivery/tests.rs')
LOCK=HERE/'source-lock.tsv'
TEST=HERE/'h9_single_receipt_test.rs'
METHOD='h9_single_manual_once_lost_final_reply_reopen_and_exact_receipt'

def blob(data):
    return hashlib.sha1(b'blob '+str(len(data)).encode()+b'\0'+data).hexdigest()

def plain(root,rel):
    p=root
    for part in Path(rel).parts:
        if part in ('.','..') or not part or part.startswith('/'): raise ValueError('invalid locked path')
        p=p/part
        if p.is_symlink(): raise ValueError('symlink rejected: '+str(rel))
    return p

def verify_sources(root):
    sources={}
    for line in LOCK.read_text().splitlines():
        rel,expected=line.split('\t')
        if not re.fullmatch('[0-9a-f]{40}',expected) or not rel.startswith(('p0/','p1/core/')):
            raise ValueError('invalid source lock')
        file=plain(root,rel)
        if not file.is_file() or blob(file.read_bytes())!=expected: raise ValueError('source mismatch: '+rel)
        if rel in sources: raise ValueError('duplicate source path')
        sources[rel]=file.read_bytes()
    if len(sources)!=17: raise ValueError('source lock size drift')
    return sources

def verify_test():
    source=TEST.read_text()
    if re.findall(r'#\[test\]\s*fn\s+(\w+)\(',source)!=[METHOD]:
        raise ValueError('method inventory mismatch')
    for token in ['std::fs::create_dir(&root)', 'std::env::temp_dir()', 'crate::Vault::new(root.clone())',
                  'reopened.unlock(Some(profile),pass)', 'checkpoints.get()==3', 'win.close()',
                  'Err(ec::SESSION_LOCKED)', 'ingest_ledger::device_counts(', 'ingest_ledger::device_consumed(',
                  'historical_scope(', 'assert_eq!(ingest_ledger::copy(db,None)?,tail)',
                  'assert_eq!(history[0].projection,projections[0])', 'assert!(grant.once)']:
        if token not in source: raise ValueError('planned native guard changed: '+token)
    if any(x in source for x in ('TcpStream','UdpSocket','Command::new','r3_upload_checked','add_device_binding')):
        raise ValueError('unexpected live transport/command entry')
    return source.encode()

def consume_sql(sources):
    code=sources['p1/core/src/ingest_ledger.rs'].decode()
    fields=re.findall(r'\("(r2_(?:receipt|fact|head))","(CREATE TABLE [^"\n]+)"\)',code)
    if [name for name,_ in fields]!=['r2_receipt','r2_fact','r2_head']: raise ValueError('DDL mismatch')
    for name,ddl in fields:
        if not ddl.startswith('CREATE TABLE '+name+'('): raise ValueError('unknown DDL')
    consumed=code.split('pub(crate) fn device_consumed(',1)[1].split('#[cfg(test)]',1)[0]
    counts=code.split('pub(crate) fn device_counts(',1)[1].split('pub(crate) fn device_consumed',1)[0]
    consume=re.findall(r'"(SELECT EXISTS\(SELECT 1 FROM r2_receipt WHERE ns GLOB \?\))"',consumed)
    lookup=re.findall(r'"(SELECT payload,digest,seq FROM r2_receipt WHERE ns=\? AND instance=\? AND bid=\?)"',counts)
    if len(consume)!=1 or len(lookup)!=1: raise ValueError('actual reader SQL changed')
    if 'format!(":R3:{}:*", o.partition)' not in consumed:
        raise ValueError('one-shot partition wildcard changed')
    return [ddl for _,ddl in fields],consume[0],lookup[0]

def git(root,*args):
    return subprocess.check_output(['git','-C',str(root),*args],text=True).strip()

def stage(root):
    if root.is_symlink() or Path(git(root,'rev-parse','--show-toplevel')).resolve()!=root.resolve():
        raise ValueError('not checkout root')
    if git(root,'rev-parse','HEAD')!=BASE: raise ValueError('wrong source HEAD')
    if git(root,'rev-parse','--abbrev-ref','HEAD')!='HEAD': raise ValueError('not detached')
    if git(root,'status','--porcelain=v1','--untracked-files=all'): raise ValueError('not clean')
    sources=verify_sources(root)
    extra=verify_test()
    target=plain(root,DEST)
    old=sources[DEST.as_posix()]
    if METHOD.encode() in old: raise ValueError('test already present')
    # Original test bytes remain unchanged; append only one isolated test.
    target.write_bytes(old+b'\n'+extra)
    return blob(target.read_bytes())

if __name__=='__main__':
    parser=argparse.ArgumentParser()
    mode=parser.add_mutually_exclusive_group(required=True)
    mode.add_argument('--snapshot',type=Path)
    mode.add_argument('--stage',type=Path)
    args=parser.parse_args()
    if args.snapshot is not None:
        sources=verify_sources(args.snapshot)
        verify_test(); ddl,consume,lookup=consume_sql(sources)
        print(f'{len(sources)} actual frozen blobs; {len(ddl)} exact DDL; 2 original SELECT; 1 planned Rust native test (compiled/run 0/0)')
    else:
        print(f'Appended one test to exact detached checkout; staged test Git blob {stage(args.stage)}; native compiled/run 0/0')
