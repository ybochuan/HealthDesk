#!/usr/bin/env python3
"""Offline H9 Windows single-native-test plan and reported packet checker.
Only reads packet files; does not execute any command, update checkout, build or install.
"""
import argparse
import hashlib
import json
from pathlib import Path, PureWindowsPath
import re
import struct

HERE=Path(__file__).parent
BASE='f50aacf25121cc007ac95fa923b6a50aa2444809'
TREE='209d72cc68d00e052e12066f14b8424d84240234'
RECEIVER='29c7bf6666397bd6f2b430a33d1c438602671ae0'
TARGET='x86_64-pc-windows-msvc'
TEST='r3_delivery::tests::h9_single_manual_once_lost_final_reply_reopen_and_exact_receipt'
TEST_PATH='p1/core/src/r3_delivery/tests.rs'
STAGED_BLOB='59e9b94c09c32a15fdd87f7b43e02707720fef88'
STAGED_SHA='6c333ffbfccf5b1c5687cd09cbb09fd351ba7cd765a68fe3bd9b797f4748f7d9'
LOCK_SHA='98b75387a74939b202807043c811761dc473ff2483d21d58a17449ab7b61ac79'
CARGO_SHA='9a5e614f54a59cf44e5d0e3ad37a14e49cac0120dfcb49626af8bae80dc21b80'
MODELS={
    'ch_PP-OCRv5_det_mobile.onnx':'4d97c44a20d30a81aad087d6a396b08f786c4635742afc391f6621f5c6ae78ae',
    'ch_PP-OCRv5_rec_mobile.onnx':'5825fc7ebf84ae7a412be049820b4d86d77620f204a041697b0494669b1742c5',
    'ch_ppocr_mobile_v2.0_cls_mobile.onnx':'e47acedf663230f8863ff1ab0e64dd2d82b838fceb5957146dab185a89d6215c',
    'ppocrv5_dict.txt':'d1979e9f794c464c0d2e0b70a7fe14dd978e9dc644c0e71f14158cdf8342af1b',
}
FILES={'plan.json':32768,'preflight.log':65536,'rustc.txt':32768,'cargo.txt':32768,
       'metadata.json':2*1024*1024,'cargo-stdout.log':32*1024*1024,
       'cargo-stderr.log':32*1024*1024,'receiver-test.exe':512*1024*1024}
MODES={'synthetic-fixture','windows-native-reported'}

def strict_json_bytes(raw):
    def pairs(items):
        out={}
        for key,value in items:
            if key in out: raise ValueError('duplicate JSON key: '+key)
            out[key]=value
        return out
    def invalid_constant(value):raise ValueError('non-finite JSON constant')
    return json.loads(raw,object_pairs_hook=pairs,parse_constant=invalid_constant)

def require(ok,why):
    if not ok:raise ValueError(why)

def fields(obj,names,why):
    require(isinstance(obj,dict) and set(obj)==set(names.split()),why)

def hex64(value):
    return isinstance(value,str) and re.fullmatch('[a-f0-9]{64}',value) is not None

def sha_file(path):
    h=hashlib.sha256()
    with path.open('rb') as fp:
        for block in iter(lambda:fp.read(1024*1024),b''):h.update(block)
    return h.hexdigest()

def source_lock():
    path=HERE/'receiver-source-lock.tsv'
    require(sha_file(path)=='b5b8ac594d8f66221f04b5b9c44728feba33a1667ceca4667cc03b645e39063b','source lock hash')
    out={}
    for line in path.read_text().splitlines():
        name,sha=line.split('\t')
        out[name]=sha
    require(len(out)==17,'source lock count')
    return out

def bundle_lock():
    p=HERE/'receiver-bundle-lock.json'
    value=strict_json_bytes(p.read_bytes())
    require(value=={
        'README.md':'e43855330881bce757ab481341a64d01d8730f635d817009efafe901542e6776',
        'evidence.txt':'6200f3061f9210c429c7bf53514d18c768a554ea12bdf78cda8143af7609d497',
        'h9_single_receipt_test.rs':'16c71da992cc71606ec338e36b168c4eb78f01afeb18e5cd1cfae82bd36fb819',
        'preflight.py':'7d8116f8464fc82623ec71e472038188168e68e63f836e9c47e9e547af744cf3',
        'source-lock.tsv':'b5b8ac594d8f66221f04b5b9c44728feba33a1667ceca4667cc03b645e39063b',
        'test_preflight.py':'939fa31e8f406aa62fc8a8bdc7a5892c81b3f8574916423873ccf0fb693d0d2d'},'receiver bundle changed')
    return value

