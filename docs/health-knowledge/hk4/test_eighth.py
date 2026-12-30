import copy
import json
import unittest

import audit


class EighthBatch(unittest.TestCase):
    def setUp(self):
        self.batch = json.loads((audit.HERE / "eighth-editorial-candidate.json").read_text("utf-8"))

    def test_eighth_is_registered_and_frozen(self):
        self.assertIn(8, audit.SNAPSHOTS)
        self.assertEqual(audit.load(8), self.batch)
        self.assertEqual(len(audit.checked_articles(self.batch, 8)), 12)
        sheet = audit.sheet(self.batch, 8)
        self.assertEqual(sheet.count("SHA-256"), 24)
        self.assertIn("2016-03", sheet)
        self.assertIn("reviewed month", sheet)
        self.assertIn("Source: CDC", sheet)
        self.assertIn("禁止分发", sheet)

    def test_summary_preserves_seven_and_counts_only_new_drafts(self):
        self.assertIn(8, audit.SNAPSHOTS)
        batches = [audit.load(n) for n in range(1, 9)]
        old = audit.summary(*batches[:7])
        new = audit.summary(*batches)
        self.assertEqual((old["articles"], old["sections"], old["sources"], old["metrics"]),
                         (154, 308, 105, 71))
        self.assertEqual((new["articles"], new["sections"], new["sources"], new["metrics"]),
                         (166, 332, 115, 81))
        self.assertEqual(new["byDomain"], {
            "metrics": 81, "prevention": 38, "training": 8, "nutrition": 8,
            "sleep": 8, "men": 2, "women": 3, "sexual": 18,
        })
        self.assertEqual(new["approved"], 0)

    def test_draft_and_distribution_gate(self):
        for field, value in (("state", "approved"), ("distribution", "approved"),
                             ("registration", "reader package")):
            item = copy.deepcopy(self.batch)
            item[field] = value
            with self.subTest(field=field), self.assertRaisesRegex(ValueError, "draft only"):
                audit.validate(item, 8)
        item = copy.deepcopy(self.batch)
        item["reviews"]["rights"] = "approved"
        with self.assertRaisesRegex(ValueError, "draft only"):
            audit.validate(item, 8)

    def test_source_scope_and_date_kind(self):
        for field, value, error in (
            ("url", "https://www.cdc.gov/", "source scope"),
            ("publisher", "NLM", "source scope"),
            ("pageDate", "2028-01-01", "source scope"),
            ("dateKind", "reviewed month", "source scope"),
        ):
            item = copy.deepcopy(self.batch)
            item["sources"]["bmi-eighth"][field] = value
            with self.subTest(field=field), self.assertRaisesRegex(ValueError, error):
                audit.validate(item, 8)

    def test_review_month_not_fabricated(self):
        self.assertIn(8, audit.SNAPSHOTS)
        audit.validate(self.batch, 8)
        self.assertEqual(self.batch["sources"]["prostate-eighth"]["pageDate"], "2016-03")
        item = copy.deepcopy(self.batch)
        item["sources"]["prostate-eighth"]["pageDate"] = "2016-03-01"
        with self.assertRaisesRegex(ValueError, "source scope"):
            audit.validate(item, 8)

    def test_content_change_fails_snapshot(self):
        self.assertIn(8, audit.SNAPSHOTS)
        self.batch["articles"][0]["sections"][0]["text"][1] += " changed"
        with self.assertRaisesRegex(ValueError, "draft snapshot changed"):
            audit.checked_articles(self.batch, 8)

    def test_topic_collision_with_prior_batches_fails(self):
        self.assertIn(8, audit.SNAPSHOTS)
        self.batch["articles"][0]["topic"] = "metrics-008"
        with self.assertRaisesRegex(ValueError, "duplicate topic"):
            audit.checked_articles(self.batch, 8)
