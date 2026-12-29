"""Pure fail-closed M8 four-APK plan/metadata contract.

Never opens a repository, APK, key, or device; never executes a command or grants
approval. Metadata consistency is NOT build, byte, signature, or native evidence.
The frozen production pair preparer/verifier are deliberately not modified.
"""
import re

PACKAGE="org.healthdesk.preview"
TEST_PACKAGE=PACKAGE+".test"
RUNNER="androidx.test.runner.AndroidJUnitRunner"
TEST_PATH="mobile/android/app/src/androidTest/kotlin/org/healthdesk/preview/M8PositiveUpgradeFixtureTest.kt"
TASKS=[":app:assembleDebug",":app:assembleDebugAndroidTest"]
COMMON={
    "app_gradle_lock":"e7dca7b0debbd22a42f23f49a34426e4f4057300",
    "contract_gradle_lock":"836625a126406855ebfb099b434e41c1d727f3eb",
    "main_manifest":"87c3f4ca00c18fb1fbe5c99232feb84a1a3e3f17",
    "member_database":"b1a47cc490323cf831f3d0a0392a7e277c5a5aee",
    "weight_outbox":"7c69d0f0ca2a90e8c1d1f7f1ee6416d62bdfc152",
    "weight_repository":"e1ce405c87c337f0e5b9d3ca371433077e08b80f",
    "home_repository":"ca98ccc4a78a3037a38e842823270bfcf97be7b5",
    "preserving_helper":"cc4b16818a963226ff2bfa7b4fe86b4e7005efb9",
}
TRACKS={
    "old":{
        "base_commit":"2d732ca3e932f6676a501e0c8a59658ba9d59e62",
        "base_tree":"ba833a7e83c54c6ae97d4e67e1c2fed62735c12b",
        "app_build_gradle":"7bdabca678f08a72de658618bc20e55dbd690274",
        "verification_metadata":"39497d66f3ecc8bbb44c6bb54791ac42e1fad9de",
        "member_store":"888100777d6d69043a6d46ec9314e821e8df10d6",
        "member_gate":"b5af53a7e0fb8171e5e2b7828992adfff9a6afb0",
        "version_code":3,"version_name":"0.3-m2",**COMMON,
    },
    "new":{
        "base_commit":"cae76e58754a0efd96514ecf2ce5a293b0126c17",
        "base_tree":"dc84803c742e7cc7e3190a4a9eeb5de410a1087a",
        "app_build_gradle":"e1d2fd5cf794fdad53813adb948369a6dc84e172",
        "verification_metadata":"437527ed19fadd5661ad0f4e363d32507d924443",
        "member_store":"1c0ea3c39afc4936c39d74df6c9d27e81664540c",
        "member_gate":"9d0b71bd8bbb5b74486df4b4368c09cd5464a96f",
        "version_code":4,"version_name":"0.4-m8-synthetic",**COMMON,
    },
}
# Exact two historical ordinary objects documented in frozen preparation 49ad393.
# This denylist is not a proof of signing-key freshness for any other fingerprint.
HISTORICAL_SIGNERS={
    "67b0c8ea4b5bf83540d9e5320fb067a92645c0b435ac272d8e4e59a62d8f0e19",
    "57d392f6fded279a00dd121fbd4aa146a7b431841ddb7a2288edec391d81e77a",
}
HISTORICAL_APKS={
    "edb8a010b60a7ebffcfdbc9f615108e1eed7631eca55f38004dc522a4656dafd",
    "fb3039af3caffdb822988203e9d41cd8a044b0339fc1089553bf8a32a23ec2ce",
}
ROLES=("old-app","old-test","new-app","new-test")
ROW_KEYS={
    "artifact_role","signing_run_id","signer_sha256","apk_sha256",
    "package","target_package","instrumentation_runner","version_code","version_name",
    "base_commit","base_tree","build_overlay_sha256","test_overlay_sha256","sdk","track",
}

class Rejected(ValueError):
    """Malformed, inconsistent, or overclaiming synthetic metadata."""

def require(condition, reason):
    if not condition:
        raise Rejected(reason)

def exact_keys(value,expected,reason):
    require(type(value) is dict and set(value)==set(expected),reason)

def exact(value,expected,reason):
    require(type(value) is type(expected) and value==expected,reason)

def hex_string(value,width,reason):
    require(type(value) is str and re.fullmatch(r"[0-9a-f]{"+str(width)+r"}",value) is not None
            and value!="0"*width,reason)