def plan(run,mode):
    require(isinstance(run,str) and re.fullmatch('[a-z0-9][a-z0-9-]{3,31}',run) is not None,'invalid run id')
    require(mode in MODES,'invalid mode')
    require(run.startswith('fixture-')==(mode=='synthetic-fixture'),'mode/run family mismatch')
    root='D:/HD-H9-Receiver-20261229/'+run
    checkout=root+'/checkout'
    manifest=checkout+'/p1/core/Cargo.toml'
    target=root+'/target'
    temp=root+'/temp'
    cache=root+'/cargo-home'
    bundle=root+'/receiver-bundle'
    stage=['python',bundle+'/preflight.py','--stage',checkout]
    meta=['cargo','metadata','--offline','--locked','--no-deps','--manifest-path',manifest,'--format-version','1']
    cmd=['cargo','test','--offline','--locked','--no-default-features','--manifest-path',manifest,
         '--lib','--target',TARGET,'--message-format=json',TEST,'--','--exact','--nocapture','--test-threads=1']
    return {'format':'HD-H9-WINDOWS-PLAN/1','run_id':run,'mode':mode,
        'lane_id':'desktop-r3-receiver','root':root,'checkout':checkout,'bundle_dir':bundle,'target_dir':target,'temp_dir':temp,'cargo_home':cache,
        'source_head':BASE,'source_tree':TREE,'receiver_commit':RECEIVER,'receiver_bundle_sha256':bundle_lock(),
        'source_before':source_lock(),'staged_git_blob':STAGED_BLOB,'staged_sha256':STAGED_SHA,
        'cargo_lock_sha256':LOCK_SHA,'cargo_manifest_sha256':CARGO_SHA,'pinned_ocr_sha256':MODELS,
        'stage_argv':stage,'metadata_argv':meta,'test_argv':cmd,
        'required_env':{'CARGO_TARGET_DIR':target,'CARGO_HOME':cache,'TEMP':temp,'TMP':temp,
                        'CARGO_NET_OFFLINE':'true','CARGO_TERM_COLOR':'never','RUSTFLAGS':'','CARGO_ENCODED_RUSTFLAGS':''},
        'expected_native_test':TEST,'run_count':1,
        'operator_gates':['new independent detached checkout and empty isolated target/temp',
                          'offline MSVC x64 environment and approved pinned OCR/runtime cache; no network or downloader',
                          'only synthetic Vault test; no device/production/real account; no automatic install or restore',
                          'capture exact before/stage/after source observations and commands/exits and copy only actual linked test executable']}

def plain_path(path):
    # No symlink or reparse point anywhere in a supplied evidence/checkout path.
    p=Path(path).absolute()
    for item in [*reversed(p.parents),p]:
        info=item.lstat()
        require(not item.is_symlink() and not(getattr(info,'st_file_attributes',0)&0x400),'linked path: '+str(item))
    return p

def packet_file(root,name,limit):
    # Never dereference a path supplied by an evidence file. Reject links and
    # Windows reparse points when the local platform exposes those attributes.
    require(name in FILES or name=='receipt.json','unknown packet file')
    p=root/name
    info=p.lstat()
    require(p.is_file() and not p.is_symlink() and not (getattr(info,'st_file_attributes',0)&0x400),'invalid packet file: '+name)
    require(0<info.st_size<=limit,'size bound: '+name)
    return p

def winpath(value):
    require(isinstance(value,str) and not value.startswith(('/','\\\\')) and '\x00' not in value,'invalid Windows path')
    p=PureWindowsPath(value)
    require(p.is_absolute() and p.drive.lower()=='d:' and '..' not in p.parts,'not dedicated drive path')
    return p

def samepath(value,expected):
    return winpath(value)==winpath(expected)

def read_text(root,name):
    return (root/name).read_text(encoding='utf-8-sig')

def rust_tool(log,label):
    require(re.search(r'^'+label+r' 1\.\d+\.\d+ \([^\n]+\)$',log,re.M) is not None,'unproved '+label+' version')
    require(re.findall(r'^host: ([^\r\n]+)$',log,re.M)==[TARGET],'non-MSVC '+label+' host')
    require(len(re.findall(r'^release: 1\.\d+\.\d+$',log,re.M))==1,'unproved '+label+' release')
    return re.search(r'^release: (1\.\d+)\.\d+$',log,re.M).group(1)

