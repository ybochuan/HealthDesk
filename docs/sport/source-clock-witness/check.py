"""Only original frozen synthetic facts and read-only JVM witness. No network.
The original SD01 Rust parser/facts are SHA-checked, not rebuilt by this script.
"""
import argparse
import hashlib
from pathlib import Path
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
p = argparse.ArgumentParser(description=__doc__)
p.add_argument("--deps", type=Path, required=True)
p.add_argument("--frozen-root", type=Path,
               help="Exact exported sources using the destination paths in frozen-sources.tsv")
p.add_argument("--repo", type=Path, default=Path.cwd(), help="Repo containing frozen Git objects")
a = p.parse_args()

def sha256(data):
    return hashlib.sha256(data).hexdigest()

def blob_sha(data):
    return hashlib.sha1(b"blob "+str(len(data)).encode()+b"\0"+data).hexdigest()

jars = {}
for line in (HERE/"jars.sha256").read_text().splitlines():
    expected,name=line.split("  ")
    f=a.deps.resolve()/name
    if f.name!=name or name in jars or sha256(f.read_bytes())!=expected:
        raise ValueError("unverified locked jar "+name)
    jars[name]=str(f)
if len(jars)!=12:
    raise ValueError("wrong frozen jar set")
cp = ":".join(jars.values()) if sys.platform != "win32" else ";".join(jars.values())
sep = ";" if sys.platform=="win32" else ":"

with tempfile.TemporaryDirectory(prefix="sd01-f866-clock-witness-") as temp:
    d=Path(temp)
    seen=set()
    for row in (HERE/"frozen-sources.tsv").read_text().splitlines():
        ref,expected,source,dest=row.split("\t")
        path=d/dest
        if not path.resolve().is_relative_to(d.resolve()) or dest in seen:
            raise ValueError("invalid duplicate source")
        seen.add(dest)
        raw=(a.frozen_root/dest).read_bytes() if a.frozen_root else subprocess.check_output(
            ["git","-C",str(a.repo.resolve()),"show",ref+":"+source])
        if blob_sha(raw)!=expected:
            raise ValueError("frozen blob mismatch "+source)
        path.parent.mkdir(parents=True,exist_ok=True)
        path.write_bytes(raw)
    if len(seen)!=45:
        raise ValueError("wrong frozen blob set")
    print("PASS 45 actual Git blobs and 12 locked JAR SHA256s",flush=True)
    for name in ("encode.py","fixtures.sha256"):
        if (d/"fixtures"/name).read_bytes()!=(d/"desktop"/name).read_bytes():
            raise ValueError("U07 and SD01 generator/manifest differ")
    generated=d/"generated"
    generated.mkdir()
    manifest=subprocess.check_output([sys.executable,"-B",str(d/"fixtures/encode.py"),str(generated)])
    expected=(d/"fixtures/fixtures.sha256").read_bytes()
    if manifest!=expected:
        raise ValueError("generated manifest mismatch")
    files={}
    for line in expected.decode().splitlines():
        digest,name=line.split("  ")
        if sha256((generated/name).read_bytes())!=digest or name in files:
            raise ValueError("fixture SHA mismatch "+name)
        files[name]=digest
    if len(files)!=18 or set(f.name for f in generated.iterdir())!=set(files):
        raise ValueError("wrong synthetic fixture set")
    print("PASS 18/18 original generated synthetic SHA256s (identical U07 + SD01 generator)",flush=True)
    sources=[]
    for folder,count in (("contract",3),("main",14),("test",18)):
        paths=sorted((d/folder).glob("*.kt"))
        if len(paths)!=count:raise ValueError("wrong Kotlin set "+folder)
        sources+=paths
    out=d/"witness.jar"
    subprocess.run(["java","-cp",cp,"org.jetbrains.kotlin.cli.jvm.K2JVMCompiler",
        "-no-stdlib","-no-reflect","-jvm-target","17","-cp",
        sep.join([jars["kotlin-stdlib-2.0.21.jar"],jars["jackson-core-2.16.1.jar"]]),
        *map(str,sources),str(HERE/"SourceSportWitness.kt"),"-d",str(out)],check=True)
    subprocess.run(["java","-cp",sep.join([str(out),cp]),
                    "org.healthdesk.source.SourceSportWitnessKt",str(generated),str(d/"desktop")],check=True)