def validate_plan(plan):
    exact_keys(plan,{"schema","classification","run_id","signer_kind","source_tracks",
                     "test_only_overlay","tasks","sdk","room_schema","approval"},"PLAN_FIELDS")
    exact(plan["schema"],"hd-m8-four-apk-plan/v1","PLAN_SCHEMA")
    exact(plan["classification"],"SYNTHETIC_PREPARATION_ONLY","PLAN_CLASSIFICATION")
    hex_string(plan["run_id"],32,"PLAN_RUN_ID")
    exact(plan["signer_kind"],"NEW_INDEPENDENT_SYNTHETIC_PKCS12","SIGNER_KIND")
    exact(plan["sdk"],36,"SDK36_REQUIRED")
    exact(plan["room_schema"],6,"SAME_SCHEMA_REQUIRED")
    exact(plan["tasks"],TASKS,"TASK_WHITELIST")
    exact_keys(plan["approval"],{"build","sign","install","publish"},"APPROVAL_FIELDS")
    for flag in plan["approval"].values():
        exact(flag,False,"PLAN_CANNOT_AUTHORIZE")
    exact_keys(plan["test_only_overlay"],{"path","sha256"},"TEST_OVERLAY_FIELDS")
    exact(plan["test_only_overlay"]["path"],TEST_PATH,"TEST_OVERLAY_PATH")
    hex_string(plan["test_only_overlay"]["sha256"],64,"TEST_OVERLAY_SHA256")
    exact_keys(plan["source_tracks"],TRACKS,"TRACK_ROLES")
    for role,source in plan["source_tracks"].items():
        expected=TRACKS[role]
        exact_keys(source,{*expected,"build_overlay_sha256"},"TRACK_SOURCE_FIELDS")
        for name,value in expected.items():
            exact(source[name],value,"TRACK_SOURCE_OR_VERSION_DRIFT")
        hex_string(source["build_overlay_sha256"],64,"BUILD_OVERLAY_SHA256")
    require(plan["source_tracks"]["old"]["build_overlay_sha256"]!=
            plan["source_tracks"]["new"]["build_overlay_sha256"],"DISTINCT_BUILD_OVERLAYS_REQUIRED")
    return {"status":"SYNTHETIC_PLAN_CONSISTENT_ONLY","approved":False,"native_methods":0,
            "apk_bytes_verified":False,"signature_verified":False,
            "not_verified":["source bytes","overlay bytes","artifact build","signing-key freshness",
                            "APK/signature/manifest/DEX/ABI","installation","in-place upgrade","nonempty preservation"]}

def inspect_metadata(plan,manifest):
    validate_plan(plan)
    exact_keys(manifest,{"schema","classification","run_id","approved","artifacts"},"METADATA_FIELDS")
    exact(manifest["schema"],"hd-m8-four-apk-metadata/v1","METADATA_SCHEMA")
    exact(manifest["classification"],"UNVERIFIED_SYNTHETIC_METADATA","METADATA_CLASSIFICATION")
    exact(manifest["run_id"],plan["run_id"],"METADATA_RUN_ID")
    exact(manifest["approved"],False,"METADATA_CANNOT_AUTHORIZE")
    exact_keys(manifest["artifacts"],ROLES,"EXACT_FOUR_ARTIFACT_ROLES")
    signers=set();digests=set()
    for key in ROLES:
        role,kind=key.split("-");row=manifest["artifacts"][key];source=plan["source_tracks"][role]
        exact_keys(row,ROW_KEYS,"ARTIFACT_FIELDS")
        exact(row["artifact_role"],key,"ARTIFACT_ROLE")
        exact(row["track"],"ordinary-debug-only","ARTIFACT_TRACK")
        exact(row["signing_run_id"],plan["run_id"],"SIGNING_RUN_MISMATCH")
        hex_string(row["signer_sha256"],64,"SIGNER_SHA256")
        hex_string(row["apk_sha256"],64,"APK_SHA256")
        require(row["signer_sha256"] not in HISTORICAL_SIGNERS,"KNOWN_HISTORICAL_SIGNER")
        require(row["apk_sha256"] not in HISTORICAL_APKS,"KNOWN_HISTORICAL_APK")
        require(row["apk_sha256"] not in digests,"DUPLICATE_ARTIFACT_SHA256")
        signers.add(row["signer_sha256"]);digests.add(row["apk_sha256"])
        exact(row["base_commit"],source["base_commit"],"ARTIFACT_SOURCE_COMMIT")
        exact(row["base_tree"],source["base_tree"],"ARTIFACT_SOURCE_TREE")
        exact(row["build_overlay_sha256"],source["build_overlay_sha256"],"ARTIFACT_BUILD_OVERLAY")
        exact(row["sdk"],36,"ARTIFACT_SDK36_REQUIRED")
        if kind=="app":
            exact(row["package"],PACKAGE,"APP_PACKAGE")
            exact(row["target_package"],None,"APP_NOT_INSTRUMENTATION")
            exact(row["instrumentation_runner"],None,"APP_NOT_INSTRUMENTATION")
            exact(row["test_overlay_sha256"],None,"TEST_OVERLAY_NOT_APP")
            exact(row["version_code"],source["version_code"],"APP_VERSION_CODE")
            exact(row["version_name"],source["version_name"],"APP_VERSION_NAME")
        else:
            exact(row["package"],TEST_PACKAGE,"TEST_PACKAGE")
            exact(row["target_package"],PACKAGE,"INSTRUMENTATION_TARGET")
            exact(row["instrumentation_runner"],RUNNER,"INSTRUMENTATION_RUNNER")
            exact(row["test_overlay_sha256"],plan["test_only_overlay"]["sha256"],"TEST_OVERLAY_SHA256")
            # Test manifest version is not the application's version; no inference.
            exact(row["version_code"],None,"TEST_VERSION_NON_AUTHORITY")
            exact(row["version_name"],None,"TEST_VERSION_NON_AUTHORITY")
    require(len(signers)==1,"SIGNER_MISMATCH")
    return {"status":"METADATA_CONSISTENT_NOT_ATTESTED","approved":False,"native_methods":0,
            "apk_bytes_verified":False,"signature_verified":False,
            "not_verified":["physical signing session","key creation/freshness","actual artifact bytes",
                            "official SDK signature/manifest/DEX/ABI","independent freeze approval",
                            "device acquisition","upgrade","business data preservation"]}