def verify_pe(p):
    with p.open('rb') as fp:
        h=fp.read(64)
        require(len(h)==64 and h[:2]==b'MZ','missing PE header')
        off=struct.unpack_from('<I',h,60)[0]
        require(64<=off<=1024*1024,'invalid PE offset')
        fp.seek(off)
        header=fp.read(26)
    require(len(header)==26 and header[:4]==b'PE\0\0','missing PE signature')
    machine=struct.unpack_from('<H',header,4)[0]
    characteristic=struct.unpack_from('<H',header,22)[0]
    optional=struct.unpack_from('<H',header,24)[0]
    require(machine==0x8664 and optional==0x20b and characteristic&0x0002 and not characteristic&0x2000,
            'not a linked AMD64 PE32+ executable')

def freeze(p,phase,expected):
    fields(p,'head tree branch status blobs cargo_lock_sha256 cargo_manifest_sha256 test_sha256','invalid freeze '+phase)
    require(p['head']==BASE and p['tree']==TREE and p['branch']=='HEAD','wrong source or attached branch '+phase)
    require(p['status']==('' if phase=='before' else ' M '+TEST_PATH),'checkout status drift '+phase)
    require(p['blobs']==expected,'source blobs drift '+phase)
    require(p['cargo_lock_sha256']==LOCK_SHA and p['cargo_manifest_sha256']==CARGO_SHA,'Cargo lock/manifest drift '+phase)
    test_sha='5f44c7ec8ef4e04cd83aafb8b1adb9f2e3901d5974d5aaeb77693be0578726b3' if phase=='before' else STAGED_SHA
    require(p['test_sha256']==test_sha,'staged test drift '+phase)

def packet_hashes(root):
    root=plain_path(root)
    result={}
    for name,limit in FILES.items():
        p=packet_file(root,name,limit)
        result[name]={'sha256':sha_file(p),'size':p.stat().st_size}
    return result

def observed_source_hashes(root):
    # Reads only named source and dependency paths; never calls Git or Cargo.
    root=plain_path(root)
    before=source_lock()
    def read_sha(rel):
        p=plain_path(root/rel)
        require(p.is_file(),'missing source '+rel)
        return sha_file(p)
    blobs={}
    for rel in before:
        p=plain_path(root/rel)
        require(p.is_file(),'missing source '+rel)
        data=p.read_bytes()
        blobs[rel]=hashlib.sha1(b'blob '+str(len(data)).encode()+b'\0'+data).hexdigest()
    return {'head':None,'tree':None,'branch':None,'status':None,'blobs':blobs,
            'cargo_lock_sha256':read_sha('p1/core/Cargo.lock'),
            'cargo_manifest_sha256':read_sha('p1/core/Cargo.toml'),
            'test_sha256':read_sha(TEST_PATH)}

def observed_model_hashes(root):
    root=plain_path(root)
    return {name:sha_file(plain_path(root/'p1/core/models'/name)) for name in MODELS}

def verify_bundle(root):
    root=plain_path(root)
    expected=bundle_lock()
    actual={name:sha_file(plain_path(root/name)) for name in expected}
    require(actual==expected,'receiver bundle source mismatch')
    return actual

def template(run,mode):
    expected=plan(run,mode)
    # Never prefill reported exits, actual file hashes, gate approval or source proof.
    return {'format':'HD-H9-WINDOWS-REPORTED/1','mode':mode,'run_id':run,'plan_sha256':None,
        'stage_exit':None,'metadata_exit':None,'test_exit':None,'stage_argv':None,'metadata_argv':None,'test_argv':None,
        'environment':None,'gates':{key:None for key in ('isolated_network','dedicated_empty_target','dedicated_temp',
            'offline_cache_verified','no_live_profile_or_device','no_install_or_restore','no_rustup_proxy','msvc_x64_runtime_verified')},
        'tools':{'rustc_sha256':None,'cargo_sha256':None},'source_before':None,'source_staged':None,'source_after':None,
        'pinned_ocr':None,'bundle_sha256':None,'artifact_path':None,'files':None}

