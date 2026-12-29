"""Offline exact-source stage; does not edit a checkout or execute any device command."""
import argparse
import hashlib
import json
from pathlib import Path
import re

HERE=Path(__file__).resolve().parent
BASE="cae76e58754a0efd96514ecf2ce5a293b0126c17"
TREE="dc84803c742e7cc7e3190a4a9eeb5de410a1087a"
GIT=re.compile(r"[0-9a-f]{40}")
SHA=re.compile(r"[0-9a-f]{64}")
ASSETS=("nonempty-same-manifest","nonempty-consistent-manifest","unknown-scope-empty",
        "unknown-manifest-version","extra-authenticated-object")

def need(condition,reason):
    if not condition:raise ValueError(reason)

def sha(data):return hashlib.sha256(data).hexdigest()

def file(root,name):
    root=Path(root).absolute()
    relative=Path(name)
    need(not relative.is_absolute() and ".." not in relative.parts,"unsafe relative name")
    path=root/relative
    need(path.is_file() and not path.is_symlink() and path.resolve().is_relative_to(root.resolve()),"unsafe source file")
    return path.read_bytes()

def verify_sources(root,kit=HERE):
    checked={}
    for line in file(kit,"source-map.tsv").decode().splitlines():
        ref,expected,name=line.split("\t")
        need(ref==BASE and GIT.fullmatch(expected) and name not in checked,"source map key")
        data=file(root,name)
        actual=hashlib.sha1(b"blob "+str(len(data)).encode()+b"\0"+data).hexdigest()
        need(actual==expected,"frozen source mismatch")
        checked[name]=expected
    need(len(checked)==25,"source coverage")
    return checked

def verify_inputs(kit=HERE):
    data={}
    for line in file(kit,"overlay-inputs.sha256").decode().splitlines():
        expected,name=line.split("  ",1)
        need(SHA.fullmatch(expected) and name not in data,"input map key")
        raw=file(kit,name)
        need(sha(raw)==expected,"overlay input SHA mismatch")
        data[name]=raw
    need(set(data)=={"T08OldArchiveGateNativeTest.kt.in",*("assets/"+n+".b64" for n in ASSETS)},"overlay input coverage")
    return data

def stage(root,out,kit=HERE):
    root=Path(root).resolve(strict=True);out=Path(out).absolute();kit=Path(kit).resolve(strict=True)
    sources=verify_sources(root,kit);data=verify_inputs(kit)
    need(out.parent.is_dir() and not out.exists() and not out.is_symlink(),"new overlay directory required")
    out=out.parent.resolve(strict=True)/out.name
    need(not out.is_relative_to(root) and not out.is_relative_to(kit),"isolated output only")
    target="overlay/mobile/android/app/src/androidTest/"
    result={target+"kotlin/org/healthdesk/preview/T08OldArchiveGateNativeTest.kt":
                data["T08OldArchiveGateNativeTest.kt.in"]}
    result.update({target+"assets/t08-old-archive/"+n+".b64":data["assets/"+n+".b64"] for n in ASSETS})
    out.mkdir(exist_ok=False)
    for name,b in result.items():
        path=out/name;path.parent.mkdir(parents=True,exist_ok=True)
        with path.open("xb") as f:f.write(b)
        need(path.read_bytes()==b,"overlay readback mismatch")
    proof={"base":BASE,"base_tree":TREE,"source_count":len(sources),
           "purpose":"SYNTHETIC_LEGACY_ARCHIVE_NEGATIVE_TEST_ONLY_NOT_PRODUCT_OR_NATIVE_PASS",
           "files":{name:sha(b) for name,b in result.items()}}
    (out/"overlay.json").write_text(json.dumps(proof,indent=2,sort_keys=True)+"\n",encoding="utf-8")
    return proof

if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--frozen-root",required=True,type=Path)
    p.add_argument("--out",required=True,type=Path)
    a=p.parse_args()
    print(json.dumps(stage(a.frozen_root,a.out),sort_keys=True))
