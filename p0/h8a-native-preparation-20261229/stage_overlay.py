"""Create an independent test-only overlay from exact authorized exports.
Never edits a checkout, starts Gradle/ADB, installs or accesses real data.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re

HERE=Path(__file__).resolve().parent
BASE="cae76e58754a0efd96514ecf2ce5a293b0126c17"
BASE_TREE="dc84803c742e7cc7e3190a4a9eeb5de410a1087a"
MAPPER="mobile/health-source/native-f0/NativeSourceEvidence.kt"
TIME="mobile/health-source/src/main/kotlin/SourceTimeEvidenceV1.kt"
TARGET=Path("overlay/mobile/android/app/src/m5HcTest/kotlin/org/healthdesk/preview")
GIT_SHA=re.compile(r"[a-f0-9]{40}")

def digest(data):return hashlib.sha256(data).hexdigest()

def verify_frozen(root):
    root=root.resolve(strict=True); result={}
    for line in (HERE/"source-map.tsv").read_text(encoding="utf8").splitlines():
        ref,blob,name=line.split("\t")
        rel=Path(name)
        if (not GIT_SHA.fullmatch(ref) or not GIT_SHA.fullmatch(blob) or
            rel.is_absolute() or ".." in rel.parts or name in result):
            raise ValueError("invalid/duplicate frozen source")
        p=root/ref/rel
        if p.is_symlink() or not p.is_file() or not p.resolve().is_relative_to(root):
            raise ValueError("invalid frozen file: "+name)
        b=p.read_bytes()
        if hashlib.sha1(b"blob "+str(len(b)).encode()+b"\0"+b).hexdigest()!=blob:
            raise ValueError("source blob mismatch: "+name)
        result[name]=(ref,blob,p)
    return result

def stage(root,out):
    data=verify_frozen(root)
    root=root.resolve()
    if out.is_symlink() or out.exists() or not out.parent.is_dir():
        raise ValueError("new external overlay directory required")
    out=out.parent.resolve(strict=True)/out.name
    # Not a checkout mutation. A new artifact-only directory, outside the input.
    if out.exists() or out.is_symlink() or out.is_relative_to(root) or out.is_relative_to(HERE):
        raise ValueError("new external overlay directory required")
    sources={"NativeSourceEvidence.kt":data[MAPPER][2].read_bytes(),
             "SourceTimeEvidenceV1.kt":data[TIME][2].read_bytes(),
             "H8FixtureIdentity.kt":(HERE/"H8FixtureIdentity.kt.in").read_bytes(),
             "H8CurrentEvidenceNativeTest.kt":(HERE/"H8CurrentEvidenceNativeTest.kt.in").read_bytes()}
    out.mkdir(parents=False,exist_ok=False)
    target=out/TARGET; target.mkdir(parents=True)
    for name,content in sources.items():
        with (target/name).open("xb") as f:f.write(content)
        if (target/name).read_bytes()!=content:raise ValueError("overlay copy mismatch")
    proof={"base":BASE,"base_tree":BASE_TREE,"source_count":len(data),
           "purpose":"SYNTHETIC_NATIVE_TEST_ONLY_NOT_OFFICIAL_APK",
           "files":{str(TARGET/name):digest(content) for name,content in sources.items()}}
    (out/"overlay.json").write_text(json.dumps(proof,indent=2,sort_keys=True)+"\n",encoding="utf8")
    return proof

if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--frozen-root",required=True,type=Path)
    p.add_argument("--out",required=True,type=Path)
    a=p.parse_args()
    print(json.dumps(stage(a.frozen_root,a.out),sort_keys=True))