def verify_packet(root,expect):
    root=plain_path(root)
    info=root.lstat()
    require(root.is_dir() and not root.is_symlink() and not(getattr(info,'st_file_attributes',0)&0x400),'invalid packet root')
    rpath=packet_file(root,'receipt.json',128*1024)
    receipt=strict_json_bytes(rpath.read_bytes())
    fields(receipt,'format mode run_id plan_sha256 stage_exit metadata_exit test_exit stage_argv metadata_argv test_argv environment gates tools source_before source_staged source_after pinned_ocr bundle_sha256 artifact_path files','invalid receipt shape')
    require(receipt['format']=='HD-H9-WINDOWS-REPORTED/1' and receipt['mode']==expect,'packet mode mismatch')
    expected_plan=plan(receipt['run_id'],receipt['mode'])
    require(set(receipt['files'])==set(FILES),'packet file list mismatch')
    for name,limit in FILES.items():
        p=packet_file(root,name,limit)
        entry=receipt['files'][name]
        fields(entry,'sha256 size','invalid packet digest entry')
        require(type(entry['size']) is int and entry['size']==p.stat().st_size and entry['sha256']==sha_file(p),
                'digest or size mismatch: '+name)
    require(receipt['plan_sha256']==sha_file(root/'plan.json'),'plan digest mismatch')
    require(strict_json_bytes((root/'plan.json').read_bytes())==expected_plan,'plan not exact')
    for key in ('stage_argv','metadata_argv','test_argv'):
        require(receipt[key]==expected_plan[key],'command mismatch: '+key)
    for key in ('stage_exit','metadata_exit','test_exit'):
        require(type(receipt[key]) is int and receipt[key]==0,'nonzero or invalid exit: '+key)
    require(receipt['environment']==expected_plan['required_env'],'environment mismatch')
    fields(receipt['gates'],'isolated_network dedicated_empty_target dedicated_temp offline_cache_verified no_live_profile_or_device no_install_or_restore no_rustup_proxy msvc_x64_runtime_verified','gate set mismatch')
    require(all(v is True for v in receipt['gates'].values()),'operator isolation gate not asserted')
    require(receipt['bundle_sha256']==bundle_lock(),'receiver bundle hash mismatch')
    require(receipt['pinned_ocr']==MODELS,'pinned OCR mismatched')
    fields(receipt['tools'],'rustc_sha256 cargo_sha256','tool hashes absent')
    require(all(hex64(v) for v in receipt['tools'].values()),'invalid tool hashes')
    require(rust_tool(read_text(root,'rustc.txt'),'rustc')==rust_tool(read_text(root,'cargo.txt'),'cargo'),'Rust/Cargo release incompatible')
    blobs=source_lock();freeze(receipt['source_before'],'before',blobs)
    staged=dict(blobs);staged[TEST_PATH]=STAGED_BLOB
    freeze(receipt['source_staged'],'staged',staged);freeze(receipt['source_after'],'after',staged)
    expect_stage=f'Appended one test to exact detached checkout; staged test Git blob {STAGED_BLOB}; native compiled/run 0/0'
    require(read_text(root,'preflight.log').strip()==expect_stage,'unexpected stage output')

    metadata=strict_json_bytes((root/'metadata.json').read_bytes())
    require(samepath(metadata.get('target_directory'),expected_plan['target_dir']),'metadata target directory mismatch')
    packages=[p for p in metadata.get('packages',[]) if p.get('name')=='healthdesk' and p.get('version')=='0.1.0']
    require(len(packages)==1,'wrong Cargo package')
    pkg=packages[0]
    require(isinstance(pkg.get('id'),str) and bool(pkg['id']),'metadata package identity missing')
    require(samepath(pkg.get('manifest_path'),expected_plan['checkout']+'/p1/core/Cargo.toml'),'metadata manifest mismatch')
    targets=[t for t in pkg.get('targets',[]) if t.get('name')=='healthdesk' and t.get('kind') in (['lib'],['rlib']) and t.get('crate_types')==['rlib']]
    require(len(targets)==1 and samepath(targets[0].get('src_path'),expected_plan['checkout']+'/p1/core/src/lib.rs'),'metadata lib target mismatch')

    stdout=read_text(root,'cargo-stdout.log')
    messages=[];plain=[]
    built=False
    for line in stdout.splitlines():
        if line.startswith('{'):
            obj=strict_json_bytes(line)
            require(isinstance(obj,dict) and 'reason' in obj,'unexpected Cargo json')
            require(not built,'Cargo build record after build-finished')
            messages.append(obj)
            if obj.get('reason')=='build-finished':built=True
        elif line.strip():
            require(built,'test output before build-finished')
            plain.append(line.strip())
    finishes=[m for m in messages if m.get('reason')=='build-finished']
    require(len(finishes)==1 and finishes[0].get('success') is True,'Cargo build not successful exactly once')
    artifacts=[m for m in messages if m.get('reason')=='compiler-artifact' and m.get('executable') and m.get('package_id')==pkg['id']]
    require(len(artifacts)==1,'expected a single linked healthdesk executable')
    a=artifacts[0];t=a.get('target',{});profile=a.get('profile',{})
    require(t.get('name')=='healthdesk' and t.get('kind') in (['lib'],['rlib']) and t.get('crate_types')==['rlib'] and
            samepath(t.get('src_path'),expected_plan['checkout']+'/p1/core/src/lib.rs'),'wrong artifact target')
    require(profile.get('test') is True and profile.get('debug_assertions') is True and
            a.get('features')==[] and a.get('fresh') is False,'wrong profile/features or stale artifact')
    artifact=winpath(a['executable'])
    target=winpath(expected_plan['target_dir'])/TARGET/'debug'/'deps'
    require(artifact.parent==target and re.fullmatch(r'healthdesk-[a-f0-9]{16}\.exe',artifact.name) is not None,'artifact not in unique target')
    require(samepath(receipt['artifact_path'],str(artifact)),'captured executable path mismatch')
    require(any(samepath(name,str(artifact)) for name in a.get('filenames',[]) if name.lower().endswith('.exe')),'artifact filenames mismatch')
    require([line for line in plain if re.match(r'^running \d+ tests?$',line)]==['running 1 test'],'test count not exact')
    require([line for line in plain if re.match(r'^test .+ \.\.\. ',line)]==[f'test {TEST} ... ok'],'test identity/status mismatch')
    summaries=[line for line in plain if line.startswith('test result:')]
    require(len(summaries)==1 and re.fullmatch(r'test result: ok\. 1 passed; 0 failed; 0 ignored; 0 measured; \d+ filtered out; finished in \d+(?:\.\d+)?s',summaries[0]),
            'test summary mismatch')
    stderr=read_text(root,'cargo-stderr.log')
    run_lines=re.findall(r'^\s*Running unittests .+ \(([^\r\n]+)\)\s*$',stderr,re.M)
    require(len(run_lines)==1 and samepath(run_lines[0],str(artifact)),'Cargo actual run path mismatch')
    verify_pe(root/'receiver-test.exe')
    if expect=='windows-native-reported':
        require((root/'receiver-test.exe').stat().st_size>=65536,'reported full Core artifact unreasonably small')
    return {'result':'SYNTHETIC_FIXTURE_ONLY' if expect=='synthetic-fixture' else 'CONSISTENT_REPORTED_WINDOWS_PACKET_NOT_AUTHENTICATED',
            'lane_id':'desktop-r3-receiver','method':TEST,'reported_count':1,'native_acceptance':'NOT_ESTABLISHED_BY_CHECKER',
            'packet_index_sha256':sha_file(rpath),'plan_sha256':receipt['plan_sha256'],
            'artifact_sha256':sha_file(root/'receiver-test.exe')}

