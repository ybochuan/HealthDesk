"""Isolated P5 compile/artifact gate. No adb, emulator, real device, or release."""
import argparse
import base64
import hashlib
import itertools
import json
import os
from pathlib import Path
import platform
import re
import shutil
import struct
import subprocess
import sys
import urllib.request
from xml.etree import ElementTree as ET
import zipfile

from android_ci_gate import (make_plan, mode_spec, modes, require, tree_profile, git)

PACKAGE = "org.healthdesk.preview"
# Official Gradle diagnostic output only, kept in the isolated runner Gradle home.
VERIFICATION_DIAGNOSTICS = b"org.gradle.dependency.verification.console=verbose\n"
EXP = ("m4Lab","m5Lab","m5Readiness","m5Hc","m6Lab","m7NativeLab")
BASE_CLASSES = ("libsqlcipher.so","libsodium.so","libjnidispatch.so")
STUB_SHA = "738e68485655e955b2703adfdd838f27b62a2f5fc4f95b2ad1be82ca3d7a9f46"
STUB_BLOB = "2374e9ca9a010b9dd87815a649351854e949059e"
STUB_URL = "https://android.googlesource.com/platform/prebuilts/sdk/+/3b7daadc4e54d51439e5ae9b4dbd96cda8b6104e/36/public/android.jar?format=TEXT"
STUB_MAX_BASE64 = 80*1024*1024
M7_JARS = ("annotations-13.0.jar","hamcrest-core-1.3.jar","junit-4.13.2.jar",
           "kotlin-compiler-embeddable-2.0.21.jar","kotlin-daemon-embeddable-2.0.21.jar",
           "kotlin-reflect-1.6.10.jar","kotlin-script-runtime-2.0.21.jar","kotlin-stdlib-2.0.21.jar",
           "kotlinx-coroutines-core-jvm-1.6.4.jar","trove4j-1.0.20200330.jar")
def sha(path):
    with Path(path).open("rb") as f: return hashlib.file_digest(f,"sha256").hexdigest()
def regular(path):
    path=Path(path)
    require(path.is_file() and not path.is_symlink(), "expected regular frozen file")
    require(path.resolve()==path.absolute(), "no symlinked artifact path")
    return path
def java_env():
    require(platform.machine() in ("x86_64","AMD64") and platform.system()=="Linux", "requires Linux x86_64 CI runner")
    jdk=Path(os.environ["JAVA_HOME_17_X64"]).resolve()
    java=jdk/"bin/java"; javac=jdk/"bin/javac"
    require(java.is_file() and javac.is_file(),"runner's JDK17 is unavailable")
    env=os.environ.copy()
    for key in ("PYTHONOPTIMIZE","GRADLE_OPTS","JAVA_TOOL_OPTIONS","JDK_JAVA_OPTIONS","_JAVA_OPTIONS"):
        env.pop(key,None)
    env["JAVA_HOME"]=str(jdk); env["PATH"]=str(jdk/"bin")+os.pathsep+env["PATH"]
    output=subprocess.check_output([str(javac),"-version"],env=env,stderr=subprocess.STDOUT,text=True).strip()
    require(re.match(r"^javac 17(?:\.|$)",output),"JDK17 only")
    env["PYTHONUTF8"]="1";env["PYTHONDONTWRITEBYTECODE"]="1"
    return env,output

def parse_props(p):
    props={}
    for line in p.read_text(encoding="utf-8").splitlines():
        if not line.strip() or line.lstrip().startswith("#"):continue
        if "=" in line:
            k,v=line.split("=",1);props[k.strip()]=v.strip()
    return props

def sdk_env(env):
    sdk=Path(env["ANDROID_HOME"]).resolve()
    require(Path(env.get("ANDROID_SDK_ROOT",str(sdk))).resolve()==sdk,"SDK path mismatch")
    platform36=sdk/"platforms/android-36"; bt=sdk/"build-tools/36.0.0"
    pp=parse_props(regular(platform36/"source.properties"))
    bp=parse_props(regular(bt/"source.properties"))
    require(pp.get("AndroidVersion.ApiLevel")=="36" and bp.get("Pkg.Revision")=="36.0.0","exact platform36/build-tools36.0.0 required")
    for path,expect in [(platform36,"platforms;android-36"),(bt,"build-tools;36.0.0")]:
        packages=[e.attrib.get("path") for e in ET.parse(regular(path/"package.xml")).iter() if e.tag.rsplit("}",1)[-1]=="localPackage"]
        require(packages==[expect],"wrong official SDK package")
    jar=regular(platform36/"android.jar")
    for tool in ("aapt","apksigner","zipalign"):
        require((bt/tool).is_file() and os.access(bt/tool,os.X_OK),"missing required SDK build tool")
    env["ANDROID_HOME"]=str(sdk);env["ANDROID_SDK_ROOT"]=str(sdk)
    return bt,jar,{"platform":"android-36","platform_revision":pp.get("Pkg.Revision"),
                   "android_jar_sha256":sha(jar),"build_tools":"36.0.0",
                   "aapt_sha256":sha(bt/"aapt"),"apksigner_sha256":sha(bt/"apksigner"),"zipalign_sha256":sha(bt/"zipalign")}

