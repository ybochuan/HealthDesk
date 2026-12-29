import copy
import hashlib
import json
import os
from pathlib import Path
import unittest
import onsite_matrix as matrix

SNAP=Path(os.environ["HD_FROZEN_ROOT"])
class MatrixTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.plan=matrix.make_plan(SNAP)
    def setUp(self):
        self.plan=copy.deepcopy(self.__class__.plan)
    def record(self,lane):
        info=next(x for x in self.plan["lanes"] if x["id"]==lane)
        rec={"lane":lane,"suite":info["suite"],"source_blob":info["source_blob"],
             "methods":info["methods"],"class":info["class"],"status":"EVIDENCE_CONSISTENT_NOT_ATTESTED",
             "record_sha256":hashlib.sha256(lane.encode()).hexdigest()}
        if info["platform"]=="android":
            suite=info["suite"]; pair={"h8":"1","h9":"2","t08":"3"}[suite]
            rec.update(platform="android",guest=info["guest"],page=info["page"],package=info["package"],
                       serial="emulator-5588" if info["page"]==4096 else "emulator-5590",
                       app_sha256=pair*64,test_sha256=str(int(pair)+3)*64,signer_sha256="f"*64,
                       external_profile_reviewed=True)
            if suite=="t08": rec["synthetic_credential_reviewed"]=True
        else:
            rec.update(platform="windows",binary_sha256="b"*64,synthetic_root_reviewed=True)
        return rec
    def test_exact_lane_inventory(self):
        self.assertEqual(self.plan["unique_methods"],21)
        self.assertEqual(self.plan["planned_executions"],41)
        self.assertEqual(len(self.plan["lanes"]),7)
        self.assertEqual({x["id"]:len(x["methods"]) for x in self.plan["lanes"]},{"h8-4k":8,"h8-16k":8,"h9-4k":9,"h9-16k":9,"t08-4k":3,"t08-16k":3,"desktop-single":1})
    def test_never_native_pass_from_built_plan(self):
        r=matrix.review_index(self.plan,[])
        self.assertEqual(r["native_verified"],0)
        self.assertEqual(r["missing"],7)
    def test_all_evidence_present_is_still_not_attested(self):
        r=matrix.review_index(self.plan,[self.record(x["id"]) for x in self.plan["lanes"]])
        self.assertEqual(r["indexed"],7)
        self.assertEqual(r["native_verified"],0)
        self.assertEqual(r["state"],"REVIEW_ONLY")
    def test_same_shared_pair_can_be_sequential_between_modes(self):
        r=matrix.review_index(self.plan,[self.record("h8-4k"),self.record("h9-4k")])
        self.assertEqual(r["indexed"],2)
    def test_wrong_page_or_guest_mixing_refused(self):
        for patch in ({"page":16384},{"guest":"HDT08Archive4K"},{"package":"org.healthdesk.preview"}):
            r=self.record("h8-4k");r.update(patch)
            with self.assertRaises(ValueError):matrix.review_index(self.plan,[r])
    def test_h9_may_not_use_t08_test_methods(self):
        r=self.record("h9-4k");r["methods"]=self.record("t08-4k")["methods"]
        with self.assertRaises(ValueError):matrix.review_index(self.plan,[r])
    def test_same_count_wrong_method_refused(self):
        r=self.record("h9-4k");r["methods"]=list(r["methods"]);r["methods"][0]="incorrectMethod"
        with self.assertRaises(ValueError):matrix.review_index(self.plan,[r])
    def test_same_suite_pages_must_share_authenticated_build_record(self):
        a,b=self.record("h8-4k"),self.record("h8-16k");b["test_sha256"]="9"*64
        with self.assertRaises(ValueError):matrix.review_index(self.plan,[a,b])
    def test_same_suite_pages_cannot_be_same_emulator_serial(self):
        a,b=self.record("h8-4k"),self.record("h8-16k");b["serial"]=a["serial"]
        with self.assertRaises(ValueError):matrix.review_index(self.plan,[a,b])
    def test_ordinary_mode_test_artifacts_must_remain_distinct(self):
        a,b=self.record("h9-4k"),self.record("t08-4k");b["test_sha256"]=a["test_sha256"]
        with self.assertRaises(ValueError):matrix.review_index(self.plan,[a,b])
    def test_unknown_duplicate_or_forged_status_refused(self):
        a=self.record("h9-4k")
        with self.assertRaises(ValueError):matrix.review_index(self.plan,[a,a])
        for patch in ({"lane":"unrecognized"},{"status":"NATIVE_PASSED"},{"source_blob":"z"*40}):
            r=dict(a,**patch)
            with self.assertRaises(ValueError):matrix.review_index(self.plan,[r])
    def test_t08_secure_guest_specific_review_required(self):
        r=self.record("t08-4k");r["synthetic_credential_reviewed"]=False
        with self.assertRaises(ValueError):matrix.review_index(self.plan,[r])
    def test_desktop_evidence_cannot_be_linux(self):
        r=self.record("desktop-single");r["platform"]="linux"
        with self.assertRaises(ValueError):matrix.review_index(self.plan,[r])
    def test_missing_artifact_or_role_review_refused(self):
        for patch in ({"app_sha256":""},{"record_sha256":""},{"external_profile_reviewed":False}):
            r=self.record("h9-4k");r.update(patch)
            with self.assertRaises(ValueError):matrix.review_index(self.plan,[r])
    def test_same_capture_digest_cannot_be_reused_across_lanes(self):
        a,b=self.record("h8-4k"),self.record("h9-4k");b["record_sha256"]=a["record_sha256"]
        with self.assertRaises(ValueError):matrix.review_index(self.plan,[a,b])
if __name__=="__main__":unittest.main(verbosity=2)
