"""Offline evidence runner. No SDK/device calls, credentials, network, or writes outside temp.
JVM tests real mapper + LeaseArbiter; signature compilation uses exact project feature sources,
public Android/AndroidX jars and tiny explicitly non-runtime app/Room-generated-shell declarations.
"""
import argparse, hashlib, os, pathlib, re, subprocess, sys, tempfile, zipfile
import xml.etree.ElementTree as ET

P=pathlib.Path
arg=argparse.ArgumentParser()
for n in ("deps","json","android","health","room","sqlite"):
    arg.add_argument("--"+n,required=True,type=P)
args=arg.parse_args()
root=P(__file__).resolve().parents[2]
base=root/"mobile/android"
pre=base/"app/src"
def kt(source):
    return pre/source/"kotlin/org/healthdesk/preview"
hc,lab,tests,main=map(kt,("m5Hc","m5Lab","m5HcTest","main"))
contract=base/"contract/src/main/kotlin/org/healthdesk/contract"
locked={}
for a in ET.parse(base/"gradle/verification-metadata.xml").getroot().iter():
    if a.tag.split("}")[-1]=="artifact":
        locked.setdefault(a.get("name"),set()).update(x.attrib["value"] for x in a if x.tag.split("}")[-1]=="sha256")
def verify(file,sha):
    if hashlib.sha256(file.read_bytes()).hexdigest() not in sha:
        raise SystemExit("SHA-256 mismatch: "+file.name)
def run(*a): subprocess.run(list(map(str,a)),check=True)
jars=["annotations-13.0","hamcrest-core-1.3","junit-4.13.2","kotlin-compiler-embeddable-2.0.21",
      "kotlin-daemon-embeddable-2.0.21","kotlin-reflect-1.6.10","kotlin-script-runtime-2.0.21",
      "kotlin-stdlib-2.0.21","kotlinx-coroutines-core-jvm-1.6.4","trove4j-1.0.20200330"]
deps=[args.deps/(j+".jar") for j in jars]
for path in deps: verify(path,locked[path.name])
verify(args.json,{"dfb7bae2f404cfe0b72b4d23944698cb716b7665171812a0a4d0f5926c0fac79"})
verify(args.android,{"738e68485655e955b2703adfdd838f27b62a2f5fc4f95b2ad1be82ca3d7a9f46"})
def match(src,pat): return re.search(pat,src,re.M|re.S).group(0)
def cp(paths): return os.pathsep.join(map(str,paths))
pkg="org.healthdesk.preview"
with tempfile.TemporaryDirectory() as temp:
    tmp=P(temp)
    def write(name,data):
        p=tmp/name;p.write_text(data,encoding="utf-8");return p
    def compile(src,extra,name):
        path=tmp/(name+".jar")
        run("java","-Xmx512m","-cp",cp(deps),"org.jetbrains.kotlin.cli.jvm.K2JVMCompiler","-no-stdlib",
            "-no-reflect","-jvm-target","17","-classpath",cp(deps+extra),*src,"-d",path)
        return path
    def text(path): return path.read_text(encoding="utf-8")
    gate=write("LeaseSignature.kt","package "+pkg+"\ninternal class MemberGate {\n"+
        match(text(main/"MemberGate.kt"),r"    internal abstract class ExperimentLease \{.*?^    \}")+"\n}\n")
    kind=match(text(lab/"HcAuthority.kt"),r"^internal enum class HcKind [^\n]+")
    head=match(text(lab/"HcLedger.kt"),r"^internal class HcCurrentSdkHead[^\n]+")
    sig=write("ModelSignatures.kt","package "+pkg+"\n"+kind+"\n"+head+"\n")
    subset=[hc/"HcCurrentFact.kt",hc/"HcFactFence.kt",hc/"HcSdkEvidence.kt",contract/"SleepRules.kt",
            contract/"LeaseArbiter.kt",gate]
    unit=compile(subset+[sig,tests/"HcCurrentFactTest.kt",tests/"HcFactFenceTest.kt",
        root/"p0/hc05e/HcSdkEvidenceJvmTest.kt"],[args.json],"jvm")
    run("java","-cp",cp([unit,args.json]+deps),"org.junit.runner.JUnitCore",
        pkg+".HcCurrentFactTest",pkg+".HcFactFenceTest",pkg+".HcSdkEvidenceTest")
    for script in ("cloud_sql_probe.py","current_sdk_sql_probe.py"):
        run(sys.executable,root/"p0/hc05e"/script,lab/"HcLedger.kt")
    extra=[args.android]
    for orig,path in (("connect-client-1.1.0.aar",args.health),("room-runtime-2.6.1.aar",args.room),
                      ("sqlite-2.4.0.aar",args.sqlite)):
        verify(path,locked[orig])
        out=tmp/(orig+".jar")
        with zipfile.ZipFile(path) as z: out.write_bytes(z.read("classes.jar"))
        extra.append(out)
    daily=text(main/"DailyWeight.kt")
    shell=write("ShellSignatures.kt","""package org.healthdesk.preview
import androidx.room.RoomDatabase
internal enum class Slot { A, B }
internal class OpenMember(val slot:Slot,val spaceId:String,val sourceStore:HcLedger)
internal interface MemberInfo { val spaceId:String }
internal interface MemberDao { fun read():MemberInfo }
internal abstract class MemberDatabase: RoomDatabase() { abstract fun members():MemberDao }
internal fun refuse(code:String): Nothing = error(code)
internal fun sourceInstance(space:String)=space
internal fun newId()=java.util.UUID.randomUUID().toString()
"""+match(daily,r"^internal enum class WeightUnit [^\n]+")+"\n"+
        match(daily,r"^internal val measurementDecimal = [^\n]+")+"\ninternal object WeightFields {\n"+
        match(daily,r"        fun exactAmount.*?private val gramInput = [^\n]+")+"\n}\n")
    actual_hc_sources=subset+[shell,contract/"DailyStepRules.kt",hc/"HcMapping.kt",hc/"HcPlatform.kt"]+[
        lab/n for n in ("HcAuthority.kt","HcLedger.kt","HcPages.kt","HcSleep.kt","HcWeight.kt","HcSteps.kt")]
    compile(actual_hc_sources,extra,"sdk-types")
    print("API36 + locked Health Connect/Room/SQLite signatures: PASS (no fixture, not an APK or Android/SQLCipher run)")
    fixture=kt("m5Fixture")
    fixture_sources=[fixture/n for n in ("HcFixtureAuthority.kt","HcFixturePages.kt","HcFixtureWeight.kt","HcFixtureSleep.kt","HcFixtureSteps.kt")]
    # The exact fixture body is compiled separately against the existing non-runtime
    # Room/Member shell signatures; only the original pure authority JUnit class runs.
    # The three actual native ledger test classes still require dedicated Android.
    fixture_unit=compile(actual_hc_sources+fixture_sources+[kt("m5Test")/"HcAuthorityTest.kt"],extra,"fixture-types")
    run("java","-cp",cp([fixture_unit,args.json]+deps),"org.junit.runner.JUnitCore",pkg+".HcAuthorityTest")
    print("Separate synthetic fixture source signatures + original pure HcAuthorityTest: PASS (no APK or native DB)")
