"""Test-first metadata contract; no APK, signing, Android or external filesystem access."""
import copy
import unittest
from m8_pair_contract import validate_plan, inspect_metadata, Rejected

OLD="2d732ca3e932f6676a501e0c8a59658ba9d59e62"
NEW="cae76e58754a0efd96514ecf2ce5a293b0126c17"
PACKAGE="org.healthdesk.preview"
TEST=PACKAGE+".test"
RUNNER="androidx.test.runner.AndroidJUnitRunner"
TEST_PATH="mobile/android/app/src/androidTest/kotlin/org/healthdesk/preview/M8PositiveUpgradeFixtureTest.kt"
LOCK_COMMON={
    "app_gradle_lock":"e7dca7b0debbd22a42f23f49a34426e4f4057300",
    "contract_gradle_lock":"836625a126406855ebfb099b434e41c1d727f3eb",
    "main_manifest":"87c3f4ca00c18fb1fbe5c99232feb84a1a3e3f17",
    "member_database":"b1a47cc490323cf831f3d0a0392a7e277c5a5aee",
    "weight_outbox":"7c69d0f0ca2a90e8c1d1f7f1ee6416d62bdfc152",
    "weight_repository":"e1ce405c87c337f0e5b9d3ca371433077e08b80f",
    "home_repository":"ca98ccc4a78a3037a38e842823270bfcf97be7b5",
    "preserving_helper":"cc4b16818a963226ff2bfa7b4fe86b4e7005efb9",
}
def plan():
    return {
        "schema":"hd-m8-four-apk-plan/v1","classification":"SYNTHETIC_PREPARATION_ONLY",
        "run_id":"1"*32,"signer_kind":"NEW_INDEPENDENT_SYNTHETIC_PKCS12",
        "source_tracks":{
            "old":{
                "base_commit":OLD,"base_tree":"ba833a7e83c54c6ae97d4e67e1c2fed62735c12b",
                "app_build_gradle":"7bdabca678f08a72de658618bc20e55dbd690274",
                "verification_metadata":"39497d66f3ecc8bbb44c6bb54791ac42e1fad9de",
                "member_store":"888100777d6d69043a6d46ec9314e821e8df10d6",
                "member_gate":"b5af53a7e0fb8171e5e2b7828992adfff9a6afb0",
                "version_code":3,"version_name":"0.3-m2","build_overlay_sha256":"a"*64,
                **LOCK_COMMON,
            },
            "new":{
                "base_commit":NEW,"base_tree":"dc84803c742e7cc7e3190a4a9eeb5de410a1087a",
                "app_build_gradle":"e1d2fd5cf794fdad53813adb948369a6dc84e172",
                "verification_metadata":"437527ed19fadd5661ad0f4e363d32507d924443",
                "member_store":"1c0ea3c39afc4936c39d74df6c9d27e81664540c",
                "member_gate":"9d0b71bd8bbb5b74486df4b4368c09cd5464a96f",
                "version_code":4,"version_name":"0.4-m8-synthetic","build_overlay_sha256":"b"*64,
                **LOCK_COMMON,
            },
        },
        "test_only_overlay":{"path":TEST_PATH,"sha256":"d"*64},
        "tasks":[":app:assembleDebug",":app:assembleDebugAndroidTest"],
        "sdk":36,"room_schema":6,
        "approval":{"build":False,"sign":False,"install":False,"publish":False},
    }
def metadata(p):
    records={}
    for index,key in enumerate(("old-app","old-test","new-app","new-test"),1):
        role,kind=key.split("-");src=p["source_tracks"][role]
        records[key]={
            "artifact_role":key,"signing_run_id":p["run_id"],
            "signer_sha256":"e"*64,"apk_sha256":str(index)*64,
            "package":PACKAGE if kind=="app" else TEST,
            "target_package":None if kind=="app" else PACKAGE,
            "instrumentation_runner":None if kind=="app" else RUNNER,
            "version_code":src["version_code"] if kind=="app" else None,
            "version_name":src["version_name"] if kind=="app" else None,
            "base_commit":src["base_commit"],"base_tree":src["base_tree"],
            "build_overlay_sha256":src["build_overlay_sha256"],
            "test_overlay_sha256":None if kind=="app" else p["test_only_overlay"]["sha256"],
            "sdk":36,"track":"ordinary-debug-only",
        }
    return {"schema":"hd-m8-four-apk-metadata/v1","classification":"UNVERIFIED_SYNTHETIC_METADATA",
            "run_id":p["run_id"],"approved":False,"artifacts":records}
