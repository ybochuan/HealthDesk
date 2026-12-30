import copy
import json
import unittest

import audit


class NinthBatch(unittest.TestCase):
    def setUp(self):
        self.batch = json.loads((audit.HERE / "ninth-editorial-candidate.json").read_text("utf-8"))

    def test_registered_frozen(self):
        self.assertIn(9, audit.SNAPSHOTS)
        self.assertEqual(audit.load(9), self.batch)
        self.assertEqual(len(audit.checked_articles(self.batch, 9)), 12)
        sheet = audit.sheet(self.batch, 9)
        self.assertEqual(sheet.count("SHA-256"), 24)
        self.assertIn("reviewed month", sheet)
        self.assertIn("issue collection date", sheet)
        self.assertIn("Source: CDC", sheet)
        self.assertIn("禁止分发", sheet)

    def test_cumulative_summary(self):
        self.assertIn(9, audit.SNAPSHOTS)
        old = audit.summary(*(audit.load(n) for n in range(1, 9)))
        self.assertEqual((old["articles"], old["sections"], old["sources"], old["metrics"]),
                         (166, 332, 115, 81))
        new = audit.summary(*(audit.load(n) for n in range(1, 10)))
        self.assertEqual((new["articles"], new["sections"], new["sources"], new["metrics"]),
                         (178, 356, 121, 91))
        self.assertEqual(new["byDomain"], {"metrics": 91, "prevention": 38, "training": 8,
                         "nutrition": 8, "sleep": 8, "men": 3, "women": 4, "sexual": 18})
        self.assertEqual(new["approved"], 0)

    def test_unsigned_and_distribution_blocked(self):
        for field, value in (("state", "approved"), ("distribution", "approved"),
                             ("registration", "reader package"), ("parent", "main")):
            item = copy.deepcopy(self.batch)
            item[field] = value
            with self.subTest(field=field), self.assertRaisesRegex(ValueError, "draft only"):
                audit.validate(item, 9)
        for role in self.batch["reviews"]:
            item = copy.deepcopy(self.batch)
            item["reviews"][role] = "approved"
            with self.subTest(role=role), self.assertRaisesRegex(ValueError, "draft only"):
                audit.validate(item, 9)

    def test_exact_source_date_scope(self):
        for field, value in (("url", "https://www.cdc.gov/"), ("publisher", "NHLBI"),
                             ("pageDate", "2025-09-29"), ("dateKind", "updated")):
            item = copy.deepcopy(self.batch)
            item["sources"]["tir-ninth"][field] = value
            with self.subTest(field=field), self.assertRaisesRegex(ValueError, "source scope"):
                audit.validate(item, 9)
        item = copy.deepcopy(self.batch)
        item["sources"]["bladder-ninth"]["pageDate"] += "-01"
        with self.assertRaisesRegex(ValueError, "source scope"):
            audit.validate(item, 9)

    def test_restricted_paper_policy_not_promoted(self):
        item = copy.deepcopy(self.batch)
        item["publishers"]["American Journal of Respiratory and Critical Care Medicine"]["policy"] = "https://creativecommons.org/licenses/by/4.0/"
        with self.assertRaisesRegex(ValueError, "paper licence"):
            audit.validate(item, 9)
        item = copy.deepcopy(self.batch)
        item["publishers"]["Journal of Clinical Sleep Medicine"]["policy"] = "https://creativecommons.org/licenses/by/4.0/"
        with self.assertRaisesRegex(ValueError, "paper licence"):
            audit.validate(item, 9)

    def test_snapshot_change_fails(self):
        self.assertIn(9, audit.SNAPSHOTS)
        self.batch["articles"][0]["sections"][0]["text"][1] += " changed"
        with self.assertRaisesRegex(ValueError, "draft snapshot changed"):
            audit.checked_articles(self.batch, 9)

    def test_topic_collision_fails(self):
        self.assertIn(9, audit.SNAPSHOTS)
        self.batch["articles"][0]["topic"] = "metrics-008"
        with self.assertRaisesRegex(ValueError, "duplicate topic"):
            audit.checked_articles(self.batch, 9)
