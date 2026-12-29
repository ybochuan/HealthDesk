"""B2 read-only synthetic review oracle. Never accepts real receipts, permissions,
archives or operational requests. Independent expected values are fixture inputs,
not a production provenance verification/authentication mechanism.
"""
import hashlib
import json
import re

class Invalid(ValueError): pass
def need(v):
    if not v: raise Invalid()
def shape(obj,keys):
    need(type(obj) is dict and set(obj)==set(keys.split()))
def sha(v):
    need(type(v) is str and re.fullmatch(r"[a-f0-9]{64}",v) is not None)
def owner(v):
    need(type(v) is list and len(v)==3 and all(type(x) is str and x.startswith("synthetic-") and 10<len(x)<=96 for x in v))
def ident(v):
    need(type(v) is str and v.startswith("synthetic-") and 10<len(v)<=96)
def number(v,n):
    need(type(v) is int and v==n)
def digest(obj):
    return hashlib.sha256(json.dumps(obj,sort_keys=True,separators=(",",":"),allow_nan=False).encode("ascii")).hexdigest()

def review(history,query,mapping,evidence):
    """Result vocabulary has no adopt, sync, write, commit, receipt or grant."""
    try:
        shape(history,"source source_id intent intent_digest state")
        shape(query,"owner source_id operation intent_digest")
        shape(evidence,"history_digest archive mapping_digest selected_target scope")
        owner(query["owner"]); owner(evidence["selected_target"])
        for key in ["source_id","intent_digest"]: sha(query[key]); sha(history[key])
        for key in ["history_digest","archive","mapping_digest"]:sha(evidence[key])
        ident(query["operation"])
        need(history["state"]=="COMMITTED")
        source=history["source"]
        shape(source,"owner kind locator revision file fact projection")
        owner(source["owner"]); number(source["revision"],1)
        need(source["kind"]=="FIT" and source["locator"]=="session/0")
        for key in ["file","fact","projection"]:sha(source[key])
        need(history["source_id"]==digest(["B2-test-source",source])==query["source_id"])
        intent=history["intent"]
        shape(intent,"owner source_id operation action expected_revision")
        need(intent["owner"]==source["owner"] and intent["source_id"]==history["source_id"])
        number(intent["expected_revision"],0)
        need(intent["action"]=="sportImport" and intent["operation"]==query["operation"])
        need(history["intent_digest"]==digest(["B2-test-intent",intent])==query["intent_digest"])
        need(evidence["history_digest"]==digest(["B2-test-historical-evidence",history]))
        if mapping is None:
            need(query["owner"]==source["owner"])
            return "REVIEW_SAME_ORIGIN_ONLY"
        shape(mapping,"origin target source_id history_digest scope archive mapping_id")
        owner(mapping["origin"]);owner(mapping["target"]);ident(mapping["mapping_id"])
        need(mapping["origin"]==source["owner"] and mapping["target"]==query["owner"]==evidence["selected_target"])
        # Fixture models the specific new-account/new-member restore path, not
        # arbitrary device rebinds or the already-live source partition.
        need(mapping["origin"][0]!=mapping["target"][0] and mapping["origin"][1]!=mapping["target"][1] and mapping["origin"][2]!=mapping["target"][2])
        need(mapping["source_id"]==history["source_id"] and mapping["history_digest"]==evidence["history_digest"])
        need(mapping["archive"]==evidence["archive"] and mapping["scope"]==evidence["scope"]=="HealthOnly")
        need(evidence["mapping_digest"]==digest(["B2-test-mapping",mapping]))
        return "REVIEW_RESTORE_MAPPING_ONLY"
    except (ValueError,TypeError,KeyError,RecursionError,OverflowError):
        # Intentionally one neutral outcome for every rejected owner/intent,
        # unknown/cancelled state and incomplete or mismatched mapping.
        return "UNKNOWN"