def verify_stub_bytes(blob):
    require(hashlib.sha256(blob).hexdigest()==STUB_SHA and
            hashlib.sha1(b"blob "+str(len(blob)).encode()+b"\0"+blob).hexdigest()==STUB_BLOB,
            "detached M7 API36 public stub differs from its frozen official AOSP object")

def acquire_stub(sdk_jar,dst):
    # Exact already-approved AOSP public Git object, not a second Android SDK installation.
    # The official hosted SDK platform jar is used for actual Gradle compilation. Its independent
    # bytes/revision can differ from this detached verifier's source-pinned public type stub.
    if sha(sdk_jar)==STUB_SHA:
        blob=sdk_jar.read_bytes();source="identical hosted SDK jar"
    else:
        class NoRedirect(urllib.request.HTTPRedirectHandler):
            def redirect_request(self,*args,**kwargs):return None
        opener=urllib.request.build_opener(NoRedirect())
        with opener.open(STUB_URL,timeout=90) as response:
            require(response.status==200 and response.geturl()==STUB_URL,"wrong official AOSP stub response")
            data=response.read(STUB_MAX_BASE64+1)
        require(len(data)<=STUB_MAX_BASE64,"AOSP stub exceeds frozen input limit")
        blob=base64.b64decode(data.strip(),validate=True);source=STUB_URL
    verify_stub_bytes(blob)
    with dst.open("xb") as f:f.write(blob)
    require(sha(dst)==STUB_SHA,"detached stub file changed")
    return {"source":source,"bytes":len(blob),"git_blob":STUB_BLOB,"sha256":STUB_SHA}

def check_tasks(text,release):
    require("BUILD SUCCESSFUL" in text and bool(re.search(r"(?m)^assembleDebug(?:\s|$)",text)), "actual debug task absent")
    require(bool(re.search(r"(?m)^assembleRelease(?:\s|$)",text))==release,"wrong release task fence")
def check_negative(rc,text,reason):
    require(rc!=0 and "BUILD FAILED" in text and re.search(r"(?m)^\s*>?\s*"+re.escape(reason)+r"\s*$",text),
            "negative Gradle configuration did not fail for its exact expected reason")
def unittest_counts(text,floor):
    matches=re.findall(r"(?m)^Ran (\d+) tests? in [0-9.]+s\s*$",text)
    require(len(matches)==1 and int(matches[0])>=floor and re.search(r"(?m)^OK\s*$",text),
            "Python tests were missing, skipped, or incomplete")
    return int(matches[0])
def junit_counts(directory,floor):
    reports=sorted(Path(directory).glob("TEST-*.xml"));require(bool(reports),"JUnit report missing")
    totals={"tests":0,"failures":0,"errors":0,"skipped":0}; cases=0
    for report in reports:
        suite=ET.parse(regular(report)).getroot()
        require(suite.tag=="testsuite","unexpected JUnit report shape")
        for key in totals:
            try:value=int(suite.attrib[key])
            except (KeyError,ValueError) as exc:raise ValueError("JUnit counts absent") from exc
            require(value>=0,"invalid JUnit count")
            totals[key]+=value
        cases+=len(suite.findall("testcase"))
    require(totals["tests"]==cases and cases>=floor and not any(totals[k] for k in ("failures","errors","skipped")),
            "JUnit missing/failed/ignored/reduced tests")
    return totals

def lint_counts(report):
    root=ET.parse(regular(report)).getroot()
    require(root.tag=="issues","actual Android lint report missing or invalid")
    counts={}
    for issue in root.findall("issue"):
        severity=issue.get("severity")
        require(severity in ("Fatal","Error","Warning","Information","Ignore"),"unrecognized Android lint severity")
        counts[severity]=counts.get(severity,0)+1
    require(not counts.get("Fatal",0) and not counts.get("Error",0),"Android lint has fatal/error findings")
    return counts

