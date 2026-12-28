"""Verify OFFLINE package archives against the actual production Cargo.lock;
populate only this test's temporary vendor directory, never change prior caches."""
import argparse, hashlib, json, pathlib, tarfile, tomllib
p=argparse.ArgumentParser()
p.add_argument("--production-lock",type=pathlib.Path,required=True)
p.add_argument("--deps",type=pathlib.Path,required=True)
p.add_argument("--archives",type=pathlib.Path,required=True)
p.add_argument("--vendor",type=pathlib.Path,required=True)
a=p.parse_args()
source=a.production_lock
assert hashlib.sha256(source.read_bytes()).hexdigest()=="98b75387a74939b202807043c811761dc473ff2483d21d58a17449ab7b61ac79"
upstream={(x["name"],x["version"]):x.get("checksum") for x in tomllib.loads(source.read_text())["package"]}
a.vendor.mkdir(parents=True,exist_ok=False)
rows=a.deps.read_text().splitlines()
assert len(rows)==len(set(rows))
for line in rows:
    name,version,h=line.split("\t")
    assert upstream.get((name,version))==h,(name,version,"not in actual lock")
    prefix=f"{name}-{version}"
    archive=a.archives/f"{prefix}.crate"
    assert hashlib.sha256(archive.read_bytes()).hexdigest()==h,(archive,"archive checksum")
    with tarfile.open(archive,"r:gz") as t:
        for m in t.getmembers():
            parts=pathlib.PurePosixPath(m.name).parts
            assert parts and parts[0]==prefix and ".." not in parts and not (m.issym() or m.islnk() or m.isdev())
        t.extractall(a.vendor,filter="data")
    pkg=a.vendor/prefix
    files={str(f.relative_to(pkg)).replace("\\","/"):hashlib.sha256(f.read_bytes()).hexdigest()
           for f in sorted(pkg.rglob("*")) if f.is_file() and f.name!=".cargo-checksum.json"}
    (pkg/".cargo-checksum.json").write_text(json.dumps({"files":files,"package":h},sort_keys=True))
print("actual source lock and verified archives",len(rows))
