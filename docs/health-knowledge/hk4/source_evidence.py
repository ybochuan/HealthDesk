"""Read-only, append-only HK4 source evidence verification; never a signing or reader surface."""
from datetime import date
import hashlib
import json
import re

import audit
import review_ledger

BASE_LEDGER_COMMIT = "59a8b3d90fa633739f044d40f66a495879d1eb1c"
SOURCE_LEDGER_SHA256 = "acae20c4b2fdc0b54af6a5a880d8706b1cb80204f8a14ecc7585d5ddb561d037"
EVIDENCE_SNAPSHOT = "0eefaeade9da8cd6dfe43f8ea19721f0b4d2d5b3888ce2a3a21b91e7b2e77dc2"
PATH = audit.HERE / "review-ledger"
IDS = {"ab", "air", "alk", "bun", "ca", "cbc", "chloride", "cough", "exercise", "hiv",
       "indices", "labs", "mg", "mpv", "potassium", "protein", "retic", "sodium", "wash"}
DATE_KINDS = {"updated", "reviewed", "updated and reviewed", "publication",
              "displayed date, kind unspecified"}
FIELDS = {"sourceId", "originalUrl", "observedTitle", "observedPageDate", "dateKind",
          "dateNote", "dateLocator", "verification", "rightsLocator", "policyUrl",
          "checkDate", "status", "rightsStatus", "sourceReviewStatus", "failureReason",
          "originalPageDate", "sourceDigest", "ledgerRowDigest", "batchBindings", "sectionDigests"}


def nonempty(value):
    return isinstance(value,str) and bool(value.strip()) and value.isprintable()


def day(value):
    try:
        return isinstance(value,str) and re.fullmatch(r"\d{4}-\d{2}-\d{2}",value) and date.fromisoformat(value)
    except ValueError:
        return False


def validate_observation(row):
    audit.require(set(row)==FIELDS,"record fields")
    audit.require(row["rightsStatus"]==row["sourceReviewStatus"]=="pending","draft only")
    checked=day(row["checkDate"])
    audit.require(checked and row["checkDate"]=="2026-12-30","check date")
    if row["status"]=="source-unverified":
        audit.require(nonempty(row["failureReason"]) and row["dateNote"]=="来源待核实"
                      and all(row[k] is None for k in ("observedTitle","observedPageDate","dateKind",
                                                       "dateLocator","verification","rightsLocator")),
                      "source unverified")
        return
    audit.require(row["status"]=="page-observed" and row["failureReason"] is None
                  and nonempty(row["observedTitle"]),"source status")
    audit.require(nonempty(row["rightsLocator"]),"rights locator")
    verify=row["verification"]
    audit.require(isinstance(verify,dict) and set(verify)=={"locator","scope"}
                  and all(map(nonempty,verify.values())),"verification evidence")
    audit.require(nonempty(row["dateLocator"]) and nonempty(row["dateNote"]),"date note")
    if row["observedPageDate"] is None:
        audit.require(row["dateKind"] is None and row["dateNote"]=="原网页未标注日期","date note")
    else:
        stamp=day(row["observedPageDate"])
        audit.require(stamp and stamp<=checked and row["dateKind"] in DATE_KINDS,"observed date")
        if row["dateKind"]=="displayed date, kind unspecified":
            audit.require("没有明确" in row["dateNote"],"date note")


def validate(overlay):
    top={"schema","round","baseLedgerCommit","frozenInputCommit","ledgerSourcesSha256",
         "state","distribution","reviews","published","records"}
    audit.require(set(overlay)==top and overlay["schema"]==1 and overlay["round"]=="r1",
                  "overlay schema")
    audit.require(overlay["state"]=="draft/unreviewed" and overlay["distribution"]=="blocked"
                  and overlay["reviews"]==dict.fromkeys(review_ledger.REVIEWS)
                  and overlay["published"] is False,"draft only")
    audit.require(overlay["baseLedgerCommit"]==BASE_LEDGER_COMMIT and
                  overlay["frozenInputCommit"]==review_ledger.FROZEN_INPUT and
                  overlay["ledgerSourcesSha256"]==SOURCE_LEDGER_SHA256,"ledger identity")
    raw=(PATH/"sources.json").read_bytes()
    audit.require(hashlib.sha256(raw).hexdigest()==SOURCE_LEDGER_SHA256,"ledger source SHA")
    batches=[audit.load(n) for n in range(1,15)]
    ledger=review_ledger.build_ledger(batches)
    audit.require(json.loads(raw,object_pairs_hook=audit.unique)==ledger["sources"],"ledger source binding")
    sources={x["sourceId"]:x for x in ledger["sources"]}
    seen=set()
    records=overlay["records"]
    audit.require(isinstance(records,list),"records")
    stats={"records":0,"pagesObserved":0,"sourceUnverified":0,"dateKindSpecified":0,
           "dateKindUnspecified":0,"dateMissing":0,"rightsLocatorAdded":0,"verificationAdded":0,
           "activeSections":0,"approved":0}
    for row in records:
        validate_observation(row)
        ident=row["sourceId"]
        audit.require(ident in sources,"unknown source")
        audit.require(ident not in seen,"duplicate source")
        seen.add(ident)
        s=sources[ident]
        uses=[x for x in ledger["sections"] if x["sourceId"]==ident]
        ns=sorted({x["activeBatch"] for x in uses})
        expected=[{"batch":n,"snapshotSha256":audit.SNAPSHOTS[n]} for n in ns]
        actual=[batches[n-1]["sources"][ident] for n in ns]
        audit.require(all(x==actual[0] for x in actual),"source binding")
        audit.require((row["originalUrl"],row["originalPageDate"],row["policyUrl"],
                       row["ledgerRowDigest"],row["sourceDigest"])==
                      (s["url"],s["originalPageDate"],s["publisherPolicy"],
                       audit.knowledge.canonical_hash(s),audit.knowledge.canonical_hash(actual[0])),
                      "source binding")
        audit.require(row["batchBindings"]==expected
                      and row["sectionDigests"]==sorted(x["sectionDigest"] for x in uses),
                      "batch or section binding")
        stats["records"]+=1
        stats["activeSections"]+=len(uses)
        if row["status"]=="source-unverified":
            stats["sourceUnverified"]+=1
            continue
        stats["pagesObserved"]+=1
        if row["observedPageDate"] is None:
            stats["dateMissing"]+=1
        elif row["dateKind"]=="displayed date, kind unspecified":
            stats["dateKindUnspecified"]+=1
        else:
            stats["dateKindSpecified"]+=1
        stats["rightsLocatorAdded"]+=s["rightsLocator"] is None and bool(row["rightsLocator"])
        stats["verificationAdded"]+=s["verificationAsRecorded"] is None and bool(row["verification"])
    audit.require(seen==IDS,"round scope")
    audit.require(audit.knowledge.canonical_hash(overlay)==EVIDENCE_SNAPSHOT,"evidence snapshot")
    return stats


if __name__=="__main__":
    print(json.dumps(validate(json.loads((PATH/"source-evidence-r1.json").read_text("utf-8"),
                                         object_pairs_hook=audit.unique)),sort_keys=True))
