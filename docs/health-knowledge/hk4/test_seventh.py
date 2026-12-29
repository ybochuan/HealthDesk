import unittest

import audit


class SeventhBatch(unittest.TestCase):
    def setUp(self):
        self.batch = audit.load(7)

    def test_three_domains(self):
        rows = audit.checked_articles(self.batch, 7)
        self.assertEqual(len(rows), 18)
        self.assertTrue(all(a["topic"] is None for a in rows))
        sheet = audit.sheet(self.batch, 7)
        self.assertEqual(sheet.count("医学复核问题"), 18)
        self.assertEqual(sheet.count("SHA-256"), 36)
        self.assertIn("Source: CDC", sheet)

    def test_revision_aware_domain_counts(self):
        batches = [audit.load(i) for i in range(1, 8)]
        before, after = audit.summary(*batches[:6]), audit.summary(*batches)
        for domain in ("training", "nutrition", "sleep"):
            self.assertEqual(before["byDomain"][domain], 2)
            self.assertEqual(after["byDomain"][domain], 8)
        self.assertEqual(sum(after["byDomain"].values()), 154)
        self.assertEqual((after["metrics"], after["prevention"], after["sections"]), (71, 38, 308))

    def test_scope_rejects_misclassification(self):
        for field, value in (("topic", "metrics-045"), ("domain", "metrics"),
                             ("member", "synthetic"), ("reviewQuestion", "")):
            batch = audit.load(7)
            batch["articles"][0][field] = value
            with self.assertRaises(ValueError):
                audit.validate(batch, 7)

    def test_source_and_review_gates(self):
        for field, value in (("url", "https://www.cdc.gov/"), ("publisher", "NHLBI"),
                             ("pageDate", "2028-01-01"), ("rightsLocator", "")):
            batch = audit.load(7)
            batch["sources"]["water"][field] = value
            with self.assertRaises(ValueError):
                audit.validate(batch, 7)
        self.batch["reviews"]["medical"] = "approved"
        with self.assertRaises(ValueError):
            audit.sheet(self.batch, 7)

    def test_citation_id_cannot_be_reassigned(self):
        batch = audit.load(7)
        batch["sources"]["water"]["url"] = batch["sources"]["salt7"]["url"]
        with self.assertRaisesRegex(ValueError, "source scope"):
            audit.validate(batch, 7)

    def test_latest_snapshot_stays_frozen(self):
        batch = audit.load(7)
        batch["articles"][0]["reviewQuestion"] += " changed"
        with self.assertRaisesRegex(ValueError, "draft snapshot changed"):
            audit.checked_articles(batch, 7)

    def test_summary_does_not_promote_any_draft(self):
        all_batches = [audit.load(i) for i in range(1, 8)]
        counts = audit.summary(*all_batches)
        self.assertEqual(counts["byDomain"], {
            "metrics": 71, "prevention": 38, "training": 8, "nutrition": 8,
            "sleep": 8, "men": 1, "women": 2, "sexual": 18,
        })
        self.assertEqual(counts["sources"], 105)
        self.assertEqual(counts["approved"], 0)
        self.assertEqual(counts["linkOnly"], 0)
