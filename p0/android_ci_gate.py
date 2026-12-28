"""Fail-closed P5 CI selector. Git read-only; never invokes Android or devices."""
import argparse
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import re
import subprocess

SHA = re.compile(r"[0-9a-f]{40}\Z")
ROLLOUT_BASE = "3a028883af3fdcb542fd90e47a155d7b21e8b132"
ROOT_REL = "mobile/android/"
ROLLOUT_FILES = {
    ".github/workflows/android-p5.yml",
    "p0/android_ci_gate.py", "p0/android_ci_build.py",
    "p0/test_android_ci_gate.py", "p0/android_ci_r0_requirements.txt",
    "docs/quality/p5-android-ci-gates-20261229.md",
}
METADATA_PATH = "mobile/android/gradle/verification-metadata.xml"
METADATA_KEY = "gradle/verification-metadata.xml"
FIRST_METADATA_BASE_BLOB = "c53ecd27c882643f27cd3ce786bdcee18f1e66b6"
M14_REVIEWED_METADATA_BLOB = "39497d66f3ecc8bbb44c6bb54791ac42e1fad9de"
M567_REVIEWED_METADATA_BLOB = "437527ed19fadd5661ad0f4e363d32507d924443"
LINUX_AAPT2_SHA = "ffb7b7d419c7341dd013f2f87bfb0148f8bff0a2a47c222f54935b3b8f233605"
AAPT2_ANCHOR = b'      <component group="com.android.tools.build" name="aapt2" version="8.9.2-12782657">\n'
LINUX_AAPT2_ENTRY = (b'         <artifact name="aapt2-8.9.2-12782657-linux.jar">\n'
                    b'            <sha256 value="'+LINUX_AAPT2_SHA.encode()+b'" origin="Google Maven official SHA-256"/>\n'
                    b'         </artifact>\n')
JUNIT_5102_ANCHOR = b'      <component group="org.junit" name="junit-bom" version="5.10.2">\n'
JUNIT_592_ANCHOR = b'      <component group="org.junit" name="junit-bom" version="5.9.2">\n'
COROUTINES_171_ANCHOR = b'      <component group="org.jetbrains.kotlinx" name="kotlinx-coroutines-bom" version="1.7.1">\n'
def central_artifact(name,sha):
    return (b'         <artifact name="'+name+b'">\n'
            b'            <sha256 value="'+sha+b'" origin="Maven Central official SHA-256"/>\n'
            b'         </artifact>\n')
JUNIT_5102_ENTRY = central_artifact(b'junit-bom-5.10.2.module',b'de23b114b3e4119a8fe6eb17bed5a3852816698bace67071579d6d927ebb080a')
JUNIT_592_ENTRY = central_artifact(b'junit-bom-5.9.2.module',b'ab137ba5a8e32c9b066bf9126a1c76dd5614b724ba5c0b02549772b5e9f4cf1f')
COROUTINES_164_ENTRY = (b'      <component group="org.jetbrains.kotlinx" name="kotlinx-coroutines-bom" version="1.6.4">\n'
    +central_artifact(b'kotlinx-coroutines-bom-1.6.4.pom',b'ab2614855fba66aa8a42514dbe3d5a884315ffe1ed63f5932e710a8006245ce1')
    +b'      </component>\n')
METADATA_ADDITIONS = ((AAPT2_ANCHOR,AAPT2_ANCHOR+LINUX_AAPT2_ENTRY),
    (JUNIT_5102_ANCHOR,JUNIT_5102_ANCHOR+JUNIT_5102_ENTRY),
    (JUNIT_592_ANCHOR,JUNIT_592_ANCHOR+JUNIT_592_ENTRY),
    (COROUTINES_171_ANCHOR,COROUTINES_164_ENTRY+COROUTINES_171_ANCHOR))
