"""M8 dry-run plan only. Read exact whitelisted isolated snapshots and output JSON.

No executable command construction, no subprocess, writing, signing, key/password,
build, installer, device or approval API. Hash matches are not build/SDK/native proof.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import stat
from m8_pair_contract import TRACKS,PACKAGE,TEST_PACKAGE,RUNNER,TEST_PATH,TASKS,Rejected

B="mobile/android/"
SOURCE_PATHS={
    "app_build_gradle":B+"app/build.gradle",
    "verification_metadata":B+"gradle/verification-metadata.xml",
    "app_gradle_lock":B+"app/gradle.lockfile",
    "contract_gradle_lock":B+"contract/gradle.lockfile",
    "main_manifest":B+"app/src/main/AndroidManifest.xml",
    "member_database":B+"app/src/main/java/org/healthdesk/preview/MemberDatabase.java",
    "member_store":B+"app/src/main/kotlin/org/healthdesk/preview/MemberStore.kt",
    "member_gate":B+"app/src/main/kotlin/org/healthdesk/preview/MemberGate.kt",
    "weight_outbox":B+"app/src/main/kotlin/org/healthdesk/preview/WeightOutbox.kt",
    "weight_repository":B+"app/src/main/kotlin/org/healthdesk/preview/WeightRepository.kt",
    "home_repository":B+"app/src/main/kotlin/org/healthdesk/preview/HomeRepository.kt",
    "preserving_helper":B+"app/src/main/kotlin/org/healthdesk/preview/PreservingHelper.kt",
}
SDK_METADATA={
    "platform-36.properties":"72291ff6611dbfc46fdfb6de2821c4a62c87befa5200713847eda426e3a501c2",
    "build-tools-36.0.0.properties":"7dee6632e9ad6cb111da2bb99d747211e27927061b1276d040bb1d71fded5ebb",
}
SRC_LIMIT=2*1024*1024
META_LIMIT=4096
TEMPLATE_LIMIT=128*1024

def need(condition,reason):
    if not condition:
        raise Rejected(reason)

def hash_bytes(data):
    return hashlib.sha256(data).hexdigest()

def canonical(data):
    return json.dumps(data,sort_keys=True,separators=(",",":"),ensure_ascii=True).encode("utf-8")

def ordinary(path):
    try:
        info=path.lstat()
    except OSError as exc:
        raise Rejected("MISSING_OR_UNREADABLE_INPUT") from exc
    need(not stat.S_ISLNK(info.st_mode) and
         not getattr(info,"st_file_attributes",0)&getattr(stat,"FILE_ATTRIBUTE_REPARSE_POINT",0),
         "SYMLINK_OR_REPARSE_REJECTED")
    return info

def no_git_metadata(parent):
    try:
        (parent/".git").lstat()
    except FileNotFoundError:
        return
    except OSError as exc:
        raise Rejected("GIT_METADATA_STATUS_UNKNOWN") from exc
    raise Rejected("GIT_METADATA_REJECTED")

def standalone_root(path):
    root=Path(path).absolute()
    need(".." not in root.parts,"NONCANONICAL_INPUT_PATH")
    for parent in (root,*root.parents):
        need(stat.S_ISDIR(ordinary(parent).st_mode),"INPUT_NOT_DIRECTORY")
        no_git_metadata(parent)
    return root

def checked_bytes(path,limit):
    before=ordinary(path)
    need(stat.S_ISREG(before.st_mode) and 0<before.st_size<=limit,"INPUT_FILE_SIZE_OR_TYPE")
    try:
        with path.open("rb") as f:
            result=f.read(limit+1)
    except OSError as exc:
        raise Rejected("INPUT_READ_FAILED") from exc
    after=ordinary(path)
    need(stat.S_ISREG(after.st_mode) and
         (before.st_ino,before.st_dev,before.st_size,before.st_mtime_ns)==
         (after.st_ino,after.st_dev,after.st_size,after.st_mtime_ns) and
         len(result)==before.st_size,"INPUT_CHANGED_DURING_READ")
    return result

def exact_snapshot(root,expected,git_blobs=False,limit=SRC_LIMIT):
    root=standalone_root(root)
    allowed=set(expected)
    allowed_dirs={p.as_posix() for name in allowed for p in Path(name).parents if p!=Path(".")}
    found=set();found_dirs=set()
    def walk_error(exc):
        raise Rejected("SNAPSHOT_ENUMERATION_FAILED") from exc
    for here,children,files in os.walk(root,followlinks=False,onerror=walk_error):
        for name in children+files:
            p=Path(here)/name
            need(name.casefold()!=".git","GIT_METADATA_REJECTED")
            info=ordinary(p);rel=p.relative_to(root).as_posix()
            if stat.S_ISDIR(info.st_mode):
                need(rel in allowed_dirs,"UNLOCKED_DIRECTORY")
                found_dirs.add(rel)
            else:
                need(stat.S_ISREG(info.st_mode) and rel in allowed,"UNLOCKED_FILE_OR_TYPE")
                found.add(rel)
    need(found==allowed and found_dirs==allowed_dirs,"SNAPSHOT_WHITELIST_MISMATCH")
    locked={}
    for rel,digest in expected.items():
        p=root/rel
        # The exact whitelist is internally fixed; still check ancestry again before reading.
        for parent in (p.parent,*p.parent.parents):
            need(stat.S_ISDIR(ordinary(parent).st_mode),"INPUT_ANCESTOR_NOT_DIRECTORY")
        data=checked_bytes(p,limit)
        seen=hashlib.sha1(b"blob "+str(len(data)).encode()+b"\0"+data).hexdigest() if git_blobs else hash_bytes(data)
        need(seen==digest,"LOCKED_INPUT_SHA_MISMATCH")
        locked[rel]=data
    return locked

def properties(data):
    result={}
    try:
        for row in data.decode("utf-8").splitlines():
            if not row or row.startswith("#"):continue
            key,value=row.split("=",1)
            need(key not in result,"SDK_METADATA_DUPLICATE_KEY")
            result[key]=value
    except (ValueError,UnicodeError) as exc:
        raise Rejected("SDK_METADATA_PARSE") from exc
    return result

def dry_run(old_snapshot,new_snapshot,sdk_metadata,run_id,*,template_snapshot=None,template_sha256=None):
    need(type(run_id) is str and re.fullmatch("[0-9a-f]{32}",run_id) is not None and
         run_id!="0"*32,"RUN_ID")
    need((template_snapshot is None)==(template_sha256 is None),"TEMPLATE_PATH_SHA_PAIR_REQUIRED")
    roots=[standalone_root(p) for p in (old_snapshot,new_snapshot,sdk_metadata)]
    if template_snapshot is not None:
        need(type(template_sha256) is str and re.fullmatch("[0-9a-f]{64}",template_sha256) is not None
             and template_sha256!="0"*64,"TEMPLATE_SHA256")
        roots.append(standalone_root(template_snapshot))
    for i,p in enumerate(roots):
        for q in roots[i+1:]:
            need(p!=q and not p.is_relative_to(q) and not q.is_relative_to(p),"INPUT_ROOTS_MUST_BE_DISJOINT")
    tracks={}
    for role,path in zip(("old","new"),roots[:2]):
        source=TRACKS[role]
        expected={name:source[key] for key,name in SOURCE_PATHS.items()}
        exact_snapshot(path,expected,git_blobs=True)
        descriptor={
            "track":role,"base_commit":source["base_commit"],
            "permitted_gradle_path":SOURCE_PATHS["app_build_gradle"],
            "permitted_test_path":TEST_PATH,
            "version_code":source["version_code"],"version_name":source["version_name"],
            "tasks":list(TASKS),"signer_kind":"NEW_INDEPENDENT_SYNTHETIC_PKCS12",
            "actual_template_sha256_if_supplied":template_sha256,
        }
        tracks[role]={
            "base_commit":source["base_commit"],"declared_base_tree":source["base_tree"],
            "locked_blob_count":len(expected),"locked_blobs":expected,
            "version_code":source["version_code"],"version_name":source["version_name"],
            "overlay_descriptor":descriptor,"overlay_descriptor_sha256":hash_bytes(canonical(descriptor)),
            "actual_build_overlay_sha256":None,
        }
    sdk=exact_snapshot(roots[2],SDK_METADATA,limit=META_LIMIT)
    platform=properties(sdk["platform-36.properties"])
    tools=properties(sdk["build-tools-36.0.0.properties"])
    need(platform.get("AndroidVersion.ApiLevel")=="36" and platform.get("Pkg.Revision")=="2" and
         tools.get("Pkg.Revision")=="36.0.0","SDK36_REVISION_METADATA")
    template_status="MISSING_NOT_FROZEN"
    if template_snapshot is not None:
        exact_snapshot(roots[3],{TEST_PATH:template_sha256},limit=TEMPLATE_LIMIT)
        template_status="HASH_MATCH_NOT_REVIEWED"
    roles=[]
    for track in ("old","new"):
        for kind in ("app","test"):
            roles.append({"role":track+"-"+kind,"source":track,
                          "package":PACKAGE if kind=="app" else TEST_PACKAGE,
                          "target_package":None if kind=="app" else PACKAGE,
                          "instrumentation_runner":None if kind=="app" else RUNNER,
                          "expected_version_code":tracks[track]["version_code"] if kind=="app" else None,
                          "actual_apk_sha256":None,"actual_signer_sha256":None})
    return {
        "schema":"hd-m8-four-apk-dry-run/v1","status":"UNAPPROVED_DRY_RUN_ONLY","run_id":run_id,
        "tracks":tracks,"source_blob_count":sum(x["locked_blob_count"] for x in tracks.values()),
        "whole_git_tree_verified":False,"sdk_metadata":{"api":36,"platform_revision":2,
            "build_tools_revision":"36.0.0","locked_sha256":dict(SDK_METADATA)},
        "tasks":list(TASKS),"artifacts":roles,"native_template_status":template_status,
        "template_sha256":template_sha256,"native_methods":0,"actual_artifacts":0,
        "approved":False,"executable":False,"sdk_tools_executed":False,"signing_executed":False,
        "key_created":False,"password_created":False,"build_executed":False,
        "install_executed":False,"device_started":False,"apk_bytes_verified":False,"signature_verified":False,
        "remaining_gates":["review and freeze actual native seed/reopen template",
                           "independent authorization and resource preflight",
                           "real four-artifact build/signing and SDK verification",
                           "independent approval of real artifact hashes",
                           "actual device and in-place nonempty preservation"],
    }

def main(argv=None):
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--dry-run",action="store_true",required=True)
    parser.add_argument("--old-snapshot",type=Path,required=True)
    parser.add_argument("--new-snapshot",type=Path,required=True)
    parser.add_argument("--sdk-metadata",type=Path,required=True)
    parser.add_argument("--run-id",required=True)
    parser.add_argument("--template-snapshot",type=Path)
    parser.add_argument("--template-sha256")
    args=parser.parse_args(argv)
    try:
        plan=dry_run(args.old_snapshot,args.new_snapshot,args.sdk_metadata,args.run_id,
                     template_snapshot=args.template_snapshot,template_sha256=args.template_sha256)
    except Rejected:
        print(json.dumps({"status":"REJECTED_DRY_RUN","approved":False,"native_methods":0}))
        return 2
    print(json.dumps(plan,sort_keys=True))
    return 0

if __name__=="__main__":
    raise SystemExit(main())
