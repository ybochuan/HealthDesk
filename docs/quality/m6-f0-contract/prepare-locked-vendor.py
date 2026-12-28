from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import hashlib, json, tarfile, urllib.request, time
root=Path.cwd(); vendor=root/"vendor"; vendor.mkdir(exist_ok=True); packages=root/"crates";packages.mkdir(exist_ok=True)
def fetch(row):
    name,version,expected=row.split("\t")
    filename=f"{name}-{version}.crate"; archive=packages/filename
    url=f"https://static.crates.io/crates/{name}/{filename}"
    for attempt in range(3):
        try:
            data=urllib.request.urlopen(url,timeout=90).read()
            if hashlib.sha256(data).hexdigest()!=expected:
                raise ValueError(f"checksum mismatch {name} {version}")
            archive.write_bytes(data)
            break
        except Exception:
            if attempt==2: raise
            time.sleep(1+attempt)
    with tarfile.open(archive,"r:gz") as t:
        # Only expected package prefix; no symlink/ hardlink or absolute paths.
        prefix=f"{name}-{version}"
        for member in t.getmembers():
            parts=Path(member.name).parts
            if not parts or parts[0]!=prefix or ".." in parts or member.issym() or member.islnk() or member.isdev():
                raise ValueError(f"unexpected archive entry for {name}")
        t.extractall(vendor,filter="data")
    pkg=vendor/prefix
    files={str(f.relative_to(pkg)).replace("\\","/"):hashlib.sha256(f.read_bytes()).hexdigest() for f in sorted(pkg.rglob("*")) if f.is_file() and f.name!=".cargo-checksum.json"}
    (pkg/".cargo-checksum.json").write_text(json.dumps({"files":files,"package":expected},sort_keys=True))
    print(f"{name} {version} OK",flush=True)
rows=(root/"rust-locked-deps.tsv").read_text().splitlines()
with ThreadPoolExecutor(max_workers=10) as e:
    list(e.map(fetch,rows))
print(f"verified {len(rows)} official crate archives")
