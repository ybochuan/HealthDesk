import copy
import json
import unittest
import audit
import source_evidence


class SourceEvidenceTests(unittest.TestCase):
    def setUp(self):
        self.overlay = json.loads((audit.HERE / "review-ledger/source-evidence-r1.json").read_text("utf-8"))

    def test_overlay_counts_and_no_approval(self):
        stats = source_evidence.validate(self.overlay)
        self.assertEqual(stats, {"records": 19, "pagesObserved": 19, "sourceUnverified": 0,
                                "dateKindSpecified": 15, "dateKindUnspecified": 4,
                                "dateMissing": 0, "rightsLocatorAdded": 19, "verificationAdded": 19,
                                "activeSections": 56, "approved": 0})

    def test_exact_source_binding(self):
        for key,value in (("originalUrl","https://example.org/"),("sourceDigest","0"*64),
                          ("ledgerRowDigest","1"*64),("originalPageDate",None)):
            changed=copy.deepcopy(self.overlay)
            changed["records"][0][key]=value
            with self.subTest(key=key), self.assertRaisesRegex(ValueError,"source binding"):
                source_evidence.validate(changed)

    def test_batch_and_paragraph_bindings(self):
        for key,value in (("batchBindings", []), ("sectionDigests", ["0"*64])):
            changed=copy.deepcopy(self.overlay)
            changed["records"][0][key]=value
            with self.subTest(key=key), self.assertRaisesRegex(ValueError,"batch or section binding"):
                source_evidence.validate(changed)

    def test_duplicate_and_unknown_source(self):
        changed=copy.deepcopy(self.overlay)
        changed["records"].append(changed["records"][0])
        with self.assertRaisesRegex(ValueError,"duplicate source"):
            source_evidence.validate(changed)
        changed=copy.deepcopy(self.overlay)
        changed["records"][0]["sourceId"]="nonexistent"
        with self.assertRaisesRegex(ValueError,"unknown source"):
            source_evidence.validate(changed)

    def test_approval_and_distribution_gate(self):
        for key,value in (("published",True),("distribution","released"),("state","approved"),
                          ("reviews",{"editorial":"approved"})):
            changed=copy.deepcopy(self.overlay)
            changed[key]=value
            with self.subTest(key=key),self.assertRaisesRegex(ValueError,"draft only"):
                source_evidence.validate(changed)
        changed=copy.deepcopy(self.overlay)
        changed["records"][0]["rightsStatus"]="approved"
        with self.assertRaisesRegex(ValueError,"draft only"):
            source_evidence.validate(changed)

    def test_undated_and_unverified_notes_required(self):
        row=copy.deepcopy(self.overlay["records"][0])
        row.update(observedPageDate=None, dateKind=None, dateNote="原网页未标注日期", dateLocator="原网页正文及页尾均未见日期")
        source_evidence.validate_observation(row)
        row["dateNote"]="unknown"
        with self.assertRaisesRegex(ValueError,"date note"):
            source_evidence.validate_observation(row)
        row.update(status="source-unverified",failureReason="官方原页访问失败",observedTitle=None,
                   observedPageDate=None,dateKind=None,dateNote="来源待核实",dateLocator=None,
                   verification=None,rightsLocator=None)
        source_evidence.validate_observation(row)
        row["failureReason"]=None
        with self.assertRaisesRegex(ValueError,"source unverified"):
            source_evidence.validate_observation(row)

    def test_no_invented_date_kind_and_no_future_observation(self):
        row=copy.deepcopy(next(x for x in self.overlay["records"] if x["sourceId"]=="air"))
        self.assertEqual(row["dateKind"],"displayed date, kind unspecified")
        self.assertIn("没有明确",row["dateNote"])
        row["observedPageDate"]="2027-01-01"
        with self.assertRaisesRegex(ValueError,"observed date"):
            source_evidence.validate_observation(row)

    def test_snapshot_and_policy_binding(self):
        changed=copy.deepcopy(self.overlay)
        changed["records"][0]["verification"]["scope"]+=" 编辑改动"
        with self.assertRaisesRegex(ValueError,"evidence snapshot"):
            source_evidence.validate(changed)
        changed=copy.deepcopy(self.overlay)
        changed["records"][0]["policyUrl"]="https://example.org/"
        with self.assertRaisesRegex(ValueError,"source binding"):
            source_evidence.validate(changed)
