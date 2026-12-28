#!/usr/bin/env python3
"""Prepare only the 40 reviewed, checksum-pinned public crates. No implicit download."""
import argparse,concurrent.futures,hashlib,json,pathlib,shutil,tarfile,urllib.request
HERE=pathlib.Path(__file__).resolve().parent
items=json.loads((HERE/"dependencies.json").read_text(encoding="utf-8"))
p=argparse.ArgumentParser(description=__doc__)
p.add_argument("--out",type=pathlib.Path,required=True)
p.add_argument("--archives",type=pathlib.Path,help="existing exact .crate directory")
p.add_argument("--download",action="store_true",help="explicitly fetch only missing exact public crates")
a=p.parse_args()
if not (a.archives or a.download):p.error("provide existing archives or explicitly allow public downloads")
out=a.out.resolve();out.mkdir(mode=0o700,parents=True,exist_ok=False)
vendor=out/"vendor";vendor.mkdir();archives=out/"crates";archives.mkdir()
def digest(p):
    h=hashlib.sha256()
    with p.open("rb") as f:
        for b in iter(lambda:f.read(1<<20),b""):h.update(b)
    return h.hexdigest()
def require(ok,msg):
    if not ok:raise ValueError(msg)
def prepare(x):
    key=x["name"]+"-"+x["version"];expected=x["sha"]
    target=archives/(key+".crate")
    existing=(a.archives.resolve()/target.name) if a.archives else None
    if existing and existing.is_file() and not existing.is_symlink():
        require(digest(existing)==expected,"provided archive mismatch "+key)
        shutil.copyfile(existing,target)
    else:
        require(a.download,"missing locked crate "+key)
        url=f"https://static.crates.io/crates/{x['name']}/{key}.crate"
        size=0
        with urllib.request.urlopen(url,timeout=150) as src,target.open("xb") as dest:
            require(src.geturl()==url,"unexpected crate URL")
            for buf in iter(lambda:src.read(1<<20),b""):
                size+=len(buf);require(size<64<<20,"crate exceeds bound");dest.write(buf)
    require(digest(target)==expected,"official crate hash mismatch "+key)
    folder=vendor/key;folder.mkdir();files={}
    with tarfile.open(target,"r:gz") as tf:
        for m in tf:
            rel=pathlib.PurePosixPath(m.name);parts=rel.parts
            require(parts and parts[0]==key and not rel.is_absolute() and ".." not in parts,"unsafe crate path")
            if len(parts)==1:require(m.isdir(),"unsafe root entry");continue
            name=str(pathlib.PurePosixPath(*parts[1:]));dest=folder.joinpath(*parts[1:])
            require(dest.resolve().is_relative_to(folder.resolve()),"unsafe destination")
            if m.isdir():dest.mkdir(parents=True,exist_ok=True);continue
            require(m.isfile() and name!=".cargo-checksum.json","unsupported crate entry")
            dest.parent.mkdir(parents=True,exist_ok=True)
            src=tf.extractfile(m);require(src is not None,"missing archive member")
            h=hashlib.sha256()
            with dest.open("xb") as f:
                for b in iter(lambda:src.read(1<<20),b""):h.update(b);f.write(b)
            files[name]=h.hexdigest()
            require(digest(dest)==files[name],"unpacked artifact differs")
            dest.chmod(0o555 if m.mode&0o111 else 0o444)
    (folder/".cargo-checksum.json").write_text(json.dumps({"files":files,"package":expected},sort_keys=True))
    return {"package":key,"sha256":expected,"bytes":target.stat().st_size,"files":len(files)}
require(len(items)==40 and len({(x["name"],x["version"]) for x in items})==40,"unexpected reviewed closure")
with concurrent.futures.ThreadPoolExecutor(8) as pool:records=list(pool.map(prepare,items))
(out/"dependency-archives.json").write_text(json.dumps(records,indent=2,sort_keys=True)+"\n")
print("Verified",len(records),"exact locked public crate archives")
