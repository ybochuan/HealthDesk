import copy
import json
import unittest
import audit
import source_evidence_r3 as r3

class SourceEvidenceR3Tests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.groups=r3.load_groups() if hasattr(r3,'load_groups') else [
            json.loads((audit.HERE/'review-ledger'/f'source-evidence-{key}-preflight'/'observations.json').read_text('utf8')) for key in ('r3-a','r3-b','r3-c')]
        cls.ledger_path=audit.HERE/'review-ledger'/'source-evidence-r3.json'
    def test_disjoint_groups_and_exact_all_sources(self):
        d=r3.build_overlay(self.groups)
        self.assertEqual(len(d.get("records",[])),66)
        ids=[x["sourceId"] for x in d['records']]
        self.assertEqual(len(ids),len(set(ids)))
        self.assertEqual(d["previousRecords"],39)
        self.assertEqual(len(set(ids)|set(d["previousSourceIds"])),105)
        self.assertEqual(d["summary"]["observedDateChangedOrDifferentKind"],2)
        self.assertEqual(d["summary"]["observedDateKindUnspecified"],6)
        self.assertFalse(r3.is_explicit_kind("page date"))
        self.assertFalse(r3.is_explicit_kind("displayed-date"))
    def test_source_binding(self):
        for k,v in (("originalUrl","https://example.org/"),("originalPageDate","1900-01-01"),("policyUrl","https://example.org/policy")):
            bad=copy.deepcopy(self.groups)
            bad[0]['records'][0][k]=v
            with self.subTest(k=k),self.assertRaisesRegex(ValueError,"source binding"):
                r3.build_overlay(bad)
    def test_duplicate_and_mismatched_group_scope(self):
        bad=copy.deepcopy(self.groups)
        bad[0]['records'][1]=copy.deepcopy(bad[0]['records'][0])
        with self.assertRaisesRegex(ValueError,"group scope"):
            r3.build_overlay(bad)
        bad=copy.deepcopy(self.groups)
        bad[0]['records'][0],bad[1]['records'][0]=bad[1]['records'][0],bad[0]['records'][0]
        with self.assertRaisesRegex(ValueError,"group scope"):
            r3.build_overlay(bad)
    def test_unverified_and_undated_notes(self):
        row=copy.deepcopy(self.groups[0]['records'][0])
        row.update(status="source-unverified",failureReason="原页访问失败",observedUrl=None,observedTitle=None,
                   observedPageDate=None,dateKind=None,dateLocator=None,dateNote="来源待核实",verification=None,
                   rightsDisposition="pending",rightsNote="待核查")
        r3.validate_observation(row)
        row["failureReason"]=None
        with self.assertRaisesRegex(ValueError,"source unverified"):
            r3.validate_observation(row)
        good=copy.deepcopy(next(x for g in self.groups for x in g["records"] if x["status"]=="page-observed"))
        good.update(observedPageDate=None,dateKind=None,dateNote="原网页未标注日期")
        r3.validate_observation(good)
        good["dateNote"]=""
        with self.assertRaisesRegex(ValueError,"date note"):
            r3.validate_observation(good)
    def test_date_shape_and_future(self):
        good=copy.deepcopy(next(x for g in self.groups for x in g["records"] if x["status"]=="page-observed"))
        good.update(observedPageDate="2026-02-30",dateKind="updated",dateLocator="页尾",dateNote="页尾更新")
        with self.assertRaisesRegex(ValueError,"date value"):
            r3.validate_observation(good)
        good["observedPageDate"]="2027-01-01"
        with self.assertRaisesRegex(ValueError,"date value"):
            r3.validate_observation(good)
    def test_blocked_distribution_and_no_approval_fields(self):
        bad=copy.deepcopy(self.groups)
        bad[0]["distribution"]="released"
        with self.assertRaisesRegex(ValueError,"draft only"):
            r3.build_overlay(bad)
        row=copy.deepcopy(self.groups[0]["records"][0]);row["rightsDisposition"]="approved"
        with self.assertRaisesRegex(ValueError,"draft only"):
            r3.validate_observation(row)
        row=copy.deepcopy(self.groups[0]["records"][0]);row["body"]="not allowed"
        with self.assertRaisesRegex(ValueError,"record shape"):
            r3.validate_observation(row)
    def test_exact_generated_overlay_snapshot_and_reviewer_status(self):
        d=r3.build_overlay(self.groups)
        self.assertEqual(d["distribution"],"blocked")
        self.assertEqual(d["reviews"],dict.fromkeys(("editorial","medical","bilingual","rights")))
        self.assertEqual(d["approved"],0)
        self.assertTrue(all(s["sectionDigests"] and s["batchBindings"] for s in d["records"]))
        frozen=json.loads(self.ledger_path.read_text("utf8"),object_pairs_hook=audit.unique)
        self.assertEqual(d,frozen)
        r3.validate(frozen,self.groups)
        frozen["records"][0]["dateNote"]+=" altered"
        with self.assertRaisesRegex(ValueError,"snapshot"):
            r3.validate(frozen,self.groups)
if __name__=="__main__":
    unittest.main()
