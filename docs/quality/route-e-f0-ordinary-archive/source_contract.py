"""Read exact frozen Rust source and extract small SQL/constant slices.
Python runs the selected SQL verbatim; it DOES NOT compile Rust, run Vault,
authenticate scope, verify HDMB or execute the actual native receipt validator."""
from pathlib import Path
from hashlib import sha1,sha256
import json
import os
import re
import tomllib

HERE=Path(__file__).resolve().parent
META=json.loads((HERE/"frozen-sources.json").read_text("utf-8"))
ROOT=Path(os.environ.get("F0_SOURCE_ROOT",HERE.parents[2])).resolve()
S={}
for item in META["files"]:
    p=(ROOT/item["path"]).resolve()
    if not p.is_relative_to(ROOT):raise RuntimeError("frozen path escapes root")
    raw=p.read_bytes()
    if (len(raw)!=item["size"] or sha256(raw).hexdigest()!=item["sha256"] or
            sha1(b"blob "+str(len(raw)).encode()+b"\0"+raw).hexdigest()!=item["git_blob"]):
        raise RuntimeError("frozen source mismatch: "+item["path"])
    S[item["path"]]=raw.decode("utf-8")
def lines(path,start,end):
    return "\n".join(S[path].splitlines()[start-1:end])
P="p1/core/src/"
SCOPE=P+"p4_weather_history/scope_v2.rs"
TRANSFER=P+"p4_weather_history/transfer.rs"
SCOPE_COPY=P+"p4_weather_history/scope_v2/scope_copy.rs"
SCOPE_RESTORE=P+"p4_weather_history/scope_v2/restore.rs"
LIB=P+"lib.rs"
R3=P+"r3_delivery.rs"
LEDGER=P+"ingest_ledger.rs"
HOLDER=P+"accounts_device_ingest.rs"
FAMILY=P+"family_backup.rs"

def sql_one(text):
    # Exact Rust ordinary string literal from the selected frozen source span.
    hit=re.findall(r'"([^"]+)"',text)
    if len(hit)!=1:raise AssertionError("not exactly one selected literal")
    return hit[0]
MAIN_RESERVED=sql_one(lines(SCOPE,9,18))
TEMP_RESERVED=sql_one(lines(SCOPE,20,29))
OLD_HEADER_DDL=re.search(r'r#"(.*?)"#',lines(SCOPE,47,53),re.S).group(1)
SCHEMA_OBJECTS=sql_one(lines(LIB,398,398))
ATTACHED=sql_one(lines(SCOPE,74,74))
TEMP_ANY=sql_one(lines(SCOPE,79,79))
OLD_HEADER_COUNT=sql_one(lines(SCOPE,105,105))
RECEIPT_DDL=tuple(x[1] for x in re.findall(r'\("(r2_(?:receipt|fact|head))","([^"]+)"\)',lines(LEDGER,19,23)))
if len(RECEIPT_DDL)!=3:raise AssertionError("R2/R3 source DDL missing")
RECEIPT_SELECT=sql_one(lines(LEDGER,648,648))
PARTITION_DOMAIN=sql_one(lines(R3,181,181))
FACT_NS_FMT=sql_one(lines(LEDGER,289,289))
RECEIPT_NS_FMT=sql_one(lines(LEDGER,294,294))

def legacy_reserved(db):
    # Evaluate exact legacy main and temp query as in reject_legacy_header.
    return db.execute(MAIN_RESERVED).fetchone() is not None or db.execute(TEMP_RESERVED).fetchone() is not None

def schema_objects(db):
    # Exact query and newline normalization in lib.rs; fixture adapter uses Python tuple.
    return tuple((t,n,b,ddl.replace("\r\n","\n") if ddl is not None else None)
                 for t,n,b,ddl in db.execute(SCHEMA_OBJECTS))
def v2_layout_fixture(db,reference):
    # Translation of the actual old layout_header guard, using exact SQL/DDL.
    if db.execute(ATTACHED).fetchone() or db.execute(TEMP_ANY).fetchone():return False
    if not db.execute(MAIN_RESERVED).fetchone():return False
    reserved=lambda name:name.lower().startswith("member_archive_scope_")
    actual=tuple(r for r in schema_objects(db) if reserved(r[1]) or reserved(r[2]))
    return actual==schema_objects(reference) and db.execute(OLD_HEADER_COUNT).fetchone()[0]==1

def partition(account,member,binding):
    # IDs here are ASCII lower-case synthetic hex; serde_json tuple framing
    # matches canonical compact UTF-8 for these fixtures (not general serde emulation).
    data=json.dumps([PARTITION_DOMAIN,account,member,binding],separators=(",",":"),ensure_ascii=False).encode()
    return sha256(data).hexdigest()
def fact_ns(part,ns):
    return FACT_NS_FMT.format(part,ns)
def receipt_ns(part,gen,ns):
    return RECEIPT_NS_FMT.format(part,gen,ns)
def rust_lock():
    lock=tomllib.loads(S["p1/core/Cargo.lock"])
    return {p["name"]:(p["version"],p.get("checksum")) for p in lock["package"] if p["name"]=="rusqlite"}

def static_boundary():
    """Pinned, deliberately static call-site assertions (not a control-flow compiler)."""
    core=lines(LIB,517,615)
    assert "private_space::snapshot_any(source)?" in core
    assert "private_space::install_store(&tx, store)?" in core
    assert "private_space::copy_store_files(source, &tx, store)?" in core
    assert "private_space::snapshot_any(&check)? != private" in core
    assert "copy_rebuilt_known_core(" in lines(LIB,489,511)
    assert "RequestedScope::Full" in lines(LIB,855,875)
    assert "copy_rebuilt_known_core(" in lines(SCOPE_COPY,188,269)
    assert "preflight_source" in lines(SCOPE_COPY,188,269)
    assert "Never copy a single weather row/link/event" in lines(SCOPE_COPY,188,269)
    assert "copy_rebuilt_known_core(" in lines(SCOPE_RESTORE,35,90)
    assert "copy_rebuilt_known_core(" in lines(SCOPE_RESTORE,135,202)
    assert "RequestedScope::Full" in lines(FAMILY,158,220)
    assert "scope_v2::pack" in lines(FAMILY,158,220)
    assert "scope_v2::restore_member" in lines(FAMILY,394,489)
    assert "Full,\n    HealthOnly," in lines(TRANSFER,11,16)
    assert "request.schema_version != 2" in lines(TRANSFER,27,36)
    assert "if scope != RequestedScope::Full" in lines(TRANSFER,58,95)
    assert "return Err(ec::INTERNAL_UNAVAILABLE);" in lines(TRANSFER,58,95)
    assert "reject_legacy_header(&db)?" in lines(LIB,329,352)
    assert "p.provenance.batch_digest != digest" in lines(LEDGER,632,672)
    assert "verify_positions(db, seq, &p, true)?" in lines(LEDGER,632,672)
    assert "&authority.account" in lines(HOLDER,67,109) and "&authority.member" in lines(HOLDER,67,109)
    assert "historical_scope" in lines(HOLDER,67,109)
    assert "An absent, inconsistent or unreadable receipt never establishes non-delivery" in lines(HOLDER,100,109)
    return True

