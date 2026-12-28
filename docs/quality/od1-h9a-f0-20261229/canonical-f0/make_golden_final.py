"""Independent Python hashlib reference; generates test fixtures, NOT a production codec."""
import hashlib
from pathlib import Path
def frame(layer,fields):
    out=("HDOD1-F0/1:"+layer+";").encode("ascii")
    for k,v in fields:
        out+=k.encode("ascii")+b"="
        if v is None: out+=b"N;"
        else:
            b=str(v).encode("utf-8",errors="strict")
            out+=b"T"+str(len(b)).encode("ascii")+b":"+b+b";"
    return out
def sha(b):return hashlib.sha256(b).hexdigest()
def result(status,b=None):
    return status if b is None else f"{status}|{len(b)}|{sha(b)}|{b.hex()}"
def native(v=2,client="client",record="id",space="space",kind="weight",offset=28800,zone=None):
    return frame("native-evidence",[("space",space),("namespace","android.hc.v1"),("kind",kind),("issuer","o"),("record",record),("client",client),("nativeVersion",v),("rawValue","61000.0"),("unit","g"),("utc","2026-11-01T06:00:00Z"),("offsetSeconds",offset),("zone",zone)])
def origin(record="id",issuer="o",instance="verified-hc-origin-instance",subject="subject-opaque",kind="weight"):
    return frame("origin",[("subject",subject),("domain","measurement"),("sourceType","HC"),("namespace","android.hc.v1"),("kind",kind),("issuer",issuer),("originalInstance",instance),("record",record)])
def raw(value):
    return frame("raw",[("rawEvidenceType","fixture-exact-original-utf8"),("bytes",value)])
def f(rec,rev,parent,version,client="client",value="体重|61000.0;g\r\n",issuer="o"):
    o=origin(rec,issuer)
    return frame("fact",[("origin",o.decode()),("revision",rev),("parent",parent),("action","ADD" if parent is None else "EDIT"),("sourceNativeVersion",version),("clientAnchor",client),("rawDigest",sha(raw(value)))])
a1=f("id","r1",None,1)
a2=f("id","r2","r1",2)
b1=f("id-b","p1",None,1)
# Stable independent root order is the lexicographic UTF-8 (origin frame, revision frame) pair.
# id has T2:id, id-b has T4:id-b, so this declared expected order is A-r1/A-r2/B-p1.
def grp(facts,op="op-a"):
    return frame("group",[("subject","subject-opaque"),("domain","measurement"),("author","author-replica"),("operation",op),("count",len(facts))]+[(f"fact{i+1}",x.decode()) for i,x in enumerate(facts)])
g=grp([a1,a2,b1]);g_changed=grp([a1,f("id","r2","r1",2,value="体重|62000.0;g\r\n"),b1])
def identity(binding="binding-a",generation=1):
    return frame("batch-identity",[("protocol","OD1"),("direction","upload"),("target","target-opaque"),("subject","subject-opaque"),("binding",binding),("generation",generation),("sourceInstance","verified-hc-origin-instance"),("batchId","batch-a")])
def batch(group,binding="binding-a",generation=1):
    return frame("candidate-batch",[("identity",identity(binding,generation).decode()),("domainVersion",1),("mappingVersion",1),("sequence",1),("groupDigest",sha(group)),("group",group.decode())])
def projection(value):
    return frame("projection",[("projectionVersion",1),("schema","weight-summary"),("approvedLineage","opaque-approved-lineage"),("value",value),("unit","g")])
