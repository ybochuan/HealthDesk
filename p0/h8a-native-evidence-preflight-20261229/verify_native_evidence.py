"""Passive H8-A evidence consistency gate; no ADB, SDK, device or database access."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import stat
import sys
import zipfile

BASE="cae76e58754a0efd96514ecf2ce5a293b0126c17"
TREE="dc84803c742e7cc7e3190a4a9eeb5de410a1087a"
OVERLAY_SHA="0509be020656d7edf0c977ae0c2e4b29f166b657936b41152dcb5ae0d5810d29"
OVERLAY_DIR="overlay/mobile/android/app/src/m5HcTest/kotlin/org/healthdesk/preview/"
FILES={
    "H8CurrentEvidenceNativeTest.kt":"d795c9fc092fd53e572d38e0f7e7551e31f0f467cf94297393367f9193141796",
    "H8FixtureIdentity.kt":"16ce6836b6193b038df26363f2ffd6a21dae0e19fa65239049581bd9aa846722",
    "NativeSourceEvidence.kt":"864829132e1386ec7bab88221183af272d8bf496eaf3070fed964ade6ccae972",
    "SourceTimeEvidenceV1.kt":"a265e554e94847e0e268b76459014d8fec7e770f904cd2120e909c4284a2bb5d",
}
CLASS="org.healthdesk.preview.H8CurrentEvidenceNativeTest"
APP="org.healthdesk.preview.m5hc"
TEST=APP+".test"
COMMAND=["shell","am","instrument","-w","-r","-e","class",CLASS,TEST+"/androidx.test.runner.AndroidJUnitRunner"]
APK={APP:"app.apk",TEST:"test.apk"}
SIGN={APP:"app-apksigner.log",TEST:"test-apksigner.log"}
LOGS={"instrumentation.log",*SIGN.values()}
PAGES={4096:("HDH8Current4K","sdk_gphone64_x86_64","google_apis"),
       16384:("HDH8Current16K","sdk_gphone16k_x86_64","google_apis_ps16k")}
PERMISSIONS={"READ_WEIGHT":"denied","READ_SLEEP":"denied","READ_STEPS":"denied"}
HEX=re.compile(r"[0-9a-f]{64}")
BOOT=re.compile(r"[0-9a-fA-F]{8}(?:-[0-9a-fA-F]{4}){3}-[0-9a-fA-F]{12}")
SERIAL=re.compile(r"emulator-(\d{4})")
FAILURE=re.compile(r"FAILURES!!!|INSTRUMENTATION_(?:FAILED|ABORTED)|shortMsg\s*=|Process crashed",re.I)
LIMIT_LOG=4*1024*1024
LIMIT_APK=512*1024*1024

def need(condition,label):
    if not condition: raise ValueError(label)

def keys(value,names,label):
    need(type(value) is dict and set(value)==set(names),label)

def strict_json(data):
    def unique(pairs):
        result={}
        for key,value in pairs:
            need(key not in result,"duplicate JSON key")
            result[key]=value
        return result
    return json.loads(data.decode("utf-8"),object_pairs_hook=unique,
                      parse_constant=lambda _:(_ for _ in ()).throw(ValueError("nonfinite JSON")))

def safe_file(root,relative,limit):
    # All names come from code or the exact sealed overlay map; no arbitrary capture paths.
    root=Path(root).absolute()
    p=root/relative
    for ancestor in (p,*p.parents):
        info=ancestor.lstat()
        need(not stat.S_ISLNK(info.st_mode),"unsafe symlink")
    info=p.stat()
    need(stat.S_ISREG(info.st_mode) and 0<info.st_size<=limit,"unsafe file or size")
    return p

def read(root,relative,limit=LIMIT_LOG):
    p=safe_file(root,relative,limit)
    with p.open("rb") as f:data=f.read(limit+1)
    need(0<len(data)<=limit,"invalid byte count")
    return data

def digest(data):
    return hashlib.sha256(data).hexdigest()

def file_hash(path):
    with path.open("rb") as f:return hashlib.file_digest(f,"sha256").hexdigest()

def map_hashes(value,names):
    keys(value,names,"hash map keys")
    need(all(type(v) is str and HEX.fullmatch(v) for v in value.values()),"invalid digest")
    return value

def overlay_methods(root):
    data=read(root,"overlay.json")
    need(digest(data)==OVERLAY_SHA,"archived overlay manifest digest mismatch")
    obj=strict_json(data)
    need(obj=={"base":BASE,"base_tree":TREE,"source_count":34,
               "purpose":"SYNTHETIC_NATIVE_TEST_ONLY_NOT_OFFICIAL_APK",
               "files":{OVERLAY_DIR+k:v for k,v in FILES.items()}},"overlay manifest mismatch")
    sources={}
    for name,expected in FILES.items():
        src=read(root,OVERLAY_DIR+name)
        need(digest(src)==expected,"overlay source bytes mismatch")
        sources[name]=src
    test=sources["H8CurrentEvidenceNativeTest.kt"].decode("utf-8")
    need("package org.healthdesk.preview\n" in test and
         "class H8CurrentEvidenceNativeTest {" in test,"unexpected template identity")
    methods=re.findall(r"(?m)^\s*@Test\s+fun\s+(\w+)\(",test)
    need(len(methods)==8 and len(set(methods))==8,"unexpected frozen method set")
    return tuple(methods)

def verify_transcript(text,methods):
    methods=set(methods)
    need(len(methods)==8 and not FAILURE.search(text),"failure marker or invalid expected set")
    need(re.findall(r"(?m)^OK \((\d+) tests?\)[ \t]*$",text)==["8"],"missing or repeated summary")
    need(re.findall(r"(?m)^INSTRUMENTATION_CODE: (-?\d+)[ \t]*$",text)==["-1"],"missing or failed final code")
    bundle={}
    active=None
    finished=[]
    final=False
    result_fields=set()
    summary_seen=False
    for line in text.splitlines():
        if line.startswith("INSTRUMENTATION_STATUS: "):
            need(not final and not result_fields,"status after result")
            key,separator,value=line.removeprefix("INSTRUMENTATION_STATUS: ").partition("=")
            need(separator=="=" and key not in bundle,"malformed or duplicate status")
            bundle[key]=value
        elif line.startswith("INSTRUMENTATION_STATUS_CODE:"):
            match=re.fullmatch(r"INSTRUMENTATION_STATUS_CODE: ([01])[ \t]*",line)
            need(not final and not result_fields and match is not None,"unexpected terminal test code")
            idx=len(finished)+1
            require={"class":CLASS,"current":str(idx),"numtests":"8"}
            need(all(bundle.get(k)==v for k,v in require.items()),"class/index/count mismatch")
            method=bundle.get("test")
            need(method in methods and method not in finished,"unknown or repeated method")
            if match[1]=="1":
                need(active is None,"start before completion")
                active=method
            else:
                need(active==method,"finish does not match prior start")
                active=None
                finished.append(method)
            bundle={}
        elif line.startswith("INSTRUMENTATION_RESULT:"):
            need(not final and active is None and not bundle and len(finished)==8,"early result")
            key,separator,_=line.removeprefix("INSTRUMENTATION_RESULT: ").partition("=")
            need(separator=="=" and key not in result_fields,"malformed or duplicate result")
            result_fields.add(key)
        elif re.fullmatch(r"OK \(8 tests\)[ \t]*",line):
            need(not final and "stream" in result_fields and not summary_seen,"summary outside result stream")
            summary_seen=True
        elif line.startswith("INSTRUMENTATION_CODE:"):
            need(not final and len(finished)==8 and active is None and not bundle
                 and summary_seen,"early or repeated final result")
            final=True
        elif line.startswith("INSTRUMENTATION_"):
            raise ValueError("unknown instrumentation record")
    need(final and not bundle and active is None and set(finished)==methods and len(finished)==8,
         "missing exact method completion")
    return tuple(finished)

def verify_signer(text,expected):
    # Match attached stdout from the operator's independent apksigner verification.
    # This is not an invocation or cryptographic verification of that signature.
    need(len(re.findall(r"(?m)^Verifies[ \t]*$",text))==1,"missing signature result")
    need(not re.search(r"(?im)^DOES NOT VERIFY|^ERROR:",text),"signature error")
    need(re.findall(r"(?m)^Verified using v2 scheme \(APK Signature Scheme v2\): (true|false)[ \t]*$",text)==["true"],
         "APK v2 signature not recorded")
    need(re.findall(r"(?m)^Number of signers: (\d+)[ \t]*$",text)==["1"],"unexpected signer count")
    witnesses=re.findall(r"(?m)^Signer #(\d+) certificate SHA-256 digest: ([0-9a-fA-F]{64})[ \t]*$",text)
    need([(n,d.lower()) for n,d in witnesses]==[("1",expected)],"signer SHA mismatch")

def validate_state(state,page,hashes):
    keys(state,{"identity","serial","installed_apk_sha256","health_permissions"},"state keys")
    name,model,_=PAGES[page]
    serial=SERIAL.fullmatch(state["serial"]) if type(state["serial"]) is str else None
    need(serial and 5554<=int(serial[1])<=5598 and int(serial[1])%2==0,"not dedicated emulator serial")
    identity=state["identity"]
    exact={"name":name,"guest_name":name,"sdk":"36","hardware":"ranchu","abi":"x86_64",
           "model":model,"page":str(page),"boot_complete":"1","airplane":"1"}
    if page==16384:exact.update(linker_compat="false",pm_compat_disabled="true")
    keys(identity,{*exact,"boot_id"},"guest identity fields")
    need(all(identity[k]==v for k,v in exact.items()) and
         type(identity["boot_id"]) is str and BOOT.fullmatch(identity["boot_id"]),"guest/compat identity mismatch")
    need(map_hashes(state["installed_apk_sha256"],APK)==hashes,"installed APK digest mismatch")
    need(state["health_permissions"]==PERMISSIONS,"health permission denial not observed")

def verify_lane(root,page,methods):
    lane=root/str(page)
    capture_bytes=read(lane,"capture.json")
    c=strict_json(capture_bytes)
    keys(c,{"schema","source_commit","source_tree","overlay_sha256","page_size","image_package","image_revision",
            "apk_sha256","signer_sha256","before","after","command","exit_code","log_sha256"},"capture keys")
    need(c["schema"]=="h8-native-evidence/v1" and c["source_commit"]==BASE and c["source_tree"]==TREE
         and c["overlay_sha256"]==OVERLAY_SHA,"source/overlay identity mismatch")
    need(type(c["page_size"]) is int and c["page_size"]==page and
         c["image_package"]==f"system-images;android-36;{PAGES[page][2]};x86_64" and
         type(c["image_revision"]) is int and c["image_revision"]==7,"image/page mismatch")
    need(c["command"]==COMMAND and type(c["exit_code"]) is int and c["exit_code"]==0,
         "wrong command or nonzero exit")
    hashes=map_hashes(c["apk_sha256"],APK)
    signers=map_hashes(c["signer_sha256"],APK)
    need(hashes[APP]!=hashes[TEST] and signers[APP]==signers[TEST],"not distinct same-signer APK pair")
    expected_logs=map_hashes(c["log_sha256"],LOGS)
    for state in ("before","after"):validate_state(c[state],page,hashes)
    need(c["before"]==c["after"],"guest/boot/installed state changed")
    logs={}
    for name,expected in expected_logs.items():
        data=read(lane,name)
        need(digest(data)==expected,"attached log hash mismatch")
        logs[name]=data.decode("utf-8-sig")
    for package,name in APK.items():
        path=safe_file(lane,name,LIMIT_APK)
        need(file_hash(path)==hashes[package],"attached APK hash mismatch")
        with zipfile.ZipFile(path) as z:
            names=z.namelist()
            need(len(names)==len(set(names)) and {"AndroidManifest.xml","classes.dex"}<=set(names),"APK container shape")
        verify_signer(logs[SIGN[package]],signers[package])
    observed=verify_transcript(logs["instrumentation.log"].replace("\r\n","\n"),methods)
    return {"capture_sha256":digest(capture_bytes),"log_sha256":expected_logs,
            "observed_count":len(observed),"apk_sha256":hashes,"signer_sha256":signers,
            "boot_id":c["before"]["identity"]["boot_id"].lower()}

def verify_bundle(root,overlay):
    root=Path(root)
    methods=overlay_methods(overlay)
    lanes={str(p):verify_lane(root,p,methods) for p in PAGES}
    need(lanes["4096"]["boot_id"]!=lanes["16384"]["boot_id"],"same boot reused across lanes")
    need(lanes["4096"]["apk_sha256"]==lanes["16384"]["apk_sha256"] and
         lanes["4096"]["signer_sha256"]==lanes["16384"]["signer_sha256"],"different APK build between lanes")
    # No raw artifact paths, transcript bodies, boot identifiers or source records in result.
    for lane in lanes.values():del lane["boot_id"]
    return {"status":"EVIDENCE_CONSISTENT_NATIVE_NOT_ATTESTED","overlay_sha256":OVERLAY_SHA,
            "observed_methods":{k:v["observed_count"] for k,v in lanes.items()},"lanes":lanes,
            "not_verified":["actual device execution","authenticity of host capture",
             "cryptographic APK signature","APK DEX-to-source equivalence","real SDK/permission/MemberGate",
             "product acceptance or release"]}

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--evidence-root",required=True,type=Path)
    parser.add_argument("--overlay-root",required=True,type=Path)
    args=parser.parse_args()
    try:
        result=verify_bundle(args.evidence_root,args.overlay_root)
    except (OSError,ValueError,TypeError,KeyError,UnicodeError,zipfile.BadZipFile) as exc:
        # Never dump host paths or untrusted log contents.
        print(json.dumps({"status":"BLOCKED","reason_type":type(exc).__name__}))
        return 1
    print(json.dumps(result,sort_keys=True,indent=2))
    return 0

if __name__=="__main__":
    sys.exit(main())
