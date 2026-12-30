"""Read-only HK4 source evidence R2; leaves R1 and frozen source ledger untouched."""
from datetime import date
import hashlib
import json
import re

import audit
import review_ledger
import source_evidence as r1

PARENT_EVIDENCE_COMMIT = "56c024f0d927fc8649c25579d2d7263fa669cd72"
EVIDENCE_SNAPSHOT = "f4d425c42afc2141f4f9784bd8162400a0b6f10f7d5b307363a99415b56302c3"
IDS = {"barrier","consent","cycle","definition","diff","ed","family","fertility","food",
       "function","libido","masturbation","menopause","mind","response","safe","sleep","sti","testing","yes"}
HOLDS = {"masturbation","response"}
REDIRECTS = {"libido":"https://www.nhs.uk/symptoms/loss-of-libido/"}
FIELDS = r1.FIELDS | {"observedUrl","rightsDisposition"}
PATH = r1.PATH


def validate_observation(row):
    audit.require(set(row)==FIELDS,"record fields")
    audit.require(row["rightsStatus"]==row["sourceReviewStatus"]=="pending","draft only")
    checked=r1.day(row["checkDate"])
    audit.require(checked and row["checkDate"]=="2026-12-30","check date")
    if row["sourceId"] in HOLDS:
        audit.require(row["status"]=="metadata-rights-hold"
                      and row["rightsDisposition"]=="hold-replace-or-authorize","rights hold")
    else:
        audit.require(row["rightsDisposition"]=="pending","draft only")
    if row["status"]=="source-unverified":
        audit.require(r1.nonempty(row["failureReason"]) and row["dateNote"]=="来源待核实"
                      and all(row[k] is None for k in ("observedUrl","observedTitle","observedPageDate",
                         "dateKind","dateLocator","verification","rightsLocator")),"source unverified")
        return
    audit.require(row["status"] in {"page-observed","metadata-rights-hold"}
                  and row["failureReason"] is None and r1.nonempty(row["observedTitle"]),"source status")
    audit.require(row["observedUrl"]==REDIRECTS.get(row["sourceId"],row["originalUrl"]),
                  "observed URL binding")
    audit.require(r1.nonempty(row["rightsLocator"]),"rights locator")
    verify=row["verification"]
    audit.require(isinstance(verify,dict) and set(verify)=={"locator","scope"}
                  and all(map(r1.nonempty,verify.values())),"verification evidence")
    if row["sourceId"] in HOLDS:
        audit.require("仅页面题名/日期" in verify["locator"] and "停止源正文核查" in verify["scope"],
                      "rights hold")
    audit.require(r1.nonempty(row["dateLocator"]) and r1.nonempty(row["dateNote"]),"date note")
    if row["observedPageDate"] is None:
        audit.require(row["dateKind"] is None and row["dateNote"]=="原网页未标注日期","date note")
    elif row["dateKind"]=="reviewed month":
        stamp=row["observedPageDate"]
        audit.require(isinstance(stamp,str) and re.fullmatch(r"\d{4}-\d{2}",stamp)
                      and r1.day(stamp+"-01") and date.fromisoformat(stamp+"-01")<=checked,
                      "date precision")
        audit.require("不得补造" in row["dateNote"],"date note")
    else:
        stamp=r1.day(row["observedPageDate"])
        audit.require(stamp and stamp<=checked and row["dateKind"] in r1.DATE_KINDS,"observed date")
        if row["dateKind"]=="displayed date, kind unspecified":
            audit.require("没有明确" in row["dateNote"],"date note")