METADATA_NEW_ARTIFACTS = (b'aapt2-8.9.2-12782657-linux.jar',b'junit-bom-5.10.2.module',b'junit-bom-5.9.2.module',b'kotlinx-coroutines-bom-1.6.4.pom')
# Existing product layouts, actual blob identities from main 3a02888 and PR20 b34ecaf,
# plus the four independently verified exact Maven artifacts (one AAPT2 and three BOM metadata).
# No future Gradle configuration, lock, wrapper or module drift is silently accepted.
COMMON = {
    "build.gradle": "8c07808ec43ea27ed83915abe033febbf2ceaaa4",
    "gradle.properties": "6f0d549f56906c208e899ee6d584e4d27db6cb57",
    "gradle/wrapper/gradle-wrapper.properties": "5b6dcc2d2c4fa76511b5bd6d308b92dbaef5595f",
    "gradle/wrapper/gradle-wrapper.jar": "a4b76b9530d66f5e68d973ea569d8e19de379189",
    "gradlew": "f5feea6d6b116baaca5a2642d4d9fa1f47d574a7",
    "gradlew.bat": "9d21a21834d5195c278ba17baec3115b2aaab06e",
    "settings-gradle.lockfile": "709a43f74f807462af96e6fa3dee48a1b4f9d7cb",
    "app/gradle.lockfile": "e7dca7b0debbd22a42f23f49a34426e4f4057300",
    "contract/gradle.lockfile": "836625a126406855ebfb099b434e41c1d727f3eb",
    "contract/build.gradle": "8432f78be8c40dc53d67acc43f47158a5306c2ca",
}
PROFILES = {
    "m14": {**COMMON,
        "app/build.gradle": "7bdabca678f08a72de658618bc20e55dbd690274",
        "settings.gradle": "3fe099496023c19bf703c332627a81608a061fa5",
        "gradle/libs.versions.toml": "336f2fa70063e6ee93f29eaa94b3353549ce1ddb",
        "gradle/verification-metadata.xml": M14_REVIEWED_METADATA_BLOB,
    },
    "m567": {**COMMON,
        "app/build.gradle": "e1d2fd5cf794fdad53813adb948369a6dc84e172",
        "settings.gradle": "a5ac20f03cf1f20c7b83d13bde516f33d5545256",
        "gradle/libs.versions.toml": "cc4ea4cf19e9832e49a592d6e776d26ba15f770b",
        "gradle/verification-metadata.xml": M567_REVIEWED_METADATA_BLOB,
        "app/m5Hc.lockfile": "a68b3c864ea81facdea000782d9a9c16c843128d",
        "m6CareLab/gradle.lockfile": "4e58d990919ff53757da514537805c182cd4af9f",
        "m7Lab/gradle.lockfile": "746284e143c98c9903fd92920064356a306ac5e5",
        "m6CareLab/build.gradle": "f0a49dd8868a4d9e0a97da986907f2d87a68dd74",
        "m7Lab/build.gradle": "94ac2b98fc92bd25a4b69f7c7038ab44b47d1cf4",
    },
}
# One fixture implementation is compiled into synthetic/readiness apps and HC-test only.
M5_FIXTURE_PREFIX = "app/src/m5Fixture/kotlin/org/healthdesk/preview/"
M5_FIXTURE_SOURCES = {M5_FIXTURE_PREFIX+n+".kt" for n in (
    "HcFixtureAuthority","HcFixturePages","HcFixtureWeight","HcFixtureSleep","HcFixtureSteps")}
