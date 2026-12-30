"""Tests of the question-only overlay, not clinical sign-off."""
import copy
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

import audit
import review_questions


class QuestionOverlayTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.path = audit.HERE / "review-questions" / "questions.json"
        cls.overlay = json.loads(cls.path.read_text("utf-8"))
        cls.ledger = audit.HERE / "review-ledger"

    def test_exact_questions_and_paragraph_scope(self):
        result = review_questions.validate(self.overlay, self.ledger)
        self.assertEqual(result["questionDrafts"], 56)
        self.assertEqual(result["boundSections"], 112)
        self.assertEqual(result["sourceIds"], 39)
        self.assertEqual(result["byDomain"], {"metrics":18, "prevention":11, "sexual":18,
                    "men":1, "women":2, "sleep":2, "training":2, "nutrition":2})
        self.assertEqual(result["oldQuestionsPreserved"], 181)
        self.assertEqual(result["approved"], 0)

    def test_exact_ids_and_no_extra_or_duplicate(self):
        a = copy.deepcopy(self.overlay)
        a["articles"].pop()
        with self.assertRaises(ValueError):
            review_questions.validate(a, self.ledger)
        a = copy.deepcopy(self.overlay)
        a["articles"][-1] = a["articles"][0]
        with self.assertRaises(ValueError):
            review_questions.validate(a, self.ledger)
        a = copy.deepcopy(self.overlay)
        ledger = json.loads((self.ledger / "articles.json").read_text("utf-8"))
        a["articles"][0]["articleId"] = next(x["articleId"] for x in ledger if x["reviewQuestion"] is not None)
        with self.assertRaises(ValueError):
            review_questions.validate(a, self.ledger)

    def test_question_nonempty_unique_untampered_frozen(self):
        for value in ("", "通用问题？", self.overlay["articles"][1]["reviewQuestion"],
                      "<script>test</script>"):
            a = copy.deepcopy(self.overlay)
            a["articles"][0]["reviewQuestion"] = value
            with self.subTest(value=value), self.assertRaises(ValueError):
                review_questions.validate(a, self.ledger)

    def test_exact_article_and_section_bindings(self):
        for key, value in (("activeBatch", 7), ("title", ["错题", "changed"]), ("domain", "sexual")):
            a = copy.deepcopy(self.overlay)
            a["articles"][0][key] = value
            with self.subTest(key=key), self.assertRaises(ValueError):
                review_questions.validate(a, self.ledger)
        for key, value in (("sectionDigest", "0"*64), ("position", 2), ("sourceId", "other"),
                           ("locator", "other"), ("sourceReviewStatus", "verified"),
                           ("originalPageDate", "2000-01-01"), ("dateNote", "confirmed")):
            a = copy.deepcopy(self.overlay)
            a["articles"][0]["sectionBindings"][0][key] = value
            with self.subTest(key=key), self.assertRaises(ValueError):
                review_questions.validate(a, self.ledger)

    def test_review_distribution_and_body_gate(self):
        for key, value in (("state", "approved"), ("distribution", "allowed"),
                           ("parent", "main"), ("purpose", "reader package")):
            a = copy.deepcopy(self.overlay)
            a[key] = value
            with self.subTest(key=key), self.assertRaises(ValueError):
                review_questions.validate(a, self.ledger)
        for role in self.overlay["reviews"]:
            for target in ("top", "article"):
                a = copy.deepcopy(self.overlay)
                (a if target == "top" else a["articles"][0])["reviews"][role] = "signed"
                with self.subTest(role=role, target=target), self.assertRaises(ValueError):
                    review_questions.validate(a, self.ledger)
        a = copy.deepcopy(self.overlay)
        a["articles"][0]["body"] = ["新正文", "new body"]
        with self.assertRaises(ValueError):
            review_questions.validate(a, self.ledger)

    def test_unknown_dates_preserved_without_fabrication(self):
        result = review_questions.validate(self.overlay, self.ledger)
        self.assertEqual(result["unknownDateSourceIds"], ["definition", "food"])
        a = copy.deepcopy(self.overlay)
        section = next(s for x in a["articles"] for s in x["sectionBindings"]
                       if s["originalPageDate"] is None)
        section["originalPageDate"] = "2026-12-30"
        with self.assertRaises(ValueError):
            review_questions.validate(a, self.ledger)

    def test_frozen_ledger_bytes_and_all_old_questions_unchanged(self):
        names = ("articles.json", "sections.json", "sources.json", "summary.json")
        before = {n: (self.ledger / n).read_bytes() for n in names}
        review_questions.validate(self.overlay, self.ledger)
        self.assertEqual(before, {n: (self.ledger / n).read_bytes() for n in names})
        with tempfile.TemporaryDirectory() as base:
            clone = Path(base) / "ledger"
            shutil.copytree(self.ledger, clone)
            with (clone / "articles.json").open("ab") as f:
                f.write(b" ")
            with self.assertRaisesRegex(ValueError, "ledger bytes"):
                review_questions.validate(self.overlay, clone)

    def test_actual_cli_and_duplicate_json_rejection(self):
        p = subprocess.run([sys.executable, "-B", str(audit.HERE / "review_questions.py")],
                           check=True, capture_output=True, text=True)
        self.assertEqual(json.loads(p.stdout)["questionDrafts"], 56)
        with self.assertRaises(ValueError):
            review_questions.parse('{"schema":1,"schema":1}')


if __name__ == "__main__":
    unittest.main()
