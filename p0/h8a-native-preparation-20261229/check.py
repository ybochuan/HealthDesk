"""Offline H8-A preparation and types. No Android/Room runtime, APK or device.
Actual app Kotlin source compiled on public types with explicitly non-runtime MemberStore/MemberGate shells.
New AndroidTest overlay additionally compiled as a Kotlin friend of those real app-side types.
"""
import argparse
import hashlib
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import xml.etree.ElementTree as ET
import zipfile

from stage_overlay import HERE,TARGET,MAPPER,TIME,verify_frozen,stage

p=argparse.ArgumentParser()
for name in ("frozen-root","deps","type-deps","monitor"):
    p.add_argument("--"+name,required=True,type=Path)
a=p.parse_args()
data=verify_frozen(a.frozen_root)
def src(name):return data[name][2]
print("EXACT_SOURCE_BLOBS",len(data),flush=True)
def verify(path,expected):
    if hashlib.sha256(path.read_bytes()).hexdigest() not in expected:
        raise SystemExit("dependency SHA256 mismatch: "+path.name)

jars=[]
for line in src("mobile/health-source/native-f0/jars.sha256").read_text().splitlines():
    sha,name=line.split();path=a.deps/name;verify(path,{sha});jars.append(path.resolve())
meta=ET.parse(src("mobile/android/gradle/verification-metadata.xml"))
locked={}
for node in meta.getroot().iter():
    if node.tag.split("}")[-1]=="artifact":
        locked.setdefault(node.get("name"),set()).update(x.attrib["value"] for x in node if x.tag.split("}")[-1]=="sha256")
names=("connect-client-1.1.0.aar","room-runtime-2.6.1.aar","sqlite-2.4.0.aar")
android=(a.type_deps/"android-36-public.jar").resolve()
verify(android,{"738e68485655e955b2703adfdd838f27b62a2f5fc4f95b2ad1be82ca3d7a9f46"})
aars=[a.type_deps/name for name in names]+[a.monitor]
for name,path in zip(names+("monitor-1.7.2.aar",),aars):verify(path,locked[name])
print("LOCKED_JARS",len(jars),"FIXED_API36_STUB",1,"LOCKED_AARS",len(aars),flush=True)
def run(*args):
    subprocess.run([str(x) for x in args],check=True)
def cp(xs):return os.pathsep.join(map(str,xs))
def text(path):return path.read_text(encoding="utf8")
def exact(path,regex):
    item=re.search(regex,text(path),re.M|re.S)
    if item is None:raise ValueError("missing real source signature: "+str(path))
    return item.group(0)
prefix="mobile/android/app/src/"
preview="kotlin/org/healthdesk/preview/"
def app(lane,name):return src(prefix+lane+"/"+preview+name)
def contract(name):return src("mobile/android/contract/src/main/kotlin/org/healthdesk/contract/"+name)
def py(name):return src("p0/hc05e/"+name)

