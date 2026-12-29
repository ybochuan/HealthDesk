import unittest

import audit


class SecondBatch(unittest.TestCase):
    def setUp(self):
        self.first = audit.load()
        self.second = audit.load(2)

    def test_coverage_and_review(self):
        rows = audit.check_second(self.first, self.second)
        self.assertEqual(len(rows), 20)
        self.assertEqual(sum(a["domain"] == "metrics" for a in rows), 12)
        self.assertEqual(len(self.second["sources"]), 14)
        self.assertEqual(audit.sheet(self.second, 2).count("SHA-256"), 40)
        for batch in (self.first, self.second):
            for pub in batch["publishers"].values():
                self.assertTrue(pub["policy"].startswith("https://"))

    def test_collision_across_batches(self):
        for field in ("id", "topic"):
            self.second["articles"][0][field] = self.first["articles"][0][field]
            with self.assertRaisesRegex(ValueError, "duplicate"):
                audit.check_second(self.first, self.second)
            self.second = audit.load(2)

    def test_required_evidence(self):
        for field, invalid in (("pageDate", None), ("pageDate", "2026-02-30"),
                               ("pageDate", "2099-01-01"), ("url", "http://example.org")):
            self.second["sources"]["diff"][field] = invalid
            with self.assertRaises(ValueError):
                audit.validate(self.second, 2)
            self.second = audit.load(2)
        self.second["publishers"]["CDC"]["policy"] = None
        with self.assertRaises(ValueError):
            audit.validate(self.second, 2)

    def test_no_promotion_or_untracked_edit(self):
        self.second["reviews"]["rights"] = "approved"
        with self.assertRaises(ValueError):
            audit.sheet(self.second, 2)
        self.second = audit.load(2)
        self.second["articles"][0]["sections"][0]["text"][0] += "改"
        with self.assertRaises(ValueError):
            audit.sheet(self.second, 2)

    def test_shared_evidence_must_match(self):
        for group, key, field in (("sources", "protein", "pageDate"),
                                  ("publishers", "NLM", "rights")):
            self.second[group][key][field] = "2024-01-01"
            with self.assertRaisesRegex(ValueError, "conflicting"):
                audit.check_second(self.first, self.second)
            self.second = audit.load(2)

    def test_remaining_date_gaps_and_credit(self):
        missing = {key for key, source in self.first["sources"].items() if not source["pageDate"]}
        self.assertEqual(missing, {"definition", "food"})
        sheet = audit.sheet(self.second, 2)
        self.assertIn("Source: CDC", sheet)
        self.assertIn("免费获取", sheet)
        self.assertIn("endorsement", sheet)
