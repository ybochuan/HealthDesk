import copy
import json
import unittest

import audit


class FourteenthBatch(unittest.TestCase):
    def setUp(self):
        self.batch = json.loads((audit.HERE / "fourteenth-editorial-candidate.json").read_text("utf-8"))

    def test_registered_frozen(self):
        self.assertIn(14, audit.SNAPSHOTS)
        self.assertEqual(audit.load(14), self.batch)
        self.assertEqual(len(audit.checked_articles(self.batch, 14)), 11)
        sheet = audit.sheet(self.batch, 14)
        self.assertEqual(sheet.count("SHA-256"), 22)
        self.assertIn("2026-05-11 (FDA approval notice date)", sheet)
        self.assertIn("禁止分发", sheet)
        self.assertIn("Source: CDC", sheet)

    def test_cumulative_summary(self):
        self.assertIn(14, audit.SNAPSHOTS)
        old = audit.summary(*(audit.load(n) for n in range(1, 14)))
        self.assertEqual((old["articles"], old["sections"], old["sources"], old["metrics"]),
                         (226, 452, 147, 133))
        new = audit.summary(*(audit.load(n) for n in range(1, 15)))
        self.assertEqual((new["articles"], new["sections"], new["sources"], new["metrics"]),
                         (237, 474, 160, 144))
        self.assertEqual(new["byDomain"], {"metrics": 144, "prevention": 38, "training": 8,
                         "nutrition": 8, "sleep": 8, "men": 6, "women": 7, "sexual": 18})
        self.assertEqual(new["approved"], 0)

    def test_exact_topic_scope_and_final_backlog(self):
        self.assertIn(14, audit.SNAPSHOTS)
        expected = {f"metrics-{n:03d}" for n in range(123, 133)} | {"metrics-144"}
        self.assertEqual({a["topic"] for a in self.batch["articles"]}, expected)
        self.assertTrue(all(a["domain"] == "metrics" and len(a["sections"]) == 2
                            for a in self.batch["articles"]))
        previous = {a["topic"] for n in range(1, 14) for a in audit.load(n)["articles"]
                    if a["domain"] == "metrics"}
        frozen = {r["id"] for r in audit.knowledge.topics()["metrics"]}
        self.assertEqual(frozen - previous, expected)
        self.assertEqual(previous | expected, frozen)

    def test_unsigned_and_distribution_blocked(self):
        for field, value in (("state", "approved"), ("distribution", "approved"),
                             ("registration", "reader package"), ("parent", "main")):
            item = copy.deepcopy(self.batch)
            item[field] = value
            with self.subTest(field=field), self.assertRaisesRegex(ValueError, "draft only"):
                audit.validate(item, 14)
        for role in self.batch["reviews"]:
            item = copy.deepcopy(self.batch)
            item["reviews"][role] = "approved"
            with self.subTest(role=role), self.assertRaisesRegex(ValueError, "draft only"):
                audit.validate(item, 14)

    def test_source_date_precision_and_policy_scope(self):
        for source, field, value in (("hiv-combination-fourteenth", "url", "https://medlineplus.gov/ency/article/000594.htm"),
                                      ("free-psa-fourteenth", "pageDate", "2026-12-28"),
                                      ("free-psa-fourteenth", "dateKind", "publication"),
                                      ("energy-definition-fourteenth", "dateKind", "updated"),
                                      ("syphilis-cdc-fourteenth", "publisher", "NLM")):
            item = copy.deepcopy(self.batch)
            item["sources"][source][field] = value
            with self.subTest(source=source, field=field), self.assertRaisesRegex(ValueError, "source scope"):
                audit.validate(item, 14)
        for publisher in self.batch["publishers"]:
            item = copy.deepcopy(self.batch)
            item["publishers"][publisher]["policy"] = "https://example.org/"
            with self.subTest(publisher=publisher), self.assertRaisesRegex(ValueError, "source policy"):
                audit.validate(item, 14)

    def test_new_sources_and_reused_publisher_metadata(self):
        self.assertIn(14, audit.SNAPSHOTS)
        old = [audit.load(n) for n in range(1, 14)]
        previous_urls = {s["url"] for b in old for s in b["sources"].values()}
        fresh_urls = {s["url"] for s in self.batch["sources"].values()}
        self.assertEqual(len(fresh_urls), 13)
        self.assertTrue(fresh_urls.isdisjoint(previous_urls))
        for name in ("NLM", "CDC", "FDA"):
            for batch in old:
                if name in batch["publishers"]:
                    self.assertEqual(self.batch["publishers"][name], batch["publishers"][name])
        item = copy.deepcopy(self.batch)
        item["publishers"]["FDA"]["rights"] += " changed"
        with self.assertRaisesRegex(ValueError, "conflicting publishers"):
            audit.checked_articles(item, 14)

    def test_snapshot_change_fails(self):
        self.assertIn(14, audit.SNAPSHOTS)
        self.batch["articles"][0]["sections"][0]["text"][1] += " changed"
        with self.assertRaisesRegex(ValueError, "draft snapshot changed"):
            audit.checked_articles(self.batch, 14)

    def test_topic_collision_fails(self):
        self.assertIn(14, audit.SNAPSHOTS)
        self.batch["articles"][0]["topic"] = "metrics-008"
        with self.assertRaisesRegex(ValueError, "duplicate topic"):
            audit.checked_articles(self.batch, 14)