def ref(case):
    if case=="sha-abc":return result("SHA",b"abc")
    if case=="native-empty-source":return result("REVIEW_UNKNOWN_SOURCE",native(record=""))
    if case=="native-client-empty":return result("REVIEW_UNKNOWN_CLIENT",native(client=""))
    if case=="native-beyond-int":return result("LOCAL_EVIDENCE_ONLY",native(2147483648))
    if case=="native-negative":return result("REVIEW_UNKNOWN_VERSION",native(-1))
    if case=="native-offset-null":return result("LOCAL_EVIDENCE_ONLY",native(offset=None))
    if case=="native-offset-zero":return result("LOCAL_EVIDENCE_ONLY",native(offset=0))
    if case=="native-explicit-zone":return result("LOCAL_EVIDENCE_ONLY",native(zone="Asia/Shanghai"))
    if case=="native-zone-hint":return result("LOCAL_EVIDENCE_ONLY",native())
    if case=="native-valid":return result("LOCAL_EVIDENCE_ONLY",native())
    if case=="native-max-safe":return result("LOCAL_EVIDENCE_ONLY",native(9007199254740991))
    if case=="native-over-safe":return result("REVIEW_NONPORTABLE",native(9007199254740992))
    if case=="native-max-long":return result("REVIEW_NONPORTABLE",native(9223372036854775807))
    if case=="native-null-version":return result("REVIEW_UNKNOWN_VERSION",native(None))
    if case=="native-no-client":return result("REVIEW_UNKNOWN_CLIENT",native(None,None))
    if case=="native-long-id":return result("REVIEW_NONPORTABLE",native(record="x"*97))
    if case=="native-space-different":return result("LOCAL_EVIDENCE_ONLY",native(space="restored-space"))
    if case=="native-null-not-zero":return result("REVIEW_UNKNOWN_VERSION",native(0))
    if case=="native-no-grant":return "DENIED"
    if case in {"origin-verified","origin-transport-change","origin-space-change","origin-region-hint-change","origin-client-change"}:return result("ORIGIN",origin())
    if case=="origin-other-issuer":return result("ORIGIN",origin(issuer="other"))
    if case=="origin-other-instance":return result("ORIGIN",origin(instance="other-verified-instance"))
    if case=="origin-other-subject":return result("ORIGIN",origin(subject="subject-b"))
    if case=="origin-other-kind":return result("ORIGIN",origin(kind="sleep"))
    if case in {"origin-no-proof","origin-provider-hint","origin-no-subject"}:return "REVIEW_NO_ORIGIN"
    if case in {"origin-unbound-issuer","origin-unbound-record","origin-unbound-kind"}:return "REVIEW_NO_ORIGIN"
    if case=="origin-denied":return "DENIED"
    if case=="raw-utf8":return result("RAW",raw("体重|61000.0;g\r\n"))
    if case=="raw-delimiter":return result("RAW",raw("a=;:N;\x00"))
    if case=="raw-unicode-composed":return result("RAW",raw("\u00e9"))
    if case=="raw-unicode-decomposed":return result("RAW",raw("e\u0301"))
    if case=="raw-no-bytes":return "REVIEW_NO_RAW"
    if case=="raw-invalid-unicode":return "REVIEW_INVALID_UTF8"
    if case=="fact-valid":return result("FACT",a1)
    if case=="fact-advance":return result("FACT",a2)
    if case=="fact-raw-change":return result("FACT",f("id","r1",None,1,value="体重|62000.0;g\r\n"))
    if case=="fact-anchor-change":return result("FACT",f("id","r1",None,1,client="other-client"))
    if case=="fact-raw-lexical-change":return result("FACT",f("id","r1",None,1,value="体重|61000;g\r\n"))
    if case=="fact-beyond-int":return result("FACT",f("id","r1",None,2147483648))
    if case=="fact-max-safe":return result("FACT",f("id","r1",None,9007199254740991))
    if case in {"fact-over-safe","fact-null-version","fact-no-client"}:return "REVIEW_NATIVE_VERSION"
    if case=="fact-long-id":return "REVIEW_NONPORTABLE"
    if case=="fact-empty-client":return "REVIEW_NATIVE_VERSION"
    if case=="fact-native-only":return "REVIEW_NO_RAW"
    if case in {"group-ordered","group-reversed","group-permuted"}:return result("GROUP",g)
    if case=="group-raw-change":return result("GROUP",g_changed)
    if case=="group-dup":return "REVIEW_DUPLICATE"
    if case=="group-missing-parent":return "REVIEW_PARENT"
    if case=="group-cross-origin-parent":return "REVIEW_PARENT"
    if case=="group-kind-mismatch":return "REVIEW_DOMAIN"
    if case=="group-cycle":return "REVIEW_CYCLE"
    if case=="group-fork":return "REVIEW_FORK"
    if case=="group-client-changed":return "REVIEW_ANCHOR"
    if case=="group-other-subject":return "REVIEW_SCOPE"
    if case in {"group-empty","group-limit101"}:return "REVIEW_GROUP"
    if case=="group-stale":return "REVIEW_NATIVE_VERSION"
    if case in {"stage-forward-reverse","stage-reverse-forward"}:return "STAGED|REPLAY_GROUP"
    if case=="stage-change":return "STAGED|GROUP_CONFLICT"
    if case in {"batch-identity","batch-identity-payload-change"}:return result("IDENTITY",identity())
    if case=="batch-identity-generation-change":return result("IDENTITY",identity("binding-new",2))
    if case in {"batch-ordered","batch-reordered"}:return result("CANDIDATE_BATCH",batch(g))
    if case=="batch-content-change":return result("CANDIDATE_BATCH",batch(g_changed))
    if case=="batch-generation-change":return result("CANDIDATE_BATCH",batch(g,"binding-new",2))
    if case=="batch-same-id-content-conflict":return "STAGED|BATCH_CONFLICT"
    if case in {"projection-hidden-a","projection-hidden-b","projection-hidden-none"}:return result("PROJECTION",projection("61000.0"))
    if case=="projection-visible-change":return result("PROJECTION",projection("62000.0"))
    if case=="projection-authorized-null":return result("PROJECTION",projection(None))
    if case=="projection-unauthorized-null":return "DENIED"
    if case=="projection-unauthorized":return "DENIED"
    raise AssertionError(case)
