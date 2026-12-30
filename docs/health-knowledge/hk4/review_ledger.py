"""Offline HK4 draft review index only. No approval, package or reader connection."""
import argparse
from collections import Counter, defaultdict
import json
from pathlib import Path
import re
import audit

FROZEN_INPUT = "f9467e6d835ed20f9853ac2420ddd3d6245a9512"
REVIEWS = ("editorial", "medical", "bilingual", "rights")
DIGEST_LINE = re.compile(r"^段落 (.+)#(\d+) · SHA-256 `([a-f0-9]{64})`$", re.M)

def build_ledger(batches):
    audit.require(len(batches) == 14, "frozen HK4 batch count")
    audit.check_series(*batches)
    active = {}
    first_batch = {}
    for number, batch in enumerate(batches, 1):
        hashes = {(key, int(pos)): digest for key, pos, digest in
                  DIGEST_LINE.findall(audit.sheet(batch, number))}
        rows = batch["articles"] + batch.get("revisions", [])
        audit.require(len(hashes) == sum(len(row["sections"]) for row in rows), "sheet digest count")
        for row in rows:
            key = row["id"]
            first_batch.setdefault(key, number)
            active[key] = (number, row, batch, hashes)
    topics = {t["id"]: t for group in audit.knowledge.topics().values() for t in group}
    articles = []
    sections = []
    sources = {}
    checked_dates = defaultdict(set)
    uses = Counter()
    for key, (number, row, batch, hashes) in active.items():
        topic = topics.get(row["topic"], {})
        articles.append({
            "articleId": key, "firstBatch": first_batch[key], "activeBatch": number,
            "domain": row["domain"], "title": row["title"], "topicId": row["topic"] or None,
            "topicLabel": topic.get("label"), "plannedPriority": topic.get("priority"),
            "audience": batch["audience"], "scopeAsRecorded": batch["limits"][row["domain"]],
            "reviewQuestion": row.get("reviewQuestion"), "checkedAtAsRecorded": batch["checkedAt"],
            "sectionCount": len(row["sections"]), "reviews": dict.fromkeys(REVIEWS),
            "distribution": "blocked",
        })
        for pos, section in enumerate(row["sections"], 1):
            source_id = section["source"]
            src = batch["sources"][source_id]
            pub = batch["publishers"][src["publisher"]]
            date = src["pageDate"]
            sources[source_id] = {
                "sourceId": source_id, "publisher": src["publisher"], "title": src["title"],
                "sourceType": src["type"], "url": src["url"],
                "originalPageDate": date, "dateKind": src.get("dateKind"),
                "dateNote": "原网页未标注日期" if date is None else None,
                "datePrecision": "unknown" if date is None else ("month" if len(date) == 7 else "day"),
                "verificationAsRecorded": src.get("verification"),
                "rightsLocator": src.get("rightsLocator"), "publisherPolicy": pub["policy"],
                "publisherRightsAsRecorded": pub["rights"], "publisherRegion": pub["region"],
                "rightsStatus": "pending", "sourceReviewStatus": "pending",
            }
            uses[source_id] += 1
            checked_dates[source_id].add(batch["checkedAt"])
            sections.append({"articleId": key, "position": pos, "sectionDigest": hashes[(key,pos)],
                             "sourceId": source_id, "locator": section["locator"], "activeBatch": number})
    for source_id, src in sources.items():
        src["activeSections"] = uses[source_id]
        src["checkedDatesAsRecorded"] = sorted(checked_dates[source_id])
    source_rows = sorted(sources.values(), key=lambda s: s["sourceId"])
    by_url = defaultdict(list)
    for src in source_rows:
        by_url[src["url"]].append(src["sourceId"])
    historical = audit.summary(*batches)
    audit.require((len(articles),len(sections),len(by_url)) ==
                  (historical["articles"], historical["sections"], historical["sources"]), "ledger totals")
    return {
        "schema": 1, "frozenInputCommit": FROZEN_INPUT, "state": "draft/unreviewed",
        "distribution": "blocked", "summary": {
            **historical, "sourceIds": len(source_rows),
            "revisedArticles": sum(a["firstBatch"] != a["activeBatch"] for a in articles),
            "reviewQuestionsMissing": sum(a["reviewQuestion"] is None for a in articles),
            "sourceDateMissing": sum(s["originalPageDate"] is None for s in source_rows),
            "sourceDateKindNotRecorded": sum(s["originalPageDate"] is not None and s["dateKind"] is None for s in source_rows),
            "sourceRightsLocatorNotRecorded": sum(s["rightsLocator"] is None for s in source_rows),
            "sourceVerificationFieldNotRecorded": sum(s["verificationAsRecorded"] is None for s in source_rows),
            "datePrecision": dict(Counter(s["datePrecision"] for s in source_rows)),
            "sharedUrlSourceIds": {url: ids for url,ids in by_url.items() if len(ids)>1},
            "reviewedByThisTool": 0, "liveSourceChecksByThisTool": 0,
        },
        "articles": articles, "sections": sections, "sources": source_rows,
    }

def write_ledger(ledger, location):
    """Write an explicitly selected isolated review directory; never a knowledge package."""
    location = Path(location)
    location.mkdir(parents=True, exist_ok=False)
    files = {
        "summary.json": {k:v for k,v in ledger.items() if k not in ("articles","sections","sources")},
        "articles.json": ledger["articles"],
        "sections.json": ledger["sections"],
        "sources.json": ledger["sources"],
    }
    for name,value in files.items():
        with (location/name).open("x",encoding="utf-8",newline="\n") as f:
            f.write(json.dumps(value,ensure_ascii=False,sort_keys=True,indent=2)+"\n")

if __name__ == "__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out-dir",type=Path,required=True)
    args=parser.parse_args()
    ledger=build_ledger([audit.load(n) for n in range(1,15)])
    write_ledger(ledger,args.out_dir)
    print(json.dumps(ledger["summary"],ensure_ascii=False,sort_keys=True))
