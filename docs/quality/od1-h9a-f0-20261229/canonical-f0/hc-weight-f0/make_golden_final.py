"""Independent fixed D3 synthetic HC/P1 weight golden; never a real SDK serializer."""
from pathlib import Path
import hashlib,struct
def frame(layer,fields):
    b=("HDOD1-F0/1:"+layer+";").encode()
    for k,v in fields:
        b+=k.encode()+b"="
        if v is None:b+=b"N;"
        else:
            x=str(v).encode("utf-8","strict");b+=b"T"+str(len(x)).encode()+b":"+x+b";"
    return b
def digest(b):return hashlib.sha256(b).hexdigest()
def result(s,b=None):return s if b is None else f"{s}|{len(b)}|{digest(b)}|{b.hex()}"
def original(**changes):
    o=dict(namespace="android.hc.v1",kind="weight",issuer="o",record="id",client="client",nativeVersion=2,observedUtc="2026-11-01T06:00:00Z",offsetSeconds=28800,offsetMinutes=480,originalZone=None,rawValue="61000.0",rawUnit="g",precision=1,rawBits=struct.unpack(">q",struct.pack(">d",61000.0))[0],sourceSavedUtc="2026-11-02T06:00:00.001Z",recordingMethod=1,device=None)
    o.update(changes);return o
def raw(o):return frame("hc-weight-raw-fixture",list(o.items()))
def origin(o,subject="subject-opaque",instance="verified-hc-origin-instance"):
    return frame("origin",[("subject",subject),("domain","measurement"),("sourceType","HC"),("namespace",o["namespace"]),("kind",o["kind"]),("issuer",o["issuer"]),("originalInstance",instance),("record",o["record"])])
def fact(o,subject="subject-opaque",instance="verified-hc-origin-instance"):
    r=raw(o)
    return result("FACT",frame("hc-weight-fact-fixture",[("origin",origin(o,subject,instance).decode()),("schemaVersion",1),("revisionRef",f'native-rev:{o["nativeVersion"]}'),("rawDigest",digest(r)),("typed",r.decode())]))
def projection(v):
    return result("PROJECTION",frame("projection",[("projectionVersion",1),("schema","weight-summary"),("approvedLineage","opaque-approved-lineage"),("value",v),("unit","g")]))