class ContractTests(unittest.TestCase):
    def setUp(self):
        self.p=plan();self.m=metadata(self.p)
    def bad_plan(self,mutate):
        mutate(self.p)
        with self.assertRaises(Rejected):validate_plan(self.p)
    def bad_metadata(self,mutate):
        mutate(self.m)
        with self.assertRaises(Rejected):inspect_metadata(self.p,self.m)
    def test_plan_consistency_is_not_build_or_native_pass(self):
        out=validate_plan(self.p)
        self.assertEqual(out["status"],"SYNTHETIC_PLAN_CONSISTENT_ONLY")
        self.assertFalse(out["approved"]);self.assertEqual(out["native_methods"],0)
    def test_four_rows_consistency_is_not_apk_authentication(self):
        out=inspect_metadata(self.p,self.m)
        self.assertEqual(out["status"],"METADATA_CONSISTENT_NOT_ATTESTED")
        self.assertFalse(out["approved"]);self.assertEqual(out["native_methods"],0)
        self.assertFalse(out["apk_bytes_verified"]);self.assertFalse(out["signature_verified"])
    def test_old_source_must_be_exact(self):
        self.bad_plan(lambda p:p["source_tracks"]["old"].update(base_commit=NEW))
    def test_new_tree_must_be_exact(self):
        self.bad_plan(lambda p:p["source_tracks"]["new"].update(base_tree="0"*40))
    def test_dependency_lock_is_frozen(self):
        self.bad_plan(lambda p:p["source_tracks"]["new"].update(app_gradle_lock="0"*40))
    def test_member_schema_lock_is_frozen(self):
        self.bad_plan(lambda p:p["source_tracks"]["old"].update(member_database="0"*40))
    def test_new_version_must_increase(self):
        self.bad_plan(lambda p:p["source_tracks"]["new"].update(version_code=3))
    def test_not_claiming_schema_migration(self):
        self.bad_plan(lambda p:p.update(room_schema=7))
    def test_overlay_only_test_path(self):
        self.bad_plan(lambda p:p["test_only_overlay"].update(path="mobile/android/app/src/main/kotlin/Example.kt"))
    def test_build_overlays_must_be_distinct(self):
        self.bad_plan(lambda p:p["source_tracks"]["new"].update(build_overlay_sha256="a"*64))
    def test_task_whitelist_exact(self):
        self.bad_plan(lambda p:p["tasks"].append(":app:installDebug"))
    def test_plan_cannot_self_authorize(self):
        self.bad_plan(lambda p:p["approval"].update(sign=True))
    def test_plan_rejects_credential_or_extra_fields(self):
        self.bad_plan(lambda p:p.update(password="synthetic sentinel"))
    def test_old_signer_cannot_be_reused(self):
        self.bad_plan(lambda p:p.update(signer_kind="HISTORICAL_DEBUG_KEY"))
    def test_missing_test_apk(self):
        self.bad_metadata(lambda m:m["artifacts"].pop("new-test"))
    def test_signer_mismatch_rejected(self):
        self.bad_metadata(lambda m:m["artifacts"]["old-test"].update(signer_sha256="f"*64))
    def test_signing_run_mismatch_rejected_even_with_same_signer(self):
        self.bad_metadata(lambda m:m["artifacts"]["new-test"].update(signing_run_id="2"*32))
    def test_known_historical_signer_rejected_even_if_all_four_match(self):
        for row in self.m["artifacts"].values():
            row["signer_sha256"]="67b0c8ea4b5bf83540d9e5320fb067a92645c0b435ac272d8e4e59a62d8f0e19"
        with self.assertRaises(Rejected):inspect_metadata(self.p,self.m)
    def test_known_historical_apk_digest_rejected(self):
        self.bad_metadata(lambda m:m["artifacts"]["old-app"].update(apk_sha256="edb8a010b60a7ebffcfdbc9f615108e1eed7631eca55f38004dc522a4656dafd"))
    def test_duplicate_artifact_digest_rejected(self):
        self.bad_metadata(lambda m:m["artifacts"]["new-app"].update(apk_sha256="1"*64))
    def test_historical_same_version_pair_rejected(self):
        self.bad_metadata(lambda m:m["artifacts"]["new-app"].update(version_code=3))
    def test_test_only_package_is_exact(self):
        self.bad_metadata(lambda m:m["artifacts"]["new-test"].update(package=PACKAGE))
    def test_instrumentation_target_is_exact(self):
        self.bad_metadata(lambda m:m["artifacts"]["old-test"].update(target_package=PACKAGE+".m5hc"))
    def test_runner_is_exact(self):
        self.bad_metadata(lambda m:m["artifacts"]["old-test"].update(instrumentation_runner="arbitrary.Runner"))
    def test_app_must_not_claim_test_overlay(self):
        self.bad_metadata(lambda m:m["artifacts"]["old-app"].update(test_overlay_sha256="d"*64))
    def test_test_overlay_must_match_plan(self):
        self.bad_metadata(lambda m:m["artifacts"]["new-test"].update(test_overlay_sha256="f"*64))
    def test_metadata_binds_source_and_build_overlay(self):
        self.bad_metadata(lambda m:m["artifacts"]["new-test"].update(build_overlay_sha256="a"*64))
    def test_metadata_sdk_must_be_36(self):
        self.bad_metadata(lambda m:m["artifacts"]["old-app"].update(sdk=35))
    def test_metadata_cannot_claim_verified_or_approved(self):
        self.bad_metadata(lambda m:m.update(approved=True))
    def test_unverified_plan_does_not_accept_production_label(self):
        self.bad_metadata(lambda m:m.update(classification="RELEASE_APPROVED"))
    def test_unknown_row_field_rejected(self):
        self.bad_metadata(lambda m:m["artifacts"]["old-app"].update(secret_key="synthetic sentinel"))
    def test_boolean_integer_is_rejected(self):
        self.bad_metadata(lambda m:m["artifacts"]["old-app"].update(version_code=True))
    def test_valid_inputs_not_mutated(self):
        original=copy.deepcopy((self.p,self.m));inspect_metadata(self.p,self.m)
        self.assertEqual((self.p,self.m),original)
if __name__=="__main__":unittest.main(verbosity=2)
