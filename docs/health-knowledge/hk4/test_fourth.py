import unittest

import audit


class FourthBatch(unittest.TestCase):
    def setUp(self):
        self.batch = audit.load(4)

    def test_scope(self):
        rows = audit.checked_articles(self.batch, 4)
        self.assertEqual(len(rows), 20)
        self.assertEqual({a["topic"] for a in rows if a["domain"] == "metrics"},
                         {f"metrics-{n:03}" for n in (20, 21, 22, 35, 36, 37, 38, 54, 56, 59, 60, 61)})
        sheet = audit.sheet(self.batch, 4)
        self.assertEqual(sheet.count("医学复核问题"), 20)
        self.assertEqual(sheet.count("SHA-256"), 40)
        self.assertEqual(sheet.count("含受限来源"), 7)

    def test_same_host_does_not_mean_same_rights(self):
        for url in ("https://medlineplus.gov/ency/article/003586.htm",
                    "https://medlineplus.gov/lab-tests/../ency/article/003586.htm",
                    "https://medlineplus.gov.example.org/lab-tests/foo/"):
            self.batch["sources"]["lp"]["url"] = url
            with self.assertRaises(ValueError):
                audit.validate(self.batch, 4)

    def test_restricted_source_cannot_inherit_nlm_rights(self):
        self.batch["sources"]["cast"]["publisher"] = "NLM"
        with self.assertRaises(ValueError):
            audit.validate(self.batch, 4)

    def test_question_and_permission_are_bound(self):
        for key in ("rightsLocator", "url"):
            batch = audit.load(4)
            batch["sources"]["lp"][key] += "changed"
            with self.assertRaises(ValueError):
                audit.sheet(batch, 4)
        self.batch["articles"][0]["reviewQuestion"] = ""
        with self.assertRaises(ValueError):
            audit.validate(self.batch, 4)

    def test_all_prior_batches_are_checked(self):
        for n in (1, 2, 3):
            self.batch["articles"][0]["topic"] = audit.load(n)["articles"][0]["topic"]
            with self.assertRaisesRegex(ValueError, "duplicate topic"):
                audit.sheet(self.batch, 4)

    def test_restricted_notice_is_required(self):
        self.batch["publishers"]["AAFP"]["rights"] = "approved"
        with self.assertRaises(ValueError):
            audit.validate(self.batch, 4)
