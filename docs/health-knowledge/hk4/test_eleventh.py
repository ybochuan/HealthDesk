import copy
import json
import unittest

import audit


class EleventhBatch(unittest.TestCase):
    def setUp(self):
        self.batch = json.loads((audit.HERE / "eleventh-editorial-candidate.json").read_text("utf-8"))

    def test_registered_frozen(self):
        self.assertIn(11, audit.SNAPSHOTS)
        self.assertEqual(audit.load(11), self.batch)
        self.assertEqual(len(audit.checked_articles(self.batch, 11)), 12)
        sheet = audit.sheet(self.batch, 11)
        self.assertEqual(sheet.count("SHA-256"), 24)
        self.assertIn("2020-02 (first published month)", sheet)
        self.assertIn("禁止分发", sheet)
        self.assertIn("Source: CDC", sheet)

    def test_cumulative_summary(self):
        self.assertIn(11, audit.SNAPSHOTS)
        old = audit.summary(*(audit.load(n) for n in range(1, 11)))
        self.assertEqual((old["articles"], old["sections"], old["sources"], old["metrics"]),
                         (190, 380, 126, 101))
        new = audit.summary(*(audit.load(n) for n in range(1, 12)))
        self.assertEqual((new["articles"], new["sections"], new["sources"], new["metrics"]),
                         (202, 404, 134, 111))
        self.assertEqual(new["byDomain"], {"metrics": 111, "prevention": 38, "training": 8,
                         "nutrition": 8, "sleep": 8, "men": 5, "women": 6, "sexual": 18})
        self.assertEqual(new["approved"], 0)

    def test_exact_topic_scope(self):
        self.assertIn(11, audit.SNAPSHOTS)
        self.assertEqual({a["topic"] for a in self.batch["articles"] if a["domain"] == "metrics"},
                         {"metrics-011", "metrics-012", "metrics-031", "metrics-052", "metrics-053",
                          "metrics-055", "metrics-079", "metrics-082", "metrics-087", "metrics-106"})
        self.assertTrue(all(len(a["sections"]) == 2 for a in self.batch["articles"]))

    def test_unsigned_and_distribution_blocked(self):
        for field, value in (("state", "approved"), ("distribution", "approved"),
                             ("registration", "reader package"), ("parent", "main")):
            item = copy.deepcopy(self.batch)
            item[field] = value
            with self.subTest(field=field), self.assertRaisesRegex(ValueError, "draft only"):
                audit.validate(item, 11)
        for role in self.batch["reviews"]:
            item = copy.deepcopy(self.batch)
            item["reviews"][role] = "approved"
            with self.subTest(role=role), self.assertRaisesRegex(ValueError, "draft only"):
                audit.validate(item, 11)

    def test_source_date_precision_and_policy_scope(self):
        for source, field, value in (("urineph-eleventh", "url", "https://medlineplus.gov/ency/article/003583.htm"),
                                      ("iron-eleventh", "pageDate", "2020-02-01"),
                                      ("rdw-eleventh", "dateKind", "updated"),
                                      ("apo-eleventh", "publisher", "NLM")):
            item = copy.deepcopy(self.batch)
            item["sources"][source][field] = value
            with self.subTest(source=source, field=field), self.assertRaisesRegex(ValueError, "source scope"):
                audit.validate(item, 11)
        for publisher in self.batch["publishers"]:
            item = copy.deepcopy(self.batch)
            item["publishers"][publisher]["policy"] = "https://example.org/"
            with self.subTest(publisher=publisher), self.assertRaisesRegex(ValueError, "source policy"):
                audit.validate(item, 11)

    def test_reused_source_exact_metadata(self):
        old = audit.load(10)
        self.assertEqual(old["sources"]["thyroid-tenth"], self.batch["sources"]["thyroid-tenth"])
        item = copy.deepcopy(self.batch)
        item["sources"]["thyroid-tenth"]["verification"] += " changed"
        with self.assertRaisesRegex(ValueError, "conflicting sources"):
            audit.checked_articles(item, 11)

    def test_snapshot_change_fails(self):
        self.assertIn(11, audit.SNAPSHOTS)
        self.batch["articles"][0]["sections"][0]["text"][1] += " changed"
        with self.assertRaisesRegex(ValueError, "draft snapshot changed"):
            audit.checked_articles(self.batch, 11)

    def test_topic_collision_fails(self):
        self.assertIn(11, audit.SNAPSHOTS)
        self.batch["articles"][0]["topic"] = "metrics-008"
        with self.assertRaisesRegex(ValueError, "duplicate topic"):
            audit.checked_articles(self.batch, 11)
