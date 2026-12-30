"""Validate the frozen question-only HK4 overlay. No writes, approval or packaging."""
from collections import Counter, defaultdict
from hashlib import sha256
import json
from pathlib import Path
import re

import audit
import review_ledger


HERE = Path(__file__).resolve().parent
PARENT = "59a8b3d90fa633739f044d40f66a495879d1eb1c"
FROZEN_INPUT = "f9467e6d835ed20f9853ac2420ddd3d6245a9512"
PURPOSE = "editorial review questions only; no package or reader connection"
REVIEWS = dict.fromkeys(("editorial", "medical", "bilingual", "rights"))
LEDGER_SHA256 = {
    "articles.json": "7c21f1e571b9c754c0ea8350c61e27f69d81b0a498cf0378b1c43c0dcf2c25a6",
    "sections.json": "2fd368e99bd847b97a500f6e0d407cabaeed748f457ea7ffe72758a0bea00960",
    "sources.json": "acae20c4b2fdc0b54af6a5a880d8706b1cb80204f8a14ecc7585d5ddb561d037",
    "summary.json": "a371ab5a4361f634f1b2253fc141477f5a05ec0d35e6d5b344c9c91de1450e8b",
}
OVERLAY_SNAPSHOT = "8bef685e4077a31d58e22f8f684ecf9f8ab7e3ec04e5b29ae6420367b5fe20ef"
DOMAIN_COUNTS = {
    "metrics": 18, "prevention": 11, "sexual": 18, "men": 1,
    "women": 2, "sleep": 2, "training": 2, "nutrition": 2,
}


def parse(text):
    return json.loads(text, object_pairs_hook=audit.unique)


def read_ledger(location):
    files = {}
    for name, expected in LEDGER_SHA256.items():
        raw = (Path(location) / name).read_bytes()
        audit.require(sha256(raw).hexdigest() == expected, "ledger bytes")
        files[name] = parse(raw.decode("utf-8"))
    return files


def validate(overlay, location=HERE / "review-ledger"):
    """Return counts only after all frozen input and scope checks pass."""
    audit.require(type(overlay) is dict and set(overlay) == {
        "schema", "purpose", "parent", "frozenInputCommit", "state",
        "distribution", "reviews", "ledgerSha256", "articles",
    } and overlay["schema"] == 1 and overlay["purpose"] == PURPOSE
        and overlay["parent"] == PARENT and overlay["frozenInputCommit"] == FROZEN_INPUT
        and overlay["state"] == "draft/unreviewed" and overlay["distribution"] == "blocked"
        and overlay["reviews"] == REVIEWS and overlay["ledgerSha256"] == LEDGER_SHA256,
        "question overlay only")
    files = read_ledger(location)
    existing = files["articles.json"]
    sources = {row["sourceId"]: row for row in files["sources.json"]}
    active = {row["articleId"]: row for row in existing if row["reviewQuestion"] is None}
    audit.require(len(existing) == 237 and len(active) == 56, "historical scope")
    section_index = defaultdict(list)
    for row in files["sections.json"]:
        section_index[row["articleId"]].append(row)
    rows = overlay["articles"]
    audit.require(type(rows) is list and len(rows) == len(active), "question exact scope")
    ids, questions, used = set(), set(), set()
    domain_counts = Counter()
    bound_count = 0
    for row in rows:
        audit.require(type(row) is dict and set(row) == {
            "articleId", "activeBatch", "title", "domain", "reviewQuestion", "reviews",
            "sectionBindings",
        } and row["reviews"] == REVIEWS, "question fields")
        key = row["articleId"]
        audit.require(type(key) is str and key in active and key not in ids, "article scope")
        ids.add(key)
        article = active[key]
        for field in ("activeBatch", "title", "domain"):
            audit.require(row[field] == article[field], "article binding")
        q = row["reviewQuestion"]
        audit.require(audit.plain(q) and len(q) <= 240 and q.endswith("？")
                      and re.search(r"[\u4e00-\u9fff]", q) and q not in questions, "question text")
        questions.add(q)
        domain_counts[row["domain"]] += 1
        expected = []
        for sec in sorted(section_index[key], key=lambda x: x["position"]):
            src = sources[sec["sourceId"]]
            expected.append({
                "position": sec["position"], "sectionDigest": sec["sectionDigest"],
                "sourceId": sec["sourceId"], "locator": sec["locator"],
                "originalPageDate": src["originalPageDate"], "dateKind": src["dateKind"],
                "dateNote": src["dateNote"], "sourceReviewStatus": "pending",
            })
            audit.require(sec["activeBatch"] == article["activeBatch"], "section batch")
            used.add(sec["sourceId"])
        audit.require(len(expected) == 2 and row["sectionBindings"] == expected, "section binding")
        bound_count += len(expected)
    audit.require(ids == set(active) and dict(domain_counts) == DOMAIN_COUNTS
                  and bound_count == 112 and len(used) == 39, "overlay totals")
    audit.require(audit.knowledge.canonical_hash(overlay) == OVERLAY_SNAPSHOT, "question snapshot")

    # The ledger is also reconstructed from 14 audited drafts: byte hashes alone
    # are not an assertion that the index describes the current source material.
    generated = review_ledger.build_ledger([audit.load(n) for n in range(1, 15)])
    expected_files = {
        "articles.json": generated["articles"], "sections.json": generated["sections"],
        "sources.json": generated["sources"],
        "summary.json": {k: v for k, v in generated.items() if k not in ("articles", "sections", "sources")},
    }
    audit.require(files == expected_files, "ledger does not match frozen source drafts")
    audit.require(generated["summary"]["approved"] == 0
                  and all(a["reviews"] == REVIEWS and a["distribution"] == "blocked"
                          for a in existing), "historical approval gate")
    unknown = sorted(s for s in used if sources[s]["originalPageDate"] is None)
    audit.require(unknown == ["definition", "food"], "unknown date source scope")
    return {
        "questionDrafts": len(rows), "boundSections": bound_count, "sourceIds": len(used),
        "byDomain": dict(domain_counts), "oldQuestionsPreserved": len(existing) - len(rows),
        "remainingQuestionDrafts": len(active) - len(rows),
        "unknownDateSourceIds": unknown, "sourceReviewsApproved": 0,
        "approved": 0, "distribution": "blocked",
    }


if __name__ == "__main__":
    overlay = parse((HERE / "review-questions" / "questions.json").read_text("utf-8"))
    print(json.dumps(validate(overlay), ensure_ascii=False, sort_keys=True))
