import copy
import json
import unittest

import audit


class TenthBatch(unittest.TestCase):
    def setUp(self):
        self.batch = json.loads((audit.HERE / "tenth-editorial-candidate.json").read_text("utf-8"))

    def test_registered_frozen(self):
        self.assertIn(10, audit.SNAPSHOTS)
        self.assertEqual(audit.load(10), self.batch)
        self.assertEqual(len(audit.checked_articles(self.batch, 10)), 12)
        sheet = audit.sheet(self.batch, 10)
        self.assertEqual(sheet.count("SHA-256"), 24)
        self.assertIn("2026-12-16 (updated)", sheet)
        self.assertIn("禁止分发", sheet)

    def test_cumulative_summary(self):
        self.assertIn(10, audit.SNAPSHOTS)
        old = audit.summary(*(audit.load(n) for n in range(1, 10)))
        self.assertEqual((old["articles"], old["sections"], old["sources"], old["metrics"]),
                         (178, 356, 121, 91))
        new = audit.summary(*(audit.load(n) for n in range(1, 11)))
        self.assertEqual((new["articles"], new["sections"], new["sources"], new["metrics"]),
                         (190, 380, 126, 101))
        self.assertEqual(new["byDomain"], {"metrics": 101, "prevention": 38, "training": 8,
                         "nutrition": 8, "sleep": 8, "men": 4, "women": 5, "sexual": 18})
        self.assertEqual(new["approved"], 0)

    def test_exact_topic_scope(self):
        self.assertIn(10, audit.SNAPSHOTS)
        actual = {a["topic"] for a in self.batch["articles"] if a["domain"] == "metrics"}
        self.assertEqual(actual, {"metrics-003", "metrics-004", "metrics-005", "metrics-006",
                                 "metrics-007", "metrics-063", "metrics-080", "metrics-081",
                                 "metrics-089", "metrics-090"})
        self.assertTrue(all(len(a["sections"]) == 2 for a in self.batch["articles"]))

    def test_unsigned_and_distribution_blocked(self):
        for field, value in (("state", "approved"), ("distribution", "approved"),
                             ("registration", "reader package"), ("parent", "main")):
            item = copy.deepcopy(self.batch)
            item[field] = value
            with self.subTest(field=field), self.assertRaisesRegex(ValueError, "draft only"):
                audit.validate(item, 10)
        for role in self.batch["reviews"]:
            item = copy.deepcopy(self.batch)
            item["reviews"][role] = "approved"
            with self.subTest(role=role), self.assertRaisesRegex(ValueError, "draft only"):
                audit.validate(item, 10)

    def test_source_and_policy_scope(self):
        for field, value in (("url", "https://medlineplus.gov/ency/article/003657.htm"),
                             ("pageDate", "2024-10-08"), ("dateKind", "publication")):
            item = copy.deepcopy(self.batch)
            item["sources"]["diff-tenth"][field] = value
            with self.subTest(field=field), self.assertRaisesRegex(ValueError, "source scope"):
                audit.validate(item, 10)
        item = copy.deepcopy(self.batch)
        item["publishers"]["NLM"]["policy"] = "https://example.org/"
        with self.assertRaisesRegex(ValueError, "source policy"):
            audit.validate(item, 10)

    def test_snapshot_change_fails(self):
        self.assertIn(10, audit.SNAPSHOTS)
        self.batch["articles"][0]["sections"][0]["text"][1] += " changed"
        with self.assertRaisesRegex(ValueError, "draft snapshot changed"):
            audit.checked_articles(self.batch, 10)

    def test_topic_collision_fails(self):
        self.assertIn(10, audit.SNAPSHOTS)
        self.batch["articles"][0]["topic"] = "metrics-008"
        with self.assertRaisesRegex(ValueError, "duplicate topic"):
            audit.checked_articles(self.batch, 10)