if __name__=='__main__':
    p=argparse.ArgumentParser()
    modes=p.add_subparsers(dest='action',required=True)
    q=modes.add_parser('plan');q.add_argument('--run-id',required=True);q.add_argument('--mode',choices=sorted(MODES),required=True)
    q=modes.add_parser('template');q.add_argument('--run-id',required=True);q.add_argument('--mode',choices=sorted(MODES),required=True)
    q=modes.add_parser('hash-packet');q.add_argument('--packet',required=True,type=Path)
    q=modes.add_parser('verify');q.add_argument('--packet',required=True,type=Path);q.add_argument('--expect',choices=sorted(MODES),required=True)
    q=modes.add_parser('observe-source');q.add_argument('--run-id',required=True)
    q=modes.add_parser('observe-models');q.add_argument('--run-id',required=True)
    q=modes.add_parser('verify-bundle');q.add_argument('--run-id',required=True)
    args=p.parse_args()
    try:
        if args.action=='plan':result=plan(args.run_id,args.mode)
        elif args.action=='template':result=template(args.run_id,args.mode)
        elif args.action=='hash-packet':result=packet_hashes(args.packet)
        elif args.action=='verify':result=verify_packet(args.packet,args.expect)
        else:
            import os
            require(os.name=='nt','only real Windows dedicated root may be observed')
            expected=plan(args.run_id,'windows-native-reported')
            if args.action=='observe-source':result=observed_source_hashes(Path(expected['checkout']))
            elif args.action=='observe-models':result=observed_model_hashes(Path(expected['checkout']))
            else:result=verify_bundle(Path(expected['bundle_dir']))
        print(json.dumps(result,indent=2,ensure_ascii=False,sort_keys=True))
    except (OSError,ValueError,KeyError,TypeError,AttributeError,IndexError) as e:
        p.exit(2,'BLOCKED: '+str(e)+'\n')
