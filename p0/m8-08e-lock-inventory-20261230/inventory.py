"""Read-only Gradle lock inventory. Not a payload SBOM or a license approval."""
import argparse
import hashlib
import json
import re
import stat
from pathlib import Path
import xml.etree.ElementTree as ET

SOURCE_COMMIT="82bbc8e7229e8d1dbb9c54568364e2d34082f494"
SOURCE_LOCKS={
    "app/gradle.lockfile": "e7dca7b0debbd22a42f23f49a34426e4f4057300",
    "app/m5Hc.lockfile": "a68b3c864ea81facdea000782d9a9c16c843128d",
    "contract/gradle.lockfile": "836625a126406855ebfb099b434e41c1d727f3eb",
    "m6CareLab/gradle.lockfile": "4e58d990919ff53757da514537805c182cd4af9f",
    "m7Lab/gradle.lockfile": "746284e143c98c9903fd92920064356a306ac5e5",
    "settings-gradle.lockfile": "709a43f74f807462af96e6fa3dee48a1b4f9d7cb",
    "gradle/verification-metadata.xml": "437527ed19fadd5661ad0f4e363d32507d924443",
}
NS="{https://schema.gradle.org/dependency-verification}"
PART=re.compile(r"[A-Za-z0-9_.+-]+")
CONF=re.compile(r"[A-Za-z0-9_.-]+")
SHA256=re.compile(r"[a-f0-9]{64}")

def require(ok, reason):
    if not ok: raise ValueError(reason)

def read_locked(path, digest):
    require(stat.S_ISREG(path.lstat().st_mode), "locked input not regular")
    require(path.stat().st_size <= 1_000_000, "locked input too large")
    data=path.read_bytes()
    h=hashlib.sha1(b"blob "+str(len(data)).encode()+b"\0"+data).hexdigest()
    require(h==digest,"locked Git blob differs")
    return data

def coordinate(key):
    parts=key.split(":")
    require(len(parts)==3 and all(PART.fullmatch(x) for x in parts), "invalid coordinate")
    return tuple(parts)

def parse_lock(data):
    out={}; scopes=set(); empties=None
    for row in data.decode("utf-8").splitlines():
        if not row or row.startswith("#"): continue
        require(row.count("=")==1,"invalid lock line")
        key,value=row.split("=")
        configs=value.split(",")
        require(len(set(configs))==len(configs) and all(CONF.fullmatch(x) for x in configs),"invalid lock configurations")
        if key=="empty":
            require(empties is None,"duplicate empty configuration list")
            empties=set(configs)
            continue
        g,n,v=coordinate(key)
        require(key not in out,"duplicate coordinate")
        for cfg in configs:
            require((g,n,cfg) not in scopes,"multiple versions in configuration")
            scopes.add((g,n,cfg))
        out[key]=tuple(configs)
    require(not (empties or set()).intersection(cfg for _,_,cfg in scopes),"nonempty configuration declared empty")
    return out

def parse_verification(data):
    require(b"<!DOCTYPE" not in data.upper() and b"<!ENTITY" not in data.upper(),"XML declaration rejected")
    root=ET.fromstring(data)
    require(root.tag==NS+"verification-metadata","wrong verification metadata root")
    require([x.tag for x in root]==[NS+"configuration",NS+"components"],"unexpected metadata sections")
    config,components=root
    require([x.tag for x in config]==[NS+"verify-metadata",NS+"verify-signatures"] and config[0].text=="true" and config[1].text=="false","unexpected verification configuration")
    out={}
    for c in components:
        require(c.tag==NS+"component" and set(c.attrib)=={"group","name","version"},"invalid verification component")
        key=":".join(c.attrib[x] for x in ("group","name","version"));coordinate(key)
        require(key not in out and len(c)>0,"duplicate or empty component")
        artifacts={}
        for a in c:
            name=a.get("name","")
            require(a.tag==NS+"artifact" and set(a.attrib)=={"name"} and PART.fullmatch(name) and name not in artifacts,"invalid or duplicate artifact")
            require(len(a)==1 and a[0].tag==NS+"sha256" and SHA256.fullmatch(a[0].get("value","")) and not len(a[0]),"missing or ambiguous SHA-256")
            artifacts[name]=a[0].attrib["value"]
        out[key]=artifacts
    return out

def summarize(locks,metadata):
    all_keys=set().union(*(set(v) for v in locks.values()))
    require(all_keys <= metadata.keys(),"locked components missing SHA-256 metadata")
    scope_counts={}
    for profile,entries in locks.items():
        counts={}
        for configs in entries.values():
            for cfg in configs: counts[cfg]=counts.get(cfg,0)+1
        scope_counts[profile]=dict(sorted(counts.items()))
    return {
        "status":"LOCK_INVENTORY_ONLY",
        "locked_unique":len(all_keys),
        "verification_components":len(metadata),
        "verification_artifacts":sum(len(a) for a in metadata.values()),
        "metadata_only":len(set(metadata)-all_keys),
        "scope_counts":scope_counts,
        "actual_artifacts_verified":False,
        "license_review_complete":False,
        "components":[{"coordinate":key,"lock_scopes":{p:list(v[key]) for p,v in sorted(locks.items()) if key in v},
                       "declared_artifact_hashes":dict(sorted(metadata[key].items())),"license_status":"NOT_REVIEWED"}
                      for key in sorted(all_keys)],
    }

def inventory(root):
    contents={name:read_locked(root/name,digest) for name,digest in SOURCE_LOCKS.items()}
    metadata=parse_verification(contents.pop("gradle/verification-metadata.xml"))
    report=summarize({name:parse_lock(data) for name,data in contents.items()},metadata)
    return {"source_commit":SOURCE_COMMIT,"source_git_blobs":SOURCE_LOCKS,**report}

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("snapshot_android_dir",type=Path)
    args=parser.parse_args()
    print(json.dumps(inventory(args.snapshot_android_dir),indent=2,sort_keys=True,ensure_ascii=True))
if __name__=="__main__": main()