def validate(overlay):
    top={"schema","round","baseLedgerCommit","parentEvidenceCommit","previousEvidenceSha256",
         "frozenInputCommit","ledgerSourcesSha256","state","distribution","reviews","published","records"}
    audit.require(set(overlay)==top and overlay["schema"]==2 and overlay["round"]=="r2","overlay schema")
    audit.require(overlay["state"]=="draft/unreviewed" and overlay["distribution"]=="blocked"
                  and overlay["reviews"]==dict.fromkeys(review_ledger.REVIEWS)
                  and overlay["published"] is False,"draft only")
    audit.require(overlay["baseLedgerCommit"]==r1.BASE_LEDGER_COMMIT
                  and overlay["parentEvidenceCommit"]==PARENT_EVIDENCE_COMMIT
                  and overlay["previousEvidenceSha256"]==r1.EVIDENCE_SNAPSHOT
                  and overlay["frozenInputCommit"]==review_ledger.FROZEN_INPUT
                  and overlay["ledgerSourcesSha256"]==r1.SOURCE_LEDGER_SHA256,"ledger identity")
    previous=json.loads((PATH/"source-evidence-r1.json").read_text("utf-8"),
                        object_pairs_hook=audit.unique)
    previous_stats=r1.validate(previous)
    prior_ids={row["sourceId"] for row in previous["records"]}
    batches=[audit.load(n) for n in range(1,15)]
    ledger=review_ledger.build_ledger(batches)
    sources={s["sourceId"]:s for s in ledger["sources"]}
    seen=set()
    records=overlay["records"]
    audit.require(isinstance(records,list),"records")
    stats={"records":0,"pagesObserved":0,"sourceUnverified":0,"metadataRightsHold":0,
           "conceptLocations":0,"dateKindSpecified":0,"dateKindUnspecified":0,"dateMissing":0,
           "rightsLocatorAdded":0,"activeSections":0,"holdSections":0,"approved":0}
    for row in records:
        ident=row["sourceId"]
        audit.require(ident not in prior_ids,"prior round overlap")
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
                       row["ledgerRowDigest"],row["sourceDigest"])
                      ==(s["url"],s["originalPageDate"],s["publisherPolicy"],
                         audit.knowledge.canonical_hash(s),audit.knowledge.canonical_hash(actual[0])),
                      "source binding")
        audit.require(row["batchBindings"]==expected
                      and row["sectionDigests"]==sorted(x["sectionDigest"] for x in uses),
                      "batch or section binding")
        validate_observation(row)
        stats["records"]+=1
        stats["activeSections"]+=len(uses)
        if row["status"]=="source-unverified":
            stats["sourceUnverified"]+=1
            continue
        stats["pagesObserved"]+=1
        if row["status"]=="metadata-rights-hold":
            stats["metadataRightsHold"]+=1
            stats["holdSections"]+=len(uses)
        else:
            stats["conceptLocations"]+=1
        if row["observedPageDate"] is None:
            stats["dateMissing"]+=1
        elif row["dateKind"]=="displayed date, kind unspecified":
            stats["dateKindUnspecified"]+=1
        else:
            stats["dateKindSpecified"]+=1
        stats["rightsLocatorAdded"]+=s["rightsLocator"] is None and bool(row["rightsLocator"])
    audit.require(seen==IDS and (seen|prior_ids)=={k for k,s in sources.items() if s["rightsLocator"] is None},
                  "round scope")
    audit.require(audit.knowledge.canonical_hash(overlay)==EVIDENCE_SNAPSHOT,"evidence snapshot")
    stats["combinedRightsLocatorNotes"]=previous_stats["rightsLocatorAdded"]+stats["rightsLocatorAdded"]
    stats["combinedConceptLocations"]=previous_stats["verificationAdded"]+stats["conceptLocations"]
    stats["remainingDateKindNotConfirmed"]=ledger["summary"]["sourceDateKindNotRecorded"]         -previous_stats["dateKindSpecified"]-stats["dateKindSpecified"]
    return stats


if __name__=="__main__":
    print(json.dumps(validate(json.loads((PATH/"source-evidence-r2.json").read_text("utf-8"),
                                         object_pairs_hook=audit.unique)),sort_keys=True))