cases="""sha-abc native-valid native-empty-source native-client-empty native-beyond-int native-negative native-offset-null native-offset-zero native-explicit-zone native-zone-hint native-max-safe native-over-safe native-max-long native-null-version native-no-client native-long-id native-space-different native-null-not-zero native-no-grant
origin-verified origin-transport-change origin-space-change origin-region-hint-change origin-client-change origin-other-issuer origin-other-instance origin-other-subject origin-other-kind origin-no-proof origin-provider-hint origin-no-subject origin-unbound-issuer origin-unbound-record origin-unbound-kind origin-denied
raw-utf8 raw-delimiter raw-unicode-composed raw-unicode-decomposed raw-no-bytes raw-invalid-unicode
fact-valid fact-advance fact-raw-change fact-anchor-change fact-raw-lexical-change fact-beyond-int fact-max-safe fact-over-safe fact-null-version fact-no-client fact-empty-client fact-long-id fact-native-only
group-ordered group-reversed group-permuted group-raw-change group-dup group-missing-parent group-cross-origin-parent group-kind-mismatch group-cycle group-fork group-client-changed group-stale group-other-subject group-empty group-limit101 stage-forward-reverse stage-reverse-forward stage-change
batch-identity batch-identity-payload-change batch-identity-generation-change batch-ordered batch-reordered batch-content-change batch-generation-change batch-same-id-content-conflict
projection-hidden-a projection-hidden-b projection-hidden-none projection-visible-change projection-authorized-null projection-unauthorized projection-unauthorized-null""".split()
target=Path(__file__).with_name("canonical-vectors-final.tsv")
data="case\texpected\n"+"".join(f"{case}\t{ref(case)}\n" for case in cases)
target.write_text(data,encoding="utf-8")
print(f"generated {len(cases)} fixed golden, sha256 {sha(data.encode())}")
