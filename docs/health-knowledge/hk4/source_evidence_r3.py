"""Read-only R3 source metadata index; all review and distribution states remain pending."""
from collections import Counter
from datetime import date
import json
from pathlib import Path
import re
from urllib.parse import urlsplit
import audit
import review_ledger
import source_evidence as r1
import source_evidence_r2 as r2

BASE_COMMIT="a3ffa4d030f130b8419de267657b12a77cbc54d0"
EVIDENCE_SNAPSHOT="9702eb075638dd3af812a76e2b7c88f5217104af7a0706c60cadb1df32de3b45"
PATH=audit.HERE/"review-ledger"
GROUPS={"r3-a":["abthy","acr","acth","activity","bil","bili","bnp","ck","cort","cp","cr","crp","crystals","dd","dm","esr","factors","ferritin","fga","flu","gfr","gly"],"r3-b":["habits","hbv","hct","hcv","hcy","hem","hep6","hgb","ig","ins","iron","ket","kidney","lipids","liver","lp","mma","nit","nutrition7","older","pct","pigment"],"r3-c":["pre","pt","pth","ptt","salt7","screen","screening","sedprep","sleep7","sleepdx","start","steward","stress7","tfour","trop","tsh","tthree","urinecells","uro","vitd","water","weights7"]}
ROW_KEYS={"sourceId","originalUrl","originalPageDate","observedUrl","observedTitle",
          "observedPageDate","dateKind","dateLocator","dateNote","checkDate","status",
          "failureReason","verification","policyUrl","rightsNote","rightsDisposition"}

def text(value):
    return isinstance(value,str) and bool(value.strip())

def valid_url(value):
    if not text(value):return False
    try:
        parsed=urlsplit(value)
        return parsed.scheme=="https" and bool(parsed.hostname) and parsed.username is None and parsed.password is None
    except ValueError:
        return False

def check_observed_date(stamp,checked):
    if not isinstance(stamp,str):return False
    try:
        if re.fullmatch(r"\d{4}-\d{2}-\d{2}",stamp):
            return date.fromisoformat(stamp)<=checked
        if re.fullmatch(r"\d{4}-\d{2}",stamp):
            return date.fromisoformat(stamp+"-01")<=checked
        if re.fullmatch(r"\d{4}",stamp):
            return date.fromisoformat(stamp+"-01-01")<=checked
    except ValueError:
        return False
    return False

def validate_observation(row):
    audit.require(isinstance(row,dict) and set(row)==ROW_KEYS,"record shape")
    audit.require(row["rightsDisposition"] in ("pending","hold-replace-or-authorize"),"draft only")
    audit.require(row["checkDate"]=="2026-12-30","check date")
    checked=date.fromisoformat(row["checkDate"])
    audit.require(text(row["rightsNote"]),"rights note")
    status=row["status"]
    if status=="source-unverified":
        audit.require(row["rightsDisposition"]=="pending" and text(row["failureReason"])
                      and text(row["dateNote"]) and "来源待核实" in row["dateNote"]
                      and row["verification"] is None,"source unverified")
        # Partial metadata is a clue only. Never attribute a verified concept to it.
        if row["observedPageDate"] is not None:
            audit.require(check_observed_date(row["observedPageDate"],checked),"date value")
        return
    audit.require(status in ("page-observed","metadata-rights-hold") and valid_url(row["observedUrl"])
                  and text(row["observedTitle"]),"source status")
    audit.require(row["rightsDisposition"]==("hold-replace-or-authorize" if status=="metadata-rights-hold" else "pending"),"draft only")
    if status=="page-observed":
        audit.require(row["failureReason"] is None,"source status")
        v=row["verification"]
        audit.require(isinstance(v,dict) and set(v)=={"locator","scope"} and all(text(x) for x in v.values()),"verification evidence")
    else:
        # Metadata-only hold does not count concept locations, whether a metadata note is present or not.
        v=row["verification"]
        audit.require(v is None or (isinstance(v,dict) and set(v)=={"locator","scope"} and all(text(x) for x in v.values())),"verification evidence")
    stamp=row["observedPageDate"]
    note=row["dateNote"]
    if stamp is None:
        audit.require(row["dateKind"] is None and text(note) and ("原网页未标注日期" in note or "未标注日期" in note or "日期未注明" in note or "未见日期" in note),"date note")
    else:
        audit.require(check_observed_date(stamp,checked),"date value")
        audit.require(text(row["dateLocator"]),"date locator")
        audit.require(row["dateKind"] is None or text(row["dateKind"]),"date kind")
        if row["dateKind"] is None or not is_explicit_kind(row["dateKind"]):
            audit.require(text(note),"date note")
        if stamp!=row["originalPageDate"]:
            audit.require(text(note),"date note")

def is_explicit_kind(kind):
    if not text(kind):return False
    normalized=kind.lower().replace("-"," ").replace("_"," ").strip()
    return normalized!="page date" and not any(mark in normalized for mark in ("unspecified","unknown","unconfirmed","未明确","未标注","未区分","不明","未注明","displayed date","展示日期","页面日期（性质","日期性质"))

def load_groups():
    return [json.loads((PATH/f"source-evidence-{key}-preflight/observations.json").read_text("utf8"),object_pairs_hook=audit.unique) for key in GROUPS]

