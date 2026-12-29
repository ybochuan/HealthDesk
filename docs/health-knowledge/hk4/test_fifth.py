import unittest

import audit


class FifthBatch(unittest.TestCase):
    def setUp(self):
        self.batch = audit.load(5)

    def test_revisions_are_not_new_topics(self):
        articles = audit.checked_articles(self.batch, 5)
        self.assertEqual(len(articles), 20)
        self.assertEqual(sum(a["domain"] == "metrics" for a in articles), 13)
        revisions = self.batch["revisions"]
        self.assertEqual(len(revisions), 7)
        self.assertTrue({a["id"] for a in articles}.isdisjoint(a["id"] for a in revisions))
        sheet = audit.sheet(self.batch, 5)
        self.assertEqual(sheet.count("SHA-256"), 54)
        self.assertEqual(sheet.count("第四批修订"), 7)
        self.assertIn("CC BY 4.0", sheet)
        self.assertNotIn("含受限来源", sheet)

    def test_revisions_must_cover_exact_predecessors(self):
        for field, value in (("id", "hk4-fake"), ("topic", "metrics-045")):
            batch = audit.load(5)
            batch["revisions"][0][field] = value
            with self.assertRaisesRegex(ValueError, "revision"):
                audit.checked_articles(batch, 5)
        self.batch["revisions"].pop()
        with self.assertRaisesRegex(ValueError, "revision"):
            audit.checked_articles(self.batch, 5)

    def test_citation_is_scoped_to_specific_paper(self):
        for key, value in (("url", "https://doi.org/10.1017/ash.2021.167"),
                           ("publisher", "NLM"), ("rightsLocator", "")):
            batch = audit.load(5)
            batch["sources"]["pigment"][key] = value
            with self.assertRaises(ValueError):
                audit.validate(batch, 5)
        self.batch["sources"]["iron"]["url"] = "https://medlineplus.gov/ency/article/003586.htm"
        with self.assertRaises(ValueError):
            audit.validate(self.batch, 5)

    def test_no_review_shortcut(self):
        self.batch["reviews"]["medical"] = "approved"
        with self.assertRaises(ValueError):
            audit.sheet(self.batch, 5)
        batch = audit.load(5)
        batch["revisions"][0]["sections"][0]["text"][1] += " changed"
        with self.assertRaises(ValueError):
            audit.sheet(batch, 5)

    def test_licence_and_totals(self):
        batches = [audit.load(n) for n in range(1, 6)]
        audit.check_series(*batches)
        active = {a["id"]: (a, b) for b in batches
                  for a in b["articles"] + b.get("revisions", [])}
        self.assertEqual(len(active), 116)
        self.assertEqual(sum(len(a["sections"]) for a, _ in active.values()), 232)
        sources = [b["sources"][s["source"]] for a, b in active.values() for s in a["sections"]]
        self.assertEqual(len({s["url"] for s in sources}), 81)
        self.assertFalse(any(s["publisher"] in audit.LINK_ONLY for s in sources))
        journal = self.batch["sources"]["sedprep"]["publisher"]
        self.batch["publishers"][journal]["policy"] = "https://example.org/"
        with self.assertRaises(ValueError):
            audit.validate(self.batch, 5)