def expected(c):
    if c in {"valid","valid-transport-hint","valid-new-explicit-local-proof","valid-region-hint"}:return fact(original())
    if c=="valid-beyond-int":return fact(original(nativeVersion=2147483648))
    if c=="valid-max-safe":return fact(original(nativeVersion=9007199254740991))
    if c=="valid-other-id":return fact(original(record="id-other"))
    if c=="valid-other-issuer":return fact(original(issuer="issuer-other"))
    if c=="valid-other-subject":return fact(original(),subject="subject-other")
    if c=="valid-other-instance":return fact(original(),instance="verified-other-instance")
    if c=="valid-value-changed":return fact(original(rawValue="62000.5",rawBits=struct.unpack(">q",struct.pack(">d",62000.5))[0]))
    if c=="valid-saved-changed":return fact(original(sourceSavedUtc="2026-11-03T06:00:00.001Z"))
    if c=="valid-observed-changed":return fact(original(observedUtc="2026-11-01T07:00:00.123Z"))
    if c=="valid-offset-zero":return fact(original(offsetSeconds=0,offsetMinutes=0))
    if c=="valid-device-changed":return fact(original(device="synthetic-device"))
    if c=="window-inclusive-start":return fact(original(observedUtc="2026-01-01T00:00:00Z"))
    if c=="valid-version-advance":return fact(original(nativeVersion=3))
    if c in {"mutate-time","mutate-value","mutate-unit","mutate-offset","mutate-zone","mutate-saved","mutate-version","mutate-precision","mutate-bits","mutate-device"}:return "REVIEW_RAW_MISMATCH"
    if c in {"owner-empty","space-empty","window-narrowed","window-reversed","window-invalid"}:return "DENIED"
    if c=="raw-invalid-utf8":return "REVIEW_INVALID_UTF8"
    if c=="group-time-mismatch":return "REVIEW_RAW_MISMATCH"
    if c=="group-exact-replay":return "STAGED|REPLAY_GROUP"
    if c in {"group-change-value","group-change-save","group-change-device"}:return "STAGED|GROUP_CONFLICT"
    if c in {"projection-owner-empty","projection-space-empty"}:return "DENIED"
    if c in {"wrong-owner","wrong-space","wrong-epoch","wrong-partition","wrong-issuer","wrong-record","wrong-client","wrong-kind","revoked","no-exchange","raw-unapproved","unproved-instance","guessed-region","missing-subject","window-end"}:return "DENIED"
    if c in {"missing-raw","empty-raw"}:return "REVIEW_NO_RAW"
    if c in {"invalid-id","invalid-client","overlong-id"}:return "REVIEW_ID"
    if c in {"version-null","version-zero","version-over-safe"}:return "REVIEW_VERSION"
    if c in {"wrong-unit-full","value-invalid","value-zero","value-too-large","wrong-precision-full","wrong-bits-full"}:return "REVIEW_VALUE"
    if c in {"offset-null-full","offset-nonminute-full","offset-mismatch-full","offset-over-full","zone-full","obs-subms-full","obs-invalid-date","saved-subms-full","saved-missing"}:return "REVIEW_TIME"
    if c=="invalid-metadata":return "REVIEW_METADATA"
    if c in {"same-revision-changed-value","same-revision-changed-save","same-revision-changed-device"}:return "SAME_ORIGIN|REVISION_CONFLICT"
    if c in {"same-value-other-id","same-value-other-issuer","same-value-other-subject","same-value-other-instance"}:return "DISTINCT_ORIGIN"
    if c=="exact-replay":return "SAME_ORIGIN|REPLAY"
    if c in {"projection-hidden-a","projection-hidden-b","projection-hidden-none"}:return projection("61000.0")
    if c=="projection-null":return projection(None)
    if c in {"projection-unapproved","projection-wrong-epoch","projection-wrong-value"}:return "DENIED"
    raise AssertionError(c)
cases="""valid valid-transport-hint valid-new-explicit-local-proof valid-region-hint valid-beyond-int valid-max-safe valid-other-id valid-other-issuer valid-other-subject valid-other-instance valid-value-changed valid-saved-changed valid-observed-changed valid-offset-zero valid-device-changed valid-version-advance window-inclusive-start
mutate-time mutate-value mutate-unit mutate-offset mutate-zone mutate-saved mutate-version mutate-precision mutate-bits mutate-device
owner-empty space-empty window-narrowed window-reversed window-invalid wrong-owner wrong-space wrong-epoch wrong-partition wrong-issuer wrong-record wrong-client wrong-kind revoked no-exchange raw-unapproved unproved-instance guessed-region missing-subject window-end
missing-raw empty-raw raw-invalid-utf8 invalid-id invalid-client overlong-id version-null version-zero version-over-safe wrong-unit-full value-invalid value-zero value-too-large wrong-precision-full wrong-bits-full offset-null-full offset-nonminute-full offset-mismatch-full offset-over-full zone-full obs-subms-full obs-invalid-date saved-subms-full saved-missing invalid-metadata
same-revision-changed-value same-revision-changed-save same-revision-changed-device same-value-other-id same-value-other-issuer same-value-other-subject same-value-other-instance exact-replay group-time-mismatch group-exact-replay group-change-value group-change-save group-change-device projection-hidden-a projection-hidden-b projection-hidden-none projection-null projection-unapproved projection-wrong-epoch projection-wrong-value projection-owner-empty projection-space-empty""".split()
data="case\texpected\n"+"".join(f"{c}\t{expected(c)}\n" for c in cases)
Path(__file__).with_name("weight-vectors-final.tsv").write_text(data,encoding="utf-8")
print(f"generated {len(cases)} fixed D3 weight golden, sha256 {digest(data.encode())}")
