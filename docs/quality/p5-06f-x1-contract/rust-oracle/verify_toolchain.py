"""Verify prior official Rust 1.101 archives plus actual installed tool files.
No installation, network, or changes to the reused tool directory."""
import argparse,hashlib,pathlib,tarfile,tomllib
p=argparse.ArgumentParser();p.add_argument("--tools",type=pathlib.Path,required=True);a=p.parse_args()
root=a.tools.resolve()
prefix=(root/"prefix").resolve()
manifest=root/"stable.toml"
def digest(f):
    h=hashlib.sha256()
    with f.open("rb") as src:
        for chunk in iter(lambda:src.read(1024*1024),b""):h.update(chunk)
    return h.hexdigest()
assert digest(manifest)=="b750ac42a1da37e4f7cb272b27926dccfd7832a5c502ec5706a4bb9c6e1f441f"
m=tomllib.loads(manifest.read_text(encoding="utf-8"))
assert m["date"]=="2026-12-24"
target="x86_64-unknown-linux-gnu"
components={
"rustc":("rustc","e4b015cbd2cc8abd44ab79e97f813e9f6053069ef1cb3093829d2f25e1a6baed"),
"cargo":("cargo","3e345d27736d3fd84da125f6d9023c493bceaa3a8a6d5007cb3988a28fbca20e"),
"rust-std":("rust-std-"+target,"6114df92459b012144a6cdefd7779549344a115cb145d55541a51cba7719b3b4"),
}
count=0
for package,(component,pinned) in components.items():
    rec=m["pkg"][package]["target"][target]
    assert rec["xz_hash"]==pinned and "1.101.0-" in rec["xz_url"]
    arc=root/rec["xz_url"].split("/")[-1]
    assert digest(arc)==pinned
    n=0
    with tarfile.open(arc,"r:xz") as t:
        for member in t:
            parts=pathlib.PurePosixPath(member.name).parts
            if len(parts)<4 or parts[1]!=component or parts[2] not in ("bin","lib","libexec"):
                continue
            if not member.isfile(): continue
            assert ".." not in parts
            actual=prefix.joinpath(*parts[2:])
            assert actual.is_file() and actual.resolve().is_relative_to(prefix),(package,parts)
            v=t.extractfile(member);assert v is not None
            h=hashlib.sha256()
            for chunk in iter(lambda:v.read(1024*1024),b""):h.update(chunk)
            assert digest(actual)==h.hexdigest(),(package,parts)
            n+=1
    assert n>0
    count+=n
    print(package,"official archive and installed regular bin/lib/libexec files",n)
assert digest(prefix/"bin/rustc")=="f7e796f38a878f4be6f05a8cea03f77e5eee535c0a0746589d6f93d1a534526b"
assert digest(prefix/"bin/cargo")=="94932ba64f36893d35c9045b92e0e2412dd99f2d088af9398e5e44bbb347278b"
print("verified installed tool payload files",count)
