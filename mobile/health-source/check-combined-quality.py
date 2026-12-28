"""Offline combined HRS + SourceTimeEvidenceV1 regression.
Keep both parent suites and their frozen manifests unchanged; only use a
disposable overlay for the three precisely pinned HRS changes in the V1 suite.
"""
import argparse, hashlib, os, pathlib, shutil, subprocess, sys, tempfile

here = pathlib.Path(__file__).resolve().parent
p = argparse.ArgumentParser(description=__doc__)
p.add_argument("--deps", required=True, type=pathlib.Path)
p.add_argument("--frozen-time-root", type=pathlib.Path)
p.add_argument("--frozen-m7-root", type=pathlib.Path)
a = p.parse_args()
hrs = "a061fe6cc4df2a3d2e85bdd1215eeb0fa14e0cda"

# Exact parent additions retained byte-for-byte.
parent_files = {
    "m7-bridge/FrozenM7Bridge.kt": "d885b3ca15dac2ad0ceffac7abfbf75f44969969",
    "m7-bridge/README.md": "6c7081c2b5c2485d3e00dfdee5a42def6167ff16",
    "m7-bridge/check.sh": "57d21adcdb8ce0e847f5bd1a95ef3af245473192",
    "time-evidence/README.md": "8b2607329ee39b8a34c431514bf45874d90e1580",
    "time-evidence/frozen-sources.tsv": "de82b71cb6eaafafc72a4ec7204bf73a47fd6074",
    "time-evidence/check.py": "aadb1c04cc147dce43c029e87fce6dd1b0746d67",
    "time-evidence/jars.sha256": "2da8a20e7581d57f6d7b4035d436609f99ee9b04",
    "time-evidence/SourceTimeEvidenceV1Test.kt": "73c2ed5dda1e6f1e4dc5d8c01331a3d94fd15ae2",
    "src/main/kotlin/SourceTimeEvidenceV1.kt": "57152ad1b5470c47c989f37f7f73fcfc5edbd41f"
}
replacements = {
    "unified/SportInputs.kt": "e9195674b165124f0194b521ef0cd9db084157d7",
    "old-tests/SportInputsContract.kt": "0a71d10eef08fa34127959f2665ff383953db9c6",
    "old-tests/TelemetryContract.kt": "6607808e19dfafbfcfbbb64347e2c943d39526c9",
}
def blob(data):
    return hashlib.sha1(("blob "+str(len(data))+"\0").encode()+data).hexdigest()
def verified(data, expected, label):
    if blob(data) != expected:
        raise SystemExit("Frozen blob mismatch: "+label)
    return data
def run(*args, env=None):
    subprocess.run([str(x) for x in args], check=True, env=env)

for name, expected in parent_files.items():
    verified((here/name).read_bytes(), expected, name)

with tempfile.TemporaryDirectory(prefix="hd-source-combined-") as d:
    root = pathlib.Path(d)
    exported = root/"frozen"
    suite = root/"time-evidence"
    shutil.copytree(here/"time-evidence", suite)
    manifest = []
    actual_paths = set()
    base_count = 0
    for line in (here/"time-evidence/frozen-sources.tsv").read_text().splitlines():
        ref, expected, path, target = line.split("\t")
        original = (
            (a.frozen_time_root/target).read_bytes() if a.frozen_time_root
            else subprocess.check_output(["git","-C",str(here),"show",ref+":"+path])
        )
        verified(original,expected,target)
        base_count += 1
        selected = original
        # Regress the CURRENT combined source/test/fixture files, not a
        # detached old unified tree. Validate explicitly against both parents.
        if target.startswith(("unified/","old-tests/","old-fixtures/")):
            local_path = path.removeprefix("mobile/health-source/")
            combined_hash = replacements.get(target,expected)
            selected = verified((here/local_path).read_bytes(),combined_hash,local_path)
            actual_paths.add(local_path)
            if target in replacements:
                ref, expected = hrs, combined_hash
        output = exported/target
        output.parent.mkdir(parents=True, exist_ok=True)
        output.write_bytes(selected)
        manifest.append("\t".join((ref,expected,path,target)))
    kotlin_paths = set(str(path.relative_to(here)) for folder in ("src/main/kotlin","src/test/kotlin")
                       for path in (here/folder).rglob("*.kt"))
    expected_paths = {path for path in actual_paths if path.endswith(".kt")}
    expected_paths.add("src/main/kotlin/SourceTimeEvidenceV1.kt")
    if kotlin_paths != expected_paths:
        raise SystemExit("Unexpected unified source/test set: "+str(sorted(kotlin_paths.symmetric_difference(expected_paths))))
    if base_count != 55:
        raise SystemExit("Unexpected time-evidence frozen set")
    (suite/"frozen-sources.tsv").write_text("\n".join(manifest)+"\n")
    print("Verified both frozen parents, 55 original blobs, and 3 exact HRS overlays.",flush=True)
    run(sys.executable,suite/"check.py","--frozen-root",exported,"--deps",a.deps.resolve(),
        "--candidate",here/"src/main/kotlin/SourceTimeEvidenceV1.kt")
    env = dict(os.environ,KOTLIN_DEPS=str(a.deps.resolve()))
    if a.frozen_m7_root:
        env["FROZEN_M7_HANDOFF_ROOT"]=str(a.frozen_m7_root.resolve())
    else:
        env.pop("FROZEN_M7_HANDOFF_ROOT",None)
    run("bash",here/"m7-bridge/check.sh",env=env)

print("Combined HRS/time-evidence frozen suites passed; no production adapter, Android build or device IO.")
