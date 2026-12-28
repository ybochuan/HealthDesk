"""Offline V1 time-evidence validation and full frozen unified-source regression."""
import argparse, hashlib, os, pathlib, re, subprocess, sys, tempfile

p=argparse.ArgumentParser()
p.add_argument("--frozen-root",type=pathlib.Path,required=True)
p.add_argument("--deps",type=pathlib.Path,required=True)
here=pathlib.Path(__file__).resolve().parent
p.add_argument("--candidate",type=pathlib.Path,default=here.parent/"src/main/kotlin/SourceTimeEvidenceV1.kt")
a=p.parse_args();root=a.frozen_root.resolve()
def run(*args,env=None): subprocess.run([str(x) for x in args],check=True,env=env)
entries=[]
for line in (here/"frozen-sources.tsv").read_text().splitlines():
    ref,blob,source,target=line.split("\t")
    entries.append(target)
    b=(root/target).read_bytes()
    got=hashlib.sha1(("blob "+str(len(b))+"\0").encode()+b).hexdigest()
    if got!=blob: raise SystemExit("frozen blob mismatch: "+target)
def cp(xs):return os.pathsep.join(map(str,xs))
jars=[]
for line in (here/"jars.sha256").read_text().splitlines():
    sha,name=line.split()
    jar=a.deps/name
    if hashlib.sha256(jar.read_bytes()).hexdigest()!=sha:raise SystemExit("dependency mismatch: "+name)
    jars.append(jar.resolve())
native=root/"native"; contract=root/"contract"
def snippet(name,pat):return re.search(pat,(native/name).read_text(),re.M|re.S).group(0)
with tempfile.TemporaryDirectory() as work:
    work=pathlib.Path(work)
    sig=work/"Signature.kt"
    sig.write_text("package org.healthdesk.preview\ninternal class MemberGate {\n"+
        snippet("MemberGate.kt",r"    internal abstract class ExperimentLease \{.*?^    \}")+"\n}\n"+
        snippet("HcAuthority.kt",r"^internal enum class HcKind [^\n]+")+"\n"+
        snippet("HcLedger.kt",r"^internal class HcCurrentSdkHead[^\n]+")+"\n",encoding="utf-8")
    files=[native/n for n in ("Scope.kt","LeaseArbiter.kt","SleepRules.kt","DailyStepRules.kt",
            "HcCurrentFact.kt","HcFactFence.kt","HcSdkEvidence.kt")]
    files += [contract/n for n in ("Contract.kt","TypedContract.kt","P2b.kt")]
    files += [root/v for v in entries if v.endswith(".kt") and
              v.startswith(("unified/","old-tests/","native-tests/"))]
    out=work/"time-v1.jar"
    run("java","-Xmx768m","-cp",cp(jars),"org.jetbrains.kotlin.cli.jvm.K2JVMCompiler","-no-stdlib",
        "-no-reflect","-jvm-target","17","-classpath",cp(jars),sig,*files,
        here/"SourceTimeEvidenceV1Test.kt",a.candidate,"-d",out)
    run("java","-Dfrozen.root="+str(root),"-cp",cp([out]+jars),"org.junit.runner.JUnitCore",
        "org.healthdesk.preview.SourceTimeEvidenceV1Test","org.healthdesk.preview.HcCurrentFactTest",
        "org.healthdesk.preview.HcFactFenceTest","org.healthdesk.preview.CurrentFactHandoffTest")
    run(sys.executable,native/"current_sdk_sql_probe.py",native/"HcLedger.kt")
    # The existing health-source/check.sh's fixture generator and exact fixture hashes.
    fixtures=work/"sport-fixtures";fixtures.mkdir()
    result=subprocess.check_output([sys.executable,"-B",str(root/"old-fixtures/encode.py"),str(fixtures)])
    if result != (root/"old-fixtures/fixtures.sha256").read_bytes():
        raise SystemExit("frozen sport fixture hashes mismatch")
    print("PASS frozen sport fixture SHA256",flush=True)
    run("java","-cp",cp([out]+jars),"org.healthdesk.source.BoundariesKt",
        env=dict(os.environ,SPORT_FIXTURES=str(fixtures)))