def app_version(badging):
    first=badging.splitlines()[0]
    versions=re.findall(r"(?:^|\s)(versionCode|versionName)='([^']*)'",first)
    require(len(versions)==2 and dict(versions)=={"versionCode":"3","versionName":"0.3-m2"},"unexpected preview version; review M8 upgrade/version policy")
    return dict(versions)

def elf_alignments(data,abi):
    require(len(data)>=64 and data[:6]==b"\x7fELF\x02\x01","ELF64 little endian required")
    machine=struct.unpack_from("<H",data,18)[0]
    require(machine=={"arm64-v8a":183,"x86_64":62}[abi],"ELF ABI mismatch")
    offset=struct.unpack_from("<Q",data,32)[0];size,count=struct.unpack_from("<HH",data,54)
    require(size==56 and 0<count<=4096 and offset>=64 and offset+size*count<=len(data),"invalid ELF program table")
    aligns=[]
    for i in range(count):
        p_type,_,p_offset,vaddr,_,filesz,memsz,alignment=struct.unpack_from("<IIQQQQQQ",data,offset+i*size)
        if p_type==1:
            require(alignment>=16384 and alignment&(alignment-1)==0 and p_offset%alignment==vaddr%alignment
                    and p_offset+filesz<=len(data) and memsz>=filesz,"ELF PT_LOAD is not 16KB safe")
            aligns.append(alignment)
    require(bool(aligns),"ELF has no PT_LOAD")
    return aligns
def requested_permissions(text,package):
    rows=text.splitlines()
    require(bool(rows) and rows[0]=="package: "+package,"wrong APK package in permission dump")
    result=set()
    for line in rows[1:]:
        s=line.strip()
        if s.startswith("uses-permission"):
            m=re.fullmatch(r"uses-permission: name='([^']+)'(?:\s+.*)?",s)
            require(m is not None and m[1] not in result,"unrecognized or duplicate permission")
            result.add(m[1])
    return result
def app_permissions(package,mode):
    result={package+".DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION"}
    if not mode.startswith("m5-readiness"):result.add("android.permission.USE_BIOMETRIC")
    if mode=="m4":
        result.update("android.permission."+n for n in ("INTERNET","ACCESS_NETWORK_STATE","NEARBY_WIFI_DEVICES"))
    if mode=="m5-hc":
        result.update("android.permission.health.READ_"+n for n in ("WEIGHT","SLEEP","STEPS"))
    return result
def inspect_native(apk,abis,app):
    with zipfile.ZipFile(apk) as z:
        require(len(z.namelist())==len(set(z.namelist())),"duplicated ZIP path")
        libs=[]
        for info in z.infolist():
            if info.filename.startswith("lib/") and info.filename.endswith(".so"):
                parts=info.filename.split("/")
                require(len(parts)==3 and parts[1] in abis and info.compress_type==zipfile.ZIP_STORED,
                        "unexpected ABI, native path or compressed library")
                libs.append({"file":info.filename,"load_alignments":elf_alignments(z.read(info),parts[1])})
        if app:
            require(set(x["file"].split("/")[1] for x in libs)==set(abis),"native ABI set reduced")
            for abi in abis:
                require(set(BASE_CLASSES)<=set(x["file"].split("/")[2] for x in libs if x["file"].split("/")[1]==abi),"required SQLCipher/Sodium/JNI native library missing")
        dex=b"".join(z.read(n) for n in z.namelist() if re.fullmatch(r"classes(?:\d+)?\.dex",n))
        require(bool(dex),"APK has no DEX")
        return libs,dex
# Shared DTOs and the true SDK owner stay in HC; executable synthetic authority,
# page/record fixtures and entry UI are forbidden from the HC application.
HC_SHARED_CLASSES = ("HcPlatform","HcKind","HcOwner","HcProjection","HcLedger","HcWeight","HcSleep","HcSteps")
HC_FIXTURE_CLASSES = ("HcAuthority","HcProvider","HcPermissionState","HcPermission","HcSnapshot","SyntheticHcProvider",
                      "PageFeed","WeightFeed","SleepFeed","StepsFeed","HcFixturePagesKt","HcFixtureWeightKt",
                      "HcFixtureSleepKt","HcFixtureStepsKt")
HC_FIXTURE_ENTRY_CLASSES = ("HcLabController","HcLabEntryKt","HcScenario","HcPagesKt","HcWeightKt","HcSleepKt","HcStepsKt")
HC_TEST_CLASSES = ("HcAuthorityTest","HcWeightTest","HcSleepTest","HcStepsTest","HcCurrentFactTest","HcCurrentNativeLedgerTest",
                   "HcFactFenceTest","HcSdkColdFixtureGateTest","HcEmulatorTest","HcPlatformLedgerTest")
