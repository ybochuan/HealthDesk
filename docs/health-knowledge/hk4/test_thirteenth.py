import copy
import json
import unittest

import audit


class ThirteenthBatch(unittest.TestCase):
    def setUp(self):
        self.batch = json.loads((audit.HERE / "thirteenth-editorial-candidate.json").read_text("utf-8"))

    def test_registered_frozen(self):
        self.assertIn(13, audit.SNAPSHOTS)
        self.assertEqual(audit.load(13), self.batch)
        self.assertEqual(len(audit.checked_articles(self.batch, 13)), 12)
        sheet = audit.sheet(self.batch, 13)
        self.assertEqual(sheet.count("SHA-256"), 24)
        self.assertIn("2021-01-28 (online publication)", sheet)
        self.assertIn("2021-07-27 (publication listing date)", sheet)
        self.assertIn("禁止分发", sheet)

    def test_cumulative_summary(self):
        self.assertIn(13, audit.SNAPSHOTS)
        old = audit.summary(*(audit.load(n) for n in range(1, 13)))
        self.assertEqual((old["articles"], old["sections"], old["sources"], old["metrics"]),
                         (214, 428, 139, 121))
        new = audit.summary(*(audit.load(n) for n in range(1, 14)))
        self.assertEqual((new["articles"], new["sections"], new["sources"], new["metrics"]),
                         (226, 452, 147, 133))
        self.assertEqual(new["byDomain"], {"metrics": 133, "prevention": 38, "training": 8,
                         "nutrition": 8, "sleep": 8, "men": 6, "women": 7, "sexual": 18})
        self.assertEqual(new["approved"], 0)

    def test_exact_topic_scope(self):
        self.assertIn(13, audit.SNAPSHOTS)
        self.assertEqual({a["topic"] for a in self.batch["articles"]},
                         {"metrics-014", "metrics-023", "metrics-030", "metrics-050",
                          "metrics-057", "metrics-058", "metrics-062", "metrics-113",
                          "metrics-115", "metrics-116", "metrics-117", "metrics-118"})
        self.assertTrue(all(a["domain"] == "metrics" and len(a["sections"]) == 2
                            for a in self.batch["articles"]))

    def test_unsigned_and_distribution_blocked(self):
        for field, value in (("state", "approved"), ("distribution", "approved"),
                             ("registration", "reader package"), ("parent", "main")):
            item = copy.deepcopy(self.batch)
            item[field] = value
            with self.subTest(field=field), self.assertRaisesRegex(ValueError, "draft only"):
                audit.validate(item, 13)
        for role in self.batch["reviews"]:
            item = copy.deepcopy(self.batch)
            item["reviews"][role] = "approved"
            with self.subTest(role=role), self.assertRaisesRegex(ValueError, "draft only"):
                audit.validate(item, 13)

    def test_source_date_precision_and_policy_scope(self):
        for source, field, value in (("ckmb-thirteenth", "url", "https://medlineplus.gov/ency/article/003503.htm"),
                                      ("hcg-thirteenth", "dateKind", "publication"),
                                      ("semen-who-thirteenth", "pageDate", "2021-07-26"),
                                      ("water-thirteenth", "publisher", "NLM")):
            item = copy.deepcopy(self.batch)
            item["sources"][source][field] = value
            with self.subTest(source=source, field=field), self.assertRaisesRegex(ValueError, "source scope"):
                audit.validate(item, 13)
        for publisher in self.batch["publishers"]:
            item = copy.deepcopy(self.batch)
            item["publishers"][publisher]["policy"] = "https://example.org/"
            with self.subTest(publisher=publisher), self.assertRaisesRegex(ValueError, "source policy"):
                audit.validate(item, 13)

    def test_reused_source_exact_metadata(self):
        self.assertEqual(audit.load(12)["sources"]["semen-twelfth"], self.batch["sources"]["semen-twelfth"])
        item = copy.deepcopy(self.batch)
        item["sources"]["semen-twelfth"]["verification"] += " changed"
        with self.assertRaisesRegex(ValueError, "conflicting sources"):
            audit.checked_articles(item, 13)

    def test_snapshot_change_fails(self):
        self.assertIn(13, audit.SNAPSHOTS)
        self.batch["articles"][0]["sections"][0]["text"][1] += " changed"
        with self.assertRaisesRegex(ValueError, "draft snapshot changed"):
            audit.checked_articles(self.batch, 13)

    def test_topic_collision_fails(self):
        self.assertIn(13, audit.SNAPSHOTS)
        self.batch["articles"][0]["topic"] = "metrics-011"
        with self.assertRaisesRegex(ValueError, "duplicate topic"):
            audit.checked_articles(self.batch, 13)