def build_overlay(groups):
    r1_data=json.loads((PATH/"source-evidence-r1.json").read_text("utf8"),object_pairs_hook=audit.unique)
    r2_data=json.loads((PATH/"source-evidence-r2.json").read_text("utf8"),object_pairs_hook=audit.unique)
    r1.validate(r1_data)
    prev_stats=r2.validate(r2_data)
    previous={x["sourceId"] for d in (r1_data,r2_data) for x in d["records"]}
    batches=[audit.load(n) for n in range(1,15)]
    ledger=review_ledger.build_ledger(batches)
    sources={x["sourceId"]:x for x in ledger["sources"]}
    expected={x["sourceId"] for x in ledger["sources"] if x["verificationAsRecorded"] is None}-previous
    audit.require(expected=={s for names in GROUPS.values() for s in names} and len(expected)==66,"frozen source scope")
    audit.require(isinstance(groups,list) and len(groups)==len(GROUPS),"group scope")
    top={"schema","group","baseCommit","state","distribution","records"}
    all_rows=[];seen=set()
    for group in groups:
        audit.require(isinstance(group,dict) and set(group)==top and group["schema"]==1 and group["group"] in GROUPS,"group scope")
        audit.require(group["state"]=="draft/unregistered" and group["distribution"]=="blocked","draft only")
        audit.require(group["baseCommit"]==BASE_COMMIT,"group parent")
        audit.require(isinstance(group["records"],list) and sorted(x["sourceId"] for x in group["records"])==sorted(GROUPS[group["group"]]),"group scope")
        for row in group["records"]:
            validate_observation(row)
            ident=row["sourceId"]
            audit.require(ident not in seen and ident not in previous,"group scope")
            seen.add(ident); orig=sources[ident]
            audit.require((row["originalUrl"],row["originalPageDate"],row["policyUrl"])==(orig["url"],orig["originalPageDate"],orig["publisherPolicy"]),"source binding")
            uses=[s for s in ledger["sections"] if s["sourceId"]==ident]
            ns=sorted({s["activeBatch"] for s in uses})
            raw=[batches[n-1]["sources"][ident] for n in ns]
            audit.require(bool(raw) and all(x==raw[0] for x in raw),"source binding")
            all_rows.append({**row,"sourceDigest":audit.knowledge.canonical_hash(raw[0]),
                "ledgerRowDigest":audit.knowledge.canonical_hash(orig),
                "batchBindings":[{"batch":n,"snapshotSha256":audit.SNAPSHOTS[n]} for n in ns],
                "sectionDigests":sorted(s["sectionDigest"] for s in uses)})
    audit.require(seen==expected,"group scope")
    records=sorted(all_rows,key=lambda x:x["sourceId"])
    stats=Counter(x["status"] for x in records)
    orig_date_missing={s["sourceId"] for s in sources.values() if s["originalPageDate"] is not None and s["dateKind"] is None}
    explicit=sum(x["status"]!="source-unverified" and x["observedPageDate"] is not None and is_explicit_kind(x["dateKind"]) and x["observedPageDate"]==x["originalPageDate"] and x["sourceId"] in orig_date_missing for x in records)
    return {"schema":3,"round":"r3","baseReviewCommit":BASE_COMMIT,"frozenInputCommit":review_ledger.FROZEN_INPUT,
            "previousEvidenceSha256":[r1.EVIDENCE_SNAPSHOT,r2.EVIDENCE_SNAPSHOT],
            "previousSourceIds":sorted(previous),"previousRecords":len(previous),
            "state":"draft/unreviewed","distribution":"blocked","reviews":dict.fromkeys(review_ledger.REVIEWS),"approved":0,
            "records":records,"summary":{"records":len(records),"pagesObserved":stats["page-observed"]+stats["metadata-rights-hold"],
            "conceptLocations":stats["page-observed"],"sourceUnverified":stats["source-unverified"],"metadataRightsHold":stats["metadata-rights-hold"],
            "activeSections":sum(len(x["sectionDigests"]) for x in records),
            "additionalDateKindConfirmed":explicit,"observedDateChangedOrDifferentKind":sum(x["status"]!="source-unverified" and x["observedPageDate"]!=x["originalPageDate"] for x in records),"observedDateKindUnspecified":sum(x["status"]!="source-unverified" and x["observedPageDate"] is not None and not is_explicit_kind(x["dateKind"]) for x in records),"remainingOriginalDateKindNotConfirmed":prev_stats["remainingDateKindNotConfirmed"]-explicit,
            "priorRightsLocatorNotes":39,"combinedConceptLocations":prev_stats["combinedConceptLocations"]+stats["page-observed"],
            "unverifiedConceptLocations":105-prev_stats["combinedConceptLocations"]-stats["page-observed"],"approved":0}}

def validate(overlay,groups):
    expected=build_overlay(groups)
    audit.require(overlay==expected and audit.knowledge.canonical_hash(overlay)==EVIDENCE_SNAPSHOT,"evidence snapshot")
    return overlay["summary"]

if __name__=="__main__":
    overlay=json.loads((PATH/"source-evidence-r3.json").read_text("utf8"),object_pairs_hook=audit.unique)
    print(json.dumps(validate(overlay,load_groups()),ensure_ascii=False,sort_keys=True))