M5_FIXTURE_SOURCES.add("app/src/m5Synthetic/kotlin/org/healthdesk/preview/HcLabController.kt")
M5_OLD_CONTROLLER = "app/src/m5Lab/kotlin/org/healthdesk/preview/HcLabController.kt"
ABIS = ("arm64-v8a", "x86_64")
SPECS = {
    "ordinary": ([], "", "", ABIS),
    "m4": (["m4Lab=true"], "m4Lab", ".m4", ABIS),
    "m5-synthetic": (["m5Lab=true"], "m5Lab", ".m5", ABIS),
    "m5-readiness-arm64": (["m5Readiness=true","m5ReadinessAbi=arm64-v8a"], "m5Readiness-arm64-v8a", ".m5readiness", ("arm64-v8a",)),
    "m5-readiness-x86_64": (["m5Readiness=true","m5ReadinessAbi=x86_64"], "m5Readiness-x86_64", ".m5readiness", ("x86_64",)),
    "m5-hc": (["m5Hc=true"], "m5Hc", ".m5hc", ABIS),
    "m6": (["m6Lab=true"], "m6Lab", ".m6", ABIS),
    "m7": (["m7Lab=true","m7NativeLab=true"], "m7NativeLab", ".m7native", ABIS),
}
PROFILE_MODES = {"m14": tuple(SPECS)[:2], "m567": tuple(SPECS)}
# Only clearly non-Android docs/design are excluded; unknown code is full.
SAFE_ROOT = {"README.md","README.en.md","LICENSE","NOTICE","AGENTS.md","PROGRESS.md"}
SAFELY_UNRELATED_DOCS = ("docs/sport/","docs/ui/","docs/ocr/")
CONFIG_NAME = re.compile(r"^(?:build\.gradle(?:\.kts)?|settings\.gradle(?:\.kts)?|gradle\.properties|.*lockfile|libs\.versions\.toml|verification-metadata\.xml|gradle-wrapper\.(?:jar|properties)|gradlew(?:\.bat)?)$")

def require(ok, reason):
    if not ok:
        raise ValueError(reason)

def safe_path(path):
    require(isinstance(path,str) and bool(path) and not any(ord(c)<32 or ord(c)==127 for c in path)
            and "\\" not in path and not path.startswith("/"), "invalid changed path")
    p=PurePosixPath(path)
    require(str(p)==path and ".." not in p.parts and "." not in p.parts, "noncanonical changed path")
    return path

def affected(paths):
    paths=list(paths)
    require(bool(paths), "empty diff is not eligibility evidence")
    for p in paths: safe_path(p)
    def unrelated(p):
        return p in SAFE_ROOT or p.startswith("design/v2/") or (
            p.endswith(".md") and p.startswith(SAFELY_UNRELATED_DOCS))
    return any(not unrelated(p) for p in paths)

def profile(blobs,*,allow_first_rollout_base=False):
    for k, v in PROFILES.items():
        if blobs==v: return k
    # The one historical M14 tree may be the first rollout base, not a build target.
    if allow_first_rollout_base and blobs=={**PROFILES["m14"],METADATA_KEY:FIRST_METADATA_BASE_BLOB}:
        return "m14"
    raise ValueError("unknown/partial/unreviewed Android Gradle identity; review profile and locks before any candidate build")

def verify_first_rollout_metadata_transition(before,after):
    require(not any(b'name="'+name+b'"' in before for name in METADATA_NEW_ARTIFACTS),
            "unexpected already-present approved Maven artifact")
    expected=before
    for anchor,replacement in METADATA_ADDITIONS:
        require(expected.count(anchor)==1,"unexpected or duplicate exact metadata component anchor")
        expected=expected.replace(anchor,replacement,1)
    require(after==expected,"first rollout metadata permits only four approved exact Maven artifact additions")

def layout_transition(base, current):
    require(base in PROFILES and current in PROFILES, "unknown profile")
    require(not (base=="m567" and current!="m567"), "Android profile or locks were removed")

def modes(layout):
    require(layout in PROFILE_MODES, "unknown profile")
    return list(PROFILE_MODES[layout])

def mode_spec(mode):
    require(mode in SPECS,"unknown Android CI mode")
    flags,out,suffix,abis=SPECS[mode]
    return {"flags":list(flags),"dir":out,"suffix":suffix,"abis":list(abis)}

def plan_data(base, current, paths):
    layout_transition(base,current)
    unique=sorted(set(paths))
    need=affected(unique)
    require(need or base==current, "layout changed with an unrelated path decision")
    chosen=modes(current) if need else []
    return {"schema":"hd-android-plan/v1", "base_profile":base,"profile":current,"impacted":need,
            "changed_count":len(unique),"paths_sha256":hashlib.sha256("\0".join(unique).encode()).hexdigest(),
            "mode_count":len(chosen),
            "matrix":{"include":[{"mode":m} for m in chosen]}}