HC_SYNTHETIC_METHODS = ("syntheticWeightFeed","syntheticSleepFeed","syntheticStepsFeed")
def hc_descriptor(name):
    return ("Lorg/healthdesk/preview/"+name+";").encode()
def dex_class_defs(data):
    # DEX class definitions, not references/string markers. Accept the standard
    # production versions <= 040; Android 16's experimental 041 container is not
    # approved by this audited toolchain. Bounds checks fail closed on other layouts.
    require(len(data)>=112 and data[:8] in (b"dex\n035\0",b"dex\n037\0",b"dex\n038\0",b"dex\n039\0",b"dex\n040\0"),
            "unexpected DEX class-table format")
    file_size,header_size,endian=struct.unpack_from("<III",data,32)
    require(file_size==len(data) and header_size==112 and endian==0x12345678,"invalid DEX header")
    def table(at,width):
        count,offset=struct.unpack_from("<II",data,at)
        require((count==0 and offset==0) or (count>0 and offset>=112 and offset%4==0
                and offset+count*width<=len(data)),"invalid DEX table bounds")
        return count,offset
    ns,so=table(56,4);nt,to=table(64,4);nc,co=table(96,32)
    defs=set()
    for i in range(nc):
        type_idx=struct.unpack_from("<I",data,co+i*32)[0]
        require(type_idx<nt,"invalid DEX class type index")
        string_idx=struct.unpack_from("<I",data,to+type_idx*4)[0]
        require(string_idx<ns,"invalid DEX class string index")
        start=struct.unpack_from("<I",data,so+string_idx*4)[0]
        require(112<=start<len(data),"invalid DEX class string offset")
        # The descriptor follows the bounded ULEB128 UTF-16 length and is
        # zero-terminated MUTF-8. Keep bytes to avoid interpreting arbitrary names.
        for index in range(5):
            require(start<len(data),"truncated DEX string length")
            v=data[start];start+=1
            if v<128:
                require(index<4 or v<=15,"invalid DEX string length")
                break
        else:raise ValueError("invalid DEX string length")
        end=data.find(b"\0",start)
        require(end>start,"unterminated DEX class descriptor")
        name=data[start:end]
        require(name.startswith(b"L") and name.endswith(b";") and name not in defs,"invalid or duplicate DEX class descriptor")
        defs.add(name)
    return defs
def verify_hc_class_definitions(apk,test):
    all_defs=set()
    with zipfile.ZipFile(apk) as z:
        files=[n for n in z.namelist() if re.fullmatch(r"classes(?:\d+)?\.dex",n)]
        require(bool(files) and len(files)==len(set(files)),"missing or repeated HC DEX")
        for path in files:
            defs=dex_class_defs(z.read(path))
            require(not (defs&all_defs),"duplicate HC class across DEX files")
            all_defs.update(defs)
    required=HC_FIXTURE_CLASSES+HC_TEST_CLASSES if test else HC_SHARED_CLASSES
    for name in required:
        require(hc_descriptor(name) in all_defs,"required HC class not actually defined: "+name)
    if test:
        for name in HC_SHARED_CLASSES+HC_FIXTURE_ENTRY_CLASSES:
            require(hc_descriptor(name) not in all_defs,"HC test duplicates app or defines fixture entry: "+name)
def dex_guard(dex,mode):
    for k in (b"DetachedM7GattCallback;",b"AttemptDriver;",b"SubscriptionLifecycle;"):
        require(k not in dex,"real/unattested BLE driver in application")
    def marker(n,p="org/healthdesk/preview/"):
        return ("L"+p+n+";").encode() in dex
    for n,want,p in [
        ("HcAuthority",mode=="m5-synthetic" or mode.startswith("m5-readiness"),"org/healthdesk/preview/"),
        ("SyntheticHcProvider",mode=="m5-synthetic" or mode.startswith("m5-readiness"),"org/healthdesk/preview/"),
        ("HcPlatform",mode=="m5-hc","org/healthdesk/preview/"),
        ("ReadinessActivity",mode.startswith("m5-readiness"),"org/healthdesk/preview/"),
        ("CareController",mode=="m6","org/healthdesk/preview/"),
        ("CareJournal",mode=="m6","org/healthdesk/care/"),
        ("M7NativeController",mode=="m7","org/healthdesk/preview/"),
        ("NativeFixtureSession",mode=="m7","org/healthdesk/ble/"),
    ]:
        require(marker(n,p)==want,"unexpected candidate DEX marker: "+n)
    if mode=="m5-hc":
        for name in HC_SHARED_CLASSES:
            require(marker(name),"missing shared HC DEX marker: "+name)
        for name in HC_FIXTURE_CLASSES+HC_FIXTURE_ENTRY_CLASSES:
            descriptor=hc_descriptor(name)[:-1]
            require(descriptor+b";" not in dex and descriptor+b"$" not in dex,
                    "synthetic fixture class entered HC application: "+name)
        for name in HC_SYNTHETIC_METHODS:
            raw=name.encode()
            require(bytes([len(raw)])+raw+b"\0" not in dex,"synthetic factory entered HC application: "+name)
    require((b"LabChannel;" in dex)==(mode=="m4"),"M4 channel leaked or missing")
    require((b"androidx/health/connect/client" in dex)==(mode=="m5-hc"),"Health Connect SDK leaked or missing")
    require((b"Landroid/health/connect/HealthConnectManager;" in dex)==mode.startswith("m5-readiness") or mode=="m5-hc",
            "platform Health Connect stub leaked")
