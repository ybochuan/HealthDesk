"""F0 standalone offline compile/regression, only exact locked synthetic sources.
Nothing imports Android, starts app/SDK or opens a user's store.
"""
import argparse
import hashlib
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile

p=argparse.ArgumentParser()
p.add_argument('--frozen-root',required=True,type=pathlib.Path)
p.add_argument('--deps',required=True,type=pathlib.Path)
p.add_argument('--focused-f0-only',action='store_true',help='Only F0 JUnit for local RED; not the full checked regression')
a=p.parse_args()
here=pathlib.Path(__file__).resolve().parent
root=a.frozen_root.resolve()
jars=[]
for line in (here/'jars.sha256').read_text().splitlines():
    sha,name=line.split()
    jar=(a.deps/name).resolve(strict=True)
    if hashlib.sha256(jar.read_bytes()).hexdigest()!=sha:
        raise SystemExit('JAR DIGEST MISMATCH '+name)
    jars.append(jar)
entries=[]
for line in (here/'frozen-sources.tsv').read_text().splitlines():
    commit,blob,source,target=line.split('\t')
    entries.append(target)
    data=(root/target).read_bytes()
    if hashlib.sha1(('blob '+str(len(data))+'\0').encode()+data).hexdigest()!=blob:
        raise SystemExit('SOURCE BLOB MISMATCH '+target)
if len(set(entries))!=len(entries):raise SystemExit('DUPLICATE TARGET')
print('FROZEN_BLOBS',len(entries),'LOCKED_JARS',len(jars),flush=True)

def run(*args,env=None):
    subprocess.run([str(x) for x in args],check=True,env=env)
def cp(xs):return os.pathsep.join(map(str,xs))
native=root/'native';contract=root/'contract'
def snippet(name,pattern):
    result=re.search(pattern,(native/name).read_text(encoding='utf-8'),re.M|re.S)
    if result is None:raise SystemExit('EXACT NATIVE SIGNATURE MISSING '+name)
    return result.group(0)
with tempfile.TemporaryDirectory() as wd:
    work=pathlib.Path(wd)
    sig=work/'Signature.kt'
    sig.write_text('package org.healthdesk.preview\ninternal class MemberGate {\n'+
       snippet('MemberGate.kt',r'    internal abstract class ExperimentLease \{.*?^    \}')+'\n}\n'+
       snippet('HcAuthority.kt',r'^internal enum class HcKind [^\n]+')+'\n'+
       snippet('HcLedger.kt',r'^internal class HcCurrentSdkHead[^\n]+')+'\n',encoding='utf-8')
    # True frozen Kotlin source and original tests; only three Android-shell type
    # signatures are extracted, as in the existing time-evidence regression.
    files=[native/name for name in ('Scope.kt','LeaseArbiter.kt','SleepRules.kt','DailyStepRules.kt',
        'HcCurrentFact.kt','HcFactFence.kt','HcSdkEvidence.kt')]
    files += [contract/name for name in ('Contract.kt','TypedContract.kt','P2b.kt','ContractTest.kt','TypedContractTest.kt','Runner.kt')]
    files += [root/x for x in entries if x.endswith('.kt') and x.startswith(('unified/','old-tests/','native-tests/'))]
    out=work/'f0.jar'
    run('java','-Xmx768m','-cp',cp(jars),'org.jetbrains.kotlin.cli.jvm.K2JVMCompiler',
        '-no-stdlib','-no-reflect','-jvm-target','17','-classpath',cp(jars),
        sig,*files,here/'NativeSourceEvidence.kt',here/'NativeSourceEvidenceTest.kt','-d',out)
    witness=work/'witness.jsonl'
    witness.write_bytes(subprocess.check_output([sys.executable,'-B',str(here/'emit_sql_witness.py'),str(root)]))
    print('SQL_TO_KOTLIN_WITNESS_CASES',len(witness.read_bytes().splitlines()),flush=True)
    jvm=['java','-Dfrozen.root='+str(root),'-Df0.sql.witness='+str(witness),'-cp',cp([out]+jars)]
    run(*jvm,'org.junit.runner.JUnitCore','org.healthdesk.preview.NativeSourceEvidenceTest')
    if a.focused_f0_only:
        print('FOCUSED_F0_ONLY: original regression not run')
    else:
        run(*jvm,'org.junit.runner.JUnitCore','org.healthdesk.preview.SourceTimeEvidenceV1Test',
            'org.healthdesk.preview.HcCurrentFactTest','org.healthdesk.preview.HcFactFenceTest',
            'org.healthdesk.preview.CurrentFactHandoffTest')
        run(sys.executable,'-B',native/'current_sdk_sql_probe.py',native/'HcLedger.kt')
        fixtures=work/'sport-fixtures';fixtures.mkdir()
        exact=subprocess.check_output([sys.executable,'-B',str(root/'old-fixtures/encode.py'),str(fixtures)])
        if exact!=(root/'old-fixtures/fixtures.sha256').read_bytes():raise SystemExit('FIXTURE HASH MISMATCH')
        print('PASS frozen sport fixture SHA256',flush=True)
        run(*jvm,'org.healthdesk.source.BoundariesKt',env=dict(os.environ,SPORT_FIXTURES=str(fixtures)))
        run(*jvm,'exchange.ContractTestKt',contract)
        typed=work/'typed';typed.mkdir()
        for old,new in [('typed-golden.tsv','golden.tsv'),('typed-negative.tsv','negative.tsv'),
                        ('typed-series-bounds.tsv','series-bounds.tsv')]:
            shutil.copyfile(contract/old,typed/new)
        run(*jvm,'p2.TypedContractTestKt',typed)
        next_in=work/'next-in';next_in.mkdir()
        next_out=work/'next-out';next_out.mkdir()
        for old,new in [('next-golden.tsv','golden.tsv'),('next-negative.tsv','negative.tsv')]:
            shutil.copyfile(contract/old,next_in/new)
        run(sys.executable,'-B',contract/'boundary_vectors.py',next_in,next_out)
        run(*jvm,'p2b.RunnerKt',next_out)
        run(sys.executable,'-B',root/'r0/p0/verify_mobile_contract.py')
        print('F0_AND_FROZEN_REGRESSION_COMPLETE',flush=True)
