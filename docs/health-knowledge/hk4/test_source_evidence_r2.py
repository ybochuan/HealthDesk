import copy
import json
import unittest
import audit
import source_evidence
import source_evidence_r2 as r2


class SourceEvidenceR2Tests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.overlay=json.loads((audit.HERE/"review-ledger/source-evidence-r2.json").read_text("utf-8"))
        cls.r1=json.loads((audit.HERE/"review-ledger/source-evidence-r1.json").read_text("utf-8"))

    def test_statistics_and_approval_gate(self):
        result=r2.validate(self.overlay)
        self.assertEqual((result["records"],result["pagesObserved"],result["metadataRightsHold"],
                          result["conceptLocations"],result["dateKindSpecified"],result["dateKindUnspecified"],
                          result["dateMissing"],result["rightsLocatorAdded"],result["approved"]),
                         (20,20,2,18,12,6,2,20,0))

    def test_complete_initial_missing_rights_coverage_and_no_overlap(self):
        result=r2.validate(self.overlay)
        self.assertEqual(result["combinedRightsLocatorNotes"],39)
        self.assertEqual(result["combinedConceptLocations"],37)
        self.assertEqual(result["remainingDateKindNotConfirmed"],76)
        self.assertTrue({r["sourceId"] for r in self.overlay["records"]}.isdisjoint(
                        {r["sourceId"] for r in self.r1["records"]}))

    def test_exact_source_and_batch_binding(self):
        for k,v in (("originalUrl","https://example.org/"),("ledgerRowDigest","0"*64),
                    ("sourceDigest","1"*64),("batchBindings",[]),("sectionDigests",[])):
            changed=copy.deepcopy(self.overlay);changed["records"][0][k]=v
            with self.subTest(k=k),self.assertRaisesRegex(ValueError,"binding"):
                r2.validate(changed)

    def test_observed_redirect_and_missing_dates(self):
        rows={r["sourceId"]:r for r in self.overlay["records"]}
        self.assertEqual(rows["libido"]["originalUrl"],"https://www.nhs.uk/conditions/loss-of-libido/")
        self.assertEqual(rows["libido"]["observedUrl"],"https://www.nhs.uk/symptoms/loss-of-libido/")
        for ident in ("definition","food"):
            row=copy.deepcopy(rows[ident])
            self.assertIsNone(row["originalPageDate"])
            self.assertEqual(row["dateNote"],"原网页未标注日期")
            r2.validate_observation(row)
            row["dateNote"]="unknown"
            with self.assertRaisesRegex(ValueError,"date note"):
                r2.validate_observation(row)
        for ident in ("ed","function","mind"):
            row=copy.deepcopy(rows[ident])
            self.assertEqual(row["dateKind"],"reviewed month")
            row["observedPageDate"]+="-01"
            with self.assertRaisesRegex(ValueError,"date precision"):
                r2.validate_observation(row)

    def test_rights_hold_cannot_upgrade_or_add_body(self):
        rows={r["sourceId"]:r for r in self.overlay["records"]}
        for ident in ("masturbation","response"):
            row=copy.deepcopy(rows[ident])
            self.assertEqual(row["status"],"metadata-rights-hold")
            self.assertEqual(row["rightsDisposition"],"hold-replace-or-authorize")
            row["rightsStatus"]="approved"
            with self.assertRaisesRegex(ValueError,"draft only"):
                r2.validate_observation(row)
            row=copy.deepcopy(rows[ident]);row["status"]="page-observed"
            with self.assertRaisesRegex(ValueError,"rights hold"):
                r2.validate_observation(row)
            row=copy.deepcopy(rows[ident]);row["verification"]["body"]="unsupported"
            with self.assertRaisesRegex(ValueError,"verification evidence"):
                r2.validate_observation(row)

    def test_unverified_source_must_have_reason(self):
        row=copy.deepcopy(self.overlay["records"][0])
        row.update(status="source-unverified",failureReason="原页访问失败",observedUrl=None,
                   observedTitle=None,observedPageDate=None,dateKind=None,dateNote="来源待核实",
                   dateLocator=None,verification=None,rightsLocator=None)
        r2.validate_observation(row)
        row["failureReason"]=None
        with self.assertRaisesRegex(ValueError,"source unverified"):
            r2.validate_observation(row)

    def test_predecessor_and_distribution_gate(self):
        for key,value in (("published",True),("distribution","released"),("state","approved"),
                          ("reviews",{"editorial":"approved"})):
            changed=copy.deepcopy(self.overlay);changed[key]=value
            with self.subTest(key=key),self.assertRaisesRegex(ValueError,"draft only"):
                r2.validate(changed)
        changed=copy.deepcopy(self.overlay);changed["previousEvidenceSha256"]="0"*64
        with self.assertRaisesRegex(ValueError,"ledger identity"):
            r2.validate(changed)

    def test_snapshot_duplicate_and_prior_round_collision(self):
        changed=copy.deepcopy(self.overlay);changed["records"][0]["verification"]["scope"]+=" 改写"
        with self.assertRaisesRegex(ValueError,"evidence snapshot"):
            r2.validate(changed)
        changed=copy.deepcopy(self.overlay);changed["records"].append(changed["records"][0])
        with self.assertRaisesRegex(ValueError,"duplicate"):
            r2.validate(changed)
        changed=copy.deepcopy(self.overlay);changed["records"][0]["sourceId"]=self.r1["records"][0]["sourceId"]
        with self.assertRaisesRegex(ValueError,"prior round"):
            r2.validate(changed)
