import unittest

import audit


class ThirdBatch(unittest.TestCase):
    def setUp(self):
        self.batch = audit.load(3)

    def test_scope(self):
        rows = audit.check_series(audit.load(), audit.load(2), self.batch)
        self.assertEqual(len(rows), 20)
        self.assertEqual({a["topic"] for a in rows if a["domain"] == "metrics"},
                         {f"metrics-{n:03}" for n in (27, 28, 29, 32, 33, 34, 39, 40, 41, 42, 43, 44)})
        sheet = audit.sheet(self.batch, 3)
        self.assertEqual(sheet.count("SHA-256"), 40)
        self.assertEqual(sheet.count("医学复核问题"), 20)
        self.assertNotIn("来源含美国 CDC", sheet)

    def test_pending_questions_only(self):
        for field, value in (("reviewQuestion", ""), ("medical", "approved")):
            batch = audit.load(3)
            batch["articles"][0][field] = value
            with self.assertRaises(ValueError):
                audit.validate(batch, 3)
        self.batch["articles"][0]["reviewQuestion"] += "变更"
        with self.assertRaises(ValueError):
            audit.sheet(self.batch, 3)

    def test_collision_with_either_previous_batch(self):
        first, second = audit.load(), audit.load(2)
        for earlier in (first, second):
            self.batch["articles"][0]["topic"] = earlier["articles"][0]["topic"]
            with self.assertRaisesRegex(ValueError, "duplicate"):
                audit.check_series(first, second, self.batch)

    def test_source_evidence(self):
        for patch in ({"pageDate": "2025-13"}, {"pageDate": "2030-02"},
                      {"pageDate": None}, {"rightsLocator": ""}, {"approved": True}):
            batch = audit.load(3)
            batch["sources"]["dm"].update(patch)
            with self.assertRaises(ValueError):
                audit.validate(batch, 3)
        self.batch["reviews"]["medical"] = "approved"
        with self.assertRaises(ValueError):
            audit.sheet(self.batch, 3)

    def test_review_month_precision(self):
        sheet = audit.sheet(self.batch, 3)
        self.assertIn("2016-10 ·", sheet)
        self.assertNotIn("2016-10-01", sheet)
        self.batch["sources"]["gfr"]["pageDate"] = "2026-09"
        with self.assertRaises(ValueError):
            audit.validate(self.batch, 3)

    def test_cannot_relabel_shared_policy(self):
        self.batch["publishers"]["NLM"]["rights"] = "approved"
        with self.assertRaisesRegex(ValueError, "conflicting publishers"):
            audit.sheet(self.batch, 3)
