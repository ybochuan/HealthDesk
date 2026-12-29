"""Read-only plan derived from four exact frozen native-test sources.

This index is not a native runner, an identity attester, a signature verifier,
or a pass gate. It does not invoke Git, ADB, Cargo or a user device.
"""
import argparse
import hashlib
import json
from pathlib import Path, PurePosixPath
import re

ROOT=Path(__file__).parent
HEX40=re.compile(r"[0-9a-f]{40}")
HEX64=re.compile(r"[0-9a-f]{64}")
PRODUCT="cae76e58754a0efd96514ecf2ce5a293b0126c17"
MAIN="f50aacf25121cc007ac95fa923b6a50aa2444809"
EXPECTED={
 "h8":(8,"org.healthdesk.preview.H8CurrentEvidenceNativeTest","org.healthdesk.preview.m5hc","HDH8Current"),
 "h9":(9,"org.healthdesk.preview.H9NativeReadProofTest","org.healthdesk.preview","HDH8Current"),
 "t08":(3,"org.healthdesk.preview.T08OldArchiveGateNativeTest","org.healthdesk.preview","HDT08Archive"),
 "desktop":(1,"r3_delivery::tests",None,None),
}
def need(ok,message):
    if not ok: raise ValueError(message)
def git_blob(data):
    return hashlib.sha1(f"blob {len(data)}\0".encode()+data).hexdigest()
def make_plan(snapshot):
    root=Path(snapshot).resolve(strict=True)
    rows={}
    for line in (ROOT/"source-lock.tsv").read_text().splitlines():
        suite,ref,path,blob=line.split("\t")
        need(suite in EXPECTED and suite not in rows and HEX40.fullmatch(ref) and HEX40.fullmatch(blob),"invalid lock row")
        rel=PurePosixPath(path);need(not rel.is_absolute() and ".." not in rel.parts,"invalid source path")
        f=root/ref/path
        need(f.is_file() and f.resolve().is_relative_to(root) and not f.is_symlink(),"source path not in snapshot")
        data=f.read_bytes()
        need(git_blob(data)==blob,"frozen source blob mismatch")
        source=data.decode("utf-8")
        regex=r"#\[test\]\s*fn\s+(\w+)\s*\(" if suite=="desktop" else r"@Test\s+fun\s+(\w+)\s*\("
        methods=re.findall(regex,source)
        count,clazz,pkg,guest=EXPECTED[suite]
        need(len(methods)==count and len(set(methods))==count,"native method inventory mismatch")
        if suite!="desktop":
            need("package org.healthdesk.preview" in source and f"class {clazz.rsplit('.',1)[-1]}" in source,"native test class mismatch")
        rows[suite]={"suite":suite,"source_ref":ref,"source_blob":blob,"source_path":path,"class":clazz,"methods":methods}
    need(set(rows)==set(EXPECTED),"missing suite")
    lanes=[]
    for suite in ("h8","h9","t08"):
        _,clazz,pkg,guest=EXPECTED[suite]
        for page,suffix in ((4096,"4k"),(16384,"16k")):
            lanes.append({**rows[suite],"id":f"{suite}-{suffix}","platform":"android","page":page,
                          "guest":guest+("4K" if page==4096 else "16K"),
                          "package":pkg,"test_package":pkg+".test","state":"NOT_RUN"})
    lanes.append({**rows["desktop"],"id":"desktop-single","platform":"windows","state":"NOT_RUN"})
    return {"product":PRODUCT,"main":MAIN,"unique_methods":sum(len(v["methods"]) for v in rows.values()),
            "planned_executions":sum(len(v["methods"]) for v in lanes),"lanes":lanes}
def review_index(plan,records):
    lanes={x["id"]:x for x in plan["lanes"]}
    need(len(lanes)==7 and isinstance(records,list),"invalid lane index")
    indexed={}
    per_suite={}
    distinct_test={}
    for rec in records:
        need(type(rec) is dict and type(rec.get("lane")) is str and rec.get("lane") in lanes and rec["lane"] not in indexed,"unknown or duplicate lane")
        info=lanes[rec["lane"]]
        common={"lane","suite","source_blob","methods","class","status","record_sha256","platform"}
        if info["platform"]=="android":
            fields=common|{"guest","page","package","serial","app_sha256","test_sha256","signer_sha256","external_profile_reviewed"}
            if info["suite"]=="t08":fields.add("synthetic_credential_reviewed")
        else:fields=common|{"binary_sha256","synthetic_root_reviewed"}
        need(set(rec)==fields,"invalid captured index fields")
        need(rec["status"]=="EVIDENCE_CONSISTENT_NOT_ATTESTED","native status cannot be asserted by this index")
        need(all(rec[k]==info[k] for k in ("suite","source_blob","methods","class","platform")),"source, method, suite or platform mismatch")
        need(type(rec["record_sha256"]) is str and HEX64.fullmatch(rec["record_sha256"]) and rec["record_sha256"] not in indexed.values(),"missing or reused evidence record digest")
        if info["platform"]=="android":
            need(all(rec[k]==info[k] for k in ("guest","page","package")) and type(rec["page"]) is int,"wrong guest/page/package")
            serial=re.fullmatch(r"emulator-(\d{4})",rec["serial"]) if type(rec["serial"]) is str else None
            need(serial and 5554<=int(serial[1])<=5598 and int(serial[1])%2==0,"not a designated emulator record")
            need(rec["external_profile_reviewed"] is True,"missing isolated profile review flag")
            if info["suite"]=="t08":need(rec["synthetic_credential_reviewed"] is True,"missing T08 isolated synthetic credential review")
            names=("app_sha256","test_sha256","signer_sha256")
            need(all(type(rec[k]) is str and HEX64.fullmatch(rec[k]) for k in names),"missing artifact digest")
            need(rec["app_sha256"]!=rec["test_sha256"],"mixed app and test APK")
            suite=info["suite"]
            identities=tuple(rec[k] for k in names)
            if suite in per_suite:
                old,serial0=per_suite[suite]
                need(old==identities and serial0!=rec["serial"],"cross-page build mismatch or same serial")
            else:per_suite[suite]=(identities,rec["serial"])
            owner=distinct_test.setdefault(rec["test_sha256"],suite)
            need(owner==suite,"test APK reused across suites")
        else:
            need(rec["synthetic_root_reviewed"] is True and type(rec["binary_sha256"]) is str and HEX64.fullmatch(rec["binary_sha256"]),"missing dedicated Windows artifact or root")
        indexed[rec["lane"]]=rec["record_sha256"]
    return {"native_verified":0,"indexed":len(indexed),"missing":len(lanes)-len(indexed),
            "review_only_lanes":sorted(indexed),"unindexed_lanes":sorted(set(lanes)-set(indexed)),
            "state":"REVIEW_ONLY"}
def main():
    p=argparse.ArgumentParser(description="Review the exact planned acceptance method inventory. Not a native execution gate.")
    p.add_argument("--snapshot",required=True,type=Path)
    p.add_argument("--evidence-index",type=Path)
    a=p.parse_args()
    plan=make_plan(a.snapshot)
    records=[]
    if a.evidence_index:
        def strict_pairs(pairs):
            obj={}
            for k,v in pairs:
                need(k not in obj,"duplicate JSON key")
                obj[k]=v
            return obj
        records=json.loads(a.evidence_index.read_text(encoding="utf-8"),object_pairs_hook=strict_pairs)
    print(json.dumps({"plan":plan,"review":review_index(plan,records)},ensure_ascii=False,indent=2))
if __name__=="__main__":main()
