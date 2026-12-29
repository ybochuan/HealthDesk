import unittest

import audit


class SixthBatch(unittest.TestCase):
    def setUp(self):
        self.batch = audit.load(6)

    def test_scope(self):
        rows = audit.checked_articles(self.batch, 6)
        self.assertEqual(len(rows), 20)
        self.assertEqual({a["topic"] for a in rows if a["domain"] == "metrics"},
                         {f"metrics-{n:03}" for n in (*range(92, 104), *range(119, 123))})
        sheet = audit.sheet(self.batch, 6)
        self.assertEqual(sheet.count("医学复核问题"), 20)
        self.assertEqual(sheet.count("SHA-256"), 40)
        self.assertIn("Source: CDC", sheet)
        self.assertIn("endorsement", sheet)

    def test_policy_scope(self):
        for key, field, value in (("hbv", "url", self.batch["sources"]["hcv"]["url"]),
                                  ("crp", "url", "https://medlineplus.gov/ency/article/003586.htm"),
                                  ("fga", "publisher", "NLM"),
                                  ("fga", "rightsLocator", ""),
                                  ("hcv", "pageDate", "2030-01-01")):
            batch = audit.load(6)
            batch["sources"][key][field] = value
            with self.subTest(key=key), self.assertRaises(ValueError):
                audit.validate(batch, 6)

    def test_summary_replaces_revisions_and_checks_snapshots(self):
        batches = [audit.load(n) for n in range(1, 7)]
        counts = audit.summary(*batches)
        self.assertEqual((counts["articles"], counts["sections"], counts["metrics"],
                          counts["prevention"], counts["approved"]), (136, 272, 71, 38, 0))
        self.assertEqual(counts["sources"], 81 + len(self.batch["sources"]))
        self.assertEqual(counts["linkOnly"], 0)
        self.assertEqual(audit.summary(*batches[:4])["linkOnly"], 7)
        batches[4]["revisions"][0]["title"][0] += "改"
        with self.assertRaises(ValueError):
            audit.summary(*batches)

    def test_no_approval_or_private_fields(self):
        self.batch["reviews"]["medical"] = "approved"
        with self.assertRaises(ValueError):
            audit.sheet(self.batch, 6)
        batch = audit.load(6)
        batch["articles"][0]["member"] = "synthetic"
        with self.assertRaises(ValueError):
            audit.validate(batch, 6)