def aggregate(plan_result, contract_result, build_result, p):
    require(plan_result=="success","Android plan failed or did not run")
    require(isinstance(p,dict) and p.get("schema")=="hd-android-plan/v1", "missing Android CI plan")
    layout_transition(p.get("base_profile"),p.get("profile"))
    require(type(p.get("impacted")) is bool and type(p.get("changed_count")) is int and p["changed_count"]>0
            and re.fullmatch(r"[0-9a-f]{64}",p.get("paths_sha256","")),"invalid plan proof")
    expected=modes(p["profile"]) if p["impacted"] else []
    require(p.get("mode_count")==len(expected) and p.get("matrix")=={"include":[{"mode":m} for m in expected]},
            "missing or substituted Android mode")
    if p["impacted"]:
        require(contract_result=="success" and build_result=="success","Android contracts or candidate matrix did not complete")
        return "PASS_STATIC_BUILD_ONLY"
    require(contract_result=="skipped" and build_result=="skipped","unexpected artifact execution for non-Android PR")
    return "NOT_APPLICABLE"

def git(root,*args):
    r=subprocess.run(["git","-C",str(root),*args],stdout=subprocess.PIPE,stderr=subprocess.PIPE,check=True)
    return r.stdout

def identity(root,base,head,merge):
    require(all(isinstance(x,str) and SHA.fullmatch(x) for x in (base,head,merge)), "missing exact PR identity")
    require(git(root,"rev-parse","HEAD").decode().strip()==merge,"wrong checkout SHA")
    require(git(root,"show","-s","--format=%P",merge).decode().strip().split()==[base,head],
            "expected exact PR merge commit with base/head parents")
    roots=git(root,"merge-base","--all",base,head).decode().splitlines()
    require(len(roots)==1 and SHA.fullmatch(roots[0]),"ambiguous merge base")
    return roots[0]

def names(root,left,right,filter_status=None):
    flags=[] if filter_status is None else ["--diff-filter="+filter_status]
    raw=git(root,"diff","--name-only","-z","--no-renames",*flags,left,right,"--")
    require(not raw or raw.endswith(b"\0"),"malformed Git changed paths")
    return [safe_path(x.decode("utf-8",errors="strict")) for x in raw.split(b"\0")[:-1]]

def verify_first_rollout(root,base,merge):
    require(base==ROLLOUT_BASE,"unknown first-rollout base")
    require(set(names(root,base,merge))==ROLLOUT_FILES|{METADATA_PATH}
            and set(names(root,base,merge,"A"))==ROLLOUT_FILES
            and set(names(root,base,merge,"M"))=={METADATA_PATH},
            "first rollout requires six exact additions plus one metadata modification")
    for path in ROLLOUT_FILES|{METADATA_PATH}:
        row=git(root,"ls-tree",merge,"--",path).decode().strip()
        require(row.startswith(("100644 blob ","100755 blob ")),"nonregular first-rollout input")
    require(git(root,"rev-parse",base+":"+METADATA_PATH).decode().strip()==FIRST_METADATA_BASE_BLOB
            and git(root,"rev-parse",merge+":"+METADATA_PATH).decode().strip()==M14_REVIEWED_METADATA_BLOB,
            "first rollout metadata blob mismatch")
    verify_first_rollout_metadata_transition(git(root,"show",base+":"+METADATA_PATH),git(root,"show",merge+":"+METADATA_PATH))

