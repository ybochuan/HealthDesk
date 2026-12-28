"""Assemble already verified F0+OD1 D2 official vendor sources offline, into a NEW directory.
No dependency downloads, source repo changes or media files."""
import sys,tomllib,json,shutil,re
from pathlib import Path
here=Path(__file__).resolve().parent
d,first,second,out=map(Path,sys.argv[1:])
assert not out.exists(),"new output directory required"
locked={(x["name"],x["version"]):x.get("checksum") for x in tomllib.load((d/"p1/core/Cargo.lock").open("rb"))["package"]}
wanted=[tuple(line.split("\t")) for line in (here/"vendor-lock.tsv").read_text().splitlines()]
assert len(wanted)==56 and len({(n,z) for n,z,s in wanted})==56
for n,z,s in wanted:
 assert re.fullmatch(r"[A-Za-z0-9_-]+",n) and re.fullmatch(r"[0-9A-Za-z.+-]+",z) and locked[(n,z)]==s
out.mkdir()
for n,z,s in wanted:
 p=next((root/f"{n}-{z}" for root in (first,second) if (root/f"{n}-{z}"/".cargo-checksum.json").is_file()),None)
 assert p is not None and json.loads((p/".cargo-checksum.json").read_text())["package"]==s,(n,z)
 shutil.copytree(p,out/f"{n}-{z}")
print("56 official locked F0+D2 vendor source directories assembled offline")
