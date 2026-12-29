"""Passive H9/T08 on-site evidence consistency adapter. Never invokes ADB or a command."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import sys
import types
import zipfile

CHECKER_SHA="fa0af4325ff78c3b823ef0408905204799e600971223373fc2cd7a81f3339c3b"
H9_SOURCE="667c5b7cd9ba0d7711654db09303c4c9a4c62e8b754905dfb15dfc7924f18557"
H9_LOCK="3494d02ba1f365dcaf6834939e2bdc598da77816b3cb3b48cc8cb11f7b4b95ea"
H9_CANDIDATE="0cddb470fe31062b1bbcee25e06e2ae6f98e60c4"
H9_BASE="f50aacf25121cc007ac95fa923b6a50aa2444809"
H9_TREE="209d72cc68d00e052e12066f14b8424d84240234"
T08_SOURCE="cf7f1fc70722e05f75dbcdedb839c1efab3b31282764cfa20082769250b2c577"
T08_LOCK="573a9f02bb2ce3a12b42ff62f1380e2793d70d8af1f282ff669956700913e693"
T08_STAGE="e38f4f62f0c21fae374d183a227ab9034a6a611614a94876a1303cbb18f531f4"
T08_CANDIDATE="9915883c0de78417088b232faf4fd779875af02b"
T08_BASE="cae76e58754a0efd96514ecf2ce5a293b0126c17"
T08_TREE="dc84803c742e7cc7e3190a4a9eeb5de410a1087a"
ROOT_TEST="mobile/android/app/src/androidTest/"
H9_PATH=ROOT_TEST+"kotlin/org/healthdesk/preview/H9NativeReadProofTest.kt"
T08_PATH="overlay/"+ROOT_TEST+"kotlin/org/healthdesk/preview/T08OldArchiveGateNativeTest.kt"
T08_ASSETS={"overlay/"+ROOT_TEST+"assets/t08-old-archive/"+n+".b64" for n in (
    "extra-authenticated-object","nonempty-consistent-manifest","nonempty-same-manifest",
    "unknown-manifest-version","unknown-scope-empty")}
APP="org.healthdesk.preview"
TEST=APP+".test"
APK={APP:"app.apk",TEST:"test.apk"}
SIGN={APP:"app-apksigner.log",TEST:"test-apksigner.log"}
LOGS={"instrumentation.log",*SIGN.values()}
PERMISSIONS={"READ_WEIGHT":"denied","READ_SLEEP":"denied","READ_STEPS":"denied"}
SCHEMA="healthdesk-onsite-suite-evidence/v1"
IDENTITY_KEYS=("candidate_commit","source_commit","source_tree","source_lock_sha256",
               "stage_sha256","test_source_sha256","test_class")

def need(condition,reason):
    if not condition:raise ValueError(reason)

def load_checker(path):
    data=Path(path).read_bytes()
    need(hashlib.sha256(data).hexdigest()==CHECKER_SHA,"wrong frozen H8 helper")
    m=types.ModuleType("h8_frozen_helper")
    exec(compile(data,"h8_frozen_helper.py","exec"),m.__dict__)
    return m

def exact_file(c,path,expected):
    path=Path(path)
    data=c.read(path.parent,path.name)
    need(c.digest(data)==expected,"frozen source/lock SHA mismatch")
    return data

def canonical(value):
    return json.dumps(value,sort_keys=True,separators=(",",":")).encode("utf-8")

def make_spec(c,name,source,lock,stage,base,tree,candidate,cls,n,guest):
    text=source.decode("utf-8")
    need("package org.healthdesk.preview\n" in text and "class "+cls+" {" in text,"test source identity")
    methods=re.findall(r"(?m)^\s*@Test\s+fun\s+(\w+)\(",text)
    need(len(methods)==n and len(set(methods))==n,"exact method inventory")
    return {"suite":name,"candidate_commit":candidate,"source_commit":base,"source_tree":tree,
            "source_lock_sha256":lock,"stage_sha256":stage,"test_source_sha256":c.digest(source),
            "test_class":"org.healthdesk.preview."+cls,"methods":methods,
            "lanes":{"4096":[guest+"4K","sdk_gphone64_x86_64","google_apis"],
                     "16384":[guest+"16K","sdk_gphone16k_x86_64","google_apis_ps16k"]}}

def sources(c,h9,h9lock,t08,t08lock):
    hsrc=exact_file(c,h9,H9_SOURCE)
    exact_file(c,h9lock,H9_LOCK)
    # H9 preflight stages one exact file, no original overlay manifest. Our
    # descriptive hash binds that file, its base/tree, reviewed candidate and lock.
    hstage=c.digest(canonical({"base":H9_BASE,"tree":H9_TREE,"candidate":H9_CANDIDATE,
                               "source_lock_sha256":H9_LOCK,"files":{H9_PATH:H9_SOURCE}}))
    exact_file(c,t08lock,T08_LOCK)
    raw=c.read(t08,"overlay.json")
    need(c.digest(raw)==T08_STAGE,"wrong frozen T08 stage")
    manifest=c.strict_json(raw)
    c.keys(manifest,{"base","base_tree","source_count","purpose","files"},"T08 stage fields")
    need(manifest["base"]==T08_BASE and manifest["base_tree"]==T08_TREE and manifest["source_count"]==25
         and manifest["purpose"]=="SYNTHETIC_LEGACY_ARCHIVE_NEGATIVE_TEST_ONLY_NOT_PRODUCT_OR_NATIVE_PASS",
         "T08 stage identity")
    files=c.map_hashes(manifest["files"],{T08_PATH,*T08_ASSETS})
    tsha=files[T08_PATH];need(tsha==T08_SOURCE,"wrong T08 template")
    tsrc=None
    for path,expected in files.items():
        data=c.read(t08,path)
        need(c.digest(data)==expected,"T08 stage bytes changed")
        if path==T08_PATH:tsrc=data
    need(tsrc is not None,"missing T08 template")
    return {"h9":make_spec(c,"h9",hsrc,H9_LOCK,hstage,H9_BASE,H9_TREE,H9_CANDIDATE,
                           "H9NativeReadProofTest",9,"HDH8Current"),
            "t08":make_spec(c,"t08",tsrc,T08_LOCK,T08_STAGE,T08_BASE,T08_TREE,T08_CANDIDATE,
                            "T08OldArchiveGateNativeTest",3,"HDT08Archive")}

def expected_command(spec):
    # Exact command list for later read-only comparison; never invoked here.
    return ["shell","am","instrument","-w","-r","-e","class",spec["test_class"],TEST+"/androidx.test.runner.AndroidJUnitRunner"]

def verify_transcript(c,text,spec):
    methods=set(spec["methods"]);count=len(methods)
    need(count in (3,9) and len(spec["methods"])==count and not c.FAILURE.search(text),"failure marker/expected suite")
    need(re.findall(r"(?m)^OK \((\d+) tests?\)[ \t]*$",text)==[str(count)],"missing/extra/wrong summary")
    need(re.findall(r"(?m)^INSTRUMENTATION_CODE: (-?\d+)[ \t]*$",text)==["-1"],"missing/failing final code")
    fields={};active=None;done=[];result_fields=set();summary=False;final=False
    for line in text.splitlines():
        if line.startswith("INSTRUMENTATION_STATUS: "):
            need(not final and not result_fields,"status after result")
            key,sep,value=line.removeprefix("INSTRUMENTATION_STATUS: ").partition("=")
            need(sep=="=" and key not in fields,"malformed/duplicate status field")
            fields[key]=value
        elif line.startswith("INSTRUMENTATION_STATUS_CODE:"):
            match=re.fullmatch(r"INSTRUMENTATION_STATUS_CODE: ([01])[ \t]*",line)
            need(not final and not result_fields and match is not None,"unexpected/ignored/failed test code")
            desired={"class":spec["test_class"],"current":str(len(done)+1),"numtests":str(count)}
            need(all(fields.get(k)==v for k,v in desired.items()),"class/current/count mismatch")
            method=fields.get("test")
            need(method in methods and method not in done,"unknown/repeated method")
            if match[1]=="1":
                need(active is None,"start before previous finish");active=method
            else:
                need(active==method,"finish without matching start");active=None;done.append(method)
            fields={}
        elif line.startswith("INSTRUMENTATION_RESULT:"):
            need(not final and active is None and not fields and len(done)==count,"early result")
            key,sep,_=line.removeprefix("INSTRUMENTATION_RESULT: ").partition("=")
            need(sep=="=" and key not in result_fields,"malformed/duplicate result")
            result_fields.add(key)
        elif re.fullmatch(rf"OK \({count} tests\)[ \t]*",line):
            need(not final and "stream" in result_fields and not summary,"summary outside result stream");summary=True
        elif line.startswith("INSTRUMENTATION_CODE:"):
            need(not final and summary and len(done)==count and active is None and not fields,"early/repeated final")
            final=True
        elif line.startswith("INSTRUMENTATION_"):
            raise ValueError("unknown instrumentation record")
    need(final and summary and not fields and active is None and set(done)==methods and len(done)==count,
         "missing exact method completion")
    return tuple(done)

def validate_state(c,state,spec,page,hashes):
    c.keys(state,{"identity","serial","installed_apk_sha256","health_permissions","profile"},"state fields")
    serial=c.SERIAL.fullmatch(state["serial"]) if type(state["serial"]) is str else None
    need(serial and 5554<=int(serial[1])<=5598 and int(serial[1])%2==0,"dedicated emulator serial only")
    name,model,_=spec["lanes"][str(page)]
    expected={"name":name,"guest_name":name,"sdk":"36","hardware":"ranchu","abi":"x86_64",
              "model":model,"page":str(page),"boot_complete":"1","airplane":"1"}
    if page==16384:expected.update(linker_compat="false",pm_compat_disabled="true")
    ident=state["identity"];c.keys(ident,{*expected,"boot_id"},"guest fields")
    need(all(ident[k]==v for k,v in expected.items()) and type(ident["boot_id"]) is str and
         c.BOOT.fullmatch(ident["boot_id"]),"suite guest/page/compat mismatch")
    profile={"system_user":True,"managed_profile":False,"target_package":APP,"test_package":TEST}
    if spec["suite"]=="t08":profile.update(synthetic_guest_secure=True,device_locked=False)
    actual=state["profile"];c.keys(actual,profile,"profile fields")
    need(actual==profile and all(type(actual[k]) is bool for k,v in profile.items() if type(v) is bool),
         "profile/package/secure synthetic guest mismatch")
    need(state["health_permissions"]==PERMISSIONS,"health permissions not denied")
    need(c.map_hashes(state["installed_apk_sha256"],APK)==hashes,"installed artifact mismatch")

def verify_lane(c,root,spec,page):
    lane=root/spec["suite"]/str(page)
    data=c.read(lane,"capture.json")
    cap=c.strict_json(data)
    c.keys(cap,{"schema","suite",*IDENTITY_KEYS,"page_size","image_package","image_revision","apk_sha256",
                "signer_sha256","before","after","command","exit_code","log_sha256"},"capture fields")
    need(cap["schema"]==SCHEMA and cap["suite"]==spec["suite"] and
         all(cap[k]==spec[k] for k in IDENTITY_KEYS),"suite/locked source/stage/class identity mismatch")
    need(type(cap["page_size"]) is int and cap["page_size"]==page and
         cap["image_package"]==f"system-images;android-36;{spec['lanes'][str(page)][2]};x86_64" and
         type(cap["image_revision"]) is int and cap["image_revision"]==7,"official image/page record mismatch")
    need(cap["command"]==expected_command(spec) and type(cap["exit_code"]) is int and cap["exit_code"]==0,
         "wrong recorded command or nonzero result")
    hashes=c.map_hashes(cap["apk_sha256"],APK);signers=c.map_hashes(cap["signer_sha256"],APK)
    need(hashes[APP]!=hashes[TEST] and signers[APP]==signers[TEST],"app/test pair or signer mismatch")
    expected_logs=c.map_hashes(cap["log_sha256"],LOGS)
    logs={}
    for name,expected in expected_logs.items():
        raw=c.read(lane,name);need(c.digest(raw)==expected,"attached transcript hash mismatch")
        logs[name]=raw.decode("utf-8-sig")
    for state in ("before","after"):validate_state(c,cap[state],spec,page,hashes)
    need(cap["before"]==cap["after"],"guest/profile/boot/installed identity changed")
    for package,name in APK.items():
        path=c.safe_file(lane,name,c.LIMIT_APK)
        need(c.file_hash(path)==hashes[package],"attached APK bytes mismatch")
        with zipfile.ZipFile(path) as z:
            names=z.namelist()
            need(len(set(names))==len(names) and {"AndroidManifest.xml","classes.dex"}<=set(names),"APK container shape")
        c.verify_signer(logs[SIGN[package]],signers[package])
    observed=verify_transcript(c,logs["instrumentation.log"].replace("\r\n","\n"),spec)
    return {"capture_sha256":c.digest(data),"log_sha256":expected_logs,"observed_count":len(observed),
            "apk_sha256":hashes,"signer_sha256":signers,"boot_id":cap["before"]["identity"]["boot_id"].lower()}

def verify_bundle(c,root,plan,selected="both"):
    need(selected in ("both","h9","t08"),"unknown suite")
    root=Path(root)
    suites={}
    boot_ids=set()
    for name in ("h9","t08"):
        if selected not in ("both",name):continue
        chosen={str(page):verify_lane(c,root,plan[name],page) for page in (4096,16384)}
        a,b=chosen["4096"],chosen["16384"]
        need(a["apk_sha256"]==b["apk_sha256"] and a["signer_sha256"]==b["signer_sha256"],
             "different builds between page lanes")
        for lane in chosen.values():
            boot=lane.pop("boot_id")
            need(boot not in boot_ids,"same boot reused across suites/pages");boot_ids.add(boot)
        suites[name]=chosen
    if selected=="both":
        need(suites["h9"]["4096"]["apk_sha256"][TEST]!=suites["t08"]["4096"]["apk_sha256"][TEST],
             "same test artifact reused across suites")
    return {"status":"EVIDENCE_CONSISTENT_NATIVE_NOT_ATTESTED",
            "observed_methods":{k:{p:v["observed_count"] for p,v in lanes.items()} for k,lanes in suites.items()},
            "suites":suites,"cross_suite_checked":selected=="both",
            "not_verified":["actual device execution","authenticity of host records","cryptographic APK signature",
             "actual APK DEX-to-source or package identity","real permission/profile/system credential",
             "actual data/SDK/transfer/backup or product acceptance"]+
             ([] if selected=="both" else ["cross-suite isolation against the other suite"])}

def cli():
    p=argparse.ArgumentParser(description=__doc__)
    for name in ("checker","h9-template","h9-lock","t08-overlay","t08-lock"):
        p.add_argument("--"+name,type=Path,required=True)
    sub=p.add_subparsers(dest="action",required=True);sub.add_parser("plan")
    verify=sub.add_parser("verify");verify.add_argument("--evidence-root",required=True,type=Path)
    verify.add_argument("--suite",choices=("both","h9","t08"),default="both")
    args=p.parse_args()
    try:
        c=load_checker(args.checker)
        plan=sources(c,args.h9_template,args.h9_lock,args.t08_overlay,args.t08_lock)
        if args.action=="plan":
            value={"status":"FROZEN_SUITE_PLAN_NOT_EXECUTED","suites":plan,
                   "expected_commands":{k:expected_command(v) for k,v in plan.items()},
                   "h8":"Use frozen H8 checker separately; not counted here"}
        else:value=verify_bundle(c,args.evidence_root,plan,args.suite)
    except (OSError,ValueError,TypeError,KeyError,UnicodeError,zipfile.BadZipFile) as exc:
        print(json.dumps({"status":"BLOCKED","reason_type":type(exc).__name__}));return 1
    print(json.dumps(value,sort_keys=True,indent=2));return 0

if __name__=="__main__":sys.exit(cli())