def tree_profile(root,sha,*,allow_first_rollout_base=False):
    raw=git(root,"ls-tree","-r","-z",sha,"--",ROOT_REL)
    require(raw.endswith(b"\0"),"missing Android source tree")
    blobs={}; paths=[]; regular_sources=set()
    for entry in raw.split(b"\0")[:-1]:
        meta,path=entry.split(b"\t",1); mode,kind,oid=meta.decode().split()
        full=safe_path(path.decode("utf-8",errors="strict"))
        require(full.startswith(ROOT_REL),"unexpected tree path")
        rel=full[len(ROOT_REL):]; paths.append(rel)
        if kind=="blob" and mode in ("100644","100755") and SHA.fullmatch(oid):
            regular_sources.add(rel)
        if CONFIG_NAME.fullmatch(PurePosixPath(rel).name):
            require(kind=="blob" and mode in ("100644","100755") and SHA.fullmatch(oid)
                    and rel not in blobs,"nonregular Android build input")
            blobs[rel]=oid
    found=profile(blobs,allow_first_rollout_base=allow_first_rollout_base)
    if found=="m14":
        require(not any(x.startswith(("m6CareLab/","m7Lab/","m7PlatformContract/","app/src/m5","app/src/m6","app/src/m7")) for x in paths),
                "new experiment source not covered by approved build profile")
    else:
        require(M5_FIXTURE_SOURCES<=regular_sources and M5_OLD_CONTROLLER not in paths,
                "M5 fixture source isolation is incomplete")
        for prefix in ("m6CareLab/src/","m7Lab/src/","m7PlatformContract/","app/src/m5Hc/","app/src/m6Lab/","app/src/m7NativeLab/"):
            require(any(x.startswith(prefix) for x in paths),"missing known experiment source")
    return found

def make_plan(root,event,env=None):
    env=os.environ if env is None else env
    require(env.get("GITHUB_EVENT_NAME")=="pull_request","only pull_request is a formal Android gate")
    pr=event.get("pull_request",{})
    b=pr.get("base",{}); h=pr.get("head",{})
    base,head,merge=b.get("sha"),h.get("sha"),env.get("GITHUB_SHA")
    require(b.get("ref")=="main" and h.get("repo",{}).get("full_name")==env.get("GITHUB_REPOSITORY")
            and env.get("GITHUB_REPOSITORY")=="ybochuan/HealthDesk", "only same-repository main PRs")
    ancestor=identity(root,base,head,merge)
    changed=sorted(set(names(root,ancestor,head)+names(root,base,merge)))
    first=base==ROLLOUT_BASE
    if first:
        verify_first_rollout(root,base,merge)
    data=plan_data(tree_profile(root,base,allow_first_rollout_base=first),tree_profile(root,merge),changed)
    data.update(base_sha=base,head_sha=head,merge_sha=merge)
    return data

def main():
    cli=argparse.ArgumentParser(description=__doc__)
    sub=cli.add_subparsers(dest="action",required=True)
    plan=sub.add_parser("plan");plan.add_argument("--root",type=Path,required=True)
    plan.add_argument("--event",type=Path,required=True)
    plan.add_argument("--output",type=Path,required=True)
    agg=sub.add_parser("aggregate");agg.add_argument("--root",type=Path,required=True);agg.add_argument("--event",type=Path,required=True)
    args=cli.parse_args()
    if args.action=="plan":
        p=make_plan(args.root,json.loads(args.event.read_text(encoding="utf-8")))
        print(json.dumps(p,sort_keys=True))
        with args.output.open("a",encoding="utf-8") as out:
            out.write("plan="+json.dumps(p,separators=(",",":"))+"\n")
            out.write("impacted="+str(p["impacted"]).lower()+"\n")
            # Use an explicit placeholder only for the false job-level condition
            # (no empty matrix expansion); the actual policy plan remains empty.
            mat=p["matrix"] if p["impacted"] else {"include":[{"mode":"not-applicable"}]}
            out.write("matrix="+json.dumps(mat,separators=(",",":"))+"\n")
    else:
        p=json.loads(os.environ.get("PLAN_JSON") or "{}")
        require(os.environ.get("PLAN_RESULT")=="success","plan failed or skipped")
        require(p==make_plan(args.root,json.loads(args.event.read_text(encoding="utf-8"))),
                "aggregate independently recomputed a different plan")
        status=aggregate(os.environ.get("PLAN_RESULT"),os.environ.get("CONTRACT_RESULT"),
                         os.environ.get("BUILD_RESULT"),p)
        print(status)
        if os.environ.get("GITHUB_STEP_SUMMARY"):
            with open(os.environ["GITHUB_STEP_SUMMARY"],"a",encoding="utf-8") as f:
                f.write("Android P5 gate: "+status+"\n")
if __name__=="__main__":main()