def inspect_apk(bt,apk,mode,test=False):
    spec=mode_spec(mode);pkg=PACKAGE+spec["suffix"];expected=pkg+".test" if test else pkg
    original=sha(regular(apk))
    def tool(name,*args):return subprocess.check_output([str(bt/name),*map(str,args)],stderr=subprocess.STDOUT,text=True,encoding="utf-8")
    permissions=requested_permissions(tool("aapt","dump","permissions",apk),expected)
    if test:
        allow={"android.permission.REORDER_TASKS",pkg+".DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION",expected+".DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION"}
        require(permissions<=allow,"test APK requests permission outside its test-only allowlist")
    else:require(permissions==app_permissions(pkg,mode),"app permissions do not equal the mode allowlist")
    badging=tool("aapt","dump","badging",apk);lines=badging.splitlines()
    require(bool(lines) and re.match(r"^package: name='"+re.escape(expected)+r"'(?:\s|$)",lines[0]),"wrong APK package")
    for key in ("sdkVersion","targetSdkVersion"):
        require([x for x in lines if x.startswith(key+":")]==[key+":'36'"],"wrong min/target Android SDK")
    version=app_version(badging) if not test else None
    tree=tool("aapt","dump","xmltree",apk,"AndroidManifest.xml")
    if test:
        require(re.search(r'android:targetPackage[^\n]*="'+re.escape(pkg)+r'"',tree) and "androidx.test.runner.AndroidJUnitRunner" in tree,"wrong instrumentation target or runner")
    else:
        for key in ("allowBackup","usesCleartextTraffic"):
            require(re.search(r"android:"+key+r"[^\n]*0x0\s*$",tree,re.M),"backup/cleartext fence missing")
        launch="ReadinessActivity" if mode.startswith("m5-readiness") else "MainActivity"
        require("launchable-activity: name='"+PACKAGE+"."+launch+"'" in badging,"wrong variant launcher")
        if mode.startswith("m5-readiness"): require(PACKAGE+".MainActivity" not in tree,"readiness can launch ordinary UI")
        if mode=="m5-hc":
            require("START_VIEW_PERMISSION_USAGE" in tree and "ViewPermissionUsageActivity" in tree and "HcPrivacyActivity" in tree,"missing constrained HC usage alias")
    signing=tool("apksigner","verify","--verbose","--print-certs",apk)
    signer=re.findall(r"(?mi)^Signer #\d+ certificate SHA-256 digest: ([a-f0-9]{64})\s*$",signing)
    require(len(signer)==1 and re.search(r"Verified using v(?:2|3|3\.1) scheme.*: true",signing),"not a single verified modern APK signer")
    tool("zipalign","-c","-P","16","4",apk)
    libs,dex=inspect_native(apk,spec["abis"],not test)
    if not test: dex_guard(dex,mode)
    else:
        if mode=="m5-hc":required="HcSdkColdFixtureGateTest"
        elif mode=="m6":required="M6FollowForegroundTest"
        elif mode=="m7":required="ExperimentRevocationsTest"
        elif mode.startswith("m5-readiness"):required="ReadinessProbeTest"
        else:required="StorageTest"
        require(("Lorg/healthdesk/preview/"+required+";").encode() in dex,"required candidate instrumented test missing from APK")
    if mode=="m5-hc":verify_hc_class_definitions(apk,test)
    require(original==sha(apk),"APK changed during actual SDK tool verification")
    return {"sha256":original,"bytes":apk.stat().st_size,"package":expected,"requested_permissions":sorted(permissions),
            "signer_sha256":signer[0].lower(),"version":version,"minSdk":36,"targetSdk":36,"zipalign_16kb":True,
            "native_libraries":libs,"manifest_sha256":hashlib.sha256(tree.encode()).hexdigest(),
            "badging_sha256":hashlib.sha256(badging.encode()).hexdigest(),
            "instrumentation_target":pkg if test else None}

