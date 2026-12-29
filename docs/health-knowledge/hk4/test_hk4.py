import unittest

import audit


class DraftTest(unittest.TestCase):
    def setUp(self):
        self.batch = audit.load()

    def test_baseline(self):
        articles = audit.check(self.batch)
        self.assertEqual(len(articles), 36)
        self.assertEqual(sum(a["domain"] == "sexual" for a in articles), 18)
        self.assertEqual(sum(len(a["sections"]) for a in articles), 72)
        self.assertIn("https://medlineplus.gov/", audit.sheet(self.batch))

    def test_invalid_article(self):
        for patch in ({"reviews": "approved"}, {"domain": "private"},
                      {"topic": "metrics-145"}, {"title": ["中文", ""]},
                      {"member": "synthetic"}, {"sections": []}):
            with self.subTest(patch=patch), self.assertRaises(ValueError):
                batch = audit.load()
                batch["articles"][0].update(patch)
                audit.validate(batch)

    def test_invalid_section(self):
        for patch in ({"source": "unknown"}, {"locator": ""},
                      {"text": ["中文", "中文"]}, {"text": ["<img>", "English"]},
                      {"text": ["中文", "https://example.org"]}):
            with self.subTest(patch=patch), self.assertRaises(ValueError):
                batch = audit.load()
                batch["articles"][0]["sections"][0].update(patch)
                audit.validate(batch)

    def test_duplicate_and_missing(self):
        articles = self.batch["articles"]
        articles.append(articles[0])
        with self.assertRaises(ValueError):
            audit.validate(self.batch)
        articles.pop()
        articles.pop()
        with self.assertRaises(ValueError):
            audit.check(self.batch)

    def test_revision_requires_new_snapshot(self):
        for name in ("rights", "url", "locator", "text"):
            batch = audit.load()
            section = batch["articles"][0]["sections"][0]
            if name == "rights":
                batch["publishers"]["NLM"]["rights"] = "approved"
            elif name == "url":
                batch["sources"]["cbc"]["url"] += "changed"
            elif name == "locator":
                section[name] += " changed"
            else:
                section[name][1] += " changed"
            with self.subTest(name=name), self.assertRaises(ValueError):
                audit.check(batch)

    def test_review_copy(self):
        sheet = audit.sheet(self.batch)
        self.assertEqual(sheet.count("SHA-256"), 72)
        self.assertEqual(sheet.count("适用边界"), 36)
        self.assertIn("原页日期待核", sheet)
        self.assertNotIn("许可未知", sheet)
        self.assertIn("无背书声明", sheet)
        with self.assertRaises(ValueError):
            audit.unique([("medical", None), ("medical", "approved")])

    def test_cannot_claim_review_or_shift_topic(self):
        self.batch["reviews"]["medical"] = "approved"
        with self.assertRaises(ValueError):
            audit.sheet(self.batch)
        self.batch["reviews"]["medical"] = None
        self.batch["articles"][0]["topic"] = "sexual-001"
        with self.assertRaises(ValueError):
            audit.validate(self.batch)