with tempfile.TemporaryDirectory() as d:
    tmp=Path(d)
    out=tmp/"stage"
    manifest=stage(a.frozen_root,out)
    print("OVERLAY",manifest["purpose"],"files",len(manifest["files"]),flush=True)
    target=out/TARGET
    assert (target/"NativeSourceEvidence.kt").read_bytes()==src(MAPPER).read_bytes()
    assert (target/"SourceTimeEvidenceV1.kt").read_bytes()==src(TIME).read_bytes()
    try:stage(a.frozen_root,out)
    except ValueError:pass
    else:raise AssertionError("existing output accepted")
    # Reconstruct a separate complete source export, tamper one tiny locked file.
    # Never modify the caller's real frozen inputs or checkout.
    bad=tmp/"tampered"
    for name,(ref,blob,original) in data.items():
        copy=bad/ref/name;copy.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(original,copy)
    name="mobile/health-source/native-f0/jars.sha256"
    ref,_,_=data[name];p=bad/ref/name
    with p.open("ab") as f:f.write(b"\n")
    try:stage(bad,tmp/"bad-overlay")
    except ValueError as e:
        assert "source blob mismatch" in str(e)
    else:raise AssertionError("modified input accepted")
    assert not (tmp/"bad-overlay").exists()
    print("OVERLAY_EXACT_EXISTING_AND_TAMPER_NEGATIVES PASS",flush=True)

    def write(name,content):
        path=tmp/name;path.write_text(content,encoding="utf8");return path
    def compile(name,files,extra=(),friends=()):
        jar=tmp/(name+".jar")
        flags=["-Xfriend-paths="+cp(friends)] if friends else []
        run("java","-XX:-UsePerfData","-Xmx768m","-cp",cp(jars),"org.jetbrains.kotlin.cli.jvm.K2JVMCompiler",
            "-no-stdlib","-no-reflect","-jvm-target","17","-classpath",cp(jars+list(extra)),*flags,*files,"-d",jar)
        return jar
    # Same new pure guard tests against the intentionally inert implementation (TDD RED).
    red=write("H8FixtureIdentityRED.kt",(HERE/"H8FixtureIdentityRED.kt.in").read_text(encoding="utf8"))
    redjar=compile("guard-red",[red,HERE/"H8FixtureIdentityPureTest.kt"])
    redrun=subprocess.run(["java","-XX:-UsePerfData","-cp",cp([redjar]+jars),"org.junit.runner.JUnitCore",
        "org.healthdesk.preview.H8FixtureIdentityPureTest"],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    if redrun.returncode!=1 or "Tests run: 4,  Failures: 1" not in redrun.stdout or "exactOfficialPageAndNamePairs" not in redrun.stdout:
        raise AssertionError("expected specific guard RED not observed")
    print("GUARD_RED 3/4 EXPECTED",flush=True)
    # Exactly the current app native signatures; types only, not live Android.
    lease=exact(app("main","MemberGate.kt"),r"    internal abstract class ExperimentLease \{.*?^    \}")
    gate=write("LeaseSignature.kt","package org.healthdesk.preview\ninternal class MemberGate {\n"+lease+"\n}\n")
    sig=write("SelectedSignatures.kt","package org.healthdesk.preview\n"+
        exact(app("m5Lab","HcAuthority.kt"),r"^internal enum class HcKind [^\n]+")+"\n"+
        exact(app("m5Lab","HcLedger.kt"),r"^internal class HcCurrentSdkHead[^\n]+")+"\n")
    pure=[contract(n) for n in ("Scope.kt","LeaseArbiter.kt","SleepRules.kt","DailyStepRules.kt")]
    pure += [app("m5Hc",n) for n in ("HcCurrentFact.kt","HcFactFence.kt","HcSdkEvidence.kt")]
    unit=compile("pure",pure+[gate,sig,target/"H8FixtureIdentity.kt",HERE/"H8FixtureIdentityPureTest.kt",
        app("m5HcTest","HcCurrentFactTest.kt"),app("m5HcTest","HcFactFenceTest.kt"),py("HcSdkEvidenceJvmTest.kt")])
    run("java","-XX:-UsePerfData","-cp",cp([unit]+jars),"org.junit.runner.JUnitCore",
        "org.healthdesk.preview.H8FixtureIdentityPureTest",
        "org.healthdesk.preview.HcCurrentFactTest","org.healthdesk.preview.HcFactFenceTest","org.healthdesk.preview.HcSdkEvidenceTest")
    for name in ("cloud_sql_probe.py","current_sdk_sql_probe.py"):
        run(sys.executable,"-B",py(name),app("m5Lab","HcLedger.kt"))

    public=[android]
    for name,aar in zip(names+("monitor-1.7.2.aar",),aars):
        jar=tmp/(name+".jar")
        with zipfile.ZipFile(aar) as z:jar.write_bytes(z.read("classes.jar"))
        public.append(jar)
    daily=app("main","DailyWeight.kt")
    attach=exact(app("main","MemberStore.kt"),r"    internal fun attach\(context: Context, name: String, slot: Slot, id: String,\s*pass: ByteArray, create: Boolean\): OpenMember")
    shell=write("NativeShellSignatures.kt","""package org.healthdesk.preview
import android.content.Context
import androidx.room.RoomDatabase
internal enum class Slot { A, B }
// Non-runtime type shell: NOT a second member store or authentication path.
internal class OpenMember(val slot:Slot,val spaceId:String,val sourceStore:HcLedger):java.io.Closeable {
    override fun close():Unit=error("type shell")
}
internal object MemberStore {
"""+attach+""" = error("type shell")
}
internal interface MemberInfo { val spaceId:String }
internal interface MemberDao { fun read():MemberInfo }
internal abstract class MemberDatabase: RoomDatabase() { abstract fun members():MemberDao }
internal fun refuse(code:String): Nothing = error(code)
internal fun sourceInstance(space:String)=space
internal fun newId()=java.util.UUID.randomUUID().toString()
"""+exact(daily,r"^internal enum class WeightUnit [^\n]+")+"\n"+
        exact(daily,r"^internal val measurementDecimal = [^\n]+")+"\ninternal object WeightFields {\n"+
        exact(daily,r"        fun exactAmount.*?private val gramInput = [^\n]+")+"\n}\n")
    app_sources=pure+[gate,shell,app("m5Hc","HcMapping.kt"),app("m5Hc","HcPlatform.kt")]
    app_sources += [app("m5Lab",n) for n in ("HcAuthority.kt","HcLedger.kt","HcPages.kt","HcSleep.kt","HcWeight.kt","HcSteps.kt")]
    appjar=compile("actual-app-types",app_sources,public[:-1])
    print("ACTUAL_HC_PLATFORM_LEDGER_TYPES PASS (public types, non-runtime MemberStore/MemberGate shells)",flush=True)
    compile("native-h8-test-types",sorted(target.glob("*.kt")),public+[appjar],friends=[appjar])
    print("H8_NATIVE_TEST_OVERLAY_TYPES PASS (separate friend compile; NOT Android native runtime/APK)",flush=True)
print("H8_NATIVE_RUNTIME_4K_16K NOT_RUN",flush=True)