class Runner:
    def __init__(self,root,mode,plan):
        self.root=root.resolve();self.android=self.root/"mobile/android";self.plan=plan
        self.root_temp=Path(os.environ["RUNNER_TEMP"]).resolve()
        self.evidence=self.root_temp/("hd-android-evidence-"+mode);self.evidence.mkdir()
        self.work=self.root_temp/("hd-android-work-"+mode);self.work.mkdir()
        self.env,javac=java_env()
        self.env["GRADLE_USER_HOME"]=str(self.work/"gradle");self.env["ANDROID_USER_HOME"]=str(self.work/"android")
        self.env["TMPDIR"]=str(self.work/"tmp")
        for name in ("gradle","android","tmp"): (self.work/name).mkdir()
        (self.work/"gradle/gradle.properties").write_bytes(VERIFICATION_DIAGNOSTICS)
        self.bt,self.jar,sdk=sdk_env(self.env)
        self.info={"source":plan,"runner_os":self.env.get("RUNNER_OS"),"runner_arch":self.env.get("RUNNER_ARCH"),
                   "image_os":self.env.get("ImageOS"),"image_version":self.env.get("ImageVersion"),"javac":javac,"sdk":sdk,
                   "gradle_wrapper":"8.11.1","dependency_policy":"strict locked verification, public repository downloads allowed; actual build not described as offline",
                   "commands":[],"native_or_device_run":False,"verification_diagnostics":"verbose console only; strict unchanged"}
        self.write()
        self.assert_clean()
    def write(self):
        (self.evidence/"evidence.json").write_text(json.dumps(self.info,indent=2,sort_keys=True)+"\n")
    def assert_clean(self):
        require(git(self.root,"diff","--name-only","HEAD","--")==b"" and
                git(self.root,"diff","--cached","--name-only","HEAD","--")==b"","tracked product/lock files changed")
        require(tree_profile(self.root,self.plan["merge_sha"])==self.plan["profile"],"source profile changed")
    def run(self,label,args,cwd=None,negative_reason=None):
        path=self.evidence/(label+".log");require(not path.exists(),"repeated evidence step")
        print("RUN",label,flush=True)
        with path.open("xb") as out:
            rc=subprocess.run(list(map(str,args)),cwd=cwd or self.root,env=self.env,stdout=out,stderr=subprocess.STDOUT,timeout=1800).returncode
        t=path.read_text(encoding="utf-8",errors="replace")
        print(t[-20000:],flush=True)
        def normalized(arg):
            return str(arg).replace(str(self.root),"<checkout>").replace(str(self.root_temp),"<runner-temp>")
        self.info["commands"].append({"label":label,"argv":[normalized(x) for x in args],"cwd":normalized(cwd or self.root),
                                      "exit":rc,"log_sha256":sha(path),"expected_negative":negative_reason})
        self.write()
        if negative_reason:check_negative(rc,t,negative_reason)
        else:require(rc==0, label+" failed")
        return t
    def gradle(self,label,tasks,flags=(),offline=False,negative_reason=None):
        cmd=["bash","./gradlew","--no-daemon","--no-build-cache","--console=plain","--dependency-verification","strict",
             "--max-workers","2","-Pkotlin.compiler.execution.strategy=in-process"]
        if offline:cmd.append("--offline")
        cmd+=["-P"+x for x in flags]+list(tasks)
        return self.run(label,cmd,self.android,negative_reason)
    def test_pattern(self,pattern,floor,dirname="p0"):
        log=self.run(pattern.replace(".py",""),[sys.executable,"-B","-m","unittest","discover","-s",dirname,"-p",pattern,"-v"])
        self.info.setdefault("python_tests",{})[pattern]=unittest_counts(log,floor)
        self.write()
    def contract(self,lock_file):
        full=self.plan["profile"]=="m567"
        p5=self.run("p5-static",[sys.executable,"-B","p0/verify_p5_plan.py"])
        require("PASS: P5 task count 50" in p5,"P5 plan count missing")
        for name,floor in (("test_android_auth.py",4),("test_m4_enroll.py",3)): self.test_pattern(name,floor)
        self.gradle("contract-test",[":contract:test"])
        self.info["contract_junit"]=junit_counts(self.android/"contract/build/test-results/test",46 if full else 30)
        # Exact user-approved earlier six R0 versions; Python3.12 adds one pinned typing-extensions wheel.
        require(sys.version_info[:2]==(3,12),"R0 wheel lock is for CPython3.12 x86_64")
        venv=self.work/"r0-venv"
        self.run("r0-venv",[sys.executable,"-m","venv",venv])
        python=venv/"bin/python"
        self.run("r0-dependencies",[python,"-m","pip","--isolated","install","--no-cache-dir","--index-url","https://pypi.org/simple",
                                   "--require-hashes","--only-binary=:all:","-r",lock_file])
        self.run("r0-dependencies-check",[python,"-m","pip","--isolated","check"])
        oracle=self.run("r0-oracle",[python,"-B","p0/verify_mobile_contract.py"])
        require("PASS: IANA 2026f; schema; 10 coexisting projections; 26 invalid batches; 18 raw JSON vectors + 5 wire cases; 7 sequences / 30 attempts" in oracle,"R0 frozen coverage missing")
        self.info["r0_lock_sha256"]=sha(lock_file)
        if full:
            self.gradle("m6-care-jvm",[":m6CareLab:test"],["m6CareLab=true"])
            self.info["m6_junit"]=junit_counts(self.android/"m6CareLab/build/test-results/test",20)
            self.gradle("m7-lab-jvm",[":m7Lab:test"],["m7Lab=true"])
            self.info["m7_lab_junit"]=junit_counts(self.android/"m7Lab/build/test-results/test",59)
            for name,count in (("test_m567_foreground_claim_source.py",3),("test_apk_candidate_permissions.py",5),("test_m6_follow_diagnostics.py",7)):self.test_pattern(name,count)
            self.test_pattern("test_hc_final_ui_grant_probe.py",7,"p0/hc05e")
            for name,count in (("cloud_sql_probe.py",5),("current_sdk_sql_probe.py",12)):
                log=self.run(name[:-3],[sys.executable,"-B","p0/hc05e/"+name,
                    "mobile/android/app/src/m5Lab/kotlin/org/healthdesk/preview/HcLedger.kt"])
                self.info.setdefault("python_tests",{})[name]=unittest_counts(log,count)
            # Detached module is never assembled into a production APK. Use only exact cache jars and original frozen SDK stub.
            stub=self.work/"m7-api36-public-pinned.jar"
            self.info["m7_detached_stub"]=acquire_stub(self.jar,stub);self.write()
            meta=ET.parse(self.android/"gradle/verification-metadata.xml")
            deps=self.work/"m7-deps";deps.mkdir()
            for name in M7_JARS:
                allowed={node.get("value") for a in meta.iterfind(".//{*}artifact[@name=\"%s\"]"%name) for node in a.findall("{*}sha256")}
                candidates=[p for p in Path(self.env["GRADLE_USER_HOME"]).glob("caches/modules-2/files-2.1/**/*") if p.name==name and p.is_file() and sha(p) in allowed]
                require(bool(candidates) and len({sha(p) for p in candidates})==1,"missing or ambiguous locked M7 compiler jar "+name)
                shutil.copyfile(candidates[0],deps/name)
            cp=os.pathsep.join(str(deps/name) for name in M7_JARS)
            jar=self.work/"hc-evidence-jvm.jar"
            self.run("m5-sdk-evidence-compile",["java","-cp",cp,"org.jetbrains.kotlin.cli.jvm.K2JVMCompiler",
                "-no-stdlib","-no-reflect","-jvm-target","17","-classpath",cp,"-d",jar,
                "mobile/android/app/src/m5Hc/kotlin/org/healthdesk/preview/HcSdkEvidence.kt","p0/hc05e/HcSdkEvidenceJvmTest.kt"])
            jvm=self.run("m5-sdk-evidence-jvm",["java","-cp",str(jar)+os.pathsep+cp,"org.junit.runner.JUnitCore","org.healthdesk.preview.HcSdkEvidenceTest"])
            require(re.search(r"(?m)^OK \(5 tests?\)\s*$",jvm),"five M5 SDK evidence JVM methods not executed")
            detached=self.run("m7-detached",[sys.executable,"-B","mobile/android/m7PlatformContract/verify.py","--deps",deps,"--android-jar",stub])
            counts=[int(x) for x in re.findall(r"(?m)^OK \((\d+) tests?\)\s*$",detached)]
            require(len(counts)==2 and counts[0]>=118 and counts[1]>=3,"detached M7 contracts or actual pinned SDK stub tests missing")
            self.info["m7_detached_counts"]=counts
            self.info["m7_detached_note"]="includes overlap with m7Lab JVM; do not sum; typed SDK stub and no BLE runtime"
            for a,b in itertools.combinations(EXP,2):
                flags=[a+"=true",b+"=true"]
                if "m7NativeLab" in (a,b): flags.append("m7Lab=true")
                self.gradle("reject-"+a+"-"+b,[":app:tasks","--all"],flags,True,"Android application experiments are mutually exclusive")
            for label,flags,reason in [
                ("reject-m7-module",["m7NativeLab=true"],"M7 native fixture requires m7Lab"),
                ("reject-unbound-abi",["m5ReadinessAbi=x86_64"],"Only an explicit readiness ABI may be selected"),
                ("reject-invalid-abi",["m5Readiness=true","m5ReadinessAbi=armeabi-v7a"],"Only an explicit readiness ABI may be selected")]:
                self.gradle(label,[":app:tasks","--all"],flags,True,reason)
            self.info["configuration_negative_controls"]=18
        else:self.info["configuration_negative_controls"]="NOT_APPLICABLE_M14_ONLY_ONE_EXPERIMENT"
        self.assert_clean();self.info["result"]="PASS_PURE_CONTRACT_STATIC";self.write()
    def candidate(self,mode):
        spec=mode_spec(mode)
        build=self.android/"app/build"/spec["dir"]
        app=build/"outputs/apk/debug/app-debug.apk";test=build/"outputs/apk/androidTest/debug/app-debug-androidTest.apk"
        lint=build/"reports/lint-results-debug.xml"
        require(not app.exists() and not test.exists() and not lint.exists(),"cached or pre-existing APK or lint report not accepted")
        log=self.gradle("build-debug",[":app:assembleDebug",":app:assembleDebugAndroidTest",":app:lintDebug"],spec["flags"])
        require(re.search(r"(?m)^> Task :app:lintDebug(?:\s+UP-TO-DATE)?\s*$",log),"lintDebug task did not execute")
        self.info["lint"]={"severity_counts":lint_counts(lint),"report_sha256":sha(lint)}
        shutil.copyfile(lint,self.evidence/"lint-results-debug.xml");self.write()
        # Offline configuration check, not a duplicate/offline APK compilation claim.
        check_tasks(self.gradle("configuration-offline",[":app:tasks","--all"],spec["flags"],True),mode=="ordinary")
        a=inspect_apk(self.bt,app,mode);t=inspect_apk(self.bt,test,mode,True)
        require(a["signer_sha256"]==t["signer_sha256"],"app/instrumentation signer mismatch")
        if self.plan["profile"]=="m567":
            if mode.startswith("m5-readiness"):
                self.run("existing-apk-guard",[sys.executable,"-B","p0/verify_m5_readiness_apk.py","--aapt",self.bt/"aapt","--abi",spec["abis"][0]])
            elif mode=="m5-hc":
                self.run("existing-apk-guard",[sys.executable,"-B","p0/verify_m567_hc_apk.py","--aapt",self.bt/"aapt","--apk",app,"--test-apk",test])
            else:
                name={"ordinary":"ordinary","m4":"m4Lab","m5-synthetic":"m5Lab","m6":"m6Lab","m7":"m7NativeLab"}[mode]
                self.run("existing-apk-guard",[sys.executable,"-B","p0/verify_m5_apks.py","--aapt",self.bt/"aapt","--mode",name])
        for src,data in [(app,a),(test,t)]:
            require(sha(src)==data["sha256"],"post-tool APK changed")
            dst=self.evidence/src.name;shutil.copyfile(src,dst);require(sha(dst)==data["sha256"],"artifact copy mismatch")
        self.assert_clean()
        self.info.update(mode=mode,app=a,test=t,result="PASS_STATIC_BUILD_ONLY");self.write()
def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument("mode");ap.add_argument("--root",type=Path,required=True)
    ap.add_argument("--event",type=Path,required=True);ap.add_argument("--r0-lock",type=Path,required=True)
    args=ap.parse_args()
    plan=make_plan(args.root,json.loads(args.event.read_text(encoding="utf-8")))
    require(plan["impacted"] and (args.mode=="contract" or args.mode in modes(plan["profile"])),"unexpected or nonapplicable matrix invocation")
    runner=Runner(args.root,args.mode,plan)
    if args.mode=="contract":runner.contract(args.r0_lock)
    else:runner.candidate(args.mode)
if __name__=="__main__":main()
