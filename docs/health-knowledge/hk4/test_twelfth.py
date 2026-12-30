import copy
import json
import unittest

import audit


class TwelfthBatch(unittest.TestCase):
    def setUp(self):
        self.batch = json.loads((audit.HERE / "twelfth-editorial-candidate.json").read_text("utf-8"))

    def test_registered_frozen(self):
        self.assertIn(12, audit.SNAPSHOTS)
        self.assertEqual(audit.load(12), self.batch)
        self.assertEqual(len(audit.checked_articles(self.batch, 12)), 12)
        sheet = audit.sheet(self.batch, 12)
        self.assertEqual(sheet.count("SHA-256"), 24)
        self.assertIn("2020-11-09 (publication)", sheet)
        self.assertIn("禁止分发", sheet)

    def test_cumulative_summary(self):
        self.assertIn(12, audit.SNAPSHOTS)
        old = audit.summary(*(audit.load(n) for n in range(1, 12)))
        self.assertEqual((old["articles"], old["sections"], old["sources"], old["metrics"]),
                         (202, 404, 134, 111))
        new = audit.summary(*(audit.load(n) for n in range(1, 13)))
        self.assertEqual((new["articles"], new["sections"], new["sources"], new["metrics"]),
                         (214, 428, 139, 121))
        self.assertEqual(new["byDomain"], {"metrics": 121, "prevention": 38, "training": 8,
                         "nutrition": 8, "sleep": 8, "men": 6, "women": 7, "sexual": 18})
        self.assertEqual(new["approved"], 0)

    def test_exact_topic_scope(self):
        self.assertIn(12, audit.SNAPSHOTS)
        self.assertEqual({a["topic"] for a in self.batch["articles"] if a["domain"] == "metrics"},
                         {"metrics-104", "metrics-105", "metrics-107", "metrics-108", "metrics-109",
                          "metrics-110", "metrics-111", "metrics-112", "metrics-114", "metrics-134"})
        self.assertTrue(all(len(a["sections"]) == 2 for a in self.batch["articles"]))

    def test_unsigned_and_distribution_blocked(self):
        for field, value in (("state", "approved"), ("distribution", "approved"),
                             ("registration", "reader package"), ("parent", "main")):
            item = copy.deepcopy(self.batch)
            item[field] = value
            with self.subTest(field=field), self.assertRaisesRegex(ValueError, "draft only"):
                audit.validate(item, 12)
        for role in self.batch["reviews"]:
            item = copy.deepcopy(self.batch)
            item["reviews"][role] = "approved"
            with self.subTest(role=role), self.assertRaisesRegex(ValueError, "draft only"):
                audit.validate(item, 12)

    def test_source_date_precision_and_policy_scope(self):
        for source, field, value in (("estradiol-twelfth", "url", "https://medlineplus.gov/ency/article/003583.htm"),
                                      ("amh-twelfth", "pageDate", "2026-08-01"),
                                      ("respiration-twelfth", "dateKind", "updated"),
                                      ("respiration-twelfth", "publisher", "NLM")):
            item = copy.deepcopy(self.batch)
            item["sources"][source][field] = value
            with self.subTest(source=source, field=field), self.assertRaisesRegex(ValueError, "source scope"):
                audit.validate(item, 12)
        for publisher in self.batch["publishers"]:
            item = copy.deepcopy(self.batch)
            item["publishers"][publisher]["policy"] = "https://example.org/"
            with self.subTest(publisher=publisher), self.assertRaisesRegex(ValueError, "source policy"):
                audit.validate(item, 12)

    def test_reused_source_exact_metadata(self):
        for batch, sid in ((10, "testosterone-tenth"), (10, "fsh-tenth"),
                           (11, "lh-eleventh"), (11, "prl-eleventh")):
            self.assertEqual(audit.load(batch)["sources"][sid], self.batch["sources"][sid])
        item = copy.deepcopy(self.batch)
        item["sources"]["lh-eleventh"]["verification"] += " changed"
        with self.assertRaisesRegex(ValueError, "conflicting sources"):
            audit.checked_articles(item, 12)

    def test_snapshot_change_fails(self):
        self.assertIn(12, audit.SNAPSHOTS)
        self.batch["articles"][0]["sections"][0]["text"][1] += " changed"
        with self.assertRaisesRegex(ValueError, "draft snapshot changed"):
            audit.checked_articles(self.batch, 12)

    def test_topic_collision_fails(self):
        self.assertIn(12, audit.SNAPSHOTS)
        self.batch["articles"][0]["topic"] = "metrics-008"
        with self.assertRaisesRegex(ValueError, "duplicate topic"):
            audit.checked_articles(self.batch, 12)
